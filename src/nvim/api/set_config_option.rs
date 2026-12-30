use agent_client_protocol::v1::schema::{InitialSessionConfigOption, SessionConfigOptionValue};
use nvim_oxi::{
    Dictionary, Object, ObjectKind,
    conversion::{Error as ConversionError, FromObject},
    lua::Poppable,
};
use tracing::error;

use crate::{
    acp::{Result, error::Error as AcpError},
    api::Api,
    nvim::state::agent::AgentInfo,
};

/// Tuple for two positional arguments: (session_id, config)
pub type SetConfigOptionArgs = (String, SetConfigOptionConfig);

/// The value carried by a config option.
///
/// ACP models these as two shapes: a string `valueId` for select options and a
/// boolean for boolean options. Lua supplies whichever matches the option's
/// `type`, and we forward it verbatim.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigOptionValue {
    ValueId(String),
    Boolean(bool),
}

impl From<ConfigOptionValue> for SessionConfigOptionValue {
    fn from(value: ConfigOptionValue) -> Self {
        match value {
            ConfigOptionValue::ValueId(id) => Self::value_id(id),
            ConfigOptionValue::Boolean(boolean) => Self::boolean(boolean),
        }
    }
}

/// Table with `id` and `value` keys for setting any config option.
#[derive(Debug, Clone, PartialEq)]
pub struct SetConfigOptionConfig {
    pub id: String,
    pub value: ConfigOptionValue,
}

impl FromObject for SetConfigOptionConfig {
    fn from_object(obj: Object) -> std::result::Result<Self, ConversionError> {
        let dict: Dictionary = obj.try_into()?;

        let id: String = dict
            .get("id")
            .and_then(|o| o.clone().try_into().ok())
            .map(|s: nvim_oxi::String| s.to_string())
            .ok_or_else(|| {
                ConversionError::Other("Missing or invalid 'id' field in config table".to_string())
            })?;

        let value_obj = dict.get("value").cloned().ok_or_else(|| {
            ConversionError::Other("Missing 'value' field in config table".to_string())
        })?;

        let value = match value_obj.kind() {
            ObjectKind::Boolean => {
                ConfigOptionValue::Boolean(unsafe { value_obj.as_boolean_unchecked() })
            }
            ObjectKind::String => {
                let s: nvim_oxi::String = value_obj.try_into().map_err(|_| {
                    ConversionError::Other("Invalid string value in config table".to_string())
                })?;
                ConfigOptionValue::ValueId(s.to_string())
            }
            _ => {
                return Err(ConversionError::Other(
                    "'value' must be a string or boolean".to_string(),
                ));
            }
        };

        Ok(Self { id, value })
    }
}

impl Poppable for SetConfigOptionConfig {
    unsafe fn pop(
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<Self, nvim_oxi::lua::Error> {
        let obj = unsafe { Object::pop(lua_state)? };
        Ok(Self::from_object(obj)
            .inspect_err(|e| error!("{:?}", e))
            .unwrap_or_default())
    }
}

impl From<SetConfigOptionConfig> for Object {
    fn from(config: SetConfigOptionConfig) -> Self {
        let mut dict = Dictionary::new();
        dict.insert("id", config.id);
        dict.insert(
            "value",
            match config.value {
                ConfigOptionValue::ValueId(id) => Object::from(id),
                ConfigOptionValue::Boolean(boolean) => Object::from(boolean),
            },
        );
        Object::from(dict)
    }
}

impl nvim_oxi::lua::Pushable for SetConfigOptionConfig {
    unsafe fn push(
        self,
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<i32, nvim_oxi::lua::Error> {
        unsafe { Object::from(self).push(lua_state) }
    }
}

impl Default for SetConfigOptionConfig {
    fn default() -> Self {
        Self {
            id: String::new(),
            value: ConfigOptionValue::ValueId(String::new()),
        }
    }
}

impl From<SetConfigOptionConfig> for InitialSessionConfigOption {
    fn from(config: SetConfigOptionConfig) -> Self {
        Self::new(config.id, SessionConfigOptionValue::from(config.value))
    }
}

/// Parse a Lua array of `{ id, value }` config tables into initial config options.
pub fn parse_initial_config_options(obj: Object) -> Option<Vec<SetConfigOptionConfig>> {
    if obj.kind() != ObjectKind::Array {
        error!("'options' must be an array of config tables");
        return None;
    }
    let array = unsafe { obj.into_array_unchecked() };
    array
        .into_iter()
        .map(SetConfigOptionConfig::from_object)
        .collect::<std::result::Result<Vec<_>, _>>()
        .inspect_err(|e| error!("Error occurred while parsing options: {:?}", e))
        .ok()
}

/// Convert Lua-supplied initial config options for a session setup request.
///
/// Per the `session-options` RFD, clients must not send `configOptions` unless
/// the agent advertises `sessionCapabilities.options`, and malformed entries or
/// duplicate IDs must be caught before reaching the agent.
pub fn into_initial_config_options(
    config_options: Vec<SetConfigOptionConfig>,
    agent_info: &AgentInfo,
) -> Result<Vec<InitialSessionConfigOption>> {
    if config_options.is_empty() {
        return Ok(Vec::new());
    }
    if !agent_info.can_get_session_options() {
        return Err(AcpError::Unsupported("session/options".to_string()));
    }

    let mut ids = std::collections::HashSet::new();
    for option in &config_options {
        if option.id.is_empty() {
            return Err(AcpError::InvalidInput(
                "Invalid options argument: 'id' must not be empty".to_string(),
            ));
        }
        if !ids.insert(option.id.as_str()) {
            return Err(AcpError::InvalidInput(format!(
                "Invalid options argument: duplicate option id '{}'",
                option.id
            )));
        }
    }

    Ok(config_options.into_iter().map(Into::into).collect())
}

impl Api {
    /// Sets any config option by id, regardless of category or value type.
    ///
    /// This is the primitive underneath the convenience setters like
    /// `set_mode` and `set_model`; use it when the option's `id` comes
    /// from `config_options()`, which is the only way to reach boolean options
    /// since their ids are chosen by the agent.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_config_option(&self, (session_id, config): SetConfigOptionArgs) -> Result<()> {
        if config.id.is_empty() {
            return Err(AcpError::Internal(
                "Invalid set_config_option argument: 'id' must be a non-empty string".to_string(),
            ));
        }

        let state = self.state.lock().await;
        state
            .session_info
            .get(&session_id)
            .ok_or_else(|| AcpError::SessionNotFound(session_id.clone()))?;
        drop(state);

        let connection_manager = self.connection_manager.lock().await;
        let connection = connection_manager
            .get_current_connection()
            .await
            .ok_or_else(|| AcpError::Connection("No connection found".to_string()))?;
        let result = connection
            .set_config_option(
                agent_client_protocol::v1::schema::SetSessionConfigOptionRequest::new(
                    session_id,
                    config.id,
                    SessionConfigOptionValue::from(config.value),
                ),
            )
            .await;
        drop(connection_manager);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::v1::schema::SessionConfigKind;
    use pretty_assertions::assert_eq;

    #[test]
    fn config_option_value_from_string_is_value_id() {
        let mut dict = Dictionary::new();
        dict.insert("id", "mode");
        dict.insert("value", "plan");
        let obj = Object::from(dict);

        let result = SetConfigOptionConfig::from_object(obj);

        assert_eq!(
            result,
            Ok(SetConfigOptionConfig {
                id: "mode".to_string(),
                value: ConfigOptionValue::ValueId("plan".to_string()),
            })
        );
    }

    #[test]
    fn config_option_value_from_boolean_is_boolean() {
        let mut dict = Dictionary::new();
        dict.insert("id", "brave_mode");
        dict.insert("value", true);
        let obj = Object::from(dict);

        let result = SetConfigOptionConfig::from_object(obj);

        assert_eq!(
            result,
            Ok(SetConfigOptionConfig {
                id: "brave_mode".to_string(),
                value: ConfigOptionValue::Boolean(true),
            })
        );
    }

    #[test]
    fn config_option_value_from_number_is_rejected() {
        let mut dict = Dictionary::new();
        dict.insert("id", "brave_mode");
        dict.insert("value", 1);
        let obj = Object::from(dict);

        let result = SetConfigOptionConfig::from_object(obj);

        assert!(result.is_err());
    }

    #[test]
    fn set_config_option_missing_id_is_rejected() {
        let mut dict = Dictionary::new();
        dict.insert("value", true);
        let obj = Object::from(dict);

        let result = SetConfigOptionConfig::from_object(obj);

        assert!(result.is_err());
    }

    #[test]
    fn set_config_option_missing_value_is_rejected() {
        let mut dict = Dictionary::new();
        dict.insert("id", "brave_mode");
        let obj = Object::from(dict);

        let result = SetConfigOptionConfig::from_object(obj);

        assert!(result.is_err());
    }

    #[test]
    fn string_value_converts_to_value_id() {
        let value: SessionConfigOptionValue = ConfigOptionValue::ValueId("plan".to_string()).into();

        assert_eq!(value, SessionConfigOptionValue::value_id("plan"));
    }

    #[test]
    fn boolean_value_converts_to_boolean() {
        let value: SessionConfigOptionValue = ConfigOptionValue::Boolean(true).into();

        assert_eq!(value, SessionConfigOptionValue::boolean(true));
    }

    #[test]
    fn boolean_value_serializes_with_boolean_type_tag() {
        let value = serde_json::to_value(SessionConfigOptionValue::boolean(true))
            .expect("serialization should succeed");

        assert_eq!(value["type"], serde_json::json!("boolean"));
    }

    #[test]
    fn value_id_value_serializes_as_string() {
        let value = serde_json::to_value(SessionConfigOptionValue::value_id("plan"))
            .expect("serialization should succeed");

        assert_eq!(value["value"], serde_json::json!("plan"));
    }

    /// The `type` discriminator is flattened into the option object itself,
    /// so Lua receives `{ id, name, type = "boolean", currentValue }`.
    #[test]
    fn boolean_option_serializes_with_flattened_type_tag() {
        let option = agent_client_protocol::v1::schema::SessionConfigOption::new(
            "brave_mode",
            "Brave Mode",
            SessionConfigKind::Boolean(
                agent_client_protocol::v1::schema::SessionConfigBoolean::new(true),
            ),
        );
        let json = serde_json::to_value(&option).expect("serialization should succeed");

        assert_eq!(json["type"], serde_json::json!("boolean"));
    }

    #[test]
    fn boolean_option_serializes_current_value_as_bool() {
        let option = agent_client_protocol::v1::schema::SessionConfigOption::new(
            "brave_mode",
            "Brave Mode",
            SessionConfigKind::Boolean(
                agent_client_protocol::v1::schema::SessionConfigBoolean::new(false),
            ),
        );
        let json = serde_json::to_value(&option).expect("serialization should succeed");

        assert_eq!(json["currentValue"], serde_json::json!(false));
    }

    fn agent_with_options_capability(enabled: bool) -> AgentInfo {
        use crate::acp::connection::Assistant;
        use agent_client_protocol::schema::ProtocolVersion;
        use agent_client_protocol::v1::schema::{
            AgentCapabilities, InitializeResponse, SessionCapabilities, SessionOptionsCapabilities,
        };

        let agent = Assistant::CustomStdio {
            name: "opencode".to_string(),
            command: "opencode".to_string(),
            args: vec!["acp".to_string()],
        };
        let session_capabilities = if enabled {
            SessionCapabilities::new().options(Some(SessionOptionsCapabilities::new()))
        } else {
            SessionCapabilities::new()
        };
        let response = InitializeResponse::new(ProtocolVersion::V1).agent_capabilities(
            AgentCapabilities::new().session_capabilities(session_capabilities),
        );
        let mut info = AgentInfo::new();
        info.add_agent(agent.clone(), response);
        info.set_agent(agent);
        info
    }

    fn config(id: &str, value: ConfigOptionValue) -> SetConfigOptionConfig {
        SetConfigOptionConfig {
            id: id.to_string(),
            value,
        }
    }

    #[test]
    fn initial_config_options_empty_without_capability_is_allowed() {
        let info = agent_with_options_capability(false);
        assert_eq!(
            into_initial_config_options(vec![], &info).unwrap(),
            Vec::<InitialSessionConfigOption>::new()
        );
    }

    #[test]
    fn initial_config_options_without_capability_is_unsupported() {
        let info = agent_with_options_capability(false);
        let result = into_initial_config_options(
            vec![config(
                "model",
                ConfigOptionValue::ValueId("sonnet".to_string()),
            )],
            &info,
        );
        assert!(
            matches!(result, Err(AcpError::Unsupported(feature)) if feature == "session/options")
        );
    }

    #[test]
    fn initial_config_options_rejects_empty_id() {
        let info = agent_with_options_capability(true);
        let result = into_initial_config_options(
            vec![config("", ConfigOptionValue::ValueId("sonnet".to_string()))],
            &info,
        );
        assert!(matches!(result, Err(AcpError::InvalidInput(_))));
    }

    #[test]
    fn initial_config_options_rejects_duplicate_ids() {
        let info = agent_with_options_capability(true);
        let result = into_initial_config_options(
            vec![
                config("model", ConfigOptionValue::ValueId("sonnet".to_string())),
                config("model", ConfigOptionValue::ValueId("opus".to_string())),
            ],
            &info,
        );
        assert!(matches!(result, Err(AcpError::InvalidInput(_))));
    }

    #[test]
    fn initial_config_options_converts_to_schema_options() {
        let info = agent_with_options_capability(true);
        let result = into_initial_config_options(
            vec![
                config("model", ConfigOptionValue::ValueId("sonnet".to_string())),
                config("brave_mode", ConfigOptionValue::Boolean(true)),
            ],
            &info,
        )
        .unwrap();

        assert_eq!(
            serde_json::to_value(result).unwrap(),
            serde_json::json!([
                { "configId": "model", "value": "sonnet" },
                { "configId": "brave_mode", "value": true, "type": "boolean" }
            ])
        );
    }
}
