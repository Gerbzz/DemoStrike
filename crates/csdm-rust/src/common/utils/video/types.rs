//! Self-contained video sequence domain types used by `common/utils/video/*`.

use super::super::counter_strike::WeaponName;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerSequenceEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "rounds")]
    Rounds,
}

pub fn is_valid_player_sequence_event(value: &str) -> bool {
    matches!(value, "kills" | "deaths" | "rounds")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

pub fn is_valid_perspective(value: &str) -> bool {
    matches!(value, "player" | "enemy")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayerOptions {
    pub player_name: String,
    pub steam_id: String,
    pub show_kill: bool,
    pub highlight_kill: bool,
    pub is_voice_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraFocus {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraFocus {
    pub tick: i64,
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    pub number: u32,
    pub start_tick: i64,
    pub end_tick: i64,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub players_options: Vec<SequencePlayerOptions>,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<CustomCameraFocus>,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    pub death_notices_duration: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg: Option<String>,
}

/// Subset of `VideoSettings` used when building sequences.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSequenceSettings {
    pub show_only_death_notices: bool,
    pub death_notices_duration: f64,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub player_voices_enabled: bool,
}

impl Default for VideoSequenceSettings {
    fn default() -> Self {
        Self {
            show_only_death_notices: true,
            death_notices_duration: 5.0,
            show_x_ray: true,
            show_assists: true,
            record_audio: true,
            player_voices_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceMatchPlayer {
    pub steam_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceKill {
    pub tick: i64,
    pub round_number: u32,
    pub killer_steam_id: String,
    pub victim_steam_id: String,
    pub weapon_name: WeaponName,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceRound {
    pub number: u32,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceMatch {
    pub demo_file_path: String,
    pub tickrate: f64,
    pub tick_count: i64,
    pub players: Vec<SequenceMatchPlayer>,
    pub kills: Vec<SequenceKill>,
    pub rounds: Vec<SequenceRound>,
}
