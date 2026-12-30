use agent_client_protocol::v1::schema::{SessionId, SessionOptionsRequest};
use nvim_oxi::{
    Dictionary, Object,
    conversion::FromObject,
    lua::{Poppable, Pushable},
};
use std::path::PathBuf;
use tracing::error;

use crate::{
    acp::{Result, error::Error},
    api::Api,
};

/// Arguments for the `session/options` query.
///
/// `cwd` defaults to the configured project root when omitted. `session_id`
/// is optional and queries the options a restored session would start with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionOptionsArgs {
    pub cwd: Option<PathBuf>,
    pub additional_directories: Option<Vec<PathBuf>>,
    pub session_id: Option<String>,
}

pub type SessionOptionsQueryArgs = Option<SessionOptionsArgs>;

impl FromObject for SessionOptionsArgs {
    fn from_object(obj: Object) -> std::result::Result<Self, nvim_oxi::conversion::Error> {
        let dict = crate::nvim::configuration::dict_from_object(obj)?;

        let cwd: Option<PathBuf> = dict.get("cwd").and_then(|obj| {
            obj.clone()
                .try_into()
                .ok()
                .map(|s: nvim_oxi::String| PathBuf::from(s.to_string()))
        });

        let additional_directories: Option<Vec<PathBuf>> =
            dict.get("additional_directories").and_then(|obj| {
                if let nvim_oxi::ObjectKind::Array = obj.kind() {
                    let array = unsafe { obj.clone().into_array_unchecked() };
                    Some(
                        array
                            .into_iter()
                            .filter_map(|v| {
                                v.try_into()
                                    .ok()
                                    .map(|s: nvim_oxi::String| PathBuf::from(s.to_string()))
                            })
                            .collect(),
                    )
                } else {
                    None
                }
            });

        let session_id: Option<String> = dict.get("session_id").and_then(|obj| {
            obj.clone()
                .try_into()
                .ok()
                .map(|s: nvim_oxi::String| s.to_string())
        });

        Ok(Self {
            cwd,
            additional_directories,
            session_id,
        })
    }
}

impl Poppable for SessionOptionsArgs {
    unsafe fn pop(
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<Self, nvim_oxi::lua::Error> {
        let obj = unsafe { Object::pop(lua_state)? };
        Ok(Self::from_object(obj)
            .inspect_err(|e| {
                error!(
                    "Error occurred while parsing session_options arguments, reverting to defaults: {:?}",
                    e
                )
            })
            .unwrap_or_default())
    }
}

impl Pushable for SessionOptionsArgs {
    unsafe fn push(
        self,
        lua_state: *mut nvim_oxi::lua::ffi::State,
    ) -> std::result::Result<i32, nvim_oxi::lua::Error> {
        let mut dict = Dictionary::new();
        if let Some(cwd) = self.cwd {
            dict.insert("cwd", cwd.to_string_lossy().to_string());
        }
        if let Some(dirs) = self.additional_directories {
            let arr: nvim_oxi::Array = dirs
                .into_iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect();
            dict.insert("additional_directories", arr);
        }
        if let Some(session_id) = self.session_id {
            dict.insert("session_id", session_id);
        }
        unsafe { Object::from(dict).push(lua_state) }
    }
}

impl Api {
    /// Query the config options a session would start with, without creating or
    /// resuming it. Requires `agentCapabilities.sessionCapabilities.options`.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn session_options(&self, args: SessionOptionsQueryArgs) -> Result<()> {
        let state = self.state.lock().await;
        let project_root = state.config.project_root.clone();
        let agent_info = state.agent_info.clone();
        drop(state);

        if !agent_info.can_get_session_options() {
            return Err(Error::Unsupported("session/options".to_string()));
        }

        let args = args.unwrap_or_default();
        let mut request = SessionOptionsRequest::new(args.cwd.unwrap_or(project_root));
        if agent_info.can_use_additional_directories() {
            request =
                request.additional_directories(args.additional_directories.unwrap_or_default());
        }
        if let Some(session_id) = args.session_id {
            if !agent_info.can_load_session()
                && !agent_info.can_resume_sessions()
                && !agent_info.can_fork_sessions()
            {
                return Err(Error::Unsupported(
                    "session/options with sessionId".to_string(),
                ));
            }
            request = request.session_id(SessionId::from(session_id));
        }

        let connection_manager = self.connection_manager.lock().await;
        let connection = connection_manager
            .get_current_connection()
            .await
            .ok_or_else(|| Error::Connection("No connection found".to_string()))?;
        let result = connection.session_options(request).await;
        drop(connection_manager);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvim_oxi::Array;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    #[test]
    fn from_object_nil_returns_error() {
        assert!(SessionOptionsArgs::from_object(Object::nil()).is_err());
    }

    #[test]
    fn from_object_empty_table_returns_defaults() {
        let args = SessionOptionsArgs::from_object(Object::from(Dictionary::new())).unwrap();
        assert_eq!(args, SessionOptionsArgs::default());
    }

    #[test]
    fn from_object_parses_all_fields() {
        let mut dict = Dictionary::new();
        dict.insert("cwd", "/tmp/project");
        dict.insert(
            "additional_directories",
            vec!["/tmp/lib1", "/tmp/lib2"]
                .into_iter()
                .collect::<Array>(),
        );
        dict.insert("session_id", "session-42");

        let args = SessionOptionsArgs::from_object(Object::from(dict)).unwrap();

        assert_eq!(
            args,
            SessionOptionsArgs {
                cwd: Some(PathBuf::from("/tmp/project")),
                additional_directories: Some(vec![
                    PathBuf::from("/tmp/lib1"),
                    PathBuf::from("/tmp/lib2")
                ]),
                session_id: Some("session-42".to_string()),
            }
        );
    }

    proptest! {
        #[test]
        fn from_object_string_fields_never_panic(
            cwd in "[a-zA-Z0-9_./-]{0,32}",
            session_id in "[a-zA-Z0-9_-]{0,32}",
        ) {
            let mut dict = Dictionary::new();
            dict.insert("cwd", cwd.clone());
            dict.insert("session_id", session_id.clone());

            let args = SessionOptionsArgs::from_object(Object::from(dict)).unwrap();

            prop_assert_eq!(args.cwd, Some(PathBuf::from(cwd)));
            prop_assert_eq!(args.session_id, Some(session_id));
        }
    }
}
