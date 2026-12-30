pub mod connect;
pub mod http;
pub mod manager;
pub mod socket;
pub mod stdio;
pub mod tcp;
use std::sync::Arc;
use std::thread::JoinHandle;
use tracing::{debug, warn};

use crate::{
    acp::{Result, error::Error},
    api::authenticate::TerminalAuthRequest,
};
use agent_client_protocol::RawJsonRpcId;
use agent_client_protocol::v1::schema::{
    AuthStatusRequest, AuthenticateRequest, CancelNotification, CloseSessionRequest,
    DeleteSessionRequest, ForkSessionRequest, InitializeRequest, ListSessionsRequest,
    LoadSessionRequest, LogoutRequest, NewSessionRequest, PromptRequest, ResumeSessionRequest,
    SessionOptionsRequest, SetSessionConfigOptionRequest, SetSessionModeRequest,
    SetSessionTitleRequest,
};
use async_channel::Sender;
pub use manager::*;

#[derive(PartialEq, Debug, Clone)]
pub enum UserRequest {
    Close,
    Initialize(InitializeRequest),
    Cancel(CancelNotification),
    CancelRequest(RawJsonRpcId),
    CreateSession(NewSessionRequest),
    Prompt(PromptRequest),
    Authenticate(AuthenticateRequest),
    TerminalAuthentication(Assistant, TerminalAuthRequest),
    SetConfigOption(SetSessionConfigOptionRequest),
    SetMode(SetSessionModeRequest),
    LoadSession(LoadSessionRequest),
    ListSessions(ListSessionsRequest),
    ForkSession(ForkSessionRequest),
    ResumeSession(ResumeSessionRequest),
    CloseSession(CloseSessionRequest),
    DeleteSession(DeleteSessionRequest),
    Logout(LogoutRequest),
    AuthenticationStatus(AuthStatusRequest),
    SetSessionTitle(SetSessionTitleRequest),
    SessionOptions(SessionOptionsRequest),
}

#[derive(Debug)]
pub struct Connection {
    sender: Option<Sender<UserRequest>>,
    handle: Option<JoinHandle<Result<()>>>,
    /// Shared child process handle for stdio connections, enabling concurrent
    /// wait/kill. `None` for non-stdio connections (TCP, HTTP, etc.).
    child: Option<Arc<stdio::child::Child>>,
    details: ConnectionDetails,
}

impl Connection {
    #[tracing::instrument(level = "trace", skip(self))]
    async fn send(&self, request: UserRequest) -> Result<()> {
        if let Some(sender) = &self.sender {
            sender
                .send(request)
                .await
                .map_err(|e| Error::Internal(e.to_string()))
        } else {
            Err(Error::Internal(
                "Connection sender is not available".to_string(),
            ))
        }
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn close(&self) -> Result<()> {
        self.send(UserRequest::Close).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(child))]
    pub fn new(
        sender: Sender<UserRequest>,
        handle: JoinHandle<Result<()>>,
        child: Option<Arc<stdio::child::Child>>,
        details: ConnectionDetails,
    ) -> Self {
        Self {
            sender: Some(sender),
            handle: Some(handle),
            details,
            child,
        }
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn initialize(&self, request: InitializeRequest) -> Result<()> {
        self.send(UserRequest::Initialize(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub fn details(&self) -> ConnectionDetails {
        self.details.clone()
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn create_session(&self, session: NewSessionRequest) -> Result<()> {
        self.send(UserRequest::CreateSession(session)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn cancel(&self, notification: CancelNotification) -> Result<()> {
        self.send(UserRequest::Cancel(notification)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn cancel_request(&self, id: RawJsonRpcId) -> Result<()> {
        self.send(UserRequest::CancelRequest(id)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn prompt(&self, request: PromptRequest) -> Result<()> {
        self.send(UserRequest::Prompt(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn terminal_authentication(
        &self,
        agent: Assistant,
        request: TerminalAuthRequest,
    ) -> Result<()> {
        self.send(UserRequest::TerminalAuthentication(agent, request))
            .await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn authenticate(&self, request: AuthenticateRequest) -> Result<()> {
        self.send(UserRequest::Authenticate(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_config_option(&self, request: SetSessionConfigOptionRequest) -> Result<()> {
        self.send(UserRequest::SetConfigOption(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_mode(&self, request: SetSessionModeRequest) -> Result<()> {
        self.send(UserRequest::SetMode(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn load_session(&self, request: LoadSessionRequest) -> Result<()> {
        self.send(UserRequest::LoadSession(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn list_sessions(&self, request: ListSessionsRequest) -> Result<()> {
        self.send(UserRequest::ListSessions(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn fork_session(&self, request: ForkSessionRequest) -> Result<()> {
        self.send(UserRequest::ForkSession(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn resume_session(&self, request: ResumeSessionRequest) -> Result<()> {
        self.send(UserRequest::ResumeSession(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn close_session(&self, request: CloseSessionRequest) -> Result<()> {
        self.send(UserRequest::CloseSession(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn delete_session(&self, request: DeleteSessionRequest) -> Result<()> {
        self.send(UserRequest::DeleteSession(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn logout(&self, request: LogoutRequest) -> Result<()> {
        self.send(UserRequest::Logout(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn authentication_status(&self, request: AuthStatusRequest) -> Result<()> {
        self.send(UserRequest::AuthenticationStatus(request))
            .await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn set_session_title(&self, request: SetSessionTitleRequest) -> Result<()> {
        self.send(UserRequest::SetSessionTitle(request)).await?;
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn session_options(&self, request: SessionOptionsRequest) -> Result<()> {
        self.send(UserRequest::SessionOptions(request)).await?;
        Ok(())
    }

    /// Non-blocking request to shut down this connection.
    ///
    /// Signals the message loop to exit by dropping the channel sender and
    /// best-effort kills the child process. Never waits on the worker thread:
    /// `reconnect` runs on the connection's own thread, so waiting for it to
    /// finish would always time out. The thread exits on its own once the
    /// current message dispatch returns and its `recv()` observes the closed
    /// channel.
    #[tracing::instrument(level = "trace", skip(self))]
    pub fn shutdown(&mut self) {
        if let Some(sender) = self.sender.take() {
            drop(sender);
        }

        if let Some(ref handle) = self.handle {
            if handle.is_finished() {
                debug!("Connection thread already exited during shutdown");
                return;
            }
        }

        if let Some(ref child) = self.child {
            if let Err(e) = child.try_kill_sync() {
                warn!(
                    "Failed to kill child process during connection shutdown: {}",
                    e
                );
            }
        }
    }
}

impl Drop for Connection {
    /// Best-effort synchronous cleanup.
    ///
    /// Equivalent to `shutdown()`: closes the channel so the connection thread
    /// exits on its own, and non-blockingly kills the child process if present.
    /// No waiting or joining is performed to avoid panicking from a nested
    /// `block_on` on the `current_thread` runtime.
    fn drop(&mut self) {
        // Phase 1: Drop the sender to signal the message loop to exit.
        // When the receiver sees the channel closed, it breaks the loop and the
        // connection thread will begin shutting down on its own.
        if let Some(sender) = self.sender.take() {
            drop(sender);
        }

        // Phase 2: If the connection thread already exited, nothing more to do.
        if let Some(ref handle) = self.handle {
            if handle.is_finished() {
                debug!("Connection thread already exited during drop");
                return;
            }
        }

        // Phase 3: If there's a child process, send a kill signal synchronously.
        // This is non-blocking (just sends the signal). The child's own `Drop` impl
        // also calls `start_kill()` and the process was spawned with `kill_on_drop(true)`,
        // providing additional insurance.
        if let Some(ref child) = self.child {
            if let Err(e) = child.try_kill_sync() {
                warn!("Failed to kill child process during connection drop: {}", e);
            }
        }

        // We intentionally do NOT block waiting for the thread to exit.
        // The thread will exit on its own once the channel is closed and/or
        // the child process is killed. Blocking here would risk deadlocking
        // or panicking inside a nested `block_on`.
        if self.handle.is_some() {
            warn!(
                "Connection dropped without explicit disconnect. \
                 The connection thread may still be running briefly."
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use agent_client_protocol::RawJsonRpcId;
    use agent_client_protocol::schema::ProtocolVersion;
    use agent_client_protocol::v1::schema::{InitializeRequest, SessionId};
    use pretty_assertions::assert_eq;

    /// Creates a mock thread handle that immediately returns Ok for testing
    fn mock_handle() -> JoinHandle<Result<()>> {
        std::thread::spawn(|| Ok::<(), Error>(()))
    }

    fn mock_runtime() -> smol::LocalExecutor<'static> {
        smol::LocalExecutor::new()
    }

    /// A `Connection` with no child process; enough for exercising the
    /// request-sending methods.
    fn mock_connection(sender: async_channel::Sender<UserRequest>) -> Connection {
        Connection::new(sender, mock_handle(), None, ConnectionDetails::default())
    }

    #[test]
    fn test_connection_initialize() {
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));
        let request = InitializeRequest::new(ProtocolVersion::LATEST);

        smol::block_on(executor.run(async {
            connection.initialize(request.clone()).await.unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            if let Ok(UserRequest::Initialize(received)) = receiver.recv().await {
                assert_eq!(received.protocol_version, request.protocol_version);
            } else {
                panic!("Expected Initialize request");
            }
        }));
    }

    #[test]
    fn test_connection_cancel_request() {
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));
        let request_id = RawJsonRpcId::Number(1);

        smol::block_on(executor.run(async {
            connection.cancel_request(request_id.clone()).await.unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            if let Ok(UserRequest::CancelRequest(received)) = receiver.recv().await {
                assert_eq!(received, request_id);
            } else {
                panic!("Expected CancelRequest");
            }
        }));
    }

    #[test]
    fn test_connection_create_session() {
        use agent_client_protocol::v1::schema::NewSessionRequest;
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));

        let request = NewSessionRequest::new(std::path::PathBuf::from("/"));

        smol::block_on(executor.run(async {
            connection.create_session(request).await.unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            assert!(matches!(
                receiver.recv().await,
                Ok(UserRequest::CreateSession(_))
            ));
        }));
    }

    #[test]
    fn test_connection_terminal_authentication() {
        use agent_client_protocol::v1::schema::AuthMethodTerminal;
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));

        let request = TerminalAuthRequest::new(
            AuthMethodTerminal::new("tui-auth", "Terminal Auth"),
            "opencode".to_string(),
        );

        smol::block_on(executor.run(async {
            connection
                .terminal_authentication(
                    Assistant::CustomStdio {
                        name: "opencode".to_string(),
                        command: "opencode".to_string(),
                        args: vec!["acp".to_string()],
                    },
                    request,
                )
                .await
                .unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            assert!(matches!(
                receiver.recv().await,
                Ok(UserRequest::TerminalAuthentication(_, _))
            ));
        }));
    }

    #[test]
    fn test_connection_delete_session() {
        use agent_client_protocol::v1::schema::DeleteSessionRequest;
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));

        let request = DeleteSessionRequest::new(SessionId::from("test-session"));

        smol::block_on(executor.run(async {
            connection.delete_session(request.clone()).await.unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            if let Ok(UserRequest::DeleteSession(received)) = receiver.recv().await {
                assert_eq!(received.session_id.0.as_ref(), "test-session");
            } else {
                panic!("Expected DeleteSession request");
            }
        }));
    }

    #[test]
    fn test_connection_set_session_title() {
        use agent_client_protocol::v1::schema::{SessionId, SetSessionTitleRequest};
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let connection = Arc::new(mock_connection(sender));

        let request = SetSessionTitleRequest::new(SessionId::from("test-session"), "New Title");

        smol::block_on(executor.run(async {
            connection.set_session_title(request).await.unwrap();
        }));

        drop(connection);

        smol::block_on(executor.run(async {
            if let Ok(UserRequest::SetSessionTitle(received)) = receiver.recv().await {
                assert_eq!(
                    (received.session_id.to_string(), received.title.as_str()),
                    ("test-session".to_string(), "New Title")
                );
            } else {
                panic!("Expected SetSessionTitle request");
            }
        }));
    }

    #[test]
    fn test_connection_shutdown_closes_sender() {
        let executor = mock_runtime();
        let (sender, receiver) = async_channel::bounded(1);
        let mut connection = mock_connection(sender);

        connection.shutdown();

        smol::block_on(executor.run(async {
            assert!(matches!(
                receiver.recv().await,
                Err(async_channel::RecvError)
            ));
        }));
    }
}
