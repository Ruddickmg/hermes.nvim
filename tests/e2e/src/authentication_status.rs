use std::time::Duration;

use agent_client_protocol::v1::schema::{
    AgentAuthCapabilities, AgentCapabilities, AuthAccount, AuthState, AuthStatusCapabilities,
    AuthStatusResponse, AuthStatusUpdateNotification, InitializeResponse, NewSessionResponse,
};
use hermes::{
    api::{ConnectionArgs, DisconnectArgs, PromptArgs},
    nvim::{autocommands::Commands, hermes},
};
use nvim_oxi::{Dictionary, Function, conversion::FromObject};
use pretty_assertions::assert_eq;

use crate::{
    TIMEOUT_IN_SECONDS,
    utilities::{
        autocommand, mock_agent::MockAgent, mock_config::generate_session_id,
        test_helpers::connect_to_mock_agent,
    },
};

fn mock_agent_with_authentication_status() -> MockAgent {
    let agent = MockAgent::new();
    let mut config = agent.config().lock().unwrap();
    config.initialize_response = config.initialize_response.clone().agent_capabilities(
        AgentCapabilities::new()
            .auth(AgentAuthCapabilities::new().status(AuthStatusCapabilities::new())),
    );
    config.authentication_status_response = Some(
        AuthStatusResponse::new(AuthState::Authenticated).accounts(vec![
            AuthAccount::new("Claude Max")
                .active(true)
                .email("user@example.com".to_string()),
        ]),
    );
    drop(config);
    agent
}

#[nvim_oxi::test]
fn test_authentication_status_fires_autocommand() -> Result<(), nvim_oxi::Error> {
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let authentication_status: Function<(), ()> =
        FromObject::from_object(dict.get("authentication_status").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_authentication_status =
        autocommand::listen_for_autocommand::<AuthStatusResponse>(Commands::AuthenticationStatus);

    let agent = mock_agent_with_authentication_status();
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    authentication_status.call(())?;
    let response = wait_for_authentication_status(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    assert_eq!(
        (
            response.state,
            response.accounts.first().map(|a| a.label.as_str()),
            response.accounts.first().and_then(|a| a.active),
        ),
        (AuthState::Authenticated, Some("Claude Max"), Some(true))
    );

    Ok(())
}

#[nvim_oxi::test]
fn test_authentication_status_update_notification_fires_autocommand() -> Result<(), nvim_oxi::Error>
{
    let dict: Dictionary = hermes()?;
    let connect: Function<ConnectionArgs, ()> =
        FromObject::from_object(dict.get("connect").unwrap().clone())?;
    let disconnect: Function<DisconnectArgs, ()> =
        FromObject::from_object(dict.get("disconnect").unwrap().clone())?;
    let create_session: Function<hermes::api::CreateSessionArgs, ()> =
        FromObject::from_object(dict.get("create_session").unwrap().clone())?;
    let prompt: Function<PromptArgs, Option<nvim_oxi::String>> =
        FromObject::from_object(dict.get("prompt").unwrap().clone())?;

    let wait_for_initialization =
        autocommand::listen_for_autocommand::<InitializeResponse>(Commands::ConnectionInitialized);
    let wait_for_session =
        autocommand::listen_for_autocommand::<NewSessionResponse>(Commands::SessionCreated);
    let wait_for_authentication_status_update = autocommand::listen_for_autocommand::<
        AuthStatusUpdateNotification,
    >(Commands::AuthenticationStatusUpdate);

    let agent = mock_agent_with_authentication_status();
    {
        let mut config = agent.config().lock().unwrap();
        config.authentication_status_update_notification = Some(
            AuthStatusUpdateNotification::new(AuthState::Unauthenticated)
                .accounts(vec![AuthAccount::new("Claude Max").active(false)]),
        );
        config.new_session_response = NewSessionResponse::new(generate_session_id());
    }
    let mock_handle = MockAgent::start(agent).expect("Failed to start mock agent");

    connect_to_mock_agent(&connect, &mock_handle)?;
    wait_for_initialization(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    create_session.call(hermes::api::CreateSessionArgs::Default)?;
    let session = wait_for_session(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    prompt.call((
        session.session_id.to_string(),
        hermes::api::PromptContent::Single(hermes::api::ContentBlockType::Text {
            text: "trigger".to_string(),
        }),
    ))?;
    let update = wait_for_authentication_status_update(Duration::from_secs(TIMEOUT_IN_SECONDS))?;

    disconnect.call(DisconnectArgs::All)?;
    mock_handle.close();

    assert_eq!(
        (
            update.state,
            update.accounts.first().map(|a| a.label.as_str()),
        ),
        (AuthState::Unauthenticated, Some("Claude Max"))
    );

    Ok(())
}
