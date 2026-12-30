use agent_client_protocol::v1::schema::SetSessionTitleRequest;

use crate::{
    acp::{Result, error::Error},
    api::Api,
};

/// Tuple for two positional arguments: (session_id, title)
pub type SetSessionTitleArgs = (String, String);

impl Api {
    /// Set the title of a session via `session/set_title`, receiving the persisted
    /// title through the `SessionTitleUpdated` autocommand.
    ///
    /// Sessions do not need to be loaded locally: agents that support
    /// `session/list` can retitle sessions from the list.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_session_title(&self, (session_id, title): SetSessionTitleArgs) -> Result<()> {
        let state = self.state.lock().await;
        let agent_info = state.agent_info.clone();
        drop(state);

        if !agent_info.can_set_session_title() {
            return Err(Error::Unsupported("session/set_title".to_string()));
        }

        if title.trim().is_empty() {
            return Err(Error::InvalidInput(
                "Invalid set_session_title argument: 'title' must not be empty".to_string(),
            ));
        }

        let connection_manager = self.connection_manager.lock().await;
        let connection = connection_manager
            .get_current_connection()
            .await
            .ok_or_else(|| Error::Connection("No connection found".to_string()))?;
        let result = connection
            .set_session_title(SetSessionTitleRequest::new(session_id, title))
            .await;
        drop(connection_manager);
        result
    }
}
