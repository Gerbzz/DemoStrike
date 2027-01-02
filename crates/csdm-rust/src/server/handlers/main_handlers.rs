// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-handlers-mapping.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-counter-strike-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-minimized-mode-handler.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{
    build_counter_strike_error_payload, CounterStrikeErrorPayload, ErrorCode, HandlerError,
    HandlerResult, RuntimeError,
};
use super::renderer_counter_strike::StartCounterStrikePayload;
use super::runtime::HandlerRuntime;
use super::types::{Game, ServerPushMessage, ServerPushMessageName};

/// Retry interval used by `startMinimizedModeHandler` while waiting for PostgreSQL at startup.
pub const START_MINIMIZED_MODE_RETRY_INTERVAL_MS: u64 = 10_000;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-handlers-mapping.ts
/// Message names sent from the Electron main process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MainClientMessageName {
    #[serde(rename = "start-minimized-mode")]
    StartMinimizedMode,
    #[serde(rename = "start-counter-strike")]
    StartCounterStrike,
}

impl MainClientMessageName {
    pub const ALL: &'static [MainClientMessageName] =
        &[Self::StartMinimizedMode, Self::StartCounterStrike];

    pub fn from_wire_name(name: &str) -> Option<Self> {
        match name {
            "start-minimized-mode" => Some(Self::StartMinimizedMode),
            "start-counter-strike" => Some(Self::StartCounterStrike),
            _ => None,
        }
    }

    pub const fn as_wire_name(self) -> &'static str {
        match self {
            Self::StartMinimizedMode => "start-minimized-mode",
            Self::StartCounterStrike => "start-counter-strike",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-counter-strike-handler.ts
pub fn start_counter_strike_from_main_handler(
    runtime: &mut impl HandlerRuntime,
    game: Game,
) -> HandlerResult<Option<CounterStrikeErrorPayload>> {
    let mut run = || -> Result<(), RuntimeError> {
        if runtime.is_counter_strike_running()? {
            return Err(RuntimeError::coded_with_game(
                ErrorCode::CounterStrikeAlreadyRunning,
                game,
                "Counter-Strike is already running",
            ));
        }

        let use_hlae = runtime.playback_use_hlae()?;
        let mut started = false;
        if use_hlae {
            runtime.start_counter_strike_with_hlae(game, &mut || {
                started = true;
            })?;
        } else {
            let options = StartCounterStrikePayload {
                game,
                additional_launch_parameters: None,
                map: None,
                mode: None,
            };
            runtime.start_counter_strike(&options, &mut || {
                started = true;
            })?;
        }
        if started {
            runtime.send_push_message(ServerPushMessage::empty(
                ServerPushMessageName::StartingCounterStrike,
            ));
        }
        Ok(())
    };

    match run() {
        Ok(()) => Ok(None),
        Err(err) => {
            let payload = build_counter_strike_error_payload(&err);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &payload,
            ));
            Ok(Some(payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-minimized-mode-handler.ts
/// Attempts once to connect to the database and launch background tasks in minimized mode.
/// Returns `Ok(true)` once started, or `Ok(false)` if the database is not ready yet and the
/// caller should retry after `START_MINIMIZED_MODE_RETRY_INTERVAL_MS`.
pub fn try_start_minimized_mode_once(runtime: &mut impl HandlerRuntime) -> bool {
    if runtime.ensure_database_connection().is_ok() {
        runtime.start_background_tasks();
        true
    } else {
        false
    }
}

/// Runs `startMinimizedModeHandler` retrying up to `max_attempts` (defaulting to a single
/// immediate check when `max_attempts == 1`).
pub fn start_minimized_mode_handler(
    runtime: &mut impl HandlerRuntime,
    max_attempts: usize,
) -> HandlerResult<bool> {
    let attempts = max_attempts.max(1);
    for _ in 0..attempts {
        if try_start_minimized_mode_once(runtime) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Dispatches a message sent from the Electron main process according to `mainHandlers`.
pub fn dispatch_main_message(
    runtime: &mut impl HandlerRuntime,
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<Option<Value>> {
    let Some(msg) = MainClientMessageName::from_wire_name(name) else {
        return Err(HandlerError::UnknownMessage(name.to_string()));
    };

    match msg {
        MainClientMessageName::StartMinimizedMode => {
            let _ = start_minimized_mode_handler(runtime, 1)?;
            Ok(None)
        }
        MainClientMessageName::StartCounterStrike => {
            let game: Game =
                serde_json::from_value(payload.unwrap_or(Value::Null)).map_err(|e| {
                    HandlerError::InvalidPayload {
                        message: name.to_string(),
                        details: e.to_string(),
                    }
                })?;
            let result = start_counter_strike_from_main_handler(runtime, game)?;
            match result {
                Some(err_payload) => serde_json::to_value(err_payload)
                    .map(Some)
                    .map_err(|e| HandlerError::Message(e.to_string())),
                None => Ok(None),
            }
        }
    }
}
