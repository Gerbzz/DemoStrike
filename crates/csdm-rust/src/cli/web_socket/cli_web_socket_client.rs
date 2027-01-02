// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/web-socket/cli-web-socket-client.ts

use crate::cli::errors::{CliError, CommandError};
use crate::cli::types::{
    AddDemoPathsToAnalysesPayload, AddVideoPayload, CliClientMessageName, CliErrorCode,
    ServerPushMessageName, SharedServerMessageName, WatchDemoPayload,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Default request timeout (3 seconds), matching `{ timeoutMs = 3_000 }`.
pub const DEFAULT_REQUEST_TIMEOUT_MS: u64 = 3_000;

static UUID_COUNTER: AtomicU64 = AtomicU64::new(1);
static LISTENER_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Builds the WebSocket URL used by the CLI to attach to the local daemon.
pub fn build_daemon_ws_url(port: u16) -> String {
    format!("ws://localhost:{port}?process=cli")
}

/// Generates a unique correlation identifier for outgoing WebSocket frames.
pub fn generate_message_uuid() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = UUID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!(
        "{:08x}-{:04x}-4{:03x}-8{:03x}-{:012x}",
        (nanos & 0xffff_ffff) as u32,
        ((nanos >> 32) & 0xffff) as u16,
        ((nanos >> 48) & 0x0fff) as u16,
        (seq & 0x0fff) as u16,
        ((nanos >> 60) as u64 ^ (seq.wrapping_mul(0x9e37_79b9_7f4a_7c15))) & 0xffff_ffff_ffff
    )
}

/// Per-request timeout configuration (`None` = no timeout, matching `{ timeoutMs: null }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendOptions {
    pub timeout_ms: Option<u64>,
}

impl Default for SendOptions {
    fn default() -> Self {
        Self {
            timeout_ms: Some(DEFAULT_REQUEST_TIMEOUT_MS),
        }
    }
}

impl SendOptions {
    pub const fn with_timeout_ms(timeout_ms: u64) -> Self {
        Self {
            timeout_ms: Some(timeout_ms),
        }
    }

    pub const fn no_timeout() -> Self {
        Self { timeout_ms: None }
    }
}

/// Strongly-typed requests sent by CLI commands to the daemon WebSocket server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CliRequest {
    GetDaemonStatus,
    ShutdownDaemon,
    GetDatabaseConnectionSettings,
    EnsureDatabaseConnection,
    AddDemoPathsToAnalyses(AddDemoPathsToAnalysesPayload),
    AddVideoToQueue(AddVideoPayload),
    PauseVideoQueue,
    ResumeVideoQueue,
    GetVideoQueue,
    InstallHlae,
    InstallVirtualDub,
    InstallFfmpeg,
    WatchDemo(WatchDemoPayload),
}

impl CliRequest {
    pub const fn name(&self) -> CliClientMessageName {
        match self {
            Self::GetDaemonStatus => CliClientMessageName::GetDaemonStatus,
            Self::ShutdownDaemon => CliClientMessageName::ShutdownDaemon,
            Self::GetDatabaseConnectionSettings => {
                CliClientMessageName::GetDatabaseConnectionSettings
            }
            Self::EnsureDatabaseConnection => CliClientMessageName::EnsureDatabaseConnection,
            Self::AddDemoPathsToAnalyses(_) => CliClientMessageName::AddDemoPathsToAnalyses,
            Self::AddVideoToQueue(_) => CliClientMessageName::AddVideoToQueue,
            Self::PauseVideoQueue => CliClientMessageName::PauseVideoQueue,
            Self::ResumeVideoQueue => CliClientMessageName::ResumeVideoQueue,
            Self::GetVideoQueue => CliClientMessageName::GetVideoQueue,
            Self::InstallHlae => CliClientMessageName::InstallHlae,
            Self::InstallVirtualDub => CliClientMessageName::InstallVirtualDub,
            Self::InstallFfmpeg => CliClientMessageName::InstallFfmpeg,
            Self::WatchDemo(_) => CliClientMessageName::WatchDemo,
        }
    }

    pub fn payload_json(&self) -> Result<Option<Value>, serde_json::Error> {
        match self {
            Self::GetDaemonStatus
            | Self::ShutdownDaemon
            | Self::GetDatabaseConnectionSettings
            | Self::EnsureDatabaseConnection
            | Self::PauseVideoQueue
            | Self::ResumeVideoQueue
            | Self::GetVideoQueue
            | Self::InstallHlae
            | Self::InstallVirtualDub
            | Self::InstallFfmpeg => Ok(None),
            Self::AddDemoPathsToAnalyses(payload) => serde_json::to_value(payload).map(Some),
            Self::AddVideoToQueue(payload) => serde_json::to_value(payload).map(Some),
            Self::WatchDemo(payload) => serde_json::to_value(payload).map(Some),
        }
    }
}

/// Wire JSON envelope sent from CLI client to daemon (`IdentifiableClientMessage`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClientEnvelope {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    pub uuid: String,
}

/// Wire JSON envelope received from daemon (`reply`, `reply-error`, or push message).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerEnvelope {
    pub name: String,
    #[serde(default)]
    pub payload: Value,
    #[serde(default)]
    pub uuid: Option<String>,
}

/// Handle returned by `CliWebSocketClient::on` so callers can unregister listeners via `off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PushListenerId(u64);

pub type PushListener = Box<dyn FnMut(&Value) + Send>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingReply {
    pub message_name: CliClientMessageName,
    pub timeout_ms: Option<u64>,
    pub outcome: Option<Result<Value, CliError>>,
}

/// Pluggable transport layer backing `CliWebSocketClient` (allows deterministic in-memory
/// tests or plugging in a real WebSocket socket implementation).
pub trait CliWebSocketTransport {
    fn url(&self) -> &str;
    fn send_text(&mut self, text: &str) -> Result<(), CliError>;
    fn close(&mut self);
    /// Optional synchronous request-response hook for transports that deliver replies directly.
    fn next_incoming(&mut self) -> Option<String> {
        None
    }
}

/// In-memory transport for unit testing and offline contract verification.
#[derive(Debug, Default)]
pub struct InMemoryTransport {
    pub url: String,
    pub sent_frames: Vec<String>,
    pub incoming_queue: Vec<String>,
    pub closed: bool,
}

impl InMemoryTransport {
    pub fn new(port: u16) -> Self {
        Self {
            url: build_daemon_ws_url(port),
            sent_frames: Vec::new(),
            incoming_queue: Vec::new(),
            closed: false,
        }
    }

    pub fn push_incoming_envelope(&mut self, envelope: &ServerEnvelope) {
        if let Ok(text) = serde_json::to_string(envelope) {
            self.incoming_queue.push(text);
        }
    }
}

impl CliWebSocketTransport for InMemoryTransport {
    fn url(&self) -> &str {
        &self.url
    }

    fn send_text(&mut self, text: &str) -> Result<(), CliError> {
        if self.closed {
            return Err(CliError::Command(CommandError::new(
                "The connection to the daemon has been closed",
            )));
        }
        self.sent_frames.push(text.to_string());
        Ok(())
    }

    fn close(&mut self) {
        self.closed = true;
    }

    fn next_incoming(&mut self) -> Option<String> {
        if self.incoming_queue.is_empty() {
            None
        } else {
            Some(self.incoming_queue.remove(0))
        }
    }
}

/// Pure-Rust port of `CliWebSocketClient` (`src/cli/web-socket/cli-web-socket-client.ts`).
/// Manages request UUID correlation, reply/reply-error decoding, timeout error contracts,
/// push-event subscription (`on` / `off`), and disconnect cleanup (`close` / `on_close`).
pub struct CliWebSocketClient<T: CliWebSocketTransport = InMemoryTransport> {
    transport: T,
    is_connected: bool,
    listeners: HashMap<String, Vec<(PushListenerId, PushListener)>>,
    pending_replies: HashMap<String, PendingReply>,
    resolved_replies: HashMap<String, Result<Value, CliError>>,
    errors_logged: Vec<String>,
}

impl<T: CliWebSocketTransport> CliWebSocketClient<T> {
    pub fn from_transport(transport: T) -> Self {
        Self {
            transport,
            is_connected: true,
            listeners: HashMap::new(),
            pending_replies: HashMap::new(),
            resolved_replies: HashMap::new(),
            errors_logged: Vec::new(),
        }
    }

    pub fn is_connected(&self) -> bool {
        self.is_connected
    }

    pub fn url(&self) -> &str {
        self.transport.url()
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    pub fn logged_errors(&self) -> &[String] {
        &self.errors_logged
    }

    pub fn on<F>(&mut self, name: ServerPushMessageName, listener: F) -> PushListenerId
    where
        F: FnMut(&Value) + Send + 'static,
    {
        let id = PushListenerId(LISTENER_ID_COUNTER.fetch_add(1, Ordering::Relaxed));
        self.listeners
            .entry(name.as_str().to_string())
            .or_default()
            .push((id, Box::new(listener)));
        id
    }

    pub fn off(&mut self, name: ServerPushMessageName, listener_id: PushListenerId) {
        if let Some(entries) = self.listeners.get_mut(name.as_str()) {
            entries.retain(|(id, _)| *id != listener_id);
        }
    }

    /// Formats the exact timeout `CommandError` produced by `CliWebSocketClient.send()`.
    pub fn timeout_error(message_name: CliClientMessageName, timeout_ms: u64) -> CommandError {
        let secs = timeout_ms as f64 / 1000.0;
        let secs_display = if secs.fract() == 0.0 {
            format!("{}", secs as u64)
        } else {
            format!("{secs}")
        };
        CommandError::new(format!(
            "The daemon didn't answer to the message {message_name} within {secs_display}s"
        ))
    }

    /// Sends a typed CLI request over the transport and registers a reply correlation entry.
    /// Returns the correlation `uuid` of the dispatched frame.
    pub fn send_request(
        &mut self,
        request: &CliRequest,
        options: SendOptions,
    ) -> Result<String, CliError> {
        if !self.is_connected {
            return Err(CliError::Command(CommandError::new(
                "The connection to the daemon has been closed",
            )));
        }

        let uuid = generate_message_uuid();
        let envelope = ClientEnvelope {
            name: request.name().as_str().to_string(),
            payload: request.payload_json()?,
            uuid: uuid.clone(),
        };
        let encoded = serde_json::to_string(&envelope)?;
        self.pending_replies.insert(
            uuid.clone(),
            PendingReply {
                message_name: request.name(),
                timeout_ms: options.timeout_ms,
                outcome: None,
            },
        );
        self.transport.send_text(&encoded)?;
        Ok(uuid)
    }

    /// Sends a request, drains incoming transport messages until a reply with matching UUID
    /// arrives (or returns the timeout error if none is available on a synchronous transport).
    pub fn send_and_receive(
        &mut self,
        request: &CliRequest,
        options: SendOptions,
    ) -> Result<Value, CliError> {
        let uuid = self.send_request(request, options)?;
        while let Some(raw) = self.transport.next_incoming() {
            self.handle_incoming_message(&raw);
            if let Some(result) = self.take_reply(&uuid) {
                return result;
            }
        }
        if let Some(result) = self.take_reply(&uuid) {
            return result;
        }
        let message_name = request.name();
        self.pending_replies.remove(&uuid);
        match options.timeout_ms {
            Some(ms) => Err(CliError::Command(Self::timeout_error(message_name, ms))),
            None => Err(CliError::Command(CommandError::new(
                "The connection to the daemon has been closed",
            ))),
        }
    }

    /// Marks a pending request as timed out and removes its handler.
    pub fn expire_request(&mut self, uuid: &str) -> Option<CliError> {
        let pending = self.pending_replies.remove(uuid)?;
        let timeout_ms = pending.timeout_ms.unwrap_or(DEFAULT_REQUEST_TIMEOUT_MS);
        let err = CliError::Command(Self::timeout_error(pending.message_name, timeout_ms));
        self.resolved_replies.insert(uuid.to_string(), Err(err.clone()));
        Some(err)
    }

    /// Retrieves and removes a resolved reply for the given correlation UUID.
    pub fn take_reply(&mut self, uuid: &str) -> Option<Result<Value, CliError>> {
        self.resolved_replies.remove(uuid)
    }

    pub fn pending_count(&self) -> usize {
        self.pending_replies.len()
    }

    /// Processes an incoming raw JSON WebSocket frame (`reply`, `reply-error`, or push event).
    pub fn handle_incoming_message(&mut self, raw_json: &str) {
        let envelope: ServerEnvelope = match serde_json::from_str(raw_json) {
            Ok(msg) => msg,
            Err(error) => {
                self.errors_logged
                    .push(format!("WS:: Error on message: {error}"));
                return;
            }
        };

        if envelope.name == SharedServerMessageName::Reply.as_str()
            || envelope.name == SharedServerMessageName::ReplyError.as_str()
        {
            let Some(uuid) = envelope.uuid else {
                return;
            };
            if self.pending_replies.remove(&uuid).is_none() {
                // Timed out or does not belong to this client.
                return;
            }

            let outcome = if envelope.name == SharedServerMessageName::Reply.as_str() {
                Ok(envelope.payload)
            } else {
                Err(decode_reply_error(&envelope.payload))
            };
            self.resolved_replies.insert(uuid, outcome);
            return;
        }

        if let Some(entries) = self.listeners.get_mut(&envelope.name) {
            for (_, listener) in entries.iter_mut() {
                listener(&envelope.payload);
            }
        }
    }

    /// Handles unexpected socket closure, rejecting all in-flight requests.
    pub fn on_close(&mut self) {
        self.is_connected = false;
        let error = CliError::Command(CommandError::new(
            "The connection to the daemon has been closed",
        ));
        let pending_uuids: Vec<String> = self.pending_replies.drain().map(|(k, _)| k).collect();
        for uuid in pending_uuids {
            self.resolved_replies.insert(uuid, Err(error.clone()));
        }
    }

    pub fn on_error(&mut self, error: &str) {
        self.errors_logged.push(format!("WS:: error: {error}"));
    }

    /// Closes the socket cleanly and removes all registered push listeners.
    pub fn close(&mut self) {
        self.listeners.clear();
        self.transport.close();
        self.is_connected = false;
    }
}

fn decode_reply_error(payload: &Value) -> CliError {
    if let Some(code_u64) = payload.as_u64() {
        if let Ok(code_u32) = u32::try_from(code_u64) {
            if let Some(code) = CliErrorCode::from_u32(code_u32) {
                return CliError::ErrorCode(code);
            }
        }
    }
    if let Some(msg) = payload.as_str() {
        return CliError::Command(CommandError::new(msg));
    }
    CliError::Command(CommandError::new(payload.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn correlates_replies_and_reply_errors_by_uuid() {
        let transport = InMemoryTransport::new(4574);
        assert_eq!(transport.url(), "ws://localhost:4574?process=cli");
        let mut client = CliWebSocketClient::from_transport(transport);

        let uuid1 = client
            .send_request(&CliRequest::GetDaemonStatus, SendOptions::default())
            .unwrap();
        let uuid2 = client
            .send_request(&CliRequest::PauseVideoQueue, SendOptions::with_timeout_ms(5_000))
            .unwrap();
        assert_eq!(client.pending_count(), 2);

        let reply_ok = serde_json::to_string(&ServerEnvelope {
            name: SharedServerMessageName::Reply.as_str().to_string(),
            payload: serde_json::json!({ "version": "3.21.1", "busy": false }),
            uuid: Some(uuid1.clone()),
        })
        .unwrap();
        client.handle_incoming_message(&reply_ok);

        let reply_err = serde_json::to_string(&ServerEnvelope {
            name: SharedServerMessageName::ReplyError.as_str().to_string(),
            payload: serde_json::json!(CliErrorCode::DemoNotFound.as_u32()),
            uuid: Some(uuid2.clone()),
        })
        .unwrap();
        client.handle_incoming_message(&reply_err);

        assert_eq!(client.pending_count(), 0);
        let res1 = client.take_reply(&uuid1).unwrap().unwrap();
        assert_eq!(res1["version"], "3.21.1");
        let res2 = client.take_reply(&uuid2).unwrap().unwrap_err();
        assert_eq!(res2, CliError::ErrorCode(CliErrorCode::DemoNotFound));
    }

    #[test]
    fn dispatches_and_unregisters_push_listeners() {
        let mut client = CliWebSocketClient::from_transport(InMemoryTransport::new(4574));
        let received = Arc::new(Mutex::new(Vec::<String>::new()));
        let captured = Arc::clone(&received);

        let id = client.on(ServerPushMessageName::AnalysisUpdated, move |payload| {
            if let Some(status) = payload.get("status").and_then(Value::as_str) {
                captured.lock().unwrap().push(status.to_string());
            }
        });

        let frame = serde_json::to_string(&ServerEnvelope {
            name: ServerPushMessageName::AnalysisUpdated.as_str().to_string(),
            payload: serde_json::json!({ "status": "analyzing" }),
            uuid: None,
        })
        .unwrap();
        client.handle_incoming_message(&frame);
        assert_eq!(*received.lock().unwrap(), vec!["analyzing"]);

        client.off(ServerPushMessageName::AnalysisUpdated, id);
        client.handle_incoming_message(&frame);
        assert_eq!(*received.lock().unwrap(), vec!["analyzing"]);
    }

    #[test]
    fn rejects_inflight_requests_on_close_and_formats_timeout() {
        let mut client = CliWebSocketClient::from_transport(InMemoryTransport::new(4574));
        let uuid = client
            .send_request(&CliRequest::GetVideoQueue, SendOptions::default())
            .unwrap();
        client.on_close();
        assert!(!client.is_connected());

        let err = client.take_reply(&uuid).unwrap().unwrap_err();
        assert_eq!(err.to_string(), "The connection to the daemon has been closed");

        let timeout = CliWebSocketClient::<InMemoryTransport>::timeout_error(
            CliClientMessageName::GetDaemonStatus,
            3_000,
        );
        assert_eq!(
            timeout.message,
            "The daemon didn't answer to the message get-daemon-status within 3s"
        );
    }
}
