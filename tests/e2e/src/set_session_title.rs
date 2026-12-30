use std::time::Duration;

use agent_client_protocol::schema::MaybeUndefined;
use agent_client_protocol::v1::schema::{
    AgentCapabilities, InitializeResponse, NewSessionResponse, SessionCapabilities,
    SessionInfoUpdate, SessionNotification, SessionTitleCapabilities, SessionUpdate,
    SetSessionTitleResponse,
};
use hermes::{
    api::{ConnectionArgs, CreateSessionArgs, DisconnectArgs, PromptArgs, SetSessionTitleArgs},
    nvim::{autocommands::Commands, hermes},
};
use nvim_oxi::{Dictionary, Function, conversion::FromObject};
use pretty_assertions::assert_eq;
use serde::Deserialize;

use crate::{
    TIMEOUT_IN_SECONDS,
    utilities::{
        autocommand, mock_agent::MockAgent, mock_config::generate_session_id,
        test_helpers::connect_to_mock_agent,
    },
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionTitleUpdatedPayload {
    session_id: String,
    title: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionInfoUpdatePayload {
    update: SessionInfoUpdate,
}

fn mock_agent_with_session_title() -> MockAgent {
    let agent = MockAgent::new();
    let mut config = agent.config().lock().unwrap();
    config.initialize_response = config.initialize_response.clone().agent_capabilities(
        AgentCapabilities::new().session_capabilities(
            SessionCapabilities::new().title(Some(SessionTitleCapabilities::new())),
        ),
    );
    config.set_session_title_response =
        Some(SetSessionTitleResponse::new("Investigate OAuth timeout"));
    drop(config);
    agent
}

#[nvim_oxi::test]
fn test_set_session_title_fires_autocommand_for_unloaded_session() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let set_session_title: Function<SetSessionTitleArgs, ()> =
        FromObject::from_object(dict.get("set_session_title").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_title_updated = autocommand::listen_for_autocommand::<SessionTitleUpdatedPayload>(
        Commands::SessionTitleUpdated,
    );

    let agent = mock_agent_with_session_title();
    let config = agent.config().clone();
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    // No create_session/load_session call: agents must support retitling unloaded sessions.
    set_session_title.call((
        "sess_123".to_string(),
        "  Investigate   OAuth timeout  ".to_string(),
    ))?;
    let update = wait_for_title_updated(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    let captured = config.lock().unwrap().set_session_title_request.clone();
    assert_eq!(
        (
            update.session_id.as_str(),
            update.title.as_str(),
            captured.map(|r| (r.session_id.to_string(), r.title))
        ),
        (
            "sess_123",
            "Investigate OAuth timeout",
            Some((
                "sess_123".to_string(),
                "  Investigate   OAuth timeout  ".to_string()
            ))
        )
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_session_info_update_notification_fires_session_update_autocommand_with_title()
-> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;
    let prompt: Function<PromptArgs, Option<nvim_oxi::String>> =
        FromObject::from_object(dict.get("prompt").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);
    let wait_for_session_update =
        autocommand::listen_for_autocommand::<SessionInfoUpdatePayload>(Commands::SessionUpdate);

    let agent = mock_agent_with_session_title();
    {
        let mut config = agent.config().lock().unwrap();
        let session_id = generate_session_id();
        config.new_session_response = NewSessionResponse::new(session_id.clone());
        config.session_notifications.push(SessionNotification::new(
            session_id,
            SessionUpdate::SessionInfoUpdate(
                SessionInfoUpdate::new().title("Investigate OAuth timeout"),
            ),
        ));
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    prompt.call((
        session.session_id.to_string(),
        hermes::api::PromptContent::Single(hermes::api::ContentBlockType::Text {
            text: "trigger".to_string(),
        }),
    ))?;
    let update = wait_for_session_update(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    assert_eq!(
        update.update.title,
        MaybeUndefined::Value("Investigate OAuth timeout".to_string())
    );

    Ok(())
}
