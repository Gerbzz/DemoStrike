// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/counter-strike.ts

use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::get_error_code_from_error::get_error_code_from_error;
use super::messages::{GameClientMessageName, Message, ServerPushMessageName};
use super::server::{SendableGameMessage, WebSocketServer};
use super::types::{ErrorCode, Game, ServerError};

/// Default timeout waiting for Counter-Strike plugin to reply to a server command (2s).
pub const GAME_RESPONSE_TIMEOUT_MS: u64 = 2_000;

/// Error payload pushed when launching or communicating with Counter-Strike fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterStrikeErrorPayload {
    pub error_code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
}

/// Extended error payload pushed when watching a demo fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoErrorPayload {
    pub error_code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    pub demo_path: String,
}

/// Notifies clients that Counter-Strike is starting.
pub fn on_game_start(server: &WebSocketServer) {
    server.send_push_message(&Message::without_payload(
        ServerPushMessageName::StartingCounterStrike,
    ));
}

pub fn build_counter_strike_error_payload(error: &ServerError) -> CounterStrikeErrorPayload {
    let error_code = get_error_code_from_error(error);
    let game = error.game();
    CounterStrikeErrorPayload { error_code, game }
}

pub fn handle_counter_strike_error(
    server: &WebSocketServer,
    error: &ServerError,
) -> CounterStrikeErrorPayload {
    let payload = build_counter_strike_error_payload(error);
    if let Ok(msg) = Message::from_typed(ServerPushMessageName::CounterStrikeError, &payload) {
        server.send_push_message(&msg);
    }
    payload
}

pub fn handle_watch_demo_error(
    server: &WebSocketServer,
    error: &ServerError,
    demo_path: impl Into<String>,
) -> WatchDemoErrorPayload {
    let base = build_counter_strike_error_payload(error);
    let payload = WatchDemoErrorPayload {
        error_code: base.error_code,
        game: base.game,
        demo_path: demo_path.into(),
    };
    if let Ok(msg) = Message::from_typed(ServerPushMessageName::CounterStrikeError, &payload) {
        server.send_push_message(&msg);
    }
    payload
}

/// Sends a message to the connected Counter-Strike game process and waits up to `timeout`
/// (default `GAME_RESPONSE_TIMEOUT_MS`) for `response_message_name`.
pub fn send_message_to_game<F>(
    server: &WebSocketServer,
    message: &SendableGameMessage,
    response_message_name: GameClientMessageName,
    timeout: Duration,
    on_response: Option<F>,
) -> Result<(), ServerError>
where
    F: Fn(Option<Value>) + Send + Sync + 'static,
{
    if !server.is_game_connected() {
        return Err(ServerError::CounterStrikeNotConnected);
    }

    let (tx, rx) = mpsc::channel::<Option<Value>>();
    let tx = Arc::new(Mutex::new(Some(tx)));
    let callback = on_response.map(Arc::new);

    server.add_game_message_listener(response_message_name, move |data| {
        if let Some(cb) = &callback {
            cb(data.clone());
        }
        if let Ok(mut guard) = tx.lock()
            && let Some(sender) = guard.take()
        {
            let _ = sender.send(data);
        }
    });

    server.send_message_to_game_process(message);

    let received = rx.recv_timeout(timeout).is_ok();
    server.remove_game_event_listeners(response_message_name);

    if received {
        Ok(())
    } else {
        Err(ServerError::CounterStrikeNoResponse)
    }
}
