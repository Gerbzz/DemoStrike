//! Self-contained domain types, errors, and pure helper functions for
//! `ui/player`, `ui/videos`, and `ui/xlsx` (shard `ui_rest_part_1`).

use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by pure-Rust selectors and operations in `ui/rest/part_1`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UiRestPart1Error {
    #[error("steamId is not a string")]
    MissingSteamId,
    #[error("player not defined")]
    PlayerNotDefined,
    #[error("unsupported chart axis: {0}")]
    UnsupportedAxis(String),
    #[error("unsupported video status: {0}")]
    UnsupportedVideoStatus(String),
    #[error("invalid ISO-8601 date string: {0}")]
    InvalidDate(String),
    #[error("unknown game: {0}")]
    UnknownGame(String),
}

/// Async loading status matching upstream `Status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Status {
    #[default]
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Subset of upstream `ErrorCode` numeric values used in player & video UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    #[default]
    UnknownError = 1,
    NetworkError = 2,
    RoundNotFound = 403,
    DemoNotFound = 404,
    MatchNotFound = 405,
    PlayerNotFound = 406,
    CounterStrikeExecutableNotFound = 407,
    UnsupportedGame = 420,
    GameError = 421,
    HlaeNotInstalled = 900,
    NoSequencesFound = 901,
    FfmpegNotInstalled = 902,
    FfmpegError = 903,
    VirtualDubNotInstalled = 904,
    VirtualDubError = 905,
}

impl ErrorCode {
    pub fn as_u16(self) -> u16 {
        self as u16
    }

    pub fn from_u16(code: u16) -> Option<Self> {
        match code {
            1 => Some(Self::UnknownError),
            2 => Some(Self::NetworkError),
            403 => Some(Self::RoundNotFound),
            404 => Some(Self::DemoNotFound),
            405 => Some(Self::MatchNotFound),
            406 => Some(Self::PlayerNotFound),
            407 => Some(Self::CounterStrikeExecutableNotFound),
            420 => Some(Self::UnsupportedGame),
            421 => Some(Self::GameError),
            900 => Some(Self::HlaeNotInstalled),
            901 => Some(Self::NoSequencesFound),
            902 => Some(Self::FfmpegNotInstalled),
            903 => Some(Self::FfmpegError),
            904 => Some(Self::VirtualDubNotInstalled),
            905 => Some(Self::VirtualDubError),
            _ => None,
        }
    }
}

/// CS game identifier matching upstream `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    CSGO,
    #[default]
    #[serde(rename = "CS2")]
    CS2,
    #[serde(rename = "CS2 LT")]
    CS2LT,
}

/// Exact port of `csdm/ui/shared/get-game-name.ts`.
pub fn get_game_name(game: Game) -> &'static str {
    match game {
        Game::CSGO => "CS:GO",
        Game::CS2 => "CS2",
        Game::CS2LT => "CS2 Limited Test",
    }
}

/// Exact port of `isCounterStrikeStartable` from `ui/hooks/use-counter-strike.tsx`.
pub fn is_counter_strike_startable(game: Game, is_mac: bool) -> bool {
    if is_mac {
        game == Game::CSGO
    } else {
        true
    }
}

/// Competitive matchmaking ranks (0 = Unknown .. 18 = Global Elite).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[repr(u8)]
pub enum CompetitiveRank {
    #[default]
    Unknown = 0,
    SilverI = 1,
    SilverII = 2,
    SilverIII = 3,
    SilverIV = 4,
    SilverElite = 5,
    SilverEliteMaster = 6,
    GoldNovaI = 7,
    GoldNovaII = 8,
    GoldNovaIII = 9,
    GoldNovaMaster = 10,
    MasterGuardianI = 11,
    MasterGuardianII = 12,
    MasterGuardianElite = 13,
    DistinguishedMasterGuardian = 14,
    LegendaryEagle = 15,
    LegendaryEagleMaster = 16,
    SupremeMasterFirstClass = 17,
    GlobalElite = 18,
}

impl CompetitiveRank {
    pub const ALL: [Self; 19] = [
        Self::Unknown,
        Self::SilverI,
        Self::SilverII,
        Self::SilverIII,
        Self::SilverIV,
        Self::SilverElite,
        Self::SilverEliteMaster,
        Self::GoldNovaI,
        Self::GoldNovaII,
        Self::GoldNovaIII,
        Self::GoldNovaMaster,
        Self::MasterGuardianI,
        Self::MasterGuardianII,
        Self::MasterGuardianElite,
        Self::DistinguishedMasterGuardian,
        Self::LegendaryEagle,
        Self::LegendaryEagleMaster,
        Self::SupremeMasterFirstClass,
        Self::GlobalElite,
    ];

    pub const KNOWN: [Self; 18] = [
        Self::SilverI,
        Self::SilverII,
        Self::SilverIII,
        Self::SilverIV,
        Self::SilverElite,
        Self::SilverEliteMaster,
        Self::GoldNovaI,
        Self::GoldNovaII,
        Self::GoldNovaIII,
        Self::GoldNovaMaster,
        Self::MasterGuardianI,
        Self::MasterGuardianII,
        Self::MasterGuardianElite,
        Self::DistinguishedMasterGuardian,
        Self::LegendaryEagle,
        Self::LegendaryEagleMaster,
        Self::SupremeMasterFirstClass,
        Self::GlobalElite,
    ];

    pub fn as_u32(self) -> u32 {
        self as u32
    }

    pub fn from_u32(value: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|rank| rank.as_u32() == value)
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Unknown => "Unranked",
            Self::SilverI => "Silver I",
            Self::SilverII => "Silver II",
            Self::SilverIII => "Silver III",
            Self::SilverIV => "Silver IV",
            Self::SilverElite => "Silver Elite",
            Self::SilverEliteMaster => "Silver Elite Master",
            Self::GoldNovaI => "Gold Nova I",
            Self::GoldNovaII => "Gold Nova II",
            Self::GoldNovaIII => "Gold Nova III",
            Self::GoldNovaMaster => "Gold Nova Master",
            Self::MasterGuardianI => "Master Guardian I",
            Self::MasterGuardianII => "Master Guardian II",
            Self::MasterGuardianElite => "Master Guardian Elite",
            Self::DistinguishedMasterGuardian => "Distinguished Master Guardian",
            Self::LegendaryEagle => "Legendary Eagle",
            Self::LegendaryEagleMaster => "Legendary Eagle Master",
            Self::SupremeMasterFirstClass => "Supreme Master First Class",
            Self::GlobalElite => "Global Elite",
        }
    }
}

/// Premier CS Rating (0 = unranked, or numeric rating e.g. 15000).
pub type PremierRank = u32;

/// Exact port of `csdm/ui/shared/get-premier-rank-tier.ts`.
pub fn get_premier_rank_tier(rank: PremierRank) -> u32 {
    let remapped = rank / 5_000;
    remapped.min(6)
}

/// Team side number matching upstream `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[repr(i32)]
pub enum TeamNumber {
    #[default]
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    CT = 3,
}

/// Demo source filter value.
pub type DemoSource = String;
/// Demo type filter value.
pub type DemoType = String;
/// Game mode filter value.
pub type GameMode = String;
/// Weapon identifier string matching upstream `WeaponName`.
pub type WeaponName = String;

/// Ranking filter enum matching `RankingFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RankingFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ranked")]
    Ranked,
    #[serde(rename = "unranked")]
    Unranked,
}

/// Economy ban status matching upstream `EconomyBan`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum EconomyBan {
    #[default]
    #[serde(rename = "none")]
    None,
    #[serde(rename = "probation")]
    Probation,
    #[serde(rename = "banned")]
    Banned,
}

impl EconomyBan {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Probation => "Probation",
            Self::Banned => "Banned",
        }
    }
}

/// Heatmap event type matching `HeatmapEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum HeatmapEvent {
    #[default]
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "shots")]
    Shots,
    #[serde(rename = "positions")]
    Positions,
    #[serde(rename = "heGrenade")]
    HeGrenade,
    #[serde(rename = "flashbang")]
    Flashbang,
    #[serde(rename = "smoke")]
    Smoke,
    #[serde(rename = "molotov")]
    Molotov,
    #[serde(rename = "decoy")]
    Decoy,
}

/// Radar level matching `RadarLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RadarLevel {
    #[default]
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

/// 2D point matching `csdm/common/types/point.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Spray trajectory point matching `SprayPoint`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SprayPoint {
    pub x: f64,
    pub y: f64,
}

/// Weapon average spray summary matching `WeaponAverageSpray`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponAverageSpray {
    pub game: Game,
    pub weapon_name: WeaponName,
    pub weapon: Vec<SprayPoint>,
    pub player: Vec<SprayPoint>,
    pub spray_count: usize,
    pub pull_down_ratio: f64,
    pub vertical_control: f64,
}

/// Per-match chart row matching `PlayerChartsData`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerChartsData {
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub clutch_won_percentage: f64,
    pub match_date: String,
}

/// Numeric chart field selector matching `PlayerChartDataField`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerChartDataField {
    #[serde(rename = "headshotPercentage")]
    HeadshotPercentage,
    #[serde(rename = "killDeathRatio")]
    KillDeathRatio,
    #[serde(rename = "averageDamagePerRound")]
    AverageDamagePerRound,
    #[serde(rename = "clutchWonPercentage")]
    ClutchWonPercentage,
}

impl PlayerChartsData {
    pub fn field_value(&self, field: PlayerChartDataField) -> f64 {
        match field {
            PlayerChartDataField::HeadshotPercentage => self.headshot_percentage,
            PlayerChartDataField::KillDeathRatio => self.kill_death_ratio,
            PlayerChartDataField::AverageDamagePerRound => self.average_damage_per_round,
            PlayerChartDataField::ClutchWonPercentage => self.clutch_won_percentage,
        }
    }
}

/// Competitive rank history point matching `CompetitiveRankHistory`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompetitiveRankHistory {
    pub match_date: String,
    pub old_rank: CompetitiveRank,
    pub rank: CompetitiveRank,
    pub win_count: u32,
}

/// Premier rank history point matching `PremierRankHistory`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PremierRankHistory {
    pub match_date: String,
    pub rank: PremierRank,
    pub win_count: u32,
}

/// Opening duels summary matching `PlayerOpeningDuelsStats`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlayerOpeningDuelsStats {
    pub success_percentage: f64,
    pub trade_percentage: f64,
    pub best_weapon: WeaponName,
}

/// Clutch record matching `Clutch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clutch {
    pub match_checksum: String,
    pub round_number: u32,
    pub opponent_count: u32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: u32,
}

/// Recent match summary matching `LastMatch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastMatch {
    pub checksum: String,
    pub game: Game,
    pub date: String,
    pub score_team_a: u32,
    pub score_team_b: u32,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}

/// Per-map stats matching `MapStats`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MapStats {
    pub map_name: String,
    pub match_count: u32,
    pub win_count: u32,
    pub lost_count: u32,
    pub tied_count: u32,
    pub round_count: u32,
    pub round_count_as_t: u32,
    pub round_count_as_ct: u32,
    pub round_win_count: u32,
    pub round_lost_count: u32,
    pub round_win_count_as_ct: u32,
    pub round_win_count_as_t: u32,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Minimal map metadata needed for player heatmap lookup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapDefinition {
    pub name: String,
    pub game: Game,
    pub threshold_z: Option<f64>,
}

/// Match row matching `MatchTable`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MatchTable {
    pub checksum: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub demo_file_path: String,
    pub share_code: String,
    pub demo_type: DemoType,
    pub source: DemoSource,
    pub game_mode: GameMode,
    pub date: String,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: u32,
    pub team_b_score: u32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub hltv_rating_2: f64,
}

/// Full player profile matching `PlayerProfile`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub match_count: u32,
    pub premier_rank: PremierRank,
    pub competitive_rank: CompetitiveRank,
    pub comment: String,
    pub lost_match_count: u32,
    pub tied_match_count: u32,
    pub won_match_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub damage_health: u32,
    pub damage_armor: u32,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub mvp_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_planted_count: u32,
    pub bomb_defused_count: u32,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub utility_damage: u32,
    pub trade_kill_count: u32,
    pub trade_death_count: u32,
    pub first_trade_kill_count: u32,
    pub first_trade_death_count: u32,
    pub one_kill_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub hostage_rescued_count: u32,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub wins_count: u32,
    pub last_ban_date: Option<String>,
    pub vac_ban_count: u32,
    pub game_ban_count: u32,
    pub is_community_banned: bool,
    pub economy_ban: EconomyBan,
    pub has_private_profile: bool,
    pub inspect_weapon_count: u32,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub death_while_inspecting_weapon_count: u32,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
    pub opening_duels_stats: PlayerOpeningDuelsStats,
    pub clutches: Vec<Clutch>,
    pub enemy_count_per_rank: BTreeMap<u32, u32>,
    pub competitive_rank_history: Vec<CompetitiveRankHistory>,
    pub premier_rank_history: Vec<PremierRankHistory>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTable>,
    pub charts_data: Vec<PlayerChartsData>,
    pub tag_ids: Vec<String>,
}

/// Filter settings matching `defaultSettings.playerProfile`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerProfileSettings {
    pub game_modes: Vec<GameMode>,
    pub games: Vec<Game>,
    pub demo_sources: Vec<DemoSource>,
    pub demo_types: Vec<DemoType>,
    pub ranking: RankingFilter,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Partial filter patch matching `Partial<MatchFilters>` in `use-fetch-player.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerMatchFiltersPatch {
    pub game_modes: Option<Vec<GameMode>>,
    pub games: Option<Vec<Game>>,
    pub demo_sources: Option<Vec<DemoSource>>,
    pub demo_types: Option<Vec<DemoType>>,
    pub ranking: Option<RankingFilter>,
    pub tag_ids: Option<Vec<String>>,
    pub max_rounds: Option<Vec<u32>>,
    /// Outer `Option`: whether field was explicitly present; inner `Option`: nullable date.
    pub start_date: Option<Option<String>>,
    /// Outer `Option`: whether field was explicitly present; inner `Option`: nullable date.
    pub end_date: Option<Option<String>>,
}

/// Request payload matching `FetchPlayerPayload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchPlayerPayload {
    pub steam_id: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub demo_types: Vec<DemoType>,
    pub ranking: RankingFilter,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
}

/// Heatmap query filter matching `PlayerHeatmapFilter`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerHeatmapFilter {
    pub steam_id: String,
    pub event: HeatmapEvent,
    pub games: Vec<Game>,
    pub map_name: String,
    pub demo_types: Vec<DemoType>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub game_modes: Vec<GameMode>,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub tag_ids: Vec<String>,
}

/// Partial heatmap query patch matching `Partial<PlayerHeatmapFilter>`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlayerHeatmapFilterPatch {
    pub event: Option<HeatmapEvent>,
    pub map_name: Option<String>,
    pub sides: Option<Vec<TeamNumber>>,
    pub radar_level: Option<RadarLevel>,
}

/// Video job status matching `VideoStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum VideoStatus {
    #[default]
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "recording")]
    Recording,
    #[serde(rename = "moving-files")]
    MovingFiles,
    #[serde(rename = "converting")]
    Converting,
    #[serde(rename = "concatenating")]
    Concatenating,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Encoder software matching `EncoderSoftware`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum EncoderSoftware {
    VirtualDub,
    #[default]
    FFmpeg,
}

/// Recording output mode matching `RecordingOutput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RecordingOutput {
    #[serde(rename = "images")]
    Images,
    #[serde(rename = "images-and-video")]
    ImagesAndVideo,
    #[default]
    #[serde(rename = "video")]
    Video,
}

/// Recording system matching `RecordingSystem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[default]
    #[serde(rename = "HLAE")]
    Hlae,
}

/// Player camera focus entry matching `PlayerCameraFocus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCameraFocus {
    pub tick: u32,
    pub player_steam_id: String,
    pub player_name: String,
}

/// Custom camera focus entry matching `CustomCameraFocus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomCameraFocus {
    pub tick: u32,
    pub name: String,
}

/// Video sequence matching `Sequence`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VideoSequence {
    pub number: u32,
    pub start_tick: u32,
    pub end_tick: u32,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<CustomCameraFocus>,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    pub death_notices_duration: u32,
    pub cfg: Option<String>,
}

/// Video job matching `Video`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Video {
    pub id: String,
    pub date: String,
    pub checksum: String,
    pub demo_path: String,
    pub map_name: String,
    pub game: Game,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub output_folder_path: String,
    pub sequences: Vec<VideoSequence>,
    pub output: String,
    pub status: VideoStatus,
    pub true_view: bool,
    pub error_code: Option<ErrorCode>,
    pub current_sequence: Option<u32>,
    pub current_sequence_position: Option<usize>,
}

/// Message descriptor mirroring Lingui's `MessageDescriptor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MessageDescriptor {
    pub context: &'static str,
    pub message: &'static str,
}

/// Player XLSX sheet names matching `PlayerSheetName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerSheetName {
    #[serde(rename = "general")]
    General,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "clutch")]
    Clutch,
    #[serde(rename = "maps")]
    Maps,
    #[serde(rename = "utility")]
    Utility,
    #[serde(rename = "economy")]
    Economy,
    #[serde(rename = "rounds")]
    Rounds,
}

impl PlayerSheetName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Clutch => "clutch",
            Self::Maps => "maps",
            Self::Utility => "utility",
            Self::Economy => "economy",
            Self::Rounds => "rounds",
        }
    }
}

/// Match XLSX sheet names matching `SheetName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SheetName {
    #[serde(rename = "general")]
    General,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "rounds")]
    Rounds,
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "weapons")]
    Weapons,
    #[serde(rename = "clutches")]
    Clutches,
    #[serde(rename = "utility")]
    Utility,
    #[serde(rename = "players-flashbang-matrix")]
    PlayersFlashbangMatrix,
}

impl SheetName {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Rounds => "rounds",
            Self::Kills => "kills",
            Self::Weapons => "weapons",
            Self::Clutches => "clutches",
            Self::Utility => "utility",
            Self::PlayersFlashbangMatrix => "players-flashbang-matrix",
        }
    }
}

/// Exact port of `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None | Some(0) => js_round(number),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            js_round((number + f64::EPSILON) * precision) / precision
        }
    }
}

/// JavaScript `Math.round` rounds half towards +infinity.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Exact port of `csdm/common/math/round-number-percentage.ts`.
pub fn round_number_percentage(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    round_number(number * 100.0, places)
}

/// Exact port of `csdm/common/counter-strike/is-defuse-map-from-name.ts`.
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

/// Exact port of `csdm/common/string/is-empty-string.ts` (`isBlankString`).
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|ch| !ch.is_whitespace())
}

/// Exact port of `csdm/common/array/are-arrays-values-the-same.ts`.
pub fn are_arrays_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().all(|value| b.contains(value))
}

/// Exact port of `buildPlayerPath` from `csdm/ui/routes-paths.ts`.
pub fn build_player_path(player_steam_id: &str) -> String {
    format!("/players/{player_steam_id}")
}

/// Exact port of `csdm/ui/shared/build-player-steam-profile-url.ts`.
pub fn build_player_steam_profile_url(steam_id: &str) -> String {
    format!("https://steamcommunity.com/profiles/{steam_id}")
}

/// Parse an ISO-8601 RFC3339 or `YYYY-MM-DD` date string into UTC `DateTime`.
pub fn parse_date_utc(date_str: &str) -> Result<DateTime<Utc>, UiRestPart1Error> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(naive) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        && let Some(ndt) = naive.and_hms_opt(0, 0, 0)
    {
        return Ok(Utc.from_utc_datetime(&ndt));
    }
    Err(UiRestPart1Error::InvalidDate(date_str.to_string()))
}

/// Port of `dateToUnixTimestamp(date)` (seconds, rounded to integer).
pub fn date_to_unix_timestamp(dt: DateTime<Utc>) -> i64 {
    js_round(dt.timestamp_millis() as f64 / 1000.0) as i64
}

/// Port of `getDateTimestampAtMidnight(date)` using UTC calendar date.
pub fn get_date_timestamp_at_midnight(dt: DateTime<Utc>) -> i64 {
    let midnight = Utc
        .with_ymd_and_hms(dt.year(), dt.month(), dt.day(), 0, 0, 0)
        .single()
        .unwrap_or(dt);
    midnight.timestamp()
}

/// Port of `getDateFirstDay(date)` using UTC calendar year/month.
pub fn get_date_first_day(dt: DateTime<Utc>) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(dt.year(), dt.month(), 1, 0, 0, 0)
        .single()
        .unwrap_or(dt)
}

/// Port of `getDateFirstMonth(date)` using UTC calendar year.
pub fn get_date_first_month(dt: DateTime<Utc>) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(dt.year(), 1, 1, 0, 0, 0)
        .single()
        .unwrap_or(dt)
}
