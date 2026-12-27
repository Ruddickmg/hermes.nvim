//! E2E tests for ACP Subagent Sessions (https://agentclientprotocol.com/rfds/subagents).

use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::{
    TIMEOUT_IN_SECONDS,
    utilities::{
        autocommand,
        mock_agent::MockAgent,
        mock_agent_handle::MockAgentHandle,
        mock_config::{MockConfig, generate_session_id},
        test_helpers::{connect_to_mock_agent, connect_to_mock_agent_named},
    },
};
use agent_client_protocol::v1::schema::{
    ContentBlock, InitializeRequest, InitializeResponse, NewSessionResponse, PromptResponse,
    SessionCancelCapabilities, SessionId, SessionMessage, SessionMessageChunk, SessionNotification,
    SessionUpdate, SubagentCapabilities, SubagentSessionCapabilities, SubagentUpdate, TextContent,
};
use hermes::{
    acp::{connection::Assistant, handler::client::HermesNotification},
    api::{ConnectionArgs, CreateSessionArgs, DisconnectArgs, PromptArgs, PromptContent},
    nvim::{autocommands::Commands, hermes},
};
use nvim_oxi::{Dictionary, Function, Object, conversion::FromObject};
use pretty_assertions::assert_eq;

fn create_func<A, R>(plugin: Dictionary, name: &str) -> Function<A, R> {
    FromObject::from_object(plugin.get(name).unwrap().clone())
        .unwrap_or_else(|_| panic!("Failed to create function for {}", name))
}

fn make_err(msg: &str) -> nvim_oxi::Error {
    nvim_oxi::Error::Api(nvim_oxi::api::Error::Other(msg.to_string()))
}

thread_local! {
    static PLUGIN: RefCell<Option<Dictionary>> = const { RefCell::new(None) };
}

/// `hermes()` clears the `hermes` augroup, so initialize the plugin exactly once
/// per test before registering any autocommand listeners.
fn plugin_dict() -> Dictionary {
    PLUGIN.with(|plugin| {
        let mut plugin = plugin.borrow_mut();
        plugin
            .get_or_insert_with(|| hermes().expect("hermes plugin should initialize"))
            .clone()
    })
}

/// Register an autocommand listener after the plugin's augroup exists.
fn listen<T>(command: Commands) -> Box<dyn Fn(Duration) -> Result<T, nvim_oxi::Error>>
where
    T: std::fmt::Debug + serde::de::DeserializeOwned + Send + Clone + 'static,
{
    let _ = plugin_dict();
    autocommand::listen_for_autocommand::<T>(command)
}

fn subagent_announcement(
    child_id: &str,
    capabilities: Option<SubagentSessionCapabilities>,
) -> SessionNotification {
    let mut update = SubagentUpdate::new(SessionId::from(child_id.to_string())).title("Worker");
    if let Some(capabilities) = capabilities {
        update = update.capabilities(capabilities);
    }
    SessionNotification::new(generate_session_id(), SessionUpdate::SubagentUpdate(update))
}

fn cancel_granting_announcement(child_id: &str) -> SessionNotification {
    subagent_announcement(
        child_id,
        Some(SubagentSessionCapabilities::new().cancel(SessionCancelCapabilities::new())),
    )
}

/// Shared handles for driving a test from connect through disconnect.
struct Harness {
    dict: Dictionary,
    config: Arc<Mutex<MockConfig>>,
    mock_handle: MockAgentHandle,
    disconnect: Function<DisconnectArgs, ()>,
    session_id: SessionId,
}

impl Harness {
    fn finish(self) -> Result<(), nvim_oxi::Error> {
        self.disconnect.call(DisconnectArgs::All)?;
        self.mock_handle.close();
        Ok(())
    }

    fn prompt(&self) -> Result<(), nvim_oxi::Error> {
        prompt_session(&self.dict, &self.session_id)
    }

    fn cancel(&self, id: &str) -> Result<(), nvim_oxi::Error> {
        let cancel: Function<String, ()> = create_func(self.dict.clone(), "cancel");
        Ok(cancel.call(id.to_string())?)
    }
}

/// Configure the mock agent, connect, and create a session.
/// Callers must attach autocommand listeners BEFORE calling `start` so that
/// capability negotiation sees them.
fn start(configure: impl FnOnce(MockConfig) -> MockConfig) -> Result<Harness, nvim_oxi::Error> {
    let agent = MockAgent::new();
    let config = agent.config().clone();
    {
        let mut locked = config.lock().unwrap();
        *locked = configure(MockConfig::new());
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    let dict = plugin_dict();
    let connect: Function<ConnectionArgs, ()> = create_func(dict.clone(), "connect");
    let disconnect: Function<DisconnectArgs, ()> = create_func(dict.clone(), "disconnect");
    let create_session: Function<CreateSessionArgs, ()> =
        create_func(dict.clone(), "create_session");

    let wait_for_init = listen::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session = listen::<NewSessionResponse>(Commands::SessionCreated);

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_init(Duration::from_secs(TIMEOUT_IN_SECONDS)).map_err(|_| make_err("init timeout"))?;

    create_session.call(CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("session timeout"))?;

    Ok(Harness {
        dict,
        config,
        mock_handle,
        disconnect,
        session_id: session.session_id,
    })
}

fn initialize_request(harness: &Harness) -> Result<InitializeRequest, nvim_oxi::Error> {
    harness
        .config
        .lock()
        .unwrap()
        .initialize_request
        .clone()
        .ok_or_else(|| make_err("initialize request should be captured"))
}

/// Pump Neovim's event loop briefly so async API calls can be processed.
fn settle() {
    for _ in 0..5 {
        let _ = nvim_oxi::api::command("sleep 20m");
    }
}

/// `subagents` capability is advertised when a SubAgentUpdate listener exists.
#[nvim_oxi::test]
fn test_subagents_capability_advertised_with_subagent_update_listener()
-> Result<(), nvim_oxi::Error> {
    let _wait = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let harness = start(|config| config)?;
    let request = initialize_request(&harness)?;
    let subagents = request.client_capabilities.subagents.clone();
    harness.finish()?;

    assert_eq!(subagents, Some(SubagentCapabilities::new()));
    Ok(())
}

/// `subagents` capability is advertised when a SessionMessage listener exists.
#[nvim_oxi::test]
fn test_subagents_capability_advertised_with_session_message_listener()
-> Result<(), nvim_oxi::Error> {
    let _wait = listen::<HermesNotification>(Commands::SessionMessage);
    let harness = start(|config| config)?;
    let request = initialize_request(&harness)?;
    let subagents = request.client_capabilities.subagents.clone();
    harness.finish()?;

    assert_eq!(subagents, Some(SubagentCapabilities::new()));
    Ok(())
}

/// `subagents` capability is advertised when a SessionMessageChunk listener exists.
#[nvim_oxi::test]
fn test_subagents_capability_advertised_with_session_message_chunk_listener()
-> Result<(), nvim_oxi::Error> {
    let _wait = listen::<HermesNotification>(Commands::SessionMessageChunk);
    let harness = start(|config| config)?;
    let request = initialize_request(&harness)?;
    let subagents = request.client_capabilities.subagents.clone();
    harness.finish()?;

    assert_eq!(subagents, Some(SubagentCapabilities::new()));
    Ok(())
}

/// `subagents` capability is omitted when no subagent autocommand listener exists.
#[nvim_oxi::test]
fn test_subagents_capability_not_advertised_without_listener() -> Result<(), nvim_oxi::Error> {
    let harness = start(|config| config)?;
    let request = initialize_request(&harness)?;
    let subagents = request.client_capabilities.subagents.clone();
    harness.finish()?;

    assert_eq!(subagents, None);
    Ok(())
}

/// SubAgentUpdate delivers the raw ACP payload with both outer sessionId and
/// child sessionId, plus a stable synthetic promptId.
#[nvim_oxi::test]
fn test_subagent_update_autocommand_receives_raw_payload() -> Result<(), nvim_oxi::Error> {
    let wait = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let harness = start(|config| {
        config.set_session_notifications(vec![
            cancel_granting_announcement("child-1"),
            SessionNotification::new(
                SessionId::from("parent-placeholder"),
                SessionUpdate::SubagentUpdate(
                    SubagentUpdate::new(SessionId::from("child-1")).title("Updated Worker"),
                ),
            ),
        ])
    })?;
    harness.prompt()?;
    let notification = wait(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate autocommand did not fire"))?;
    harness.finish()?;

    assert_eq!(
        notification.update,
        SessionUpdate::SubagentUpdate(
            SubagentUpdate::new(SessionId::from("child-1")).title("Updated Worker")
        ),
        "SubAgentUpdate should deliver the raw ACP update verbatim"
    );
    Ok(())
}

/// SessionMessage delivers the raw ACP upsert payload.
#[nvim_oxi::test]
fn test_session_message_autocommand_receives_raw_payload() -> Result<(), nvim_oxi::Error> {
    let wait = listen::<HermesNotification>(Commands::SessionMessage);
    let message = SessionMessage::new("msg-1")
        .sender_session_id(SessionId::from("parent-1"))
        .content(vec![ContentBlock::Text(TextContent::new("delegated task"))]);
    let harness = start(|config| {
        config.set_session_notifications(vec![SessionNotification::new(
            SessionId::from("child-1"),
            SessionUpdate::SessionMessage(message.clone()),
        )])
    })?;
    harness.prompt()?;
    let notification = wait(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SessionMessage autocommand did not fire"))?;
    harness.finish()?;

    assert_eq!(notification.update, SessionUpdate::SessionMessage(message));
    Ok(())
}

/// SessionMessageChunk delivers the raw ACP chunk payload.
#[nvim_oxi::test]
fn test_session_message_chunk_autocommand_receives_raw_payload() -> Result<(), nvim_oxi::Error> {
    let wait = listen::<HermesNotification>(Commands::SessionMessageChunk);
    let chunk = SessionMessageChunk::new(
        "msg-1",
        ContentBlock::Text(TextContent::new("streamed chunk")),
    );
    let harness = start(|config| {
        config.set_session_notifications(vec![SessionNotification::new(
            SessionId::from("child-1"),
            SessionUpdate::SessionMessageChunk(chunk.clone()),
        )])
    })?;
    harness.prompt()?;
    let notification = wait(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SessionMessageChunk autocommand did not fire"))?;
    harness.finish()?;

    assert_eq!(
        notification.update,
        SessionUpdate::SessionMessageChunk(chunk)
    );
    Ok(())
}

/// A cancel-capable subagent ID can be passed to `hermes.cancel()` and forwards
/// `session/cancel` to the agent.
#[nvim_oxi::test]
fn test_cancel_subagent_with_capability_sends_cancel_notification() -> Result<(), nvim_oxi::Error> {
    let wait_subagent = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let wait_prompt = listen::<PromptResponse>(Commands::Prompted);
    let harness = start(|config| {
        config.set_session_notifications(vec![cancel_granting_announcement("child-1")])
    })?;

    harness.prompt()?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate autocommand did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("Prompted autocommand did not fire"))?;

    harness.cancel("child-1")?;
    settle();
    let cancelled = harness.config.lock().unwrap().cancelled_session_ids.clone();
    harness.finish()?;

    assert_eq!(cancelled, vec!["child-1".to_string()]);
    Ok(())
}

/// A child without `cancel` capability cannot be cancelled by ID.
#[nvim_oxi::test]
fn test_cancel_subagent_without_capability_does_not_notify_agent() -> Result<(), nvim_oxi::Error> {
    let wait_subagent = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let wait_prompt = listen::<PromptResponse>(Commands::Prompted);
    let harness = start(|config| {
        config.set_session_notifications(vec![subagent_announcement("child-1", None)])
    })?;

    harness.prompt()?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate autocommand did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("Prompted autocommand did not fire"))?;

    harness.cancel("child-1")?;
    settle();
    let cancelled = harness.config.lock().unwrap().cancelled_session_ids.clone();
    harness.finish()?;

    assert_eq!(cancelled, Vec::<String>::new());
    Ok(())
}

/// A capability revocation (`capabilities: {}`) disables child cancellation.
#[nvim_oxi::test]
fn test_cancel_subagent_after_capability_revocation_does_not_notify_agent()
-> Result<(), nvim_oxi::Error> {
    let wait_subagent = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let wait_prompt = listen::<PromptResponse>(Commands::Prompted);
    let harness = start(|config| {
        config.set_session_notifications(vec![
            cancel_granting_announcement("child-1"),
            SessionNotification::new(
                SessionId::from("parent-placeholder"),
                SessionUpdate::SubagentUpdate(
                    SubagentUpdate::new(SessionId::from("child-1"))
                        .capabilities(SubagentSessionCapabilities::new()),
                ),
            ),
        ])
    })?;

    harness.prompt()?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate autocommand did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("Prompted autocommand did not fire"))?;

    harness.cancel("child-1")?;
    settle();
    let cancelled = harness.config.lock().unwrap().cancelled_session_ids.clone();
    harness.finish()?;

    assert_eq!(cancelled, Vec::<String>::new());
    Ok(())
}

/// Unknown non-UUID IDs remain rejected even when subagent support is active.
#[nvim_oxi::test]
fn test_cancel_unknown_id_with_subagents_enabled_does_not_notify_agent()
-> Result<(), nvim_oxi::Error> {
    let _wait = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let harness = start(|config| config)?;
    harness.cancel("not-a-subagent")?;
    settle();
    let cancelled = harness.config.lock().unwrap().cancelled_session_ids.clone();
    harness.finish()?;

    assert_eq!(cancelled, Vec::<String>::new());
    Ok(())
}

fn prompt_session(dict: &Dictionary, session_id: &SessionId) -> Result<(), nvim_oxi::Error> {
    let prompt = create_func::<PromptArgs, Option<nvim_oxi::String>>(dict.clone(), "prompt");
    let mut content_dict = Dictionary::new();
    content_dict.insert("type", "text");
    content_dict.insert("text", "do some work");
    let content = PromptContent::Single(FromObject::from_object(Object::from(content_dict))?);
    let _ = prompt.call((session_id.to_string(), content))?;
    Ok(())
}

/// Initializing a second agent must not discard the first agent's subagents,
/// and cancelling a child must reach the agent that owns it even when another
/// agent is current.
#[nvim_oxi::test]
fn test_initializing_second_agent_preserves_first_agents_subagents() -> Result<(), nvim_oxi::Error>
{
    let wait_subagent = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let wait_init = listen::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_session = listen::<NewSessionResponse>(Commands::SessionCreated);
    let wait_prompt = listen::<PromptResponse>(Commands::Prompted);

    let agent_a = MockAgent::new();
    *agent_a.config().lock().unwrap() =
        MockConfig::new().set_session_notifications(vec![cancel_granting_announcement("child-a")]);
    let handle_a = MockAgent::start(agent_a).expect("Failed to start mock agent A");
    let agent_b = MockAgent::new();
    let handle_b = MockAgent::start(agent_b).expect("Failed to start mock agent B");

    let dict = plugin_dict();
    let connect: Function<ConnectionArgs, ()> = create_func(dict.clone(), "connect");
    let disconnect: Function<DisconnectArgs, ()> = create_func(dict.clone(), "disconnect");
    let create_session: Function<CreateSessionArgs, ()> =
        create_func(dict.clone(), "create_session");
    let cancel: Function<String, ()> = create_func(dict.clone(), "cancel");

    connect_to_mock_agent_named(&connect, &handle_a, "mock-agent-a")?;
    wait_init(Duration::from_secs(TIMEOUT_IN_SECONDS)).map_err(|_| make_err("init A timeout"))?;
    create_session.call(CreateSessionArgs::Default)?;
    let session_a = wait_session(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("session A timeout"))?;
    prompt_session(&dict, &session_a.session_id)?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate A did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("prompt A timeout"))?;

    connect_to_mock_agent_named(&connect, &handle_b, "mock-agent-b")?;
    wait_init(Duration::from_secs(TIMEOUT_IN_SECONDS)).map_err(|_| make_err("init B timeout"))?;

    cancel.call("child-a".to_string())?;
    settle();
    let cancelled_a = handle_a
        .config
        .lock()
        .unwrap()
        .cancelled_session_ids
        .clone();
    disconnect.call(DisconnectArgs::All)?;
    handle_a.close();
    handle_b.close();

    assert_eq!(cancelled_a, vec!["child-a".to_string()]);
    Ok(())
}

/// Disconnecting one agent must not clear another agent's subagent capabilities.
#[nvim_oxi::test]
fn test_disconnect_one_agent_preserves_other_agents_subagents() -> Result<(), nvim_oxi::Error> {
    let wait_subagent = listen::<HermesNotification>(Commands::SubAgentUpdate);
    let wait_init = listen::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_session = listen::<NewSessionResponse>(Commands::SessionCreated);
    let wait_prompt = listen::<PromptResponse>(Commands::Prompted);

    let agent_a = MockAgent::new();
    *agent_a.config().lock().unwrap() =
        MockConfig::new().set_session_notifications(vec![cancel_granting_announcement("child-a")]);
    let handle_a = MockAgent::start(agent_a).expect("Failed to start mock agent A");
    let agent_b = MockAgent::new();
    *agent_b.config().lock().unwrap() =
        MockConfig::new().set_session_notifications(vec![cancel_granting_announcement("child-b")]);
    let handle_b = MockAgent::start(agent_b).expect("Failed to start mock agent B");

    let dict = plugin_dict();
    let connect: Function<ConnectionArgs, ()> = create_func(dict.clone(), "connect");
    let disconnect: Function<DisconnectArgs, ()> = create_func(dict.clone(), "disconnect");
    let create_session: Function<CreateSessionArgs, ()> =
        create_func(dict.clone(), "create_session");
    let cancel: Function<String, ()> = create_func(dict.clone(), "cancel");

    connect_to_mock_agent_named(&connect, &handle_a, "mock-agent-a")?;
    wait_init(Duration::from_secs(TIMEOUT_IN_SECONDS)).map_err(|_| make_err("init A timeout"))?;
    create_session.call(CreateSessionArgs::Default)?;
    let session_a = wait_session(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("session A timeout"))?;
    prompt_session(&dict, &session_a.session_id)?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate A did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("prompt A timeout"))?;

    connect_to_mock_agent_named(&connect, &handle_b, "mock-agent-b")?;
    wait_init(Duration::from_secs(TIMEOUT_IN_SECONDS)).map_err(|_| make_err("init B timeout"))?;
    create_session.call(CreateSessionArgs::Default)?;
    let session_b = wait_session(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("session B timeout"))?;
    prompt_session(&dict, &session_b.session_id)?;
    wait_subagent(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("SubAgentUpdate B did not fire"))?;
    wait_prompt(Duration::from_secs(TIMEOUT_IN_SECONDS))
        .map_err(|_| make_err("prompt B timeout"))?;

    disconnect.call(DisconnectArgs::Single(Assistant::from("mock-agent-a")))?;
    cancel.call("child-a".to_string())?;
    cancel.call("child-b".to_string())?;
    settle();
    let cancelled_b = handle_b
        .config
        .lock()
        .unwrap()
        .cancelled_session_ids
        .clone();
    disconnect.call(DisconnectArgs::All)?;
    handle_a.close();
    handle_b.close();

    assert_eq!(cancelled_b, vec!["child-b".to_string()]);
    Ok(())
}
