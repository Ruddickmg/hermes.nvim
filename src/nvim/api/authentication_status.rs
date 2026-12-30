use agent_client_protocol::v1::schema::AuthStatusRequest;

use crate::{
    acp::{Result, error::Error},
    api::Api,
};

impl Api {
    /// Query the agent's current authentication status via the `AuthenticationStatus` autocommand.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn authentication_status(&self) -> Result<()> {
        let state = self.state.lock().await;
        let agent_info = state.agent_info.clone();
        drop(state);

        if !agent_info.can_get_authentication_status() {
            return Err(Error::Unsupported("auth.status".to_string()));
        }

        let connection_manager = self.connection_manager.lock().await;
        let connection = connection_manager
            .get_current_connection()
            .await
            .ok_or_else(|| Error::Connection("No connection found".to_string()))?;
        let result = connection
            .authentication_status(AuthStatusRequest::new())
            .await;
        drop(connection_manager);
        result
    }
}
