// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/web-socket/web-socket-client.ts

//! Main-process WebSocket client coordinating request/reply frames, reconnect queueing,
//! and server-pushed event listeners against the CSDM daemon (`ws://localhost:<port>?process=main`).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::web_socket::listeners::{
    on_download_5eplay_demos_started::on_download_5eplay_demo_started,
    on_download_faceit_demos_started::on_download_faceit_demo_started,
    on_download_renown_demos_started::on_download_renown_demos_started,
    on_download_valve_demos_started::on_download_valve_demo_started,
    on_get_screen_size::on_get_screen_size,
    on_new_banned_accounts::on_new_banned_accounts,
    on_new_banned_accounts_error::on_check_for_new_banned_accounts_error,
};
use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    DesktopError, DesktopNotification, I18nCatalog, MainClientMessageName, MainServerMessageName,
    SharedServerMessageName, Size, error_codes,
};

static UUID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Generate a pure-`std` UUID v4-formatted correlation ID for WebSocket request/reply matching.
pub fn generate_correlation_uuid() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = UUID_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let mixed = nanos ^ (seq.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let hi = ((mixed >> 64) as u64) ^ seq as u64;
    let lo = (mixed as u64).rotate_left(17) ^ 0xA5A5_5A5A_1234_5678;

    let b0 = (hi >> 32) as u32;
    let b1 = ((hi >> 16) & 0xFFFF) as u16;
    let b2 = (((hi & 0x0FFF) as u16) | 0x4000) as u16; // version 4
    let b3 = ((((lo >> 48) as u16) & 0x3FFF) | 0x8000) as u16; // RFC 4122 variant
    let b4 = lo & 0xFFFF_FFFF_FFFF;

    format!("{b0:08x}-{b1:04x}-{b2:04x}-{b3:04x}-{b4:012x}")
}

/// Wire frame exchanged over the CSDM WebSocket daemon channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IdentifiableWebSocketMessage {
    pub name: String,
    #[serde(default)]
    pub payload: Value,
    pub uuid: String,
}

/// Built-in main-process server-event listener identifiers wired by `create-web-socket-client.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MainWsListenerKind {
    OnNewBannedAccounts,
    OnCheckForNewBannedAccountsError,
    OnDownloadValveDemoStarted,
    OnDownloadFaceitDemoStarted,
    OnDownload5EplayDemoStarted,
    OnDownloadRenownDemosStarted,
    OnGetScreenSize,
    Custom(String),
}

/// Outcome of a previously sent client request once a `reply` or `reply-error` frame arrives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "kebab-case")]
pub enum PendingReplyState {
    Pending,
    Resolved { payload: Value },
    Rejected { payload: Value },
}

/// Mutable desktop context provided when dispatching incoming server WebSocket frames.
#[derive(Debug)]
pub struct WebSocketDispatchContext<'a> {
    pub window_manager: &'a WindowManager,
    pub catalog: &'a I18nCatalog,
    pub primary_display_size: Size,
    pub notifications: Vec<DesktopNotification>,
}

impl<'a> WebSocketDispatchContext<'a> {
    pub fn new(
        window_manager: &'a WindowManager,
        catalog: &'a I18nCatalog,
        primary_display_size: Size,
    ) -> Self {
        Self {
            window_manager,
            catalog,
            primary_display_size,
            notifications: Vec::new(),
        }
    }
}

/// Pure-Rust port of `WebSocketClient` (`src/electron-main/web-socket/web-socket-client.ts`).
#[derive(Debug, Clone)]
pub struct WebSocketClient {
    pub port: u16,
    pub is_connected: bool,
    pub reconnect_attempts: u64,
    message_queue: Vec<IdentifiableWebSocketMessage>,
    sent_frames: Vec<String>,
    listeners: BTreeMap<MainServerMessageName, Vec<MainWsListenerKind>>,
    reply_states: BTreeMap<String, PendingReplyState>,
}

impl WebSocketClient {
    /// Construct a new client targeting `ws://localhost:<port>?process=main`.
    pub fn new(port: u16) -> Self {
        Self {
            port,
            is_connected: false,
            reconnect_attempts: 0,
            message_queue: Vec::new(),
            sent_frames: Vec::new(),
            listeners: BTreeMap::new(),
            reply_states: BTreeMap::new(),
        }
    }

    /// Return the daemon WebSocket endpoint URL (`ws://localhost:{port}?process=main`).
    pub fn connection_url(&self) -> String {
        format!("ws://localhost:{}?process=main", self.port)
    }

    /// Register a listener for `name`.
    pub fn on(&mut self, name: MainServerMessageName, listener: MainWsListenerKind) {
        self.listeners.entry(name).or_default().push(listener);
    }

    /// Unregister a specific listener from `name`.
    pub fn off(&mut self, name: MainServerMessageName, listener: &MainWsListenerKind) {
        if let Some(entries) = self.listeners.get_mut(&name) {
            entries.retain(|cb| cb != listener);
        }
    }

    /// Remove all listeners registered for `name`.
    pub fn remove_all_event_listeners(&mut self, name: MainServerMessageName) {
        self.listeners.insert(name, Vec::new());
    }

    /// Return registered listeners for `name`.
    pub fn listeners_for(&self, name: MainServerMessageName) -> &[MainWsListenerKind] {
        self.listeners.get(&name).map_or(&[], Vec::as_slice)
    }

    /// Queue or immediately transmit a client message to the WebSocket daemon, returning its UUID.
    pub fn send(&mut self, name: MainClientMessageName, payload: Option<Value>) -> String {
        let uuid = generate_correlation_uuid();
        let frame = IdentifiableWebSocketMessage {
            name: name.as_str().to_string(),
            payload: payload.unwrap_or(Value::Null),
            uuid: uuid.clone(),
        };
        self.reply_states
            .insert(uuid.clone(), PendingReplyState::Pending);
        if self.is_connected {
            if let Ok(encoded) = serde_json::to_string(&frame) {
                self.sent_frames.push(encoded);
            }
        } else {
            self.message_queue.push(frame);
        }
        uuid
    }

    /// Mark the socket connected and flush all queued outbound messages in FIFO order.
    pub fn on_connect(&mut self) -> Vec<String> {
        self.is_connected = true;
        let mut flushed = Vec::with_capacity(self.message_queue.len());
        for frame in self.message_queue.drain(..) {
            if let Ok(encoded) = serde_json::to_string(&frame) {
                self.sent_frames.push(encoded.clone());
                flushed.push(encoded);
            }
        }
        flushed
    }

    /// Handle socket close/disconnect and record reconnect scheduling.
    pub fn on_disconnect(&mut self) {
        self.is_connected = false;
        self.reconnect_attempts += 1;
    }

    /// Handle socket error event.
    pub fn on_error(&mut self) {
        self.is_connected = false;
    }

    pub fn queued_messages(&self) -> &[IdentifiableWebSocketMessage] {
        &self.message_queue
    }

    pub fn sent_frames(&self) -> &[String] {
        &self.sent_frames
    }

    pub fn reply_state(&self, uuid: &str) -> Option<&PendingReplyState> {
        self.reply_states.get(uuid)
    }

    /// Parse and process an incoming JSON WebSocket message from the server, returning any
    /// serialized `reply` / `reply-error` outbound frames generated by registered listeners.
    pub fn handle_incoming_message(
        &mut self,
        raw_json: &str,
        ctx: &mut WebSocketDispatchContext<'_>,
    ) -> Result<Vec<String>, DesktopError> {
        let message: IdentifiableWebSocketMessage = serde_json::from_str(raw_json)?;
        let Some(msg_name) = MainServerMessageName::from_message_name(&message.name) else {
            return Ok(Vec::new());
        };

        match msg_name {
            MainServerMessageName::Reply => {
                if let Some(state) = self.reply_states.get_mut(&message.uuid) {
                    *state = PendingReplyState::Resolved {
                        payload: message.payload,
                    };
                }
                Ok(Vec::new())
            }
            MainServerMessageName::ReplyError => {
                if let Some(state) = self.reply_states.get_mut(&message.uuid) {
                    *state = PendingReplyState::Rejected {
                        payload: message.payload,
                    };
                }
                Ok(Vec::new())
            }
            other => {
                let listeners = self.listeners.get(&other).cloned().unwrap_or_default();
                let mut replies = Vec::new();
                for listener in listeners {
                    let result = dispatch_listener(&listener, &message.payload, ctx);
                    let outbound = match result {
                        Ok(reply_payload) => IdentifiableWebSocketMessage {
                            name: SharedServerMessageName::Reply.as_str().to_string(),
                            payload: reply_payload,
                            uuid: message.uuid.clone(),
                        },
                        Err(code) => IdentifiableWebSocketMessage {
                            name: SharedServerMessageName::ReplyError.as_str().to_string(),
                            payload: Value::from(code),
                            uuid: message.uuid.clone(),
                        },
                    };
                    let encoded = serde_json::to_string(&outbound)?;
                    self.sent_frames.push(encoded.clone());
                    replies.push(encoded);
                }
                Ok(replies)
            }
        }
    }
}

fn dispatch_listener(
    listener: &MainWsListenerKind,
    payload: &Value,
    ctx: &mut WebSocketDispatchContext<'_>,
) -> Result<Value, u32> {
    match listener {
        MainWsListenerKind::OnNewBannedAccounts => {
            let steam_ids: Vec<String> = serde_json::from_value(payload.clone())
                .map_err(|_| error_codes::UNKNOWN_ERROR)?;
            if let Some(notif) =
                on_new_banned_accounts(&steam_ids, ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnCheckForNewBannedAccountsError => {
            let code = payload
                .as_u64()
                .map(|c| c as u32)
                .unwrap_or(error_codes::UNKNOWN_ERROR);
            if let Some(notif) =
                on_check_for_new_banned_accounts_error(code, ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnDownloadValveDemoStarted => {
            if let Some(notif) =
                on_download_valve_demo_started(ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnDownloadFaceitDemoStarted => {
            if let Some(notif) =
                on_download_faceit_demo_started(ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnDownload5EplayDemoStarted => {
            if let Some(notif) =
                on_download_5eplay_demo_started(ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnDownloadRenownDemosStarted => {
            if let Some(notif) =
                on_download_renown_demos_started(ctx.window_manager, ctx.catalog)
            {
                ctx.notifications.push(notif);
            }
            Ok(Value::Null)
        }
        MainWsListenerKind::OnGetScreenSize => {
            let size = on_get_screen_size(ctx.primary_display_size);
            serde_json::to_value(size).map_err(|_| error_codes::UNKNOWN_ERROR)
        }
        MainWsListenerKind::Custom(_) => Ok(Value::Null),
    }
}
