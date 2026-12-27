use crate::acp::connection::Assistant;
use agent_client_protocol::v1::schema::{SubagentSessionCapabilities, SubagentUpdate};

/// Client-side record for an Agent-owned child session announced by `subagent_update`.
///
/// The Agent owns the child's lifecycle; this record exists to track the owning
/// agent, parent session association, and the capabilities the Client is allowed
/// to invoke for the child.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SubagentInfo {
    pub agent: Assistant,
    pub parent_id: String,
    pub capabilities: Option<SubagentSessionCapabilities>,
}

impl SubagentInfo {
    pub fn new(agent: Assistant, parent_id: String) -> Self {
        Self {
            agent,
            parent_id,
            capabilities: None,
        }
    }

    pub fn apply_patch(&mut self, update: &SubagentUpdate) {
        if let Some(capabilities) = update.capabilities.as_opt_ref() {
            self.capabilities = capabilities.cloned();
        }
    }

    pub fn can_cancel(&self) -> bool {
        self.capabilities
            .as_ref()
            .and_then(|caps| caps.cancel.as_ref())
            .is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_client_protocol::v1::schema::SessionId;
    use pretty_assertions::assert_eq;
    use proptest::prelude::*;

    fn announcement() -> SubagentUpdate {
        SubagentUpdate::new(SessionId::from("child"))
    }

    fn update_with_capabilities(capabilities: serde_json::Value) -> SubagentUpdate {
        serde_json::from_value(serde_json::json!({
            "sessionUpdate": "subagent_update",
            "sessionId": "child",
            "capabilities": capabilities,
        }))
        .unwrap()
    }

    #[test]
    fn new_info_has_no_capabilities() {
        let info = SubagentInfo::new(Assistant::default(), "parent".to_string());
        assert_eq!(info.capabilities, None);
    }

    #[test]
    fn announcement_with_cancel_enables_cancellation() {
        let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());

        info.apply_patch(&update_with_capabilities(
            serde_json::json!({ "cancel": {} }),
        ));

        assert_eq!(info.can_cancel(), true);
    }

    #[test]
    fn announcement_without_cancel_disallows_cancellation() {
        let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());

        info.apply_patch(&update_with_capabilities(serde_json::json!({})));

        assert_eq!(info.can_cancel(), false);
    }

    #[test]
    fn undefined_capabilities_preserves_existing_grant() {
        let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());
        info.apply_patch(&update_with_capabilities(
            serde_json::json!({ "cancel": {} }),
        ));

        info.apply_patch(&announcement());

        assert_eq!(info.can_cancel(), true);
    }

    #[test]
    fn null_capabilities_revokes_existing_grant() {
        let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());
        info.apply_patch(&update_with_capabilities(
            serde_json::json!({ "cancel": {} }),
        ));

        info.apply_patch(&update_with_capabilities(serde_json::Value::Null));

        assert_eq!(info.can_cancel(), false);
    }

    #[test]
    fn capabilities_object_replaces_whole_previous_set() {
        let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());
        info.apply_patch(&update_with_capabilities(
            serde_json::json!({ "cancel": {} }),
        ));

        info.apply_patch(&update_with_capabilities(serde_json::json!({})));

        assert_eq!(info.capabilities, Some(SubagentSessionCapabilities::new()));
    }

    proptest! {
        #[test]
        fn capability_patch_sequence_matches_last_concrete_value(
            patches in prop::collection::vec(0u8..4, 0..20),
        ) {
            let mut info = SubagentInfo::new(Assistant::default(), "parent".to_string());
            let mut expected = false;
            for patch in patches {
                match patch {
                    0 => {
                        info.apply_patch(&announcement());
                    }
                    1 => {
                        info.apply_patch(&update_with_capabilities(serde_json::Value::Null));
                        expected = false;
                    }
                    2 => {
                        info.apply_patch(&update_with_capabilities(
                            serde_json::json!({ "cancel": {} }),
                        ));
                        expected = true;
                    }
                    _ => {
                        info.apply_patch(&update_with_capabilities(serde_json::json!({})));
                        expected = false;
                    }
                }
            }
            prop_assert_eq!(info.can_cancel(), expected);
        }
    }
}
