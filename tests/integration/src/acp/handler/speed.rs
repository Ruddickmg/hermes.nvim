use crate::helpers::{MockRequestHandler, mock_connection_manager, mock_runtime, ui::wait_for};
use agent_client_protocol::v1::schema::{
    ConfigOptionUpdate, NewSessionResponse, SessionConfigOption, SessionConfigOptionCategory,
    SessionNotification, SessionUpdate,
};
use async_lock::Mutex;
use hermes::{
    Handler, PluginState, acp::session_info::SessionDetails, nvim::autocommands::Commands,
    utilities::autocmd::create_augroup,
};
use nvim_oxi::api::opts::CreateAutocmdOpts;
use pretty_assertions::assert_eq;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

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
            agent_client_protocol::v1::schema::SessionConfigSelectOption::new(
                "standard", "Standard",
            ),
        ],
    )
    .category(SessionConfigOptionCategory::Speed)
}

fn setup_handler() -> (Handler, Arc<Mutex<PluginState>>) {
    let state = Arc::new(Mutex::new(PluginState::default()));
    let handler = Handler::new(
        state.clone(),
        mock_connection_manager(&state),
        mock_runtime(),
        Rc::new(MockRequestHandler::new()),
    )
    .expect("Handler creation should succeed");
    (handler, state)
}

#[nvim_oxi::test]
fn session_speed_set_errors_when_session_not_found() -> nvim_oxi::Result<()> {
    let (handler, _) = setup_handler();

    let result =
        smol::block_on(handler.session_speed_set("missing-session", &boolean_speed_option()));

    assert!(matches!(
        result,
        Err(hermes::acp::error::Error::SessionNotFound(_))
    ));

    Ok(())
}

#[nvim_oxi::test]
fn config_option_update_replaces_stored_speed_options() -> nvim_oxi::Result<()> {
    let (handler, state) = setup_handler();
    {
        let mut locked = smol::block_on(state.lock());
        let session =
            NewSessionResponse::new("test-session").config_options(vec![boolean_speed_option()]);
        locked
            .session_info
            .insert("test-session".to_string(), SessionDetails::new(&session));
    }

    let notification = SessionNotification::new(
        "test-session".to_string(),
        SessionUpdate::ConfigOptionUpdate(ConfigOptionUpdate::new(vec![select_speed_option()])),
    );
    smol::block_on(handler.session_notification(notification))
        .map_err(|e| nvim_oxi::api::Error::Other(e.to_string()))?;

    let locked = smol::block_on(state.lock());
    let ids: Vec<&str> = locked
        .session_info
        .get("test-session")
        .expect("session info should exist")
        .speed_options()
        .into_iter()
        .map(|opt| opt.id.0.as_ref())
        .collect();
    assert_eq!(ids, vec!["speed"]);

    Ok(())
}

#[nvim_oxi::test]
fn config_option_set_fires_speed_updated_for_boolean_option() -> nvim_oxi::Result<()> {
    let (handler, state) = setup_handler();
    {
        let mut locked = smol::block_on(state.lock());
        let session =
            NewSessionResponse::new("test-session").config_options(vec![boolean_speed_option()]);
        locked
            .session_info
            .insert("test-session".to_string(), SessionDetails::new(&session));
    }

    let _ = create_augroup("hermes", true);
    let opts = CreateAutocmdOpts::builder()
        .patterns([Commands::SpeedUpdated.to_string().as_str()])
        .group("hermes")
        .command("let g:hermes_test_speed_updated = 1")
        .build();
    nvim_oxi::api::create_autocmd(["User"], &opts)?;

    let option = SessionConfigOption::boolean("fast", "Fast mode", true)
        .category(SessionConfigOptionCategory::Speed);
    let response =
        agent_client_protocol::v1::schema::SetSessionConfigOptionResponse::new(vec![option]);
    smol::block_on(handler.config_option_set("test-session", response))
        .map_err(|e| nvim_oxi::api::Error::Other(e.to_string()))?;

    let fired = wait_for(
        || {
            nvim_oxi::api::get_var("hermes_test_speed_updated")
                .map(|v: i64| v == 1)
                .unwrap_or(false)
        },
        Duration::from_millis(500),
    );
    nvim_oxi::api::del_var("hermes_test_speed_updated").ok();
    assert!(fired, "SpeedUpdated autocommand should have fired");

    Ok(())
}
