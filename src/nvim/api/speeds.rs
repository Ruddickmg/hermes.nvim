use crate::{
    acp::{Result, error::Error},
    api::Api,
    nvim::autocommands::Commands,
};

impl Api {
    /// List the speed config options advertised by the agent via the `Speeds` autocommand.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn speeds(&self, session_id: String) -> Result<()> {
        let state = self.state.lock().await;
        let options = state
            .session_info
            .get(&session_id)
            .ok_or_else(|| Error::SessionNotFound(session_id.clone()))?
            .speed_options()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        drop(state);

        if options.is_empty() {
            return Err(Error::Unsupported("speed".to_string()));
        }

        self.response_handler
            .execute_autocommand(Commands::Speeds, options)
            .await
    }
}
