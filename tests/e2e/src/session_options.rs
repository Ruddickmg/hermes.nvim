use std::time::Duration;

use agent_client_protocol::v1::schema::{
    AgentCapabilities, InitializeResponse, LoadSessionResponse, NewSessionResponse,
    ResumeSessionResponse, SessionCapabilities, SessionConfigBoolean, SessionConfigKind,
    SessionConfigOption, SessionMode, SessionModeState, SessionOptionsCapabilities,
    SessionOptionsResponse,
};
use hermes::{
    api::{
        ConfigOptionValue, ConnectionArgs, CreateSessionArgs, DisconnectArgs, LoadSessionConfig,
        ResumeSessionConfig, SessionOptionsArgs, SetConfigOptionConfig,
    },
    nvim::{autocommands::Commands, hermes},
};
use nvim_oxi::{Dictionary, Function, conversion::FromObject};
use pretty_assertions::assert_eq;
use serde::Deserialize;

use crate::{
    TIMEOUT_IN_SECONDS,
    utilities::{autocommand, mock_agent::MockAgent, test_helpers::connect_to_mock_agent},
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionOptionsPayload {
    config_options: Option<Vec<SessionConfigOption>>,
    modes: Option<SessionModeState>,
}

fn mock_agent_with_session_options() -> MockAgent {
    let agent = MockAgent::new();
    let option = SessionConfigOption::new(
        "brave_mode",
        "Brave Mode",
        SessionConfigKind::Boolean(SessionConfigBoolean::new(true)),
    );
    let modes = SessionModeState::new("chat", vec![SessionMode::new("chat", "Chat")]);
    {
        let mut config = agent.config().lock().unwrap();
        config.initialize_response = config.initialize_response.clone().agent_capabilities(
            AgentCapabilities::new().load_session(true).session_capabilities(
                SessionCapabilities::new()
                    .options(Some(SessionOptionsCapabilities::new()))
                    .additional_directories(Some(
                        agent_client_protocol::v1::schema::SessionAdditionalDirectoriesCapabilities::new(),
                    ))
                    .resume(Some(
                        agent_client_protocol::v1::schema::SessionResumeCapabilities::new(),
                    )),
            ),
        );
        config.session_options_response = Some(
            SessionOptionsResponse::new()
                .config_options(vec![option])
                .modes(modes),
        );
    }
    agent
}

#[nvim_oxi::test]
fn test_session_options_fires_autocommand_and_sends_query() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let session_options: Function<Option<SessionOptionsArgs>, ()> =
        FromObject::from_object(dict.get("session_options").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session_options =
        autocommand::listen_for_autocommand::<SessionOptionsPayload>(Commands::SessionOptions);

    let agent = mock_agent_with_session_options();
    let config = agent.config().clone();
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    session_options.call(Some(SessionOptionsArgs {
        cwd: Some("/tmp/project".into()),
        additional_directories: Some(vec!["/tmp/lib".into()]),
        session_id: Some("sess_123".to_string()),
    }))?;
    let payload = wait_for_session_options(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    let captured = config
        .lock()
        .unwrap()
        .session_options_request
        .clone()
        .unwrap();
    assert_eq!(
        (
            captured.cwd.to_string_lossy().to_string(),
            captured.additional_directories.len(),
            captured.session_id.map(|id| id.to_string()),
            payload.config_options.map(|opts| opts.len()),
            payload.modes.map(|m| m.current_mode_id.to_string()),
        ),
        (
            "/tmp/project".to_string(),
            1,
            Some("sess_123".to_string()),
            Some(1),
            Some("chat".to_string()),
        )
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_create_session_sends_initial_config_options() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);

    let agent = mock_agent_with_session_options();
    let config = agent.config().clone();
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(CreateSessionArgs::Configuration {
        cwd: None,
        additional_directories: None,
        mcp_servers: None,
        system_prompt: None,
        config_options: vec![
            SetConfigOptionConfig {
                id: "model".to_string(),
                value: ConfigOptionValue::ValueId("sonnet".to_string()),
            },
            SetConfigOptionConfig {
                id: "brave_mode".to_string(),
                value: ConfigOptionValue::Boolean(true),
            },
        ],
    })?;
    wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    let captured = config.lock().unwrap().new_session_request.clone().unwrap();
    let options = captured.config_options;
    assert_eq!(
        serde_json::to_value(options).unwrap(),
        serde_json::json!([
            { "configId": "model", "value": "sonnet" },
            { "configId": "brave_mode", "value": true, "type": "boolean" }
        ])
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_load_and_resume_session_send_initial_config_options() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let load_session: Function<(String, Option<LoadSessionConfig>), ()> =
        FromObject::from_object(dict.get("load_session").unwrap().clone())?;
    let resume_session: Function<(String, Option<ResumeSessionConfig>), ()> =
        FromObject::from_object(dict.get("resume_session").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_loaded =
        autocommand::listen_for_autocommand::<LoadSessionResponse>(Commands::SessionLoaded);
    let wait_for_resumed =
        autocommand::listen_for_autocommand::<ResumeSessionResponse>(Commands::SessionResumed);

    let agent = mock_agent_with_session_options();
    {
        let mut config = agent.config().lock().unwrap();
        config.load_session_response = Some(LoadSessionResponse::new());
        config.resume_session_response = Some(ResumeSessionResponse::new());
    }
    let config = agent.config().clone();
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    load_session.call((
        "sess_load".to_string(),
        Some(LoadSessionConfig {
            cwd: None,
            additional_directories: None,
            mcp_servers: vec![],
            system_prompt: None,
            config_options: vec![SetConfigOptionConfig {
                id: "model".to_string(),
                value: ConfigOptionValue::ValueId("sonnet".to_string()),
            }],
        }),
    ))?;
    wait_for_loaded(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    resume_session.call((
        "sess_resume".to_string(),
        Some(ResumeSessionConfig {
            cwd: None,
            additional_directories: None,
            mcp_servers: vec![],
            system_prompt: None,
            config_options: vec![SetConfigOptionConfig {
                id: "brave_mode".to_string(),
                value: ConfigOptionValue::Boolean(false),
            }],
        }),
    ))?;
    wait_for_resumed(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    let config = config.lock().unwrap();
    let load_options = config
        .load_session_request
        .as_ref()
        .map(|r| r.config_options.clone())
        .unwrap();
    let resume_options = config
        .resume_session_request
        .as_ref()
        .map(|r| r.config_options.clone())
        .unwrap();
    assert_eq!(
        (
            serde_json::to_value(load_options).unwrap(),
            serde_json::to_value(resume_options).unwrap()
        ),
        (
            serde_json::json!([{ "configId": "model", "value": "sonnet" }]),
            serde_json::json!([{ "configId": "brave_mode", "value": false, "type": "boolean" }])
        )
    );

    Ok(())
}
