// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/capture-player-view-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-counter-strike-running-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-cs2-connected-to-server-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/start-counter-strike-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-demo-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-as-suspect-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-highlights-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-lowlights-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-rounds-handler.ts

use serde::{Deserialize, Serialize};

use super::error::{
    build_counter_strike_error_payload, build_watch_demo_error_payload, CounterStrikeErrorPayload,
    handle_error, HandlerResult, WatchDemoErrorPayload,
};
use super::runtime::HandlerRuntime;
use super::types::{
    CapturePlayerViewPayload, Game, Perspective, ServerPushMessage, ServerPushMessageName,
    StartCounterStrikeMode, TickCommand,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/capture-player-view-handler.ts
pub fn capture_player_view_handler(
    runtime: &mut impl HandlerRuntime,
    game: Game,
) -> HandlerResult<CapturePlayerViewPayload> {
    runtime
        .capture_player_view(game)
        .map_err(|err| handle_error(&err, "Error while capturing player view"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-counter-strike-running-handler.ts
pub fn is_counter_strike_running_handler(runtime: &impl HandlerRuntime) -> HandlerResult<bool> {
    runtime
        .is_counter_strike_running()
        .map_err(|err| handle_error(&err, "Error checking if Counter-Strike is running"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-cs2-connected-to-server-handler.ts
pub fn is_cs2_connected_to_server_handler(runtime: &impl HandlerRuntime) -> HandlerResult<bool> {
    Ok(runtime.is_game_connected())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/start-counter-strike-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartCounterStrikePayload {
    pub game: Game,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_launch_parameters: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<StartCounterStrikeMode>,
}

pub fn start_counter_strike_handler(
    runtime: &mut impl HandlerRuntime,
    payload: StartCounterStrikePayload,
) -> HandlerResult<Option<CounterStrikeErrorPayload>> {
    let mut started = false;
    let res = runtime.start_counter_strike(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_counter_strike_error_payload(&err);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-demo-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoPayload {
    pub demo_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_steam_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_tick: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub additional_arguments: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commands: Option<Vec<TickCommand>>,
}

pub fn watch_demo_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchDemoPayload,
) -> HandlerResult<Option<WatchDemoErrorPayload>> {
    let mut started = false;
    let res = runtime.watch_demo(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_watch_demo_error_payload(&err, payload.demo_path);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-as-suspect-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlayerAsSuspectPayload {
    pub demo_path: String,
    pub steam_id: String,
}

pub fn watch_player_as_suspect_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchPlayerAsSuspectPayload,
) -> HandlerResult<Option<WatchDemoErrorPayload>> {
    let mut started = false;
    let res = runtime.watch_player_as_suspect(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_watch_demo_error_payload(&err, payload.demo_path);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-highlights-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlayerHighlightsPayload {
    pub demo_path: String,
    pub steam_id: String,
    pub perspective: Perspective,
}

pub fn watch_player_highlights_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchPlayerHighlightsPayload,
) -> HandlerResult<Option<WatchDemoErrorPayload>> {
    let mut started = false;
    let res = runtime.watch_player_highlights(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_watch_demo_error_payload(&err, payload.demo_path);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-lowlights-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlayerLowlightsPayload {
    pub demo_path: String,
    pub steam_id: String,
    pub perspective: Perspective,
}

pub fn watch_player_lowlights_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchPlayerLowlightsPayload,
) -> HandlerResult<Option<WatchDemoErrorPayload>> {
    let mut started = false;
    let res = runtime.watch_player_lowlights(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_watch_demo_error_payload(&err, payload.demo_path);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-rounds-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchPlayerRoundsPayload {
    pub demo_path: String,
    pub steam_id: String,
}

pub fn watch_player_rounds_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchPlayerRoundsPayload,
) -> HandlerResult<Option<WatchDemoErrorPayload>> {
    let mut started = false;
    let res = runtime.watch_player_rounds(&payload, &mut || {
        started = true;
    });
    if started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::StartingCounterStrike,
        ));
    }
    match res {
        Ok(()) => Ok(None),
        Err(err) => {
            let err_payload = build_watch_demo_error_payload(&err, payload.demo_path);
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::CounterStrikeError,
                &err_payload,
            ));
            Ok(Some(err_payload))
        }
    }
}
