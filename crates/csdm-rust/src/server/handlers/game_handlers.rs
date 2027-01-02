// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-handlers-mapping.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-process/add-video-sequence-handler.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{HandlerError, HandlerResult};
use super::runtime::HandlerRuntime;
use super::types::{ServerPushMessage, ServerPushMessageName};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-handlers-mapping.ts
/// Message names sent from the game process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameClientMessageName {
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "capture-player-view-result")]
    CapturePlayerViewResult,
    #[serde(rename = "add-video-sequence")]
    AddVideoSequence,
}

impl GameClientMessageName {
    pub fn from_wire_name(name: &str) -> Option<Self> {
        match name {
            "status" => Some(Self::Status),
            "capture-player-view-result" => Some(Self::CapturePlayerViewResult),
            "add-video-sequence" => Some(Self::AddVideoSequence),
            _ => None,
        }
    }

    pub const fn as_wire_name(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::CapturePlayerViewResult => "capture-player-view-result",
            Self::AddVideoSequence => "add-video-sequence",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusedPlayer {
    pub steam_id: String,
    pub name: String,
}

/// Payload sent by the CS2 playback panel plugin when marking a video sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVideoSequencePayload {
    pub demo_path: String,
    pub checksum: Option<String>,
    pub start_tick: i64,
    pub end_tick: i64,
    pub focused_player: Option<FocusedPlayer>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-process/add-video-sequence-handler.ts
pub fn add_video_sequence_handler(
    runtime: &mut impl HandlerRuntime,
    payload: GameVideoSequencePayload,
) -> HandlerResult<()> {
    runtime.send_push_message(ServerPushMessage::with_payload(
        ServerPushMessageName::AddVideoSequence,
        &payload,
    ));
    Ok(())
}

/// Dispatches a message sent from the Counter-Strike game process according to `gameHandlers`.
pub fn dispatch_game_message(
    runtime: &mut impl HandlerRuntime,
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<()> {
    match GameClientMessageName::from_wire_name(name) {
        Some(GameClientMessageName::AddVideoSequence) => {
            let req: GameVideoSequencePayload = serde_json::from_value(
                payload.unwrap_or(Value::Null),
            )
            .map_err(|e| HandlerError::InvalidPayload {
                message: name.to_string(),
                details: e.to_string(),
            })?;
            add_video_sequence_handler(runtime, req)
        }
        _ => Err(HandlerError::UnknownMessage(name.to_string())),
    }
}
