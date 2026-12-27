use crate::acp::registry::Registry;
use std::collections::HashMap;
use std::path::PathBuf;

use crate::acp::connection::Assistant;
use crate::{
    acp::session_info::SessionDetails,
    nvim::{configuration::ClientConfig, state::agent::AgentInfo},
};
use agent_client_protocol::v1::schema::{InitializeResponse, NewSessionResponse, SubagentUpdate};
use tracing::{debug, instrument};

pub mod agent;
pub mod subagent;

use subagent::SubagentInfo;

#[derive(Debug)]
pub struct PluginState {
    pub config: ClientConfig,
    pub prompt: HashMap<String, String>,
    pub agent_info: AgentInfo,
    pub session_info: HashMap<String, SessionDetails>,
    pub subagents: HashMap<String, SubagentInfo>,
    pub registry: Option<Registry>,
}

impl PluginState {
    #[instrument(level = "trace")]
    pub fn new() -> Self {
        Self::with_config(ClientConfig::default())
    }

    #[instrument(level = "trace")]
    pub fn with_storage_path(mut self, storage_path: PathBuf) -> Self {
        let history_path = storage_path.join("history");
        self.agent_info.set_history(history_path);
        let binary_path = storage_path.join("binaries");
        self.config.distributions.binary.path = binary_path.to_string_lossy().to_string();
        self
    }

    #[instrument(level = "trace")]
    pub fn with_registry(mut self, registry: Option<Registry>) -> Self {
        self.registry = registry;
        self
    }

    #[instrument(level = "trace")]
    pub fn set_session_info(&mut self, session: &NewSessionResponse) -> &mut Self {
        self.session_info
            .insert(session.session_id.to_string(), SessionDetails::new(session));
        self
    }

    #[instrument(level = "trace")]
    pub fn get_session_info(&self, session_id: &str) -> Option<&SessionDetails> {
        self.session_info.get(session_id)
    }

    #[instrument(level = "trace")]
    pub fn get_session_info_mut(&mut self, session_id: &str) -> Option<&mut SessionDetails> {
        self.session_info.get_mut(session_id)
    }

    /// Register or patch an Agent-owned child session announced on `parent_id`.
    #[instrument(level = "trace", skip(self))]
    pub fn upsert_subagent(
        &mut self,
        agent: Assistant,
        parent_id: String,
        update: &SubagentUpdate,
    ) -> &mut Self {
        let child_id = update.session_id.to_string();
        let info = self
            .subagents
            .entry(child_id)
            .or_insert_with(|| SubagentInfo::new(agent, parent_id));
        info.apply_patch(update);
        self
    }

    #[instrument(level = "trace")]
    pub fn get_subagent(&self, session_id: &str) -> Option<&SubagentInfo> {
        self.subagents.get(session_id)
    }

    #[instrument(level = "trace")]
    pub fn can_cancel_subagent(&self, session_id: &str) -> bool {
        self.subagents
            .get(session_id)
            .is_some_and(SubagentInfo::can_cancel)
    }

    /// Remove a session and all of its descendants from the subagent registry.
    #[instrument(level = "trace", skip(self))]
    pub fn remove_subagent_subtree(&mut self, session_id: &str) {
        let mut pending = vec![session_id.to_string()];
        while let Some(current) = pending.pop() {
            let children: Vec<String> = self
                .subagents
                .iter()
                .filter(|(_, info)| info.parent_id == current)
                .map(|(id, _)| id.clone())
                .collect();
            pending.extend(children);
            self.subagents.remove(&current);
        }
    }

    /// Remove all child records belonging to `agent`, leaving other agents intact.
    #[instrument(level = "trace", skip(self))]
    pub fn remove_subagents_for_agent(&mut self, agent: &Assistant) {
        let agent_name = agent.name();
        self.subagents
            .retain(|_, info| info.agent.name() != agent_name);
    }

    #[instrument(level = "trace")]
    pub fn with_config(config: ClientConfig) -> Self {
        Self {
            config,
            prompt: HashMap::new(),
            session_info: HashMap::new(),
            subagents: HashMap::new(),
            agent_info: AgentInfo::new(),
            registry: None,
        }
    }

    #[instrument(level = "trace")]
    pub fn update_session_prompt_id(&mut self, session_id: String, prompt_id: String) -> &mut Self {
        self.prompt.insert(session_id.clone(), prompt_id.clone());
        debug!("Updated prompt for session '{}'", session_id);
        self
    }

    #[instrument(level = "trace")]
    pub fn get_session_prompt(&mut self, session_id: &str) -> String {
        if let Some(prompt_id) = self.prompt.get(session_id) {
            prompt_id.to_string()
        } else {
            let prompt_id = uuid::Uuid::new_v4().to_string();
            self.prompt
                .insert(session_id.to_string(), prompt_id.to_string());
            prompt_id
        }
    }

    #[instrument(level = "trace")]
    pub fn set_agent(&mut self, agent: Assistant) -> &mut Self {
        self.agent_info.set_agent(agent.clone());
        debug!("Updated current agent to: '{}'", agent);
        self
    }

    #[instrument(level = "trace")]
    pub fn set_agent_info(&mut self, agent: Assistant, info: InitializeResponse) -> &mut Self {
        self.agent_info.add_agent(agent.clone(), info.clone());
        debug!("Updated information for '{}': {:#?}", agent, info);
        self
    }
}

impl Default for PluginState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::v1::schema::{
        NewSessionResponse, SessionConfigOption, SessionConfigOptionCategory,
        SessionConfigSelectOption, SessionId, SessionMode, SessionModeState,
    };
    use pretty_assertions::assert_eq;
    use tempfile::TempDir;

    #[test]
    fn get_session_prompt_generates_and_caches_uuid_for_new_session() {
        let mut state = PluginState::default();

        let first_id = state.get_session_prompt("session-1");
        let second_id = state.get_session_prompt("session-1");

        assert_eq!(
            first_id, second_id,
            "Should return the same cached id on repeated calls"
        );
    }

    #[test]
    fn set_session_info_stores_legacy_mode_details() {
        let mut state = PluginState::default();

        let mode = SessionMode::new("chat", "Chat");
        let modes = SessionModeState::new("chat", vec![mode]);
        let session = NewSessionResponse::new("test-session").modes(modes);

        state.set_session_info(&session);

        let details = state.session_info.get("test-session").unwrap();
        assert_eq!(details.mode_is_legacy(), Some(true));
    }

    #[test]
    fn set_session_info_stores_new_mode_details() {
        let mut state = PluginState::default();

        let option = SessionConfigOption::select(
            "mode",
            "Mode",
            "chat",
            vec![SessionConfigSelectOption::new("chat", "Chat")],
        )
        .category(SessionConfigOptionCategory::Mode);

        let session = NewSessionResponse::new("test-session").config_options(vec![option]);

        state.set_session_info(&session);

        let details = state.session_info.get("test-session").unwrap();
        assert_eq!(details.mode_is_legacy(), Some(false));
    }

    #[test]
    fn set_session_info_stores_none_when_no_modes() {
        let mut state = PluginState::default();

        let session = NewSessionResponse::new("test-session");
        state.set_session_info(&session);

        let details = state.session_info.get("test-session").unwrap();
        assert_eq!(details.mode_is_legacy(), None);
    }

    #[test]
    fn with_storage_path_initializes_history_writer() {
        let temp_dir = TempDir::new().unwrap();
        let state = PluginState::new().with_storage_path(temp_dir.path().to_path_buf());

        state
            .agent_info
            .history
            .write_keyed("agent/session.jsonl", "test");
    }

    #[test]
    fn new_plugin_state_registry_is_none() {
        let state = PluginState::new();
        assert!(state.registry.is_none());
    }

    #[test]
    fn with_registry_none_leaves_registry_unset() {
        let state = PluginState::new().with_registry(None);
        assert!(state.registry.is_none());
    }

    #[test]
    fn get_session_info_returns_none_for_unknown_session() {
        let state = PluginState::default();
        assert!(state.get_session_info("unknown-session").is_none());
    }

    #[test]
    fn get_session_info_returns_some_for_known_session() {
        let mut state = PluginState::default();
        let session = NewSessionResponse::new("known-session");
        state.set_session_info(&session);
        assert!(state.get_session_info("known-session").is_some());
    }

    #[test]
    fn set_agent_changes_current_agent() {
        let mut state = PluginState::default();
        let agent = Assistant::CustomStdio {
            name: "opencode".to_string(),
            command: "opencode".to_string(),
            args: vec!["acp".to_string()],
        };
        state.set_agent(agent.clone());
        assert_eq!(state.agent_info.current, agent);
    }

    fn agent(name: &str) -> Assistant {
        Assistant::CustomStdio {
            name: name.to_string(),
            command: name.to_string(),
            args: vec![],
        }
    }

    fn cancel_granting_update() -> SubagentUpdate {
        serde_json::from_value(serde_json::json!({
            "sessionUpdate": "subagent_update",
            "sessionId": "child",
            "capabilities": { "cancel": {} }
        }))
        .unwrap()
    }

    #[test]
    fn upsert_subagent_registers_parent_association() {
        let mut state = PluginState::default();

        state.upsert_subagent(
            agent("opencode"),
            "parent".to_string(),
            &cancel_granting_update(),
        );

        assert_eq!(state.subagents.get("child").unwrap().parent_id, "parent");
    }

    #[test]
    fn upsert_subagent_registers_owning_agent() {
        let mut state = PluginState::default();

        state.upsert_subagent(
            agent("opencode"),
            "parent".to_string(),
            &cancel_granting_update(),
        );

        assert_eq!(
            state.subagents.get("child").unwrap().agent,
            agent("opencode")
        );
    }

    #[test]
    fn upsert_subagent_enables_cancel_when_granted() {
        let mut state = PluginState::default();

        state.upsert_subagent(
            agent("opencode"),
            "parent".to_string(),
            &cancel_granting_update(),
        );

        assert_eq!(state.can_cancel_subagent("child"), true);
    }

    #[test]
    fn upsert_subagent_does_not_change_existing_parent() {
        let mut state = PluginState::default();
        let update = SubagentUpdate::new(SessionId::from("child"));
        state.upsert_subagent(agent("opencode"), "parent".to_string(), &update);

        state.upsert_subagent(agent("opencode"), "other-parent".to_string(), &update);

        assert_eq!(state.subagents.get("child").unwrap().parent_id, "parent");
    }

    #[test]
    fn remove_subagent_subtree_removes_recursive_descendants() {
        let mut state = PluginState::default();
        let agent = agent("opencode");
        state.upsert_subagent(
            agent.clone(),
            "root".to_string(),
            &SubagentUpdate::new(SessionId::from("a")),
        );
        state.upsert_subagent(
            agent.clone(),
            "a".to_string(),
            &SubagentUpdate::new(SessionId::from("b")),
        );
        state.upsert_subagent(
            agent,
            "other-root".to_string(),
            &SubagentUpdate::new(SessionId::from("keep")),
        );

        state.remove_subagent_subtree("root");

        assert_eq!(
            state.subagents.keys().cloned().collect::<Vec<_>>(),
            vec!["keep".to_string()]
        );
    }

    #[test]
    fn remove_subagents_for_agent_removes_only_that_agent() {
        let mut state = PluginState::default();
        state.upsert_subagent(
            agent("opencode"),
            "parent-a".to_string(),
            &cancel_granting_update(),
        );
        state.upsert_subagent(
            agent("copilot"),
            "parent-b".to_string(),
            &SubagentUpdate::new(SessionId::from("copilot-child")),
        );

        state.remove_subagents_for_agent(&agent("opencode"));

        assert_eq!(
            state.subagents.keys().cloned().collect::<Vec<_>>(),
            vec!["copilot-child".to_string()]
        );
    }
}
