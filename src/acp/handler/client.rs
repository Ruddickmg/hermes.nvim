use crate::{
    Handler, acp,
    nvim::{autocommands::Commands, parse, requests::Responder},
};
use agent_client_protocol::RawJsonRpcId;
use agent_client_protocol::{
    Error, Result,
    v1::schema::{
        AuthStatusUpdateNotification, CompleteElicitationNotification, CreateElicitationRequest,
        CreateElicitationResponse, CreateTerminalRequest, CreateTerminalResponse, ElicitationMode,
        ElicitationScope, ReadTextFileRequest, ReadTextFileResponse, ReleaseTerminalRequest,
        ReleaseTerminalResponse, RequestPermissionRequest, RequestPermissionResponse, SessionId,
        SessionNotification, SessionUpdate, TerminalExitStatus, TerminalOutputRequest,
        TerminalOutputResponse, WaitForTerminalExitRequest, WaitForTerminalExitResponse,
        WriteTextFileRequest, WriteTextFileResponse,
    },
};
use async_channel::bounded;
use serde::{Deserialize, Serialize};
use tracing::{error, info};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HermesNotification {
    pub session_id: SessionId,
    pub prompt_id: String,
    pub update: SessionUpdate,
}

impl Handler {
    pub async fn request_permission(
        &self,
        args: RequestPermissionRequest,
        request_id: RawJsonRpcId,
    ) -> Result<RequestPermissionResponse> {
        if !self.can_request_permissions().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) =
            bounded::<agent_client_protocol::v1::schema::RequestPermissionOutcome>(1);
        info!("Requesting permission for: {:?}", args);

        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::PermissionRequest,
            args.clone(),
            Responder::PermissionResponse(sender),
        )
        .await?;
        receiver
            .recv()
            .await
            .map_err(|e| {
                error!("{:?}", e);
                Error::internal_error()
            })
            .map(RequestPermissionResponse::new)
    }

    pub async fn create_elicitation(
        &self,
        args: CreateElicitationRequest,
        request_id: RawJsonRpcId,
    ) -> Result<CreateElicitationResponse> {
        let (session_id, command) = match &args.mode {
            ElicitationMode::Form(mode) => {
                if !self.can_request_form_elicitation().await {
                    return Err(Error::method_not_found());
                }
                (
                    session_id_from_scope(&mode.scope),
                    Commands::FormElicitation,
                )
            }
            ElicitationMode::Url(mode) => {
                if !self.can_request_url_elicitation().await {
                    return Err(Error::method_not_found());
                }
                (session_id_from_scope(&mode.scope), Commands::UrlElicitation)
            }
            _ => return Err(Error::method_not_found()),
        };
        if session_id.is_empty() {
            return Err(Error::invalid_params());
        }
        let (sender, receiver) = bounded::<CreateElicitationResponse>(1);
        info!("Requesting elicitation: {:?}", args);
        self.execute_autocommand_request(
            session_id,
            request_id.clone(),
            command,
            args.clone(),
            Responder::Elicitation(sender, args),
        )
        .await?;
        receiver.recv().await.map_err(|e| {
            error!("{:?}", e);
            Error::internal_error()
        })
    }

    pub async fn elicitation_complete(
        &self,
        notification: CompleteElicitationNotification,
    ) -> Result<()> {
        if !self.elicitation_enabled().await {
            return Err(Error::method_not_found());
        }
        info!("Elicitation complete: {:?}", notification);
        Ok(self
            .execute_autocommand(Commands::ElicitationComplete, notification)
            .await?)
    }

    pub async fn authentication_status_update(
        &self,
        notification: AuthStatusUpdateNotification,
    ) -> Result<()> {
        info!("Authentication status update: {:?}", notification);
        Ok(self
            .execute_autocommand(Commands::AuthenticationStatusUpdate, notification)
            .await?)
    }

    fn command_for_update(update: &SessionUpdate) -> Option<Commands> {
        match update {
            SessionUpdate::ToolCall(_) => Some(Commands::ToolCall),
            SessionUpdate::ToolCallUpdate(_) => Some(Commands::ToolCallUpdate),
            SessionUpdate::Plan(_) => Some(Commands::Plan),
            SessionUpdate::PlanUpdate(_) => Some(Commands::PlanUpdate),
            SessionUpdate::PlanRemoved(_) => Some(Commands::PlanRemoved),
            SessionUpdate::AvailableCommandsUpdate(_) => Some(Commands::AvailableCommands),
            SessionUpdate::CurrentModeUpdate(_) => Some(Commands::ModeCurrent),
            SessionUpdate::ConfigOptionUpdate(_) => Some(Commands::ConfigurationOption),
            SessionUpdate::UsageUpdate(_) => Some(Commands::UsageUpdate),
            SessionUpdate::Notice(_) => Some(Commands::Notice),
            SessionUpdate::CompactionUpdate(_) => Some(Commands::CompactionUpdate),
            SessionUpdate::CompactionSummaryChunk(_) => Some(Commands::CompactionSummaryChunk),
            SessionUpdate::SubagentUpdate(_) => Some(Commands::SubAgentUpdate),
            SessionUpdate::SessionMessage(_) => Some(Commands::SessionMessage),
            SessionUpdate::SessionMessageChunk(_) => Some(Commands::SessionMessageChunk),
            SessionUpdate::SessionInfoUpdate(_) => Some(Commands::SessionUpdate),
            SessionUpdate::UserMessageChunk(_)
            | SessionUpdate::AgentMessageChunk(_)
            | SessionUpdate::AgentThoughtChunk(_) => None,
            _ => None,
        }
    }

    async fn process_notification(
        &self,
        session_notification: &SessionNotification,
    ) -> Result<(Commands, HermesNotification)> {
        let session_id = session_notification.session_id.to_string();
        let command = if let Some(command) = Self::command_for_update(&session_notification.update)
        {
            Ok(command)
        } else {
            match session_notification.update.clone() {
                SessionUpdate::UserMessageChunk(chunk) => {
                    self.set_prompt_id(session_id.clone(), uuid::Uuid::new_v4().to_string())
                        .await;
                    parse::communication(chunk.content)
                        .map_err(Error::into_internal_error)
                        .and_then(|s| {
                            Commands::try_from(format!("User{}Message", s))
                                .map_err(Error::into_internal_error)
                        })
                }
                SessionUpdate::AgentMessageChunk(chunk) => parse::communication(chunk.content)
                    .map_err(Error::into_internal_error)
                    .and_then(|s| {
                        Commands::try_from(format!("Agent{}Message", s))
                            .map_err(Error::into_internal_error)
                    }),
                SessionUpdate::AgentThoughtChunk(chunk) => parse::communication(chunk.content)
                    .map_err(Error::into_internal_error)
                    .and_then(|s| {
                        Commands::try_from(format!("Agent{}Thought", s))
                            .map_err(Error::into_internal_error)
                    }),
                _ => Err(Error::method_not_found()),
            }
        }?;

        let hermes_notification = HermesNotification {
            session_id: session_notification.session_id.clone(),
            prompt_id: self.get_prompt_id(&session_id).await?,
            update: session_notification.update.clone(),
        };

        Ok((command, hermes_notification))
    }

    pub async fn session_notification(
        &self,
        session_notification: SessionNotification,
    ) -> Result<()> {
        if !self.can_receive_notifications().await {
            return Err(Error::method_not_found());
        }

        let session_id = session_notification.session_id.to_string();
        let (command, hermes_notification) =
            self.process_notification(&session_notification).await?;
        // Historical notifications replayed through `replay_session_notifications`
        // must never populate live subagent mutation authorization.
        if let SessionUpdate::SubagentUpdate(update) = &session_notification.update {
            self.state
                .lock()
                .await
                .upsert_subagent(self.agent.clone(), session_id.clone(), update);
        }
        if let SessionUpdate::ConfigOptionUpdate(update) = &session_notification.update {
            let mut state = self.state.lock().await;
            if let Some(details) = state.session_info.get_mut(&session_id) {
                details.replace_config_options(update.config_options.clone());
            }
        }

        let state = self.state.lock().await;
        if !matches!(session_notification.update, SessionUpdate::Notice(_))
            && state
                .agent_info
                .needs_local_history(state.config.session.store_history)
        {
            let key = format!("{}/{}.jsonl", state.agent_info.current, session_id);
            if let Ok(content) = serde_json::to_string(&session_notification) {
                state.agent_info.history.write_keyed(key, content);
            }
        }
        drop(state);

        Ok(self
            .execute_autocommand(command, hermes_notification)
            .await?)
    }

    pub async fn replay_session_notifications(
        &self,
        session_notifications: Vec<SessionNotification>,
    ) -> acp::Result<()> {
        if self.can_receive_notifications().await {
            for notification in session_notifications {
                let (command, hermes_notification) =
                    self.process_notification(&notification).await?;
                self.execute_autocommand(command, hermes_notification)
                    .await?
            }
            Ok(())
        } else {
            Err(acp::error::Error::Permissions(
                "Notifications are disabled. Could not replay session history".to_string(),
            ))
        }
    }

    pub async fn write_text_file(
        &self,
        args: WriteTextFileRequest,
        request_id: RawJsonRpcId,
    ) -> Result<WriteTextFileResponse> {
        if !self.can_write().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<WriteTextFileResponse>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::WriteTextFile,
            args.clone(),
            Responder::WriteFileResponse(sender, args),
        )
        .await?;
        receiver.recv().await.map_err(|e| {
            error!("{:?}", e);
            Error::internal_error()
        })
    }

    pub async fn read_text_file(
        &self,
        args: ReadTextFileRequest,
        request_id: RawJsonRpcId,
    ) -> Result<ReadTextFileResponse> {
        if !self.can_read().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<Result<ReadTextFileResponse>>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::ReadTextFile,
            args.clone(),
            Responder::ReadFileResponse(sender, args),
        )
        .await?;
        receiver.recv().await.map_err(|e| {
            error!("{:?}", e);
            Error::internal_error()
        })?
    }

    pub async fn create_terminal(
        &self,
        args: CreateTerminalRequest,
        request_id: RawJsonRpcId,
    ) -> Result<CreateTerminalResponse> {
        if !self.can_access_terminal().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<acp::Result<CreateTerminalResponse>>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::TerminalCreate,
            args.clone(),
            Responder::TerminalCreate(sender, args),
        )
        .await?;
        receiver
            .recv()
            .await
            .map_err(|e| {
                error!("{:?}", e);
                Error::internal_error()
            })?
            .map_err(|_e| Error::internal_error())
    }

    pub async fn terminal_output(
        &self,
        args: TerminalOutputRequest,
        request_id: RawJsonRpcId,
    ) -> Result<TerminalOutputResponse> {
        if !self.can_access_terminal().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<acp::Result<TerminalOutputResponse>>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::TerminalOutput,
            args.clone(),
            Responder::TerminalOutput(sender, args),
        )
        .await?;
        receiver
            .recv()
            .await
            .map_err(|e| {
                error!("{:?}", e);
                Error::internal_error()
            })?
            .map_err(|_| Error::internal_error())
    }

    pub async fn wait_for_terminal_exit(
        &self,
        args: WaitForTerminalExitRequest,
        request_id: RawJsonRpcId,
    ) -> Result<WaitForTerminalExitResponse> {
        if !self.can_access_terminal().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<acp::Result<(Option<u32>, Option<String>)>>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::TerminalExit,
            args.clone(),
            Responder::TerminalExit(sender, args),
        )
        .await?;
        Ok(receiver
            .recv()
            .await
            .map_err(|_| Error::internal_error())?
            .and_then(|(exit_code, signal)| {
                if exit_code.is_none() && signal.is_none() {
                    Err(acp::error::Error::InvalidInput(
                        "Both exit code and signal are undefined".to_string(),
                    ))
                } else {
                    let mut status = TerminalExitStatus::new();
                    if let Some(code) = exit_code {
                        status = status.exit_code(code);
                    }
                    if let Some(sig) = signal {
                        status = status.signal(sig);
                    }

                    Ok(WaitForTerminalExitResponse::new(status))
                }
            })?)
    }

    pub async fn release_terminal(
        &self,
        args: ReleaseTerminalRequest,
        request_id: RawJsonRpcId,
    ) -> Result<ReleaseTerminalResponse> {
        if !self.can_access_terminal().await {
            return Err(Error::method_not_found());
        }
        let (sender, receiver) = bounded::<acp::Result<ReleaseTerminalResponse>>(1);
        self.execute_autocommand_request(
            args.session_id.to_string(),
            request_id.clone(),
            Commands::TerminalRelease,
            args.clone(),
            Responder::TerminalRelease(sender, args),
        )
        .await?;
        receiver
            .recv()
            .await
            .map_err(|e| {
                error!("{:?}", e);
                Error::internal_error()
            })?
            .map_err(|_| Error::internal_error())
    }
}

fn session_id_from_scope(scope: &ElicitationScope) -> String {
    match scope {
        ElicitationScope::Session(s) => s.session_id.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::v1::schema::{
        ContentBlock, Plan, PlanEntry, PlanEntryPriority, PlanEntryStatus, PlanRemoved, PlanUpdate,
        PlanUpdateContent, SessionId, SessionMessage, SessionMessageChunk, SubagentUpdate,
        TextContent,
    };
    use pretty_assertions::assert_eq;

    fn session_notification(update: SessionUpdate) -> SessionNotification {
        SessionNotification::new(SessionId::from("session-1"), update)
    }

    #[test]
    fn command_for_plan_update_maps_to_plan() {
        let update = SessionUpdate::Plan(Plan::new(vec![PlanEntry::new(
            "Step 1",
            PlanEntryPriority::High,
            PlanEntryStatus::Pending,
        )]));
        assert_eq!(Handler::command_for_update(&update), Some(Commands::Plan));
    }

    #[test]
    fn command_for_plan_update_items_maps_to_plan_update() {
        let update = SessionUpdate::PlanUpdate(PlanUpdate::new(PlanUpdateContent::items(
            "plan-1",
            vec![PlanEntry::new(
                "Step 1",
                PlanEntryPriority::High,
                PlanEntryStatus::Pending,
            )],
        )));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::PlanUpdate)
        );
    }

    #[test]
    fn command_for_plan_update_markdown_maps_to_plan_update() {
        let update = SessionUpdate::PlanUpdate(PlanUpdate::new(PlanUpdateContent::markdown(
            "plan-2",
            "## Plan\n- step",
        )));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::PlanUpdate)
        );
    }

    #[test]
    fn command_for_plan_removed_maps_to_plan_removed() {
        let update = SessionUpdate::PlanRemoved(PlanRemoved::new("plan-1"));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::PlanRemoved)
        );
    }

    #[test]
    fn plan_update_items_serializes_session_update_name() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::items(
                "plan-1",
                vec![PlanEntry::new(
                    "Step 1",
                    PlanEntryPriority::High,
                    PlanEntryStatus::Pending,
                )],
            ),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["sessionUpdate"], "plan_update");
    }

    #[test]
    fn plan_update_items_serializes_plan_id() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::items("plan-1", vec![]),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["plan"]["planId"], "plan-1");
    }

    #[test]
    fn plan_update_items_serializes_plan_type() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::items("plan-1", vec![]),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["plan"]["type"], "items");
    }

    #[test]
    fn plan_update_markdown_serializes_content() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::markdown("plan-2", "## Plan"),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["plan"]["content"], "## Plan");
    }

    #[test]
    fn plan_update_markdown_serializes_path_when_present() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::Markdown(
                agent_client_protocol::v1::schema::PlanMarkdown::new("plan-2", "## Plan")
                    .path(std::path::PathBuf::from("/tmp/PLAN.md")),
            ),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["plan"]["path"], "/tmp/PLAN.md");
    }

    #[test]
    fn plan_update_markdown_omits_path_when_absent() {
        let notification = session_notification(SessionUpdate::PlanUpdate(PlanUpdate::new(
            PlanUpdateContent::markdown("plan-2", "## Plan"),
        )));
        let value = serde_json::to_value(notification).unwrap();
        assert!(value["update"]["plan"]["path"].is_null());
    }

    #[test]
    fn plan_removed_serializes_session_update_name() {
        let notification =
            session_notification(SessionUpdate::PlanRemoved(PlanRemoved::new("plan-1")));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["sessionUpdate"], "plan_removed");
    }

    #[test]
    fn plan_removed_serializes_plan_id() {
        let notification =
            session_notification(SessionUpdate::PlanRemoved(PlanRemoved::new("plan-1")));
        let value = serde_json::to_value(notification).unwrap();
        assert_eq!(value["update"]["planId"], "plan-1");
    }

    #[test]
    fn plan_update_deserializes_from_wire_json() {
        let value = serde_json::json!({
            "sessionId": "session-1",
            "update": {
                "sessionUpdate": "plan_update",
                "plan": {
                    "type": "markdown",
                    "planId": "plan-2",
                    "content": "## Plan",
                    "path": "/tmp/PLAN.md"
                }
            }
        });
        let notification: SessionNotification = serde_json::from_value(value).unwrap();
        assert_eq!(
            Handler::command_for_update(&notification.update),
            Some(Commands::PlanUpdate)
        );
    }

    #[test]
    fn plan_removed_deserializes_from_wire_json() {
        let value = serde_json::json!({
            "sessionId": "session-1",
            "update": {
                "sessionUpdate": "plan_removed",
                "planId": "plan-1"
            }
        });
        let notification: SessionNotification = serde_json::from_value(value).unwrap();
        assert_eq!(
            Handler::command_for_update(&notification.update),
            Some(Commands::PlanRemoved)
        );
    }

    #[test]
    fn plan_deserializes_from_wire_json() {
        let value = serde_json::json!({
            "sessionId": "session-1",
            "update": {
                "sessionUpdate": "plan",
                "entries": [
                    { "content": "Step 1", "priority": "high", "status": "pending" }
                ]
            }
        });
        let notification: SessionNotification = serde_json::from_value(value).unwrap();
        assert_eq!(
            Handler::command_for_update(&notification.update),
            Some(Commands::Plan)
        );
    }

    #[test]
    fn command_for_subagent_update_maps_to_subagent_update() {
        let update = SessionUpdate::SubagentUpdate(SubagentUpdate::new(SessionId::from("child")));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::SubAgentUpdate)
        );
    }

    #[test]
    fn command_for_session_message_maps_to_session_message() {
        let update = SessionUpdate::SessionMessage(SessionMessage::new("msg-1"));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::SessionMessage)
        );
    }

    #[test]
    fn command_for_session_message_chunk_maps_to_session_message_chunk() {
        let update = SessionUpdate::SessionMessageChunk(SessionMessageChunk::new(
            "msg-1",
            ContentBlock::Text(TextContent::new("hello")),
        ));
        assert_eq!(
            Handler::command_for_update(&update),
            Some(Commands::SessionMessageChunk)
        );
    }
}
