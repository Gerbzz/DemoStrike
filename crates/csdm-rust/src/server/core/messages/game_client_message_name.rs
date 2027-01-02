// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/game-client-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::super::types::CameraCoordinates;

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
    pub const ALL: [GameClientMessageName; 3] = [
        Self::Status,
        Self::CapturePlayerViewResult,
        Self::AddVideoSequence,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Status => "status",
            Self::CapturePlayerViewResult => "capture-player-view-result",
            Self::AddVideoSequence => "add-video-sequence",
        }
    }
}

impl fmt::Display for GameClientMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for GameClientMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown GameClientMessageName: {s}"))
    }
}

/// Player spectated when a video sequence was marked from the CS2 plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusedPlayer {
    pub steam_id: String,
    pub name: String,
}

/// A video sequence marked from the playback panel of the CS2 plugin, to add to the video page of the match.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameVideoSequencePayload {
    pub demo_path: String,
    /// Match checksum read from the timeline file written next to the demo; `None` if not analyzed yet.
    pub checksum: Option<String>,
    pub start_tick: u32,
    pub end_tick: u32,
    /// Player spectated when the sequence ended, `None` when observing a camera or bot without Steam ID.
    pub focused_player: Option<FocusedPlayer>,
}

/// Typed payload variants sent from the game process to the WebSocket server.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GameClientMessagePayload {
    Status(String),
    CapturePlayerViewResult(Option<CameraCoordinates>),
    AddVideoSequence(GameVideoSequencePayload),
}
