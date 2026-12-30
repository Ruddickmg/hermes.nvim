use crate::helpers::{mock_connection_manager, mock_runtime};
use async_lock::Mutex;
use hermes::{
    Handler, PluginState, api::Api, nvim::requests::Requests,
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

#[nvim_oxi::test]
fn authentication_status_returns_unsupported_when_capability_not_advertised() -> nvim_oxi::Result<()>
{
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state, logger);

    let result = block_on(api.authentication_status());

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Unsupported(feature)) if feature == "auth.status"
    ));

    Ok(())
}

#[nvim_oxi::test]
fn authentication_status_returns_connection_error_when_supported_but_no_connection()
-> nvim_oxi::Result<()> {
    let plugin_state = Arc::new(Mutex::new(PluginState::new()));
    let logger =
        hermes::utilities::logging::Logger::inititalize(&detect_project_storage_path().unwrap())
            .unwrap();
    let api = create_test_api(plugin_state.clone(), logger);

    {
        let mut state = block_on(plugin_state.lock());
        let response = agent_client_protocol::v1::schema::InitializeResponse::new(
            agent_client_protocol::schema::ProtocolVersion::V1,
        )
        .agent_capabilities(
            agent_client_protocol::v1::schema::AgentCapabilities::new().auth(
                agent_client_protocol::v1::schema::AgentAuthCapabilities::new()
                    .status(agent_client_protocol::v1::schema::AuthStatusCapabilities::new()),
            ),
        );
        state.agent_info.add_agent(
            hermes::acp::connection::Assistant::CustomStdio {
                name: "opencode".to_string(),
                command: "opencode".to_string(),
                args: vec!["acp".to_string()],
            },
            response,
        );
        state
            .agent_info
            .set_agent(hermes::acp::connection::Assistant::CustomStdio {
                name: "opencode".to_string(),
                command: "opencode".to_string(),
                args: vec!["acp".to_string()],
            });
    }

    let result = block_on(api.authentication_status());

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::Connection(message)) if message == "No connection found"
    ));

    Ok(())
}
