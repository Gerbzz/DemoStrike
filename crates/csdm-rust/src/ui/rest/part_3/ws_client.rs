//! Pure-Rust port of `src/ui/web-socket-client.ts`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/web-socket-client.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, VecDeque};

use super::types::{Part3Error, SHARED_MSG_REPLY, SHARED_MSG_REPLY_ERROR};

/// Outgoing client message with optional correlation UUID.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WsClientMessage {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
}

impl WsClientMessage {
    pub fn new(name: impl Into<String>, payload: Option<Value>) -> Self {
        Self {
            name: name.into(),
            payload,
            uuid: None,
        }
    }
}

/// Incoming server message envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WsServerMessage {
    pub name: String,
    #[serde(default)]
    pub payload: Value,
    pub uuid: Option<String>,
}

/// Result of resolving or rejecting a pending request reply handler.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ReplyOutcome {
    Resolved { uuid: String, payload: Value },
    Rejected { uuid: String, error: Value },
}

/// Dispatched push message event emitted to listeners.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PushDispatch {
    pub listener_id: u64,
    pub message_name: String,
    pub payload: Value,
}

/// Effect returned by `WebSocketClient::on_message`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WsMessageEffect {
    Reply(ReplyOutcome),
    Push(Vec<PushDispatch>),
    Ignored { reason: String },
}

/// Mirrors `ws://localhost:${port}?process=renderer`.
pub fn build_ws_url(port: u16) -> String {
    format!("ws://localhost:{port}?process=renderer")
}

/// Registered listener handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ListenerId(pub u64);

/// Pure-Rust state machine port of upstream `WebSocketClient`.
#[derive(Debug, Clone, PartialEq)]
pub struct WebSocketClient {
    url: String,
    is_connected: bool,
    message_queue: VecDeque<WsClientMessage>,
    listeners: BTreeMap<String, Vec<ListenerId>>,
    reply_handlers: BTreeMap<String, String>,
    outbound_wire: Vec<String>,
    logs: Vec<String>,
    next_uuid_counter: u64,
    next_listener_id: u64,
    connection_success_count: usize,
    connection_error_count: usize,
    reconnect_attempts: usize,
}

impl WebSocketClient {
    /// Creates a new client targeting `port` and immediately initiates connection (queued until `on_connect`).
    pub fn new(port: u16) -> Self {
        let mut client = Self {
            url: build_ws_url(port),
            is_connected: false,
            message_queue: VecDeque::new(),
            listeners: BTreeMap::new(),
            reply_handlers: BTreeMap::new(),
            outbound_wire: Vec::new(),
            logs: Vec::new(),
            next_uuid_counter: 1,
            next_listener_id: 1,
            connection_success_count: 0,
            connection_error_count: 0,
            reconnect_attempts: 0,
        };
        client.connect();
        client
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub const fn is_connected(&self) -> bool {
        self.is_connected
    }

    pub fn queued_count(&self) -> usize {
        self.message_queue.len()
    }

    pub fn pending_reply_count(&self) -> usize {
        self.reply_handlers.len()
    }

    pub fn drain_outbound_wire(&mut self) -> Vec<String> {
        std::mem::take(&mut self.outbound_wire)
    }

    pub fn logs(&self) -> &[String] {
        &self.logs
    }

    pub const fn connection_success_count(&self) -> usize {
        self.connection_success_count
    }

    pub const fn connection_error_count(&self) -> usize {
        self.connection_error_count
    }

    pub const fn reconnect_attempts(&self) -> usize {
        self.reconnect_attempts
    }

    /// Registers a listener for a server push message name and returns its handle.
    pub fn on(&mut self, name: impl Into<String>) -> ListenerId {
        let id = ListenerId(self.next_listener_id);
        self.next_listener_id += 1;
        self.listeners.entry(name.into()).or_default().push(id);
        id
    }

    /// Removes a specific listener by handle.
    pub fn off(&mut self, name: &str, listener_id: ListenerId) {
        if let Some(list) = self.listeners.get_mut(name) {
            list.retain(|id| *id != listener_id);
        }
    }

    /// Removes all listeners registered for `name`.
    pub fn remove_all_event_listeners(&mut self, name: &str) {
        self.listeners.insert(name.to_string(), Vec::new());
    }

    pub fn listener_count(&self, name: &str) -> usize {
        self.listeners.get(name).map_or(0, Vec::len)
    }

    /// Queues or sends a client message and returns its generated correlation UUID.
    pub fn send(&mut self, mut message: WsClientMessage) -> Result<String, Part3Error> {
        let uuid = format!("ws-msg-{:08x}", self.next_uuid_counter);
        self.next_uuid_counter += 1;
        let message_name = message.name.clone();
        message.uuid = Some(uuid.clone());
        self.reply_handlers.insert(uuid.clone(), message_name);

        if self.is_connected {
            let serialized = serde_json::to_string(&message)
                .map_err(|err| Part3Error::JsonError(err.to_string()))?;
            self.outbound_wire.push(serialized);
        } else {
            self.message_queue.push_back(message);
        }

        Ok(uuid)
    }

    fn connect(&mut self) {
        self.logs.push("WS:: connecting to server".to_string());
        self.reconnect_attempts += 1;
    }

    /// Mirrors `onConnect`: marks connected and flushes queued messages through `send`.
    pub fn on_connect(&mut self) -> Result<Vec<String>, Part3Error> {
        self.logs.push("WS:: connected".to_string());
        self.is_connected = true;
        self.connection_success_count += 1;

        let queued: Vec<WsClientMessage> = self.message_queue.drain(..).collect();
        let mut flushed_uuids = Vec::with_capacity(queued.len());
        for message in queued {
            // Remove the stale pre-connect UUID handler when re-sending, matching upstream's
            // `for (const message of this.messageQueue) { await this.send(message); }` cleanly
            // while ensuring the old key does not leak if replaced.
            if let Some(old_uuid) = &message.uuid {
                self.reply_handlers.remove(old_uuid);
            }
            let new_uuid = self.send(WsClientMessage {
                name: message.name,
                payload: message.payload,
                uuid: None,
            })?;
            flushed_uuids.push(new_uuid);
        }
        Ok(flushed_uuids)
    }

    /// Mirrors `onDisconnect`.
    pub fn on_disconnect(&mut self) {
        self.logs.push("WS:: disconnected".to_string());
        self.is_connected = false;
        self.connection_error_count += 1;
        self.connect();
    }

    /// Mirrors `onError`.
    pub fn on_error(&mut self, error: &str) {
        self.logs.push(format!("WS:: error {error}"));
        self.is_connected = false;
        self.connect();
    }

    /// Mirrors `onMessage` with JSON parsing, reply/error resolution, and push dispatch.
    pub fn on_message(&mut self, raw_json: &str) -> WsMessageEffect {
        let parsed: WsServerMessage = match serde_json::from_str(raw_json) {
            Ok(msg) => msg,
            Err(err) => {
                self.logs.push("WS:: Error on message:".to_string());
                self.logs.push(err.to_string());
                return WsMessageEffect::Ignored {
                    reason: format!("invalid JSON: {err}"),
                };
            }
        };

        match parsed.name.as_str() {
            SHARED_MSG_REPLY => {
                let Some(uuid) = parsed.uuid else {
                    let msg = format!(
                        "WS:: missing uuid for message with name: \"{}\", can't retrieve its reply handler",
                        parsed.name
                    );
                    self.logs.push(msg.clone());
                    return WsMessageEffect::Ignored { reason: msg };
                };

                if self.reply_handlers.remove(&uuid).is_some() {
                    WsMessageEffect::Reply(ReplyOutcome::Resolved {
                        uuid,
                        payload: parsed.payload,
                    })
                } else {
                    let msg = format!(
                        "WS:: no reply handler for message with name: \"{}\" and uuid {}",
                        parsed.name, uuid
                    );
                    self.logs.push(msg.clone());
                    WsMessageEffect::Ignored { reason: msg }
                }
            }
            SHARED_MSG_REPLY_ERROR => {
                let Some(uuid) = parsed.uuid else {
                    let msg = format!(
                        "WS:: missing uuid for message with name: \"{}\", can't retrieve its reply handler",
                        parsed.name
                    );
                    self.logs.push(msg.clone());
                    return WsMessageEffect::Ignored { reason: msg };
                };

                if self.reply_handlers.remove(&uuid).is_some() {
                    WsMessageEffect::Reply(ReplyOutcome::Rejected {
                        uuid,
                        error: parsed.payload,
                    })
                } else {
                    let msg = format!(
                        "WS:: no reply handler for message with name: \"{}\" and uuid {}",
                        parsed.name, uuid
                    );
                    self.logs.push(msg.clone());
                    WsMessageEffect::Ignored { reason: msg }
                }
            }
            _ => {
                self.logs.push(format!(
                    "WS:: message with name \"{}\" received from server",
                    parsed.name
                ));
                if let Some(listeners) = self.listeners.get(&parsed.name) {
                    let dispatches = listeners
                        .iter()
                        .map(|id| PushDispatch {
                            listener_id: id.0,
                            message_name: parsed.name.clone(),
                            payload: parsed.payload.clone(),
                        })
                        .collect();
                    WsMessageEffect::Push(dispatches)
                } else {
                    let msg = format!("WS:: no listener for message with name: \"{}\"", parsed.name);
                    self.logs.push(msg.clone());
                    WsMessageEffect::Ignored { reason: msg }
                }
            }
        }
    }
}
