use crate::helpers::{mock_connection_manager, mock_runtime};
use agent_client_protocol::v1::schema::{
    AgentCapabilities, InitializeResponse, SessionCapabilities, SessionOptionsCapabilities,
};
use async_lock::Mutex;
use hermes::{
    PluginState, acp::connection::Assistant, api::Api, nvim::requests::Requests,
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
        hermes::Handler::new(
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

fn set_agent_with_options_capability(
    plugin_state: &Arc<Mutex<PluginState>>,
    options: bool,
    restorable: bool,
) {
    let agent = Assistant::CustomStdio {
        name: "opencode".to_string(),
        command: "opencode".to_string(),
        args: vec!["acp".to_string()],
    };
    let session_capabilities = SessionCapabilities::new()
        .options(if options {
            Some(SessionOptionsCapabilities::new())
        } else {
            None
        })
        .resume(if restorable {
            Some(agent_client_protocol::v1::schema::SessionResumeCapabilities::new())
        } else {
            None
        });
    let response = InitializeResponse::new(agent_client_protocol::schema::ProtocolVersion::V1)
        .agent_capabilities(AgentCapabilities::new().session_capabilities(session_capabilities));

    let mut state = block_on(plugin_state.lock());
    state.agent_info.add_agent(agent.clone(), response);
    state.agent_info.set_agent(agent);
}

#[nvim_oxi::test]
fn session_options_returns_unsupported_when_capability_not_advertised() -> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.session_options(None));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "session/options"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn session_options_returns_connection_error_when_supported_but_no_connection()
-> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    set_agent_with_options_capability(&plugin_state, true, false);
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.session_options(None));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Connection(message)) if message == "No connection found"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn session_options_returns_unsupported_for_session_id_when_not_restorable() -> nvim_oxi::Result<()>
{
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    set_agent_with_options_capability(&plugin_state, true, false);
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.session_options(Some(
        hermes::api::session_options::SessionOptionsArgs {
            session_id: Some("session-1".to_string()),
            ..Default::default()
        },
    )));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "session/options with sessionId"
    ));

    Ok(())
}
