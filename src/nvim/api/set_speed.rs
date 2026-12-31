use agent_client_protocol::v1::schema::{SessionConfigOptionValue, SetSessionConfigOptionRequest};
use nvim_oxi::{
    Object, ObjectKind,
    conversion::{Error as ConversionError, FromObject},
    lua::{Poppable, Pushable},
};
use tracing::error;

use crate::{
    acp::{Result, error::Error},
    api::Api,
};

/// Tuple for two positional arguments: (session_id, speed)
pub type SetSpeedArgs = (String, SpeedValue);

/// Value for a `speed` config option: boolean (`true` is faster) for a fast
/// mode toggle, or a string value ID for a speed selector.
#[derive(Debug, Clone, PartialEq)]
pub enum SpeedValue {
    ValueId(String),
    Boolean(bool),
    Invalid,
}

impl From<SpeedValue> for SessionConfigOptionValue {
    fn from(value: SpeedValue) -> Self {
        match value {
            SpeedValue::ValueId(id) => Self::value_id(id),
            SpeedValue::Boolean(boolean) => Self::boolean(boolean),
            SpeedValue::Invalid => Self::value_id(String::new()),
        }
    }
}

impl FromObject for SpeedValue {
    fn from_object(obj: Object) -> std::result::Result<Self, ConversionError> {
        match obj.kind() {
            ObjectKind::Boolean => Ok(Self::Boolean(unsafe { obj.as_boolean_unchecked() })),
            ObjectKind::String => {
                let s: nvim_oxi::String = obj.try_into().map_err(|_| {
                    ConversionError::Other("Invalid string speed value".to_string())
                })?;
                Ok(Self::ValueId(s.to_string()))
            }
            other => Err(ConversionError::FromWrongType {
                expected: "Boolean or String",
                actual: other.as_static(),
            }),
        }
    }
}

impl Poppable for SpeedValue {
    unsafe fn pop(
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<Self, nvim_oxi::lua::Error> {
        let obj = unsafe { Object::pop(lua_state)? };
        Ok(Self::from_object(obj)
            .inspect_err(|e| error!("{:?}", e))
            .unwrap_or(Self::Invalid))
    }
}

impl Pushable for SpeedValue {
    unsafe fn push(
        self,
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<i32, nvim_oxi::lua::Error> {
        let obj = match self {
            Self::ValueId(id) => Object::from(id),
            Self::Boolean(boolean) => Object::from(boolean),
            Self::Invalid => Object::nil(),
        };
        unsafe { obj.push(lua_state) }
    }
}

impl Api {
    /// Set a single speed value on the agent's `speed` config option.
    ///
    /// The target option ID is resolved from the agent's advertised `speed`
    /// options based on the value's type, so callers don't need to know the
    /// agent-specific option ID.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_speed(&self, (session_id, value): SetSpeedArgs) -> Result<()> {
        if value == SpeedValue::Invalid {
            return Err(Error::InvalidInput(
                "speed must be a boolean or a string value ID".to_string(),
            ));
        }

        let option_id = {
            let state = self.state.lock().await;
            state
                .session_info
                .get(&session_id)
                .ok_or_else(|| Error::SessionNotFound(session_id.clone()))?
                .find_speed_option(&SessionConfigOptionValue::from(value.clone()))
                .map(|option| option.id.to_string())
        }
        .ok_or_else(|| Error::Unsupported("speed".to_string()))?;

        let connection_manager = self.connection_manager.lock().await;
        let connection = connection_manager
            .get_current_connection()
            .await
            .ok_or_else(|| Error::Connection("No connection found".to_string()))?;
        let result = connection
            .set_config_option(SetSessionConfigOptionRequest::new(
                session_id,
                option_id,
                SessionConfigOptionValue::from(value),
            ))
            .await;
        drop(connection_manager);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvim_oxi::Dictionary;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    #[test]
    fn speed_value_from_boolean() {
        assert_eq!(
            SpeedValue::from_object(Object::from(true)),
            Ok(SpeedValue::Boolean(true))
        );
    }

    #[test]
    fn speed_value_from_string() {
        assert_eq!(
            SpeedValue::from_object(Object::from("ultrafast")),
            Ok(SpeedValue::ValueId("ultrafast".to_string()))
        );
    }

    #[test]
    fn speed_value_from_number_is_rejected() {
        assert!(SpeedValue::from_object(Object::from(1)).is_err());
    }

    #[test]
    fn speed_value_from_dictionary_is_rejected() {
        let mut dict = Dictionary::new();
        dict.insert("value", true);
        assert!(SpeedValue::from_object(Object::from(dict)).is_err());
    }

    #[test]
    fn speed_value_boolean_converts_to_boolean_config_value() {
        assert_eq!(
            SessionConfigOptionValue::from(SpeedValue::Boolean(true)),
            SessionConfigOptionValue::boolean(true)
        );
    }

    #[test]
    fn speed_value_string_converts_to_value_id_config_value() {
        assert_eq!(
            SessionConfigOptionValue::from(SpeedValue::ValueId("fast".to_string())),
            SessionConfigOptionValue::value_id("fast")
        );
    }

    proptest! {
        #[test]
        fn speed_value_from_boolean_never_panics(value in any::<bool>()) {
            prop_assert_eq!(
                SpeedValue::from_object(Object::from(value)),
                Ok(SpeedValue::Boolean(value))
            );
        }

        #[test]
        fn speed_value_from_string_never_panics(value in ".*") {
            prop_assert_eq!(
                SpeedValue::from_object(Object::from(value.as_str())),
                Ok(SpeedValue::ValueId(value))
            );
        }
    }
}
