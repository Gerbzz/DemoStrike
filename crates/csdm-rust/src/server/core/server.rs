// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/server.ts

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, RwLock};
use std::time::Duration;

use serde_json::Value;

use super::messages::{
    GameClientMessageName, GameServerMessageName, HandlerContext, HandlerRegistry,
    IdentifiableClientMessage, MainServerMessageName, Message, ReplyErrorPayload,
    ServerPushMessageName, SharedServerMessageName,
};
use super::port::{get_web_socket_server_port, WEB_SOCKET_SERVER_PORT_ENV_NAME};
use super::server_setup::set_server_env;
use super::types::{generate_uuid_v4, DaemonStatus, ServerError};

/// Classification of a WebSocket client derived from the `?process=<name>` URL query parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClientKind {
    Main,
    Renderer,
    Cli,
    Probe,
    Game,
}

/// Handle returned when a client connects via `WebSocketServer::on_connection`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedClient {
    pub kind: ClientKind,
    /// Assigned UUID for `Cli` and `Probe` connections; `None` for singleton connections.
    pub client_id: Option<String>,
}

/// Outcome of `WebSocketServer::listen_with_hooks`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListenOutcome {
    /// Server bound and listening on `port`.
    Listening { port: u16 },
    /// Another daemon of the same dev/prod flavor is already listening on `port`; caller should exit(0).
    DuplicateDaemonRunning { port: u16 },
}

/// Result of attempting to bind a port on the underlying transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortBindResult {
    Bound(u16),
    AddrInUse,
    Error(String),
}

/// Transport sink for an individual connected WebSocket client.
pub trait ClientSink: Send + Sync {
    fn send_text(&self, text: &str) -> Result<(), ServerError>;
    fn terminate(&self);
}

/// In-memory `ClientSink` capturing all sent JSON frames and termination state.
#[derive(Default)]
pub struct RecordingClientSink {
    messages: Mutex<Vec<String>>,
    terminated: AtomicBool,
}

impl RecordingClientSink {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn messages(&self) -> Vec<String> {
        self.messages
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    pub fn parsed_messages(&self) -> Vec<Value> {
        self.messages()
            .into_iter()
            .filter_map(|raw| serde_json::from_str::<Value>(&raw).ok())
            .collect()
    }

    pub fn take_messages(&self) -> Vec<String> {
        self.messages
            .lock()
            .map(|mut guard| std::mem::take(&mut *guard))
            .unwrap_or_default()
    }

    pub fn is_terminated(&self) -> bool {
        self.terminated.load(Ordering::SeqCst)
    }
}

impl ClientSink for RecordingClientSink {
    fn send_text(&self, text: &str) -> Result<(), ServerError> {
        if let Ok(mut guard) = self.messages.lock() {
            guard.push(text.to_owned());
        }
        Ok(())
    }

    fn terminate(&self) {
        self.terminated.store(true, Ordering::SeqCst);
    }
}

pub type SendablePushMessage = Message<ServerPushMessageName, Value>;
pub type SendableMainMessage = Message<MainServerMessageName, Value>;
pub type SendableGameMessage = Message<GameServerMessageName, Value>;
pub type SharedMessage = Message<SharedServerMessageName, Value>;

/// Listener callback invoked when a specific `GameClientMessageName` arrives from the game process.
pub type GameListener = Arc<dyn Fn(Option<Value>) + Send + Sync>;

/// Callback invoked when a CLI socket disconnects, passing the disconnected `client_id`.
pub type CliDisconnectHook = Arc<dyn Fn(&str) + Send + Sync>;

/// Pending reply handle returned when sending a request from the daemon to the main process.
pub struct MainReplyHandle {
    pub uuid: String,
    receiver: mpsc::Receiver<Result<Value, ReplyErrorPayload>>,
}

impl MainReplyHandle {
    pub fn wait_timeout(self, timeout: Duration) -> Result<Value, MainReplyError> {
        match self.receiver.recv_timeout(timeout) {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(err)) => Err(MainReplyError::Rejected(err)),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(MainReplyError::Timeout),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(MainReplyError::Disconnected),
        }
    }

    pub fn try_recv(&self) -> Result<Result<Value, ReplyErrorPayload>, mpsc::TryRecvError> {
        self.receiver.try_recv()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MainReplyError {
    Rejected(ReplyErrorPayload),
    Timeout,
    Disconnected,
}

/// Parses `?process=<name>` from an HTTP upgrade request URL (e.g. `/?process=renderer`).
/// Matches `server.ts` lines 216-270:
/// - `"main"` -> `Main`
/// - `"renderer"` -> `Renderer`
/// - `"cli"` -> `Cli`
/// - `"probe"` -> `Probe`
/// - any other value or absent -> `Game`
pub fn parse_client_kind_from_url(request_url: Option<&str>) -> Result<ClientKind, ServerError> {
    let url = request_url.ok_or(ServerError::MissingRequestUrl)?;
    let query = url
        .split_once('?')
        .map(|(_, q)| q.split('#').next().unwrap_or(q))
        .unwrap_or("");

    let mut process_name: Option<&str> = None;
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=')
            && key == "process"
        {
            process_name = Some(value);
            break;
        }
    }

    let kind = match process_name {
        Some("main") => ClientKind::Main,
        Some("renderer") => ClientKind::Renderer,
        Some("cli") => ClientKind::Cli,
        Some("probe") => ClientKind::Probe,
        _ => ClientKind::Game,
    };

    Ok(kind)
}

/// Pure-Rust port of `WebSocketServer` from `src/server/server.ts`.
///
/// Manages connection slots (`main`, `renderer`, `cli`, `probe`, `game`), message routing to
/// per-process handler registries, request/reply UUID correlation, push/broadcast fanout,
/// game event listeners, port fallback on `EADDRINUSE`, and CLI disconnect cleanup hooks.
pub struct WebSocketServer {
    is_dev: bool,
    bound_port: Mutex<Option<u16>>,
    renderer_process_socket: Mutex<Option<Arc<dyn ClientSink>>>,
    main_process_socket: Mutex<Option<Arc<dyn ClientSink>>>,
    game_process_socket: Mutex<Option<Arc<dyn ClientSink>>>,
    cli_sockets: Mutex<HashMap<String, Arc<dyn ClientSink>>>,
    probe_sockets: Mutex<HashMap<String, Arc<dyn ClientSink>>>,
    game_listeners: Mutex<HashMap<GameClientMessageName, Vec<GameListener>>>,
    main_reply_handlers: Mutex<HashMap<String, mpsc::Sender<Result<Value, ReplyErrorPayload>>>>,
    renderer_handlers: RwLock<HandlerRegistry>,
    main_handlers: RwLock<HandlerRegistry>,
    cli_handlers: RwLock<HandlerRegistry>,
    probe_handlers: RwLock<HandlerRegistry>,
    game_handlers: RwLock<HandlerRegistry>,
    cli_disconnect_hooks: Mutex<Vec<CliDisconnectHook>>,
    warnings: Mutex<Vec<String>>,
}

impl Default for WebSocketServer {
    fn default() -> Self {
        Self::new(false)
    }
}

impl WebSocketServer {
    /// Constructs a new `WebSocketServer` without binding any port (matches TS side-effect-free construction).
    pub fn new(is_dev: bool) -> Self {
        Self {
            is_dev,
            bound_port: Mutex::new(None),
            renderer_process_socket: Mutex::new(None),
            main_process_socket: Mutex::new(None),
            game_process_socket: Mutex::new(None),
            cli_sockets: Mutex::new(HashMap::new()),
            probe_sockets: Mutex::new(HashMap::new()),
            game_listeners: Mutex::new(HashMap::new()),
            main_reply_handlers: Mutex::new(HashMap::new()),
            renderer_handlers: RwLock::new(HandlerRegistry::new()),
            main_handlers: RwLock::new(HandlerRegistry::new()),
            cli_handlers: RwLock::new(HandlerRegistry::new()),
            probe_handlers: RwLock::new(HandlerRegistry::new()),
            game_handlers: RwLock::new(HandlerRegistry::new()),
            cli_disconnect_hooks: Mutex::new(Vec::new()),
            warnings: Mutex::new(Vec::new()),
        }
    }

    pub fn is_dev(&self) -> bool {
        self.is_dev
    }

    pub fn set_renderer_handlers(&self, registry: HandlerRegistry) {
        if let Ok(mut guard) = self.renderer_handlers.write() {
            *guard = registry;
        }
    }

    pub fn set_main_handlers(&self, registry: HandlerRegistry) {
        if let Ok(mut guard) = self.main_handlers.write() {
            *guard = registry;
        }
    }

    pub fn set_cli_handlers(&self, registry: HandlerRegistry) {
        if let Ok(mut guard) = self.cli_handlers.write() {
            *guard = registry;
        }
    }

    pub fn set_probe_handlers(&self, registry: HandlerRegistry) {
        if let Ok(mut guard) = self.probe_handlers.write() {
            *guard = registry;
        }
    }

    pub fn set_game_handlers(&self, registry: HandlerRegistry) {
        if let Ok(mut guard) = self.game_handlers.write() {
            *guard = registry;
        }
    }

    pub fn renderer_handlers_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut HandlerRegistry),
    {
        if let Ok(mut guard) = self.renderer_handlers.write() {
            f(&mut guard);
        }
    }

    pub fn main_handlers_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut HandlerRegistry),
    {
        if let Ok(mut guard) = self.main_handlers.write() {
            f(&mut guard);
        }
    }

    pub fn cli_handlers_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut HandlerRegistry),
    {
        if let Ok(mut guard) = self.cli_handlers.write() {
            f(&mut guard);
        }
    }

    pub fn probe_handlers_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut HandlerRegistry),
    {
        if let Ok(mut guard) = self.probe_handlers.write() {
            f(&mut guard);
        }
    }

    pub fn game_handlers_mut<F>(&self, f: F)
    where
        F: FnOnce(&mut HandlerRegistry),
    {
        if let Ok(mut guard) = self.game_handlers.write() {
            f(&mut guard);
        }
    }

    /// Registers a hook executed whenever a CLI client disconnects (e.g. canceling videos and analyses).
    pub fn on_cli_disconnect<F>(&self, hook: F)
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        if let Ok(mut guard) = self.cli_disconnect_hooks.lock() {
            guard.push(Arc::new(hook));
        }
    }

    /// Starts listening on the configured `CSDM_WS_PORT` using `std::net::TcpListener` probe
    /// or falls back to an OS-assigned port (`0`) if used by an unrelated process.
    pub fn listen_with_hooks<B, P>(&self, mut bind_port: B, mut probe_daemon: P) -> Result<ListenOutcome, ServerError>
    where
        B: FnMut(u16) -> PortBindResult,
        P: FnMut(u16) -> Option<DaemonStatus>,
    {
        let requested_port = get_web_socket_server_port();
        match bind_port(requested_port) {
            PortBindResult::Bound(actual_port) => {
                self.record_listening_port(actual_port);
                Ok(ListenOutcome::Listening { port: actual_port })
            }
            PortBindResult::AddrInUse => {
                if let Some(status) = probe_daemon(requested_port)
                    && status.is_dev == self.is_dev
                {
                    return Ok(ListenOutcome::DuplicateDaemonRunning {
                        port: requested_port,
                    });
                }
                self.push_warning(format!(
                    "WS:: port {requested_port} is used by another application, falling back to a random port"
                ));
                match bind_port(0) {
                    PortBindResult::Bound(ephemeral_port) => {
                        self.record_listening_port(ephemeral_port);
                        Ok(ListenOutcome::Listening {
                            port: ephemeral_port,
                        })
                    }
                    PortBindResult::AddrInUse => Err(ServerError::Unknown(
                        "OS fallback port 0 reported address in use".to_owned(),
                    )),
                    PortBindResult::Error(err) => Err(ServerError::Unknown(err)),
                }
            }
            PortBindResult::Error(err) => Err(ServerError::Unknown(err)),
        }
    }

    /// Marks the server as listening on `port` directly (useful for in-memory tests and embedded callers).
    pub fn listen_in_memory(&self, port: u16) -> u16 {
        self.record_listening_port(port);
        port
    }

    fn record_listening_port(&self, port: u16) {
        if let Ok(mut guard) = self.bound_port.lock() {
            *guard = Some(port);
        }
        set_server_env(WEB_SOCKET_SERVER_PORT_ENV_NAME, port.to_string());
    }

    pub fn get_bound_port(&self) -> Result<u16, ServerError> {
        self.bound_port
            .lock()
            .ok()
            .and_then(|guard| *guard)
            .ok_or(ServerError::ServerNotListening)
    }

    pub fn is_listening(&self) -> bool {
        self.bound_port
            .lock()
            .ok()
            .and_then(|guard| *guard)
            .is_some()
    }

    /// Stops accepting connections, terminates all connected clients, and releases the bound port.
    pub fn close(&self) {
        let was_listening = self
            .bound_port
            .lock()
            .map(|mut guard| guard.take().is_some())
            .unwrap_or(false);
        if !was_listening {
            return;
        }

        if let Ok(mut guard) = self.renderer_process_socket.lock()
            && let Some(sink) = guard.take()
        {
            sink.terminate();
        }
        if let Ok(mut guard) = self.main_process_socket.lock()
            && let Some(sink) = guard.take()
        {
            sink.terminate();
        }
        if let Ok(mut guard) = self.game_process_socket.lock()
            && let Some(sink) = guard.take()
        {
            sink.terminate();
        }
        if let Ok(mut guard) = self.cli_sockets.lock() {
            for (_, sink) in guard.drain() {
                sink.terminate();
            }
        }
        if let Ok(mut guard) = self.probe_sockets.lock() {
            for (_, sink) in guard.drain() {
                sink.terminate();
            }
        }
        if let Ok(mut guard) = self.game_listeners.lock() {
            guard.clear();
        }
        if let Ok(mut guard) = self.main_reply_handlers.lock() {
            guard.clear();
        }
    }

    pub fn get_cli_client_count(&self) -> usize {
        self.cli_sockets.lock().map(|g| g.len()).unwrap_or(0)
    }

    pub fn is_cli_client_connected(&self, client_id: &str) -> bool {
        self.cli_sockets
            .lock()
            .map(|g| g.contains_key(client_id))
            .unwrap_or(false)
    }

    /// Returns total connected non-probe clients: CLI sockets + renderer + main + game.
    pub fn get_client_count(&self) -> usize {
        let mut count = self.get_cli_client_count();
        if self
            .renderer_process_socket
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
        {
            count += 1;
        }
        if self
            .main_process_socket
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
        {
            count += 1;
        }
        if self
            .game_process_socket
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
        {
            count += 1;
        }
        count
    }

    pub fn is_game_connected(&self) -> bool {
        self.game_process_socket
            .lock()
            .map(|g| g.is_some())
            .unwrap_or(false)
    }

    /// Registers a new WebSocket connection by parsing `?process=...` from `request_url`.
    pub fn on_connection(
        &self,
        request_url: Option<&str>,
        sink: Arc<dyn ClientSink>,
    ) -> Result<ConnectedClient, ServerError> {
        let kind = parse_client_kind_from_url(request_url)?;
        match kind {
            ClientKind::Main => {
                if let Ok(mut guard) = self.main_process_socket.lock() {
                    *guard = Some(sink);
                }
                Ok(ConnectedClient {
                    kind,
                    client_id: None,
                })
            }
            ClientKind::Renderer => {
                if let Ok(mut guard) = self.renderer_process_socket.lock() {
                    *guard = Some(sink);
                }
                Ok(ConnectedClient {
                    kind,
                    client_id: None,
                })
            }
            ClientKind::Cli => {
                let client_id = generate_uuid_v4();
                if let Ok(mut guard) = self.cli_sockets.lock() {
                    guard.insert(client_id.clone(), sink);
                }
                Ok(ConnectedClient {
                    kind,
                    client_id: Some(client_id),
                })
            }
            ClientKind::Probe => {
                let probe_id = generate_uuid_v4();
                if let Ok(mut guard) = self.probe_sockets.lock() {
                    guard.insert(probe_id.clone(), sink);
                }
                Ok(ConnectedClient {
                    kind,
                    client_id: Some(probe_id),
                })
            }
            ClientKind::Game => {
                if let Ok(mut guard) = self.game_process_socket.lock() {
                    *guard = Some(sink);
                }
                Ok(ConnectedClient {
                    kind,
                    client_id: None,
                })
            }
        }
    }

    /// Disconnects a previously connected client, clearing listeners and running CLI cleanup hooks.
    pub fn on_disconnect(&self, client: &ConnectedClient) {
        match client.kind {
            ClientKind::Main => {
                if let Ok(mut guard) = self.main_process_socket.lock() {
                    *guard = None;
                }
            }
            ClientKind::Renderer => {
                if let Ok(mut guard) = self.renderer_process_socket.lock() {
                    *guard = None;
                }
            }
            ClientKind::Cli => {
                if let Some(client_id) = client.client_id.as_deref() {
                    if let Ok(mut guard) = self.cli_sockets.lock() {
                        guard.remove(client_id);
                    }
                    let hooks = self
                        .cli_disconnect_hooks
                        .lock()
                        .map(|g| g.clone())
                        .unwrap_or_default();
                    for hook in hooks {
                        hook(client_id);
                    }
                }
            }
            ClientKind::Probe => {
                if let Some(probe_id) = client.client_id.as_deref()
                    && let Ok(mut guard) = self.probe_sockets.lock()
                {
                    guard.remove(probe_id);
                }
            }
            ClientKind::Game => {
                if let Ok(mut guard) = self.game_process_socket.lock() {
                    *guard = None;
                }
                if let Ok(mut guard) = self.game_listeners.lock() {
                    guard.clear();
                }
            }
        }
    }

    /// Pushes a message to all connected CLI clients and the renderer process socket.
    pub fn send_push_message(&self, message: &SendablePushMessage) {
        let Ok(json) = serde_json::to_string(message) else {
            return;
        };

        let cli_targets: Vec<Arc<dyn ClientSink>> = self
            .cli_sockets
            .lock()
            .map(|g| g.values().cloned().collect())
            .unwrap_or_default();
        for socket in &cli_targets {
            let _ = socket.send_text(&json);
        }

        let renderer = self
            .renderer_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone());
        if let Some(socket) = renderer {
            let _ = socket.send_text(&json);
        } else if cli_targets.is_empty() {
            self.push_warning(format!(
                "WS:: no renderer or CLI client connected, the push message {} has been dropped",
                message.name
            ));
        }
    }

    /// Sends a one-way message to the Electron main process socket.
    pub fn send_message_to_main_process(&self, message: &SendableMainMessage) {
        let main = self
            .main_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone());
        if let Some(socket) = main {
            if let Ok(json) = serde_json::to_string(message) {
                let _ = socket.send_text(&json);
            }
        } else {
            self.push_warning(
                "WS:: mainProcessSocket is null, can't send message to main process".to_owned(),
            );
        }
    }

    /// Sends an identifiable message to the main process and returns a `MainReplyHandle`
    /// resolved when a matching `reply` or `reply-error` arrives from the main process.
    pub fn send_to_main_and_wait_handle(
        &self,
        message: &SendableMainMessage,
    ) -> Result<MainReplyHandle, ServerError> {
        let main = self
            .main_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone())
            .ok_or(ServerError::MainProcessNotConnected)?;

        let uuid = generate_uuid_v4();
        let identifiable = IdentifiableClientMessage {
            name: message.name,
            payload: message.payload.clone(),
            uuid: uuid.clone(),
        };
        let json = serde_json::to_string(&identifiable)?;

        let (tx, rx) = mpsc::channel();
        if let Ok(mut guard) = self.main_reply_handlers.lock() {
            guard.insert(uuid.clone(), tx);
        }
        main.send_text(&json)?;

        Ok(MainReplyHandle { uuid, receiver: rx })
    }

    /// Sends a message to the game process (CS2 / CS:GO plugin).
    pub fn send_message_to_game_process(&self, message: &SendableGameMessage) {
        let game = self
            .game_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone());
        if let Some(socket) = game {
            if let Ok(json) = serde_json::to_string(message) {
                let _ = socket.send_text(&json);
            }
        } else {
            self.push_warning(
                "WS:: gameProcessSocket is null, can't send message to game process".to_owned(),
            );
        }
    }

    /// Broadcasts a shared server message to every connected client when the server is listening.
    pub fn broadcast(&self, message: &SharedMessage) {
        if !self.is_listening() {
            return;
        }
        let Ok(json) = serde_json::to_string(message) else {
            return;
        };

        let mut targets: Vec<Arc<dyn ClientSink>> = Vec::new();
        if let Ok(guard) = self.renderer_process_socket.lock()
            && let Some(s) = guard.as_ref()
        {
            targets.push(s.clone());
        }
        if let Ok(guard) = self.main_process_socket.lock()
            && let Some(s) = guard.as_ref()
        {
            targets.push(s.clone());
        }
        if let Ok(guard) = self.game_process_socket.lock()
            && let Some(s) = guard.as_ref()
        {
            targets.push(s.clone());
        }
        if let Ok(guard) = self.cli_sockets.lock() {
            targets.extend(guard.values().cloned());
        }
        if let Ok(guard) = self.probe_sockets.lock() {
            targets.extend(guard.values().cloned());
        }

        for client in targets {
            let _ = client.send_text(&json);
        }
    }

    pub fn add_game_message_listener<F>(&self, name: GameClientMessageName, listener: F)
    where
        F: Fn(Option<Value>) + Send + Sync + 'static,
    {
        if let Ok(mut guard) = self.game_listeners.lock() {
            guard.entry(name).or_default().push(Arc::new(listener));
        }
    }

    pub fn remove_game_event_listeners(&self, name: GameClientMessageName) {
        if let Ok(mut guard) = self.game_listeners.lock() {
            guard.insert(name, Vec::new());
        }
    }

    /// Routes an incoming JSON frame from any connected client according to its `ClientKind`.
    pub fn handle_incoming_message(&self, client: &ConnectedClient, raw_json: &str) {
        match client.kind {
            ClientKind::Renderer => self.handle_renderer_message(raw_json),
            ClientKind::Main => self.handle_main_message(raw_json),
            ClientKind::Cli => {
                if let Some(client_id) = client.client_id.as_deref() {
                    self.handle_cli_message(client_id, raw_json);
                }
            }
            ClientKind::Probe => {
                if let Some(probe_id) = client.client_id.as_deref() {
                    let sink = self
                        .probe_sockets
                        .lock()
                        .ok()
                        .and_then(|g| g.get(probe_id).cloned());
                    if let Some(sink) = sink {
                        self.handle_probe_message(sink.as_ref(), raw_json);
                    }
                }
            }
            ClientKind::Game => self.handle_game_message(raw_json),
        }
    }

    pub fn handle_renderer_message(&self, raw_json: &str) {
        let Some(socket) = self
            .renderer_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone())
        else {
            self.push_warning("WS:: renderer process socket not defined".to_owned());
            return;
        };

        let handlers = self
            .renderer_handlers
            .read()
            .map(|g| g.clone())
            .unwrap_or_default();
        self.on_client_process_socket_message(socket.as_ref(), &handlers, raw_json, None);
    }

    pub fn handle_cli_message(&self, client_id: &str, raw_json: &str) {
        let Some(socket) = self
            .cli_sockets
            .lock()
            .ok()
            .and_then(|g| g.get(client_id).cloned())
        else {
            return;
        };

        let handlers = self
            .cli_handlers
            .read()
            .map(|g| g.clone())
            .unwrap_or_default();
        let ctx = HandlerContext::with_client_id(client_id);
        self.on_client_process_socket_message(socket.as_ref(), &handlers, raw_json, Some(&ctx));
    }

    pub fn handle_probe_message(&self, socket: &dyn ClientSink, raw_json: &str) {
        let handlers = self
            .probe_handlers
            .read()
            .map(|g| g.clone())
            .unwrap_or_default();
        self.on_client_process_socket_message(socket, &handlers, raw_json, None);
    }

    pub fn handle_main_message(&self, raw_json: &str) {
        let Some(socket) = self
            .main_process_socket
            .lock()
            .ok()
            .and_then(|g| g.clone())
        else {
            self.push_warning("WS:: main process socket not defined".to_owned());
            return;
        };

        let Ok(message) = serde_json::from_str::<IdentifiableClientMessage<String, Value>>(raw_json)
        else {
            return;
        };

        if message.name == SharedServerMessageName::Reply.as_str() {
            let sender = self
                .main_reply_handlers
                .lock()
                .ok()
                .and_then(|mut g| g.remove(&message.uuid));
            if let Some(tx) = sender {
                let _ = tx.send(Ok(message.payload.unwrap_or(Value::Null)));
            }
            return;
        }

        if message.name == SharedServerMessageName::ReplyError.as_str() {
            let sender = self
                .main_reply_handlers
                .lock()
                .ok()
                .and_then(|mut g| g.remove(&message.uuid));
            if let Some(tx) = sender {
                let err_payload = message
                    .payload
                    .and_then(|v| serde_json::from_value::<ReplyErrorPayload>(v).ok())
                    .unwrap_or(ReplyErrorPayload::Code(super::types::ErrorCode::UnknownError));
                let _ = tx.send(Err(err_payload));
            }
            return;
        }

        let handlers = self
            .main_handlers
            .read()
            .map(|g| g.clone())
            .unwrap_or_default();
        self.dispatch_message_to_handlers(socket.as_ref(), &handlers, message, None);
    }

    pub fn handle_game_message(&self, raw_json: &str) {
        let Ok(message) = serde_json::from_str::<Message<GameClientMessageName, Value>>(raw_json)
        else {
            return;
        };

        let listeners = self
            .game_listeners
            .lock()
            .ok()
            .and_then(|g| g.get(&message.name).cloned())
            .unwrap_or_default();
        for listener in listeners {
            listener(message.payload.clone());
        }

        let handlers = self
            .game_handlers
            .read()
            .map(|g| g.clone())
            .unwrap_or_default();
        // The game doesn't wait for a reply, so nothing is sent back.
        let _ = handlers.dispatch(message.name.as_str(), message.payload, None);
    }

    fn on_client_process_socket_message(
        &self,
        socket: &dyn ClientSink,
        handlers: &HandlerRegistry,
        raw_json: &str,
        context: Option<&HandlerContext>,
    ) {
        let Ok(message) = serde_json::from_str::<IdentifiableClientMessage<String, Value>>(raw_json)
        else {
            return;
        };
        self.dispatch_message_to_handlers(socket, handlers, message, context);
    }

    fn dispatch_message_to_handlers(
        &self,
        socket: &dyn ClientSink,
        handlers: &HandlerRegistry,
        message: IdentifiableClientMessage<String, Value>,
        context: Option<&HandlerContext>,
    ) {
        let Some(result) = handlers.dispatch(&message.name, message.payload, context) else {
            self.push_warning(format!("WS:: unknown message name: {}", message.name));
            return;
        };

        match result {
            Ok(reply_value) => {
                let envelope = IdentifiableClientMessage {
                    name: SharedServerMessageName::Reply,
                    payload: Some(reply_value),
                    uuid: message.uuid,
                };
                if let Ok(json) = serde_json::to_string(&envelope) {
                    let _ = socket.send_text(&json);
                }
            }
            Err(err) => {
                if err.should_log_error() {
                    self.push_warning(format!(
                        "WS:: error handling message with name {}",
                        message.name
                    ));
                }
                let error_payload = serde_json::to_value(err.to_reply_payload()).ok();
                let envelope = IdentifiableClientMessage {
                    name: SharedServerMessageName::ReplyError,
                    payload: error_payload,
                    uuid: message.uuid,
                };
                if let Ok(json) = serde_json::to_string(&envelope) {
                    let _ = socket.send_text(&json);
                }
            }
        }
    }

    fn push_warning(&self, msg: String) {
        if let Ok(mut guard) = self.warnings.lock() {
            guard.push(msg);
        }
    }

    pub fn warnings(&self) -> Vec<String> {
        self.warnings
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default()
    }
}
