use crate::helpers::{mock_connection_manager, mock_runtime};
use agent_client_protocol::v1::schema::{
    AgentCapabilities, InitializeResponse, SessionCapabilities, SessionTitleCapabilities,
};
use async_lock::Mutex;
use hermes::{
    Handler, PluginState, acp::connection::Assistant, api::Api, nvim::requests::Requests,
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

fn set_agent_with_session_title_capability(plugin_state: &Arc<Mutex<PluginState>>, enabled: bool) {
    let agent = Assistant::CustomStdio {
        name: "opencode".to_string(),
        command: "opencode".to_string(),
        args: vec!["acp".to_string()],
    };
    let session_capabilities = if enabled {
        SessionCapabilities::new().title(Some(SessionTitleCapabilities::new()))
    } else {
        SessionCapabilities::new()
    };
    let response = InitializeResponse::new(agent_client_protocol::schema::ProtocolVersion::V1)
        .agent_capabilities(AgentCapabilities::new().session_capabilities(session_capabilities));

    let mut state = block_on(plugin_state.lock());
    state.agent_info.add_agent(agent.clone(), response);
    state.agent_info.set_agent(agent);
}

#[nvim_oxi::test]
fn set_session_title_returns_unsupported_when_capability_not_advertised() -> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.set_session_title(("session-1".to_string(), "Title".to_string())));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "session/set_title"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_session_title_returns_connection_error_when_supported_but_no_connection()
-> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    set_agent_with_session_title_capability(&plugin_state, true);
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.set_session_title(("session-1".to_string(), "Title".to_string())));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Connection(message)) if message == "No connection found"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn set_session_title_returns_invalid_input_for_whitespace_only_title() -> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    set_agent_with_session_title_capability(&plugin_state, true);
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.set_session_title(("session-1".to_string(), "   ".to_string())));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::InvalidInput(_))
    ));

    Ok(())
}
