//! Shared pure-Rust view-model types and helpers for `ui/match` (part 2).
//!
//! All imports within this shard use `super::` relative paths so `part_2`
//! stays 100% self-contained with only `std`, `serde`, `serde_json`,
//! `thiserror`, and `chrono`.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

// ---------------------------------------------------------------------------
// Core enums
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    #[default]
    Cs2,
    #[serde(rename = "CS2LT")]
    Cs2Lt,
    #[serde(rename = "CS2D")]
    Cs2D,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum TeamNumber {
    #[default]
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum PlayerColor {
    Grey = -1,
    Blue = 0,
    Green = 1,
    Yellow = 2,
    Orange = 3,
    Purple = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EconomyType {
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "eco")]
    #[default]
    Eco,
    #[serde(rename = "semi")]
    Semi,
    #[serde(rename = "force-buy")]
    ForceBuy,
    #[serde(rename = "full")]
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum RoundEndReason {
    TargetBombed = 1,
    TerroristsEscaped = 3,
    CounterTerroristsStoppedEscape = 4,
    TerroristsStopped = 5,
    BombDefused = 7,
    CtWin = 8,
    TerroristWin = 9,
    Draw = 10,
    HostagesRescued = 11,
    TargetSaved = 12,
    HostagesNotRescued = 13,
    TerroristsNotEscaped = 14,
    GameStart = 16,
    TerroristsSurrender = 17,
    CounterTerroristsSurrender = 18,
    TerroristsPlanted = 19,
    CounterTerroristsReachedHostage = 20,
    #[default]
    Unknown = 0,
}

impl RoundEndReason {
    pub fn from_i32(value: i32) -> Self {
        match value {
            1 => Self::TargetBombed,
            3 => Self::TerroristsEscaped,
            4 => Self::CounterTerroristsStoppedEscape,
            5 => Self::TerroristsStopped,
            7 => Self::BombDefused,
            8 => Self::CtWin,
            9 => Self::TerroristWin,
            10 => Self::Draw,
            11 => Self::HostagesRescued,
            12 => Self::TargetSaved,
            13 => Self::HostagesNotRescued,
            14 => Self::TerroristsNotEscaped,
            16 => Self::GameStart,
            17 => Self::TerroristsSurrender,
            18 => Self::CounterTerroristsSurrender,
            19 => Self::TerroristsPlanted,
            20 => Self::CounterTerroristsReachedHostage,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EncoderSoftware {
    #[serde(rename = "FFmpeg")]
    #[default]
    FFmpeg,
    #[serde(rename = "VirtualDub")]
    VirtualDub,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum RecordingOutput {
    #[serde(rename = "video")]
    #[default]
    Video,
    #[serde(rename = "images")]
    Images,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum VideoContainer {
    #[serde(rename = "mp4")]
    #[default]
    Mp4,
    #[serde(rename = "mkv")]
    Mkv,
    #[serde(rename = "avi")]
    Avi,
    #[serde(rename = "mov")]
    Mov,
}

impl VideoContainer {
    pub const ALL: &'static [Self] = &[Self::Mp4, Self::Mkv, Self::Avi, Self::Mov];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Avi => "avi",
            Self::Mov => "mov",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Perspective {
    #[serde(rename = "player")]
    #[default]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PlayerSequenceEvent {
    #[serde(rename = "kills")]
    #[default]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "rounds")]
    Rounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DemoSource {
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "faceit")]
    Faceit,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "fiveeplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    GamersClub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ButtonVariant {
    #[default]
    Default,
    Primary,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ToastType {
    #[default]
    Info,
    Success,
    Error,
    Warning,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum CompetitiveRank {
    #[default]
    Unknown = 0,
    GlobalElite = 18,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    UnknownError,
    CounterStrikeExecutableNotFound,
    CounterStrikeAlreadyRunning,
    DemoNotFound,
    InvalidDemo,
    NoSequences,
    Custom(i32),
}

// ---------------------------------------------------------------------------
// Weapon / grenade constants
// ---------------------------------------------------------------------------

pub const GRENADE_NAMES: &[&str] = &[
    "Flashbang",
    "HE Grenade",
    "Smoke Grenade",
    "Decoy Grenade",
    "Molotov",
    "Incendiary",
];

pub const WEAPON_KNIFE: &str = "Knife";
pub const WEAPON_BOMB: &str = "C4";
pub const WEAPON_WORLD: &str = "World";
pub const GRENADE_FLASHBANG: &str = "Flashbang";
pub const GRENADE_HE: &str = "HE Grenade";
pub const GRENADE_SMOKE: &str = "Smoke Grenade";
pub const GRENADE_DECOY: &str = "Decoy Grenade";
pub const GRENADE_MOLOTOV: &str = "Molotov";
pub const GRENADE_INCENDIARY: &str = "Incendiary";

pub fn is_grenade(weapon_name: &str) -> bool {
    GRENADE_NAMES.contains(&weapon_name)
}

pub fn fires_bullets(weapon_name: &str) -> bool {
    !is_grenade(weapon_name) && weapon_name != WEAPON_BOMB && weapon_name != WEAPON_WORLD
}

// ---------------------------------------------------------------------------
// Match data models
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub name: String,
    pub score: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    #[serde(default)]
    pub color: Option<PlayerColor>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub last_ban_date: Option<String>,
    #[serde(default)]
    pub rank: i32,
    #[serde(default)]
    pub crosshair_share_code: Option<String>,
    #[serde(default)]
    pub score: i32,
    #[serde(default)]
    pub mvp_count: i32,
    #[serde(default)]
    pub kill_count: i32,
    #[serde(default)]
    pub assist_count: i32,
    #[serde(default)]
    pub death_count: i32,
    #[serde(default)]
    pub kill_death_ratio: f64,
    #[serde(default)]
    pub average_kills_per_round: f64,
    #[serde(default)]
    pub average_deaths_per_round: f64,
    #[serde(default)]
    pub damage_health: i32,
    #[serde(default)]
    pub average_damage_per_round: f64,
    #[serde(default)]
    pub utility_damage: i32,
    #[serde(default)]
    pub average_utility_damage_per_round: f64,
    #[serde(default)]
    pub kast: f64,
    #[serde(default)]
    pub average_time_to_damage: Option<f64>,
    #[serde(default)]
    pub average_time_to_kill: Option<f64>,
    #[serde(default)]
    pub headshot_count: i32,
    #[serde(default)]
    pub headshot_percentage: f64,
    #[serde(default)]
    pub hltv_rating: f64,
    #[serde(default)]
    pub hltv_rating2: f64,
    #[serde(default)]
    pub first_kill_count: i32,
    #[serde(default)]
    pub first_death_count: i32,
    #[serde(default)]
    pub trade_kill_count: i32,
    #[serde(default)]
    pub trade_death_count: i32,
    #[serde(default)]
    pub first_trade_kill_count: i32,
    #[serde(default)]
    pub first_trade_death_count: i32,
    #[serde(default)]
    pub wallbang_kill_count: i32,
    #[serde(default)]
    pub collateral_kill_count: i32,
    #[serde(default)]
    pub no_scope_kill_count: i32,
    #[serde(default)]
    pub bomb_planted_count: i32,
    #[serde(default)]
    pub bomb_defused_count: i32,
    #[serde(default)]
    pub hostage_rescued_count: i32,
    #[serde(default)]
    pub five_kill_count: i32,
    #[serde(default)]
    pub four_kill_count: i32,
    #[serde(default)]
    pub three_kill_count: i32,
    #[serde(default)]
    pub two_kill_count: i32,
    #[serde(default)]
    pub vs_five_won_count: i32,
    #[serde(default)]
    pub vs_four_won_count: i32,
    #[serde(default)]
    pub vs_three_won_count: i32,
    #[serde(default)]
    pub vs_two_won_count: i32,
    #[serde(default)]
    pub vs_one_won_count: i32,
    #[serde(default)]
    pub inspect_weapon_count: i32,
    #[serde(default)]
    pub death_while_inspecting_weapon_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub end_officially_tick: i64,
    pub duration: i64,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub winner_side: TeamNumber,
    pub winner_team_name: String,
    pub end_reason: i32,
    pub team_a_start_money: i32,
    pub team_b_start_money: i32,
    pub team_a_money_spent: i32,
    pub team_b_money_spent: i32,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
    pub team_a_economy_type: EconomyType,
    pub team_b_economy_type: EconomyType,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    pub id: i64,
    pub round_number: i32,
    pub tick: i64,
    #[serde(default)]
    pub killer_steam_id: Option<String>,
    #[serde(default)]
    pub killer_name: String,
    #[serde(default)]
    pub killer_side: TeamNumber,
    #[serde(default)]
    pub victim_steam_id: String,
    #[serde(default)]
    pub victim_name: String,
    #[serde(default)]
    pub victim_side: TeamNumber,
    #[serde(default)]
    pub weapon_name: String,
    #[serde(default)]
    pub is_headshot: bool,
    #[serde(default)]
    pub is_killer_airborne: bool,
    #[serde(default)]
    pub is_killer_blinded: bool,
    #[serde(default)]
    pub is_victim_blinded: bool,
    #[serde(default)]
    pub is_trade_kill: bool,
    #[serde(default)]
    pub is_trade_death: bool,
    #[serde(default)]
    pub time_to_kill: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    pub round_number: i32,
    pub tick: i64,
    #[serde(default)]
    pub attacker_steam_id: String,
    #[serde(default)]
    pub attacker_side: TeamNumber,
    #[serde(default)]
    pub victim_steam_id: String,
    #[serde(default)]
    pub victim_side: TeamNumber,
    #[serde(default)]
    pub victim_team_name: String,
    #[serde(default)]
    pub weapon_name: String,
    #[serde(default)]
    pub health_damage: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub round_number: i32,
    pub tick: i64,
    #[serde(default)]
    pub player_steam_id: String,
    #[serde(default)]
    pub weapon_name: String,
    #[serde(default)]
    pub fire_mode: i32,
    #[serde(default)]
    pub is_player_controlling_bot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    pub round_number: i32,
    pub tick: i64,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub side: TeamNumber,
    pub opponent_count: i32,
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BombPlanted {
    pub round_number: i32,
    pub planter_steam_id: String,
    #[serde(default)]
    pub is_planter_controlling_bot: bool,
    #[serde(default)]
    pub site: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BombDefused {
    pub round_number: i32,
    pub defuser_steam_id: String,
    #[serde(default)]
    pub is_defuser_controlling_bot: bool,
    #[serde(default)]
    pub site: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BombExploded {
    pub round_number: i32,
    #[serde(default)]
    pub site: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HostageRescued {
    pub round_number: i32,
    pub player_steam_id: String,
    #[serde(default)]
    pub is_player_controlling_bot: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChickenDeath {
    pub round_number: i32,
    pub killer_steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEconomy {
    pub round_number: i32,
    pub player_steam_id: String,
    pub start_money: i32,
    pub money_spent: i32,
    pub equipment_value: i32,
    #[serde(rename = "type")]
    pub economy_type: EconomyType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MapInfo {
    pub name: String,
    pub game: Game,
    #[serde(default)]
    pub thumbnail_src: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchData {
    pub checksum: String,
    pub game: Game,
    pub demo_file_path: String,
    pub map_name: String,
    pub name: String,
    #[serde(default)]
    pub client_name: String,
    #[serde(default)]
    pub server_name: String,
    pub source: DemoSource,
    pub date: String,
    pub duration: f64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub team_a: Team,
    pub team_b: Team,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub players: Vec<MatchPlayer>,
    #[serde(default)]
    pub rounds: Vec<Round>,
    #[serde(default)]
    pub kills: Vec<Kill>,
    #[serde(default)]
    pub damages: Vec<Damage>,
    #[serde(default)]
    pub shots: Vec<Shot>,
    #[serde(default)]
    pub clutches: Vec<Clutch>,
    #[serde(default)]
    pub bombs_planted: Vec<BombPlanted>,
    #[serde(default)]
    pub bombs_defused: Vec<BombDefused>,
    #[serde(default)]
    pub bombs_exploded: Vec<BombExploded>,
    #[serde(default)]
    pub hostages_rescued: Vec<HostageRescued>,
    #[serde(default)]
    pub chicken_deaths: Vec<ChickenDeath>,
    #[serde(default)]
    pub players_economies: Vec<PlayerEconomy>,
}

// ---------------------------------------------------------------------------
// Video settings and payloads
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_codec: String,
    pub video_codec: String,
    pub video_container: VideoContainer,
    pub audio_bitrate: u32,
    pub constant_rate_factor: i32,
    pub input_parameters: String,
    pub output_parameters: String,
    pub custom_location_enabled: bool,
}

impl Default for FfmpegSettings {
    fn default() -> Self {
        Self {
            audio_codec: "libmp3lame".to_string(),
            video_codec: "libx264".to_string(),
            video_container: VideoContainer::Mp4,
            audio_bitrate: 256,
            constant_rate_factor: 23,
            input_parameters: String::new(),
            output_parameters: String::new(),
            custom_location_enabled: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSettings {
    pub custom_location_enabled: bool,
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
    pub parameters: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub encoder_software: EncoderSoftware,
    pub recording_output: RecordingOutput,
    pub close_game_after_recording: bool,
    pub concatenate_sequences: bool,
    pub framerate: i32,
    pub height: i32,
    pub player_voices_enabled: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub hlae_settings: HlaeSettings,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            encoder_software: EncoderSoftware::FFmpeg,
            recording_output: RecordingOutput::Video,
            close_game_after_recording: false,
            concatenate_sequences: false,
            framerate: 60,
            height: 720,
            player_voices_enabled: false,
            ffmpeg_settings: FfmpegSettings::default(),
            hlae_settings: HlaeSettings::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoSequence {
    pub number: i32,
    pub start_tick: i64,
    pub end_tick: i64,
    #[serde(default)]
    pub player_focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSequencesOptions {
    pub event: PlayerSequenceEvent,
    pub steam_ids: Vec<String>,
    pub rounds: Vec<i32>,
    pub perspective: Perspective,
    pub weapons: Vec<String>,
    pub start_seconds_before_event: i32,
    pub end_seconds_after_event: i32,
    pub preserve_existing_sequences: bool,
    pub voice_steam_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayersEventPayload {
    pub match_checksum: String,
    pub steam_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perspective: Option<Perspective>,
    pub rounds: Vec<i32>,
    #[serde(default)]
    pub weapons: Vec<String>,
    pub settings: VideoSettings,
    pub start_seconds_before_event: i32,
    pub end_seconds_after_event: i32,
    pub preserve_existing_sequences: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_steam_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddVideoPayload {
    pub settings: VideoSettings,
    pub checksum: String,
    pub game: Game,
    pub tickrate: f64,
    pub demo_path: String,
    pub map_name: String,
    pub sequences: Vec<VideoSequence>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoundCommentPayload {
    pub checksum: String,
    pub number: i32,
    pub comment: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoundTagsPayload {
    pub checksum: String,
    pub round_number: i32,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastMessage {
    pub id: String,
    pub toast_type: ToastType,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CrosshairDecodeError {
    #[error("Invalid crosshair share code")]
    InvalidCrosshairShareCode,
    #[error("An error occurred")]
    Other(String),
}

/// Summary point for weapon spray visualizations.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SprayPoint {
    pub x: f64,
    pub y: f64,
}

/// Average spray descriptor passed to `WeaponSprayCard`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAverageSpray {
    pub game: Game,
    pub weapon_name: String,
    pub weapon: Vec<SprayPoint>,
    pub player: Vec<SprayPoint>,
    pub spray_count: usize,
}

/// Shared keyboard event descriptor used by keyboard navigation handlers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyboardEventInput<'a> {
    pub key: &'a str,
    pub shift_key: bool,
    pub alt_key: bool,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub is_editable_target: bool,
}

impl<'a> KeyboardEventInput<'a> {
    pub fn has_modifier_key(&self) -> bool {
        self.shift_key || self.alt_key || self.ctrl_key || self.meta_key
    }
}

// ---------------------------------------------------------------------------
// Shared pure math, formatting, and routing helpers
// ---------------------------------------------------------------------------

/// Mirrors JavaScript `Math.round(value * factor) / factor`.
pub fn round_number(value: f64, precision: u32) -> f64 {
    let factor = 10_f64.powi(precision as i32);
    let rounded = (value * factor + 0.5).floor() / factor;
    if rounded == 0.0 {
        0.0
    } else {
        rounded
    }
}

/// Mirrors `roundNumberPercentage(ratio)` (`roundNumber(ratio * 100, 1)`).
pub fn round_number_percentage(ratio: f64) -> f64 {
    round_number(ratio * 100.0, 1)
}

pub fn get_mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

pub fn sum_by_i32<T>(items: &[T], f: impl Fn(&T) -> i32) -> i32 {
    items.iter().map(f).sum()
}

pub fn unique_strings(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for v in values {
        if seen.insert(v.clone()) {
            out.push(v);
        }
    }
    out
}

pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    !map_name.starts_with("cs_")
}

pub fn is_counter_strike_startable(game: Game) -> bool {
    matches!(game, Game::Csgo | Game::Cs2)
}

pub fn is_video_generation_available(game: Game) -> bool {
    matches!(game, Game::Csgo | Game::Cs2)
}

pub fn get_team_color(side: TeamNumber) -> &'static str {
    match side {
        TeamNumber::Ct => "var(--color-ct)",
        TeamNumber::T => "var(--color-terro)",
        _ => "var(--color-gray-500)",
    }
}

pub fn get_team_score_class_name(team_score: i32, opposite_score: i32) -> &'static str {
    if team_score > opposite_score {
        "text-green-700"
    } else if team_score < opposite_score {
        "text-red-700"
    } else {
        "text-gray-900"
    }
}

pub fn format_milliseconds_to_timer(duration_ms: i64) -> String {
    let total_seconds = (duration_ms.max(0)) / 1000;
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}:{seconds:02}")
}

pub fn format_seconds_to_minutes(duration_seconds: f64) -> String {
    let total_seconds = duration_seconds.max(0.0).round() as i64;
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes}m {seconds:02}s")
}

pub fn format_utc_date(iso_date: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso_date) {
        return dt.with_timezone(&Utc).format("%Y-%m-%d %H:%M UTC").to_string();
    }
    iso_date.to_string()
}

pub fn format_time_to_damage(milliseconds: Option<f64>, show_unit: bool) -> String {
    match milliseconds {
        None => "-".to_string(),
        Some(ms) => {
            let rounded = ms.round() as i64;
            if show_unit {
                format!("{rounded} ms")
            } else {
                rounded.to_string()
            }
        }
    }
}

pub fn format_money(amount: i32) -> String {
    format!("${amount}")
}

pub fn translate_economy_type(economy_type: EconomyType) -> &'static str {
    match economy_type {
        EconomyType::Pistol => "Pistol",
        EconomyType::Eco => "Eco",
        EconomyType::Semi => "Semi",
        EconomyType::ForceBuy => "Force buy",
        EconomyType::Full => "Full",
    }
}

pub fn get_demo_source_name(source: DemoSource) -> &'static str {
    match source {
        DemoSource::Valve => "Valve",
        DemoSource::Faceit => "FACEIT",
        DemoSource::Esea => "ESEA",
        DemoSource::Cevo => "CEVO",
        DemoSource::Challengermode => "Challengermode",
        DemoSource::Popflash => "Popflash",
        DemoSource::Ebot => "eBot",
        DemoSource::Esl => "ESL",
        DemoSource::Esportal => "Esportal",
        DemoSource::Fastcup => "FASTCUP",
        DemoSource::FiveEPlay => "5EPlay",
        DemoSource::GamersClub => "Gamers Club",
        DemoSource::MatchZy => "MatchZy",
        DemoSource::PerfectWorld => "Perfect World",
        DemoSource::Renown => "Renown",
        DemoSource::Unknown => "Unknown",
    }
}

pub fn get_playback_error_message(error_code: ErrorCode, game: Game) -> String {
    match error_code {
        ErrorCode::CounterStrikeExecutableNotFound => match game {
            Game::Csgo => "Counter-Strike: Global Offensive executable not found.".to_string(),
            _ => "Counter-Strike 2 executable not found.".to_string(),
        },
        ErrorCode::CounterStrikeAlreadyRunning => "Counter-Strike is already running.".to_string(),
        ErrorCode::DemoNotFound => "Demo file not found.".to_string(),
        ErrorCode::InvalidDemo => "Invalid demo file.".to_string(),
        ErrorCode::NoSequences => "No video sequences defined.".to_string(),
        ErrorCode::UnknownError | ErrorCode::Custom(_) => "An error occurred.".to_string(),
    }
}

pub fn build_match_player_path(checksum: &str, steam_id: &str) -> String {
    format!("/matches/{checksum}/players/{steam_id}")
}

pub fn build_match_round_path(checksum: &str, round_number: i32) -> String {
    format!("/matches/{checksum}/rounds/{round_number}")
}

pub fn build_match_rounds_path(checksum: &str) -> String {
    format!("/matches/{checksum}/rounds")
}

pub fn build_match_video_path(checksum: &str) -> String {
    format!("/matches/{checksum}/video")
}

pub fn build_player_path(steam_id: &str) -> String {
    format!("/players/{steam_id}")
}

pub fn build_player_steam_profile_url(steam_id: &str) -> String {
    format!("https://steamcommunity.com/profiles/{steam_id}")
}

pub const ROUTE_VIDEOS: &str = "/videos";
