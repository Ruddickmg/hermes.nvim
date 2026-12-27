use crate::{
    acp::{Result, error::Error},
    api::Api,
    nvim::{requests::RequestHandler, state::subagent::SubagentInfo},
};
use agent_client_protocol::v1::schema::CancelNotification;
use futures::future::try_join;

impl Api {
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn cancel(&self, id: String) -> Result<()> {
        let state = self.state.lock().await;
        let is_session_id = state.get_session_info(&id).is_some();
        let subagent = state.get_subagent(&id).cloned();
        let can_cancel_subagent = subagent.as_ref().is_some_and(SubagentInfo::can_cancel);
        drop(state);
        let connection_manager = self.connection_manager.lock().await;
        let connection = if let Some(agent) = subagent.map(|info| info.agent) {
            connection_manager
                .get_connection(&agent)
                .ok_or_else(|| Error::Connection("No connection found".to_string()))?
        } else {
            connection_manager
                .get_current_connection()
                .await
                .ok_or_else(|| Error::Connection("No connection found".to_string()))?
        };

        if is_session_id || can_cancel_subagent {
            connection
                .cancel(CancelNotification::new(id.clone()))
                .await?;
            drop(connection_manager);

            self.request_handler.cancel_session_requests(id).await?;
        } else {
            let request_id = uuid::Uuid::parse_str(&id).map_err(|_| {
                Error::InvalidInput(format!(
                    "No session found and id is invalid type for a request_id: {}",
                    id
                ))
            })?;
            let request = self.request_handler.get(&request_id).await.ok_or_else(|| {
                Error::InvalidInput(format!("No request found for id: {}", request_id))
            })?;

            try_join(
                connection.cancel_request(request.request_id()),
                self.response_handler.cancel_request(&request.request_id()),
            )
            .await?;

            drop(connection_manager);
        }
        Ok(())
    }
}
