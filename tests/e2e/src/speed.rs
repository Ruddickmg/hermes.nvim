use std::time::Duration;

use crate::{
    TIMEOUT_IN_SECONDS,
    utilities::{
        autocommand, mock_agent::MockAgent, mock_config::generate_session_id,
        test_helpers::connect_to_mock_agent,
    },
};
use agent_client_protocol::v1::schema::{
    InitializeResponse, NewSessionResponse, SessionConfigOption, SessionConfigOptionCategory,
    SessionConfigOptionValue, SessionConfigSelectOption, SessionConfigValueId,
    SetSessionConfigOptionResponse,
};
use hermes::{
    api::{ConnectionArgs, CreateSessionArgs, DisconnectArgs},
    nvim::{autocommands::Commands, hermes},
};
use nvim_oxi::{Dictionary, Function, conversion::FromObject};
use pretty_assertions::assert_eq;

fn boolean_speed_option(current: bool) -> SessionConfigOption {
    SessionConfigOption::boolean("fast", "Fast mode", current)
        .category(SessionConfigOptionCategory::Speed)
}

fn select_speed_option(current: &str) -> SessionConfigOption {
    SessionConfigOption::select(
        "speed",
        "Speed",
        SessionConfigValueId::new(current),
        vec![
            SessionConfigSelectOption::new("standard", "Standard"),
            SessionConfigSelectOption::new("fast", "Fast"),
            SessionConfigSelectOption::new("ultrafast", "Ultrafast"),
        ],
    )
    .category(SessionConfigOptionCategory::Speed)
}

#[nvim_oxi::test]
fn test_setup_returns_speeds_function() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;

    assert!(
        dict.get("speeds").is_some(),
        "speeds function should be registered"
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_setup_returns_set_speed_function() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;

    assert!(
        dict.get("set_speed").is_some(),
        "set_speed function should be registered"
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_speeds_fires_with_speed_category_options() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;
    let speeds: Function<String, Option<()>> =
        FromObject::from_object(dict.get("speeds").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);
    let wait_for_speeds =
        autocommand::listen_for_autocommand::<Vec<SessionConfigOption>>(Commands::Speeds);

    let agent = MockAgent::new();
    {
        let mut config = agent.config().lock().unwrap();
        config.new_session_response = NewSessionResponse::new(generate_session_id())
            .config_options(vec![
                boolean_speed_option(false),
                select_speed_option("standard"),
                SessionConfigOption::boolean("fast_mode", "Fast Mode", false)
                    .category(SessionConfigOptionCategory::ModelConfig),
            ]);
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    speeds.call(session.session_id.to_string())?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    let options = wait_for_speeds(Duration::from_secs(TIMEOUT_IN_SECONDS))?;
    let ids: Vec<&str> = options.iter().map(|option| option.id.0.as_ref()).collect();
    assert_eq!(ids, vec!["fast", "speed"]);

    Ok(())
}

#[nvim_oxi::test]
fn test_set_speed_boolean_sends_boolean_value() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;
    let set_speed: Function<(String, bool), ()> =
        FromObject::from_object(dict.get("set_speed").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);
    let wait_for_speed_updated =
        autocommand::listen_for_autocommand::<SessionConfigOption>(Commands::SpeedUpdated);

    let agent = MockAgent::new();
    let config_handle = agent.config().clone();
    {
        let mut config = config_handle.lock().unwrap();
        config.new_session_response = NewSessionResponse::new(generate_session_id())
            .config_options(vec![boolean_speed_option(false)]);
        config.set_session_config_option_response =
            Some(SetSessionConfigOptionResponse::new(vec![
                boolean_speed_option(true),
            ]));
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    set_speed.call((session.session_id.to_string(), true))?;
    let updated = wait_for_speed_updated(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    let sent = config_handle
        .lock()
        .unwrap()
        .set_session_config_option_request
        .clone()
        .expect("set_speed request should have been captured");

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    assert_eq!(
        (sent.config_id.0.as_ref(), sent.value, updated),
        (
            "fast",
            SessionConfigOptionValue::boolean(true),
            boolean_speed_option(true)
        )
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_set_speed_select_sends_value_id_and_fires_speed_updated() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;
    let set_speed: Function<(String, String), ()> =
        FromObject::from_object(dict.get("set_speed").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);
    let wait_for_speed_updated =
        autocommand::listen_for_autocommand::<SessionConfigOption>(Commands::SpeedUpdated);

    let agent = MockAgent::new();
    let config_handle = agent.config().clone();
    {
        let mut config = config_handle.lock().unwrap();
        config.new_session_response = NewSessionResponse::new(generate_session_id())
            .config_options(vec![select_speed_option("standard")]);
        config.set_session_config_option_response =
            Some(SetSessionConfigOptionResponse::new(vec![
                select_speed_option("ultrafast"),
            ]));
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    set_speed.call((session.session_id.to_string(), "ultrafast".to_string()))?;
    let updated = wait_for_speed_updated(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    let sent = config_handle
        .lock()
        .unwrap()
        .set_session_config_option_request
        .clone()
        .expect("set_speed request should have been captured");

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    assert_eq!(
        (sent.config_id.0.as_ref(), sent.value, updated),
        (
            "speed",
            SessionConfigOptionValue::value_id("ultrafast"),
            select_speed_option("ultrafast")
        )
    );

    Ok(())
}
