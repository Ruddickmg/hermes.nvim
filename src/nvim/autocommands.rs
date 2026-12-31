use core::fmt;
use std::fmt::{Debug, Display};

use crate::acp::error::Error;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Commands {
    // Permission and tool commands
    TerminalRelease,
    TerminalKill,
    TerminalExit,
    TerminalOutput,
    TerminalCreate,
    WriteTextFile,
    ReadTextFile,
    PermissionRequest,
    FormElicitation,
    UrlElicitation,
    ElicitationComplete,
    ToolCall,
    ToolCallUpdate,
    Plan,
    PlanUpdate,
    PlanRemoved,
    AvailableCommands,
    ModeCurrent,
    ConfigurationOption,
    RequestCancelled,

    // Session lifecycle commands
    ConnectionInitialized,
    SessionCreated,
    SessionUpdate,
    Prompted,
    Authenticated,
    AuthenticationStatus,
    AuthenticationStatusUpdate,
    TerminalAuthentication,
    LoggedOut,
    ConfigurationUpdated,
    ModelConfigurations,
    ModelConfigurationUpdated,
    ModeUpdated,
    SessionLoaded,
    SessionsListed,
    SessionForked,
    SessionResumed,
    SessionTitleUpdated,
    SessionClosed,
    SessionDeleted,
    SessionModelUpdated,
    ThoughtLevelUpdated,
    SpeedUpdated,
    UsageUpdate,
    Notice,
    CompactionUpdate,
    CompactionSummaryChunk,
    SubAgentUpdate,
    SessionMessage,
    SessionMessageChunk,

    // User message commands (format: User{ContentType}Message)
    UserResourceMessage,
    UserResourceLinkMessage,
    UserImageMessage,
    UserTextMessage,

    // Agent message commands (format: Agent{ContentType}Message)
    AgentResourceMessage,
    AgentResourceLinkMessage,
    AgentImageMessage,
    AgentTextMessage,

    // Agent thought commands (format: Agent{ContentType}Thought)
    AgentResourceThought,
    AgentResourceLinkThought,
    AgentImageThought,
    AgentTextThought,

    // Configuration options
    Models,
    Modes,
    Speeds,
    ThoughtLevels,
    ConfigOptions,
    SessionOptions,

    // Agent registry
    AgentList,
}

impl TryFrom<&str> for Commands {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            // Permission and tool commands
            "CreateTerminal" => Ok(Commands::TerminalCreate),
            "TerminalCreate" => Ok(Commands::TerminalCreate),
            "TerminalRelease" => Ok(Commands::TerminalRelease),
            "TerminalKill" => Ok(Commands::TerminalKill),
            "TerminalExit" => Ok(Commands::TerminalExit),
            "TerminalOutput" => Ok(Commands::TerminalOutput),
            "WriteTextFile" => Ok(Commands::WriteTextFile),
            "ReadTextFile" => Ok(Commands::ReadTextFile),
            "PermissionRequest" => Ok(Commands::PermissionRequest),
            "FormElicitation" => Ok(Commands::FormElicitation),
            "UrlElicitation" => Ok(Commands::UrlElicitation),
            "ElicitationComplete" => Ok(Commands::ElicitationComplete),
            "ToolCall" => Ok(Commands::ToolCall),
            "ToolCallUpdate" => Ok(Commands::ToolCallUpdate),
            "Plan" => Ok(Commands::Plan),
            "PlanUpdate" => Ok(Commands::PlanUpdate),
            "PlanRemoved" => Ok(Commands::PlanRemoved),
            "AvailableCommands" => Ok(Commands::AvailableCommands),
            "ModeCurrent" => Ok(Commands::ModeCurrent),
            "ConfigurationOption" => Ok(Commands::ConfigurationOption),
            "RequestCancelled" => Ok(Commands::RequestCancelled),

            // Session lifecycle commands
            "ConnectionInitialized" => Ok(Commands::ConnectionInitialized),
            "SessionCreated" => Ok(Commands::SessionCreated),
            "SessionUpdate" => Ok(Commands::SessionUpdate),
            "Prompted" => Ok(Commands::Prompted),
            "Authenticated" => Ok(Commands::Authenticated),
            "AuthenticationStatus" => Ok(Commands::AuthenticationStatus),
            "AuthenticationStatusUpdate" => Ok(Commands::AuthenticationStatusUpdate),
            "TerminalAuthentication" => Ok(Commands::TerminalAuthentication),
            "LoggedOut" => Ok(Commands::LoggedOut),
            "ConfigurationUpdated" => Ok(Commands::ConfigurationUpdated),
            "ModelConfigurations" => Ok(Commands::ModelConfigurations),
            "ModelConfigurationUpdated" => Ok(Commands::ModelConfigurationUpdated),
            "ModeUpdated" => Ok(Commands::ModeUpdated),
            "SessionLoaded" => Ok(Commands::SessionLoaded),
            "SessionsListed" => Ok(Commands::SessionsListed),
            "SessionForked" => Ok(Commands::SessionForked),
            "SessionResumed" => Ok(Commands::SessionResumed),
            "SessionTitleUpdated" => Ok(Commands::SessionTitleUpdated),
            "SessionClosed" => Ok(Commands::SessionClosed),
            "SessionDeleted" => Ok(Commands::SessionDeleted),
            "SessionModelUpdated" => Ok(Commands::SessionModelUpdated),
            "ThoughtLevelUpdated" => Ok(Commands::ThoughtLevelUpdated),
            "SpeedUpdated" => Ok(Commands::SpeedUpdated),
            "UsageUpdate" => Ok(Commands::UsageUpdate),
            "Notice" => Ok(Commands::Notice),
            "CompactionUpdate" => Ok(Commands::CompactionUpdate),
            "CompactionSummaryChunk" => Ok(Commands::CompactionSummaryChunk),
            "SubAgentUpdate" => Ok(Commands::SubAgentUpdate),
            "SessionMessage" => Ok(Commands::SessionMessage),
            "SessionMessageChunk" => Ok(Commands::SessionMessageChunk),

            // User message commands
            "UserResourceMessage" => Ok(Commands::UserResourceMessage),
            "UserResourceLinkMessage" => Ok(Commands::UserResourceLinkMessage),
            "UserImageMessage" => Ok(Commands::UserImageMessage),
            "UserTextMessage" => Ok(Commands::UserTextMessage),

            // Agent message commands
            "AgentResourceMessage" => Ok(Commands::AgentResourceMessage),
            "AgentResourceLinkMessage" => Ok(Commands::AgentResourceLinkMessage),
            "AgentImageMessage" => Ok(Commands::AgentImageMessage),
            "AgentTextMessage" => Ok(Commands::AgentTextMessage),

            // Agent thought commands
            "AgentResourceThought" => Ok(Commands::AgentResourceThought),
            "AgentResourceLinkThought" => Ok(Commands::AgentResourceLinkThought),
            "AgentImageThought" => Ok(Commands::AgentImageThought),
            "AgentTextThought" => Ok(Commands::AgentTextThought),

            // Configuration options
            "Models" => Ok(Commands::Models),
            "Modes" => Ok(Commands::Modes),
            "Speeds" => Ok(Commands::Speeds),
            "ThoughtLevels" => Ok(Commands::ThoughtLevels),
            "ConfigOptions" => Ok(Commands::ConfigOptions),
            "SessionOptions" => Ok(Commands::SessionOptions),

            // Agent registry
            "AgentList" => Ok(Commands::AgentList),

            _ => Err(Error::InvalidInput(format!("Unknown command: {}", value))),
        }
    }
}

impl TryFrom<String> for Commands {
    type Error = Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

impl Display for Commands {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Debug::fmt(self, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn test_commands_from_str_basic_variants() {
        // Test predefined variants from different categories
        assert_eq!(
            Commands::try_from("PermissionRequest").unwrap(),
            Commands::PermissionRequest
        );
        assert_eq!(Commands::try_from("ToolCall").unwrap(), Commands::ToolCall);
        assert_eq!(
            Commands::try_from("ConnectionInitialized").unwrap(),
            Commands::ConnectionInitialized
        );
        assert_eq!(
            Commands::try_from("UserTextMessage").unwrap(),
            Commands::UserTextMessage
        );
        assert_eq!(
            Commands::try_from("AgentImageMessage").unwrap(),
            Commands::AgentImageMessage
        );
        // Test UsageUpdate
        assert_eq!(
            Commands::try_from("UsageUpdate").unwrap(),
            Commands::UsageUpdate
        );
    }

    #[test]
    fn test_commands_from_str_unknown_command_returns_error() {
        let result = Commands::try_from("InvalidCommand");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Unknown command"));
    }

    #[test]
    fn test_commands_from_string_delegates_to_str() {
        assert_eq!(
            Commands::try_from("ToolCall".to_string()).unwrap(),
            Commands::ToolCall
        );
    }

    #[test]
    fn test_commands_from_string_unknown_returns_error() {
        let result = Commands::try_from("NotARealCommand".to_string());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("NotARealCommand"));
    }

    // Tests for Permission and Tool commands
    #[test]
    fn test_commands_terminal_create_variants() {
        assert_eq!(
            Commands::try_from("TerminalCreate").unwrap(),
            Commands::TerminalCreate
        );
        assert_eq!(
            Commands::try_from("CreateTerminal").unwrap(),
            Commands::TerminalCreate
        );
    }

    #[test]
    fn test_commands_terminal_release() {
        assert_eq!(
            Commands::try_from("TerminalRelease").unwrap(),
            Commands::TerminalRelease
        );
    }

    #[test]
    fn test_commands_terminal_kill() {
        assert_eq!(
            Commands::try_from("TerminalKill").unwrap(),
            Commands::TerminalKill
        );
    }

    #[test]
    fn test_commands_terminal_exit() {
        assert_eq!(
            Commands::try_from("TerminalExit").unwrap(),
            Commands::TerminalExit
        );
    }

    #[test]
    fn test_commands_terminal_output() {
        assert_eq!(
            Commands::try_from("TerminalOutput").unwrap(),
            Commands::TerminalOutput
        );
    }

    #[test]
    fn test_commands_write_text_file() {
        assert_eq!(
            Commands::try_from("WriteTextFile").unwrap(),
            Commands::WriteTextFile
        );
    }

    #[test]
    fn test_commands_read_text_file() {
        assert_eq!(
            Commands::try_from("ReadTextFile").unwrap(),
            Commands::ReadTextFile
        );
    }

    #[test]
    fn test_commands_form_elicitation_try_from() {
        assert_eq!(
            Commands::try_from("FormElicitation").unwrap(),
            Commands::FormElicitation
        );
    }

    #[test]
    fn test_commands_form_elicitation_display() {
        assert_eq!(format!("{}", Commands::FormElicitation), "FormElicitation");
    }

    #[test]
    fn test_commands_session_title_updated_try_from() {
        assert_eq!(
            Commands::try_from("SessionTitleUpdated").unwrap(),
            Commands::SessionTitleUpdated
        );
    }

    #[test]
    fn test_commands_session_title_updated_display() {
        assert_eq!(
            format!("{}", Commands::SessionTitleUpdated),
            "SessionTitleUpdated"
        );
    }

    #[test]
    fn test_commands_session_options_try_from() {
        assert_eq!(
            Commands::try_from("SessionOptions").unwrap(),
            Commands::SessionOptions
        );
    }

    #[test]
    fn test_commands_session_options_display() {
        assert_eq!(format!("{}", Commands::SessionOptions), "SessionOptions");
    }

    #[test]
    fn test_commands_url_elicitation_try_from() {
        assert_eq!(
            Commands::try_from("UrlElicitation").unwrap(),
            Commands::UrlElicitation
        );
    }

    #[test]
    fn test_commands_url_elicitation_display() {
        assert_eq!(format!("{}", Commands::UrlElicitation), "UrlElicitation");
    }

    #[test]
    fn test_commands_elicitation_complete_try_from() {
        assert_eq!(
            Commands::try_from("ElicitationComplete").unwrap(),
            Commands::ElicitationComplete
        );
    }

    #[test]
    fn test_commands_elicitation_complete_display() {
        assert_eq!(
            format!("{}", Commands::ElicitationComplete),
            "ElicitationComplete"
        );
    }

    #[test]
    fn test_commands_tool_call() {
        assert_eq!(Commands::try_from("ToolCall").unwrap(), Commands::ToolCall);
    }

    #[test]
    fn test_commands_tool_call_update() {
        assert_eq!(
            Commands::try_from("ToolCallUpdate").unwrap(),
            Commands::ToolCallUpdate
        );
    }

    #[test]
    fn test_commands_plan() {
        assert_eq!(Commands::try_from("Plan").unwrap(), Commands::Plan);
    }

    #[test]
    fn test_commands_available_commands() {
        assert_eq!(
            Commands::try_from("AvailableCommands").unwrap(),
            Commands::AvailableCommands
        );
    }

    #[test]
    fn test_commands_mode_current() {
        assert_eq!(
            Commands::try_from("ModeCurrent").unwrap(),
            Commands::ModeCurrent
        );
    }

    #[test]
    fn test_commands_configuration_option() {
        assert_eq!(
            Commands::try_from("ConfigurationOption").unwrap(),
            Commands::ConfigurationOption
        );
    }

    #[test]
    fn test_commands_request_cancelled() {
        assert_eq!(
            Commands::try_from("RequestCancelled").unwrap(),
            Commands::RequestCancelled
        );
    }

    #[test]
    fn test_commands_request_cancelled_display() {
        assert_eq!(
            format!("{}", Commands::RequestCancelled),
            "RequestCancelled"
        );
    }

    #[test]
    fn test_commands_plan_update() {
        assert_eq!(
            Commands::try_from("PlanUpdate").unwrap(),
            Commands::PlanUpdate
        );
    }

    #[test]
    fn test_commands_plan_update_display() {
        assert_eq!(format!("{}", Commands::PlanUpdate), "PlanUpdate");
    }

    #[test]
    fn test_commands_plan_removed() {
        assert_eq!(
            Commands::try_from("PlanRemoved").unwrap(),
            Commands::PlanRemoved
        );
    }

    #[test]
    fn test_commands_plan_removed_display() {
        assert_eq!(format!("{}", Commands::PlanRemoved), "PlanRemoved");
    }

    // Tests for Session lifecycle commands
    #[test]
    fn test_commands_connection_initialized() {
        assert_eq!(
            Commands::try_from("ConnectionInitialized").unwrap(),
            Commands::ConnectionInitialized
        );
    }

    #[test]
    fn test_commands_session_created() {
        assert_eq!(
            Commands::try_from("SessionCreated").unwrap(),
            Commands::SessionCreated
        );
    }

    #[test]
    fn test_commands_session_update() {
        assert_eq!(
            Commands::try_from("SessionUpdate").unwrap(),
            Commands::SessionUpdate
        );
    }

    #[test]
    fn test_commands_prompted() {
        assert_eq!(Commands::try_from("Prompted").unwrap(), Commands::Prompted);
    }

    #[test]
    fn test_commands_authenticated() {
        assert_eq!(
            Commands::try_from("Authenticated").unwrap(),
            Commands::Authenticated
        );
    }

    #[test]
    fn test_commands_authentication_status() {
        assert_eq!(
            Commands::try_from("AuthenticationStatus").unwrap(),
            Commands::AuthenticationStatus
        );
    }

    #[test]
    fn test_commands_authentication_status_display() {
        assert_eq!(
            format!("{}", Commands::AuthenticationStatus),
            "AuthenticationStatus"
        );
    }

    #[test]
    fn test_commands_authentication_status_update() {
        assert_eq!(
            Commands::try_from("AuthenticationStatusUpdate").unwrap(),
            Commands::AuthenticationStatusUpdate
        );
    }

    #[test]
    fn test_commands_authentication_status_update_display() {
        assert_eq!(
            format!("{}", Commands::AuthenticationStatusUpdate),
            "AuthenticationStatusUpdate"
        );
    }

    #[test]
    fn test_commands_terminal_authentication() {
        assert_eq!(
            Commands::try_from("TerminalAuthentication").unwrap(),
            Commands::TerminalAuthentication
        );
    }

    #[test]
    fn test_commands_terminal_authentication_display() {
        assert_eq!(
            format!("{}", Commands::TerminalAuthentication),
            "TerminalAuthentication"
        );
    }

    #[test]
    fn test_commands_logged_out() {
        assert_eq!(
            Commands::try_from("LoggedOut").unwrap(),
            Commands::LoggedOut
        );
    }

    #[test]
    fn test_commands_configuration_updated() {
        assert_eq!(
            Commands::try_from("ConfigurationUpdated").unwrap(),
            Commands::ConfigurationUpdated
        );
    }

    #[test]
    fn test_commands_mode_updated() {
        assert_eq!(
            Commands::try_from("ModeUpdated").unwrap(),
            Commands::ModeUpdated
        );
    }

    #[test]
    fn test_commands_session_loaded() {
        assert_eq!(
            Commands::try_from("SessionLoaded").unwrap(),
            Commands::SessionLoaded
        );
    }

    #[test]
    fn test_commands_sessions_listed() {
        assert_eq!(
            Commands::try_from("SessionsListed").unwrap(),
            Commands::SessionsListed
        );
    }

    #[test]
    fn test_commands_session_forked() {
        assert_eq!(
            Commands::try_from("SessionForked").unwrap(),
            Commands::SessionForked
        );
    }

    #[test]
    fn test_commands_session_resumed() {
        assert_eq!(
            Commands::try_from("SessionResumed").unwrap(),
            Commands::SessionResumed
        );
    }

    #[test]
    fn test_commands_session_model_updated() {
        assert_eq!(
            Commands::try_from("SessionModelUpdated").unwrap(),
            Commands::SessionModelUpdated
        );
    }

    #[test]
    fn test_commands_thought_level_updated() {
        assert_eq!(
            Commands::try_from("ThoughtLevelUpdated").unwrap(),
            Commands::ThoughtLevelUpdated
        );
    }

    #[test]
    fn test_commands_speed_updated() {
        assert_eq!(
            Commands::try_from("SpeedUpdated").unwrap(),
            Commands::SpeedUpdated
        );
    }

    #[test]
    fn test_commands_speed_updated_display() {
        assert_eq!(format!("{}", Commands::SpeedUpdated), "SpeedUpdated");
    }

    #[test]
    fn test_commands_session_deleted() {
        assert_eq!(
            Commands::try_from("SessionDeleted").unwrap(),
            Commands::SessionDeleted
        );
    }

    #[test]
    fn test_commands_usage_update() {
        assert_eq!(
            Commands::try_from("UsageUpdate").unwrap(),
            Commands::UsageUpdate
        );
    }

    #[test]
    fn test_commands_notice() {
        assert_eq!(Commands::try_from("Notice").unwrap(), Commands::Notice);
    }

    #[test]
    fn test_commands_notice_display() {
        assert_eq!(format!("{}", Commands::Notice), "Notice");
    }

    #[test]
    fn test_commands_compaction_update() {
        assert_eq!(
            Commands::try_from("CompactionUpdate").unwrap(),
            Commands::CompactionUpdate
        );
    }

    #[test]
    fn test_commands_compaction_update_display() {
        assert_eq!(
            format!("{}", Commands::CompactionUpdate),
            "CompactionUpdate"
        );
    }

    #[test]
    fn test_commands_compaction_summary_chunk() {
        assert_eq!(
            Commands::try_from("CompactionSummaryChunk").unwrap(),
            Commands::CompactionSummaryChunk
        );
    }

    #[test]
    fn test_commands_compaction_summary_chunk_display() {
        assert_eq!(
            format!("{}", Commands::CompactionSummaryChunk),
            "CompactionSummaryChunk"
        );
    }

    // Tests for User message commands
    #[test]
    fn test_commands_user_resource_message() {
        assert_eq!(
            Commands::try_from("UserResourceMessage").unwrap(),
            Commands::UserResourceMessage
        );
    }

    #[test]
    fn test_commands_user_resource_link_message() {
        assert_eq!(
            Commands::try_from("UserResourceLinkMessage").unwrap(),
            Commands::UserResourceLinkMessage
        );
    }

    #[test]
    fn test_commands_user_image_message() {
        assert_eq!(
            Commands::try_from("UserImageMessage").unwrap(),
            Commands::UserImageMessage
        );
    }

    #[test]
    fn test_commands_user_text_message() {
        assert_eq!(
            Commands::try_from("UserTextMessage").unwrap(),
            Commands::UserTextMessage
        );
    }

    // Tests for Agent message commands
    #[test]
    fn test_commands_agent_resource_message() {
        assert_eq!(
            Commands::try_from("AgentResourceMessage").unwrap(),
            Commands::AgentResourceMessage
        );
    }

    #[test]
    fn test_commands_agent_resource_link_message() {
        assert_eq!(
            Commands::try_from("AgentResourceLinkMessage").unwrap(),
            Commands::AgentResourceLinkMessage
        );
    }

    #[test]
    fn test_commands_agent_image_message() {
        assert_eq!(
            Commands::try_from("AgentImageMessage").unwrap(),
            Commands::AgentImageMessage
        );
    }

    #[test]
    fn test_commands_agent_text_message() {
        assert_eq!(
            Commands::try_from("AgentTextMessage").unwrap(),
            Commands::AgentTextMessage
        );
    }

    // Tests for Agent thought commands
    #[test]
    fn test_commands_agent_resource_thought() {
        assert_eq!(
            Commands::try_from("AgentResourceThought").unwrap(),
            Commands::AgentResourceThought
        );
    }

    #[test]
    fn test_commands_agent_resource_link_thought() {
        assert_eq!(
            Commands::try_from("AgentResourceLinkThought").unwrap(),
            Commands::AgentResourceLinkThought
        );
    }

    #[test]
    fn test_commands_agent_image_thought() {
        assert_eq!(
            Commands::try_from("AgentImageThought").unwrap(),
            Commands::AgentImageThought
        );
    }

    #[test]
    fn test_commands_agent_text_thought() {
        assert_eq!(
            Commands::try_from("AgentTextThought").unwrap(),
            Commands::AgentTextThought
        );
    }

    // Test Display trait
    #[test]
    fn test_commands_display() {
        assert_eq!(format!("{}", Commands::TerminalCreate), "TerminalCreate");
        assert_eq!(
            format!("{}", Commands::PermissionRequest),
            "PermissionRequest"
        );
        assert_eq!(format!("{}", Commands::UserTextMessage), "UserTextMessage");
        assert_eq!(
            format!("{}", Commands::AgentTextThought),
            "AgentTextThought"
        );
        assert_eq!(
            format!("{}", Commands::ThoughtLevelUpdated),
            "ThoughtLevelUpdated"
        );
        assert_eq!(format!("{}", Commands::Models), "Models");
        assert_eq!(format!("{}", Commands::ThoughtLevels), "ThoughtLevels");
        assert_eq!(format!("{}", Commands::SessionClosed), "SessionClosed");
        assert_eq!(format!("{}", Commands::SessionDeleted), "SessionDeleted");
        assert_eq!(format!("{}", Commands::Plan), "Plan");
        assert_eq!(format!("{}", Commands::PlanUpdate), "PlanUpdate");
        assert_eq!(format!("{}", Commands::PlanRemoved), "PlanRemoved");
    }

    #[test]
    fn test_commands_modes() {
        assert_eq!(Commands::try_from("Modes").unwrap(), Commands::Modes);
    }

    #[test]
    fn test_commands_models() {
        assert_eq!(Commands::try_from("Models").unwrap(), Commands::Models);
    }

    #[test]
    fn test_commands_thought_levels() {
        assert_eq!(
            Commands::try_from("ThoughtLevels").unwrap(),
            Commands::ThoughtLevels
        );
    }

    #[test]
    fn test_commands_speeds() {
        assert_eq!(Commands::try_from("Speeds").unwrap(), Commands::Speeds);
    }

    #[test]
    fn test_commands_speeds_display() {
        assert_eq!(format!("{}", Commands::Speeds), "Speeds");
    }

    #[test]
    fn test_commands_config_options() {
        assert_eq!(
            Commands::try_from("ConfigOptions").unwrap(),
            Commands::ConfigOptions
        );
    }

    #[test]
    fn test_commands_session_closed() {
        assert_eq!(
            Commands::try_from("SessionClosed").unwrap(),
            Commands::SessionClosed
        );
    }

    #[test]
    fn test_commands_agent_list() {
        assert_eq!(
            Commands::try_from("AgentList").unwrap(),
            Commands::AgentList
        );
    }

    #[test]
    fn test_commands_model_configurations() {
        assert_eq!(
            Commands::try_from("ModelConfigurations").unwrap(),
            Commands::ModelConfigurations
        );
    }

    #[test]
    fn test_commands_model_configuration_updated() {
        assert_eq!(
            Commands::try_from("ModelConfigurationUpdated").unwrap(),
            Commands::ModelConfigurationUpdated
        );
    }

    #[test]
    fn test_commands_sub_agent_update() {
        assert_eq!(
            Commands::try_from("SubAgentUpdate").unwrap(),
            Commands::SubAgentUpdate
        );
    }

    #[test]
    fn test_commands_session_message() {
        assert_eq!(
            Commands::try_from("SessionMessage").unwrap(),
            Commands::SessionMessage
        );
    }

    #[test]
    fn test_commands_session_message_chunk() {
        assert_eq!(
            Commands::try_from("SessionMessageChunk").unwrap(),
            Commands::SessionMessageChunk
        );
    }

    #[test]
    fn test_commands_sub_agent_display_roundtrip() {
        assert_eq!(Commands::SubAgentUpdate.to_string(), "SubAgentUpdate");
    }

    #[test]
    fn test_commands_session_message_display_roundtrip() {
        assert_eq!(Commands::SessionMessage.to_string(), "SessionMessage");
    }

    #[test]
    fn test_commands_session_message_chunk_display_roundtrip() {
        assert_eq!(
            Commands::SessionMessageChunk.to_string(),
            "SessionMessageChunk"
        );
    }
}
