use crate::helpers::{mock_connection_manager, mock_runtime};
use agent_client_protocol::v1::schema::{
    NewSessionResponse, SessionConfigOption, SessionConfigOptionCategory, SessionConfigSelectOption,
};
use async_lock::Mutex;
use hermes::{
    Handler, PluginState,
    api::{Api, SetSpeedArgs, SpeedValue},
    nvim::requests::Requests,
    utilities::detect_project_storage_path,
};
use std::rc::Rc;
use std::sync::Arc;

fn create_test_api(
    plugin_state: Arc<Mutex<PluginState>>,
    logger: &'static hermes::utilities::Logger,
) -> hermes::api::Api {
    let runtime = mock_runtime();
    let requests = Rc::new(
        Requests::new(runtime.clone(), plugin_state.clone()).expect("Failed to create requests"),
    );
    let connection_manager = mock_connection_manager(&plugin_state);
    let handler = Arc::new(
        Handler::new(
            plugin_state.clone(),
            connection_manager.clone(),
            runtime.clone(),
            requests.clone(),
        )
        .expect("Failed to create handler"),
    );
    Api::new(plugin_state, logger, handler, requests, connection_manager)
}

fn block_on<F>(fut: F) -> F::Output
where
    F: std::future::Future,
{
    futures::executor::block_on(fut)
}

fn boolean_speed_option() -> SessionConfigOption {
    SessionConfigOption::boolean("fast", "Fast mode", false)
        .category(SessionConfigOptionCategory::Speed)
}

fn select_speed_option() -> SessionConfigOption {
    SessionConfigOption::select(
        "speed",
        "Speed",
        "standard",
        vec![
            SessionConfigSelectOption::new("standard", "Standard"),
            SessionConfigSelectOption::new("fast", "Fast"),
        ],
    )
    .category(SessionConfigOptionCategory::Speed)
}

fn setup_api_with_options(options: Vec<SessionConfigOption>) -> hermes::api::Api {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state.clone(), logger);

    {
        let mut state = block_on(plugin_state.lock());
        let session = NewSessionResponse::new("test-session").config_options(options);
        state.set_session_info(&session);
    }

    api
}

#[nvim_oxi::test]
fn speeds_returns_session_not_found_when_no_session_info() -> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.speeds("nonexistent-session".to_string()));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::SessionNotFound(_))
    ));

    Ok(())
}

#[nvim_oxi::test]
fn speeds_returns_unsupported_when_session_has_no_speed_options() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![SessionConfigOption::boolean(
        "brave_mode",
        "Brave Mode",
        false,
    )]);

    let result = block_on(api.speeds("test-session".to_string()));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "speed"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn speeds_returns_ok_for_speed_config_options() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![boolean_speed_option(), select_speed_option()]);

    let result = block_on(api.speeds("test-session".to_string()));

    assert!(result.is_ok());

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_returns_invalid_input_for_invalid_value() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![boolean_speed_option()]);

    let result = block_on(api.set_speed(("test-session".to_string(), SpeedValue::Invalid)));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::InvalidInput(_))
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_returns_session_not_found_when_no_session_info() -> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result =
        block_on(api.set_speed(("nonexistent-session".to_string(), SpeedValue::Boolean(true))));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::SessionNotFound(_))
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_returns_unsupported_when_session_has_no_speed_options() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![]);

    let result = block_on(api.set_speed(("test-session".to_string(), SpeedValue::Boolean(true))));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "speed"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_returns_unsupported_for_boolean_when_only_select_speed_exists() -> nvim_oxi::Result<()>
{
    let api = setup_api_with_options(vec![select_speed_option()]);

    let result = block_on(api.set_speed(("test-session".to_string(), SpeedValue::Boolean(true))));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "speed"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_returns_unsupported_for_unknown_value_id() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![select_speed_option()]);

    let result = block_on(api.set_speed((
        "test-session".to_string(),
        SpeedValue::ValueId("warp".to_string()),
    )));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "speed"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_resolves_boolean_speed_option() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![boolean_speed_option()]);

    let result = block_on(api.set_speed(("test-session".to_string(), SpeedValue::Boolean(true))));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Connection(message)) if message == "No connection found"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_speed_resolves_select_speed_option() -> nvim_oxi::Result<()> {
    let api = setup_api_with_options(vec![select_speed_option()]);

    let result = block_on(api.set_speed(SetSpeedArgs::from((
        "test-session".to_string(),
        SpeedValue::ValueId("fast".to_string()),
    ))));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Connection(message)) if message == "No connection found"
    ));

    Ok(())
}
