//! Self-contained domain types, errors, cross-domain actions, and pure helpers
//! for `ui/rest/part_7` (`ui/team`, `ui/search`, `ui/dialogs`, `ui/cache`, `ui/tags`).

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by pure-Rust selectors and actions in `ui/rest/part_7`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum UiRestPart7Error {
    #[error("team name is not a string")]
    MissingTeamName,
    #[error("team not defined")]
    TeamNotDefined,
    #[error("invalid ISO-8601 date string: {0}")]
    InvalidDate(String),
    #[error("search result variant does not match event {event:?}")]
    SearchResultEventMismatch { event: SearchEvent },
    #[error("dialog submission failed with code {code:?}: {message}")]
    DialogOperationFailed { code: ErrorCode, message: String },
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

/// Upstream `ErrorCode` subset relevant to team, search, dialogs, cache, and tags.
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
    TeamNotFound = 424,
    TeamsNotFound = 426,
    InvalidDemoPath = 505,
    ChecksumsMismatch = 506,
    SteamAccountNameTooLong = 2003,
    TagNameAlreadyTaken = 3000,
    TagNameTooShort = 3001,
    TagNameTooLong = 3002,
    InvalidTagColor = 3003,
    TagNotFound = 3004,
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
            424 => Some(Self::TeamNotFound),
            426 => Some(Self::TeamsNotFound),
            505 => Some(Self::InvalidDemoPath),
            506 => Some(Self::ChecksumsMismatch),
            2003 => Some(Self::SteamAccountNameTooLong),
            3000 => Some(Self::TagNameAlreadyTaken),
            3001 => Some(Self::TagNameTooShort),
            3002 => Some(Self::TagNameTooLong),
            3003 => Some(Self::InvalidTagColor),
            3004 => Some(Self::TagNotFound),
            _ => None,
        }
    }
}

/// Counter-Strike game identifier matching upstream `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[default]
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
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

/// Demo source filter string matching upstream `DemoSource`.
pub type DemoSource = String;
/// Demo type filter string matching upstream `DemoType`.
pub type DemoType = String;
/// Game mode filter string matching upstream `GameMode`.
pub type GameMode = String;
/// Weapon identifier string matching upstream `WeaponName`.
pub type WeaponName = String;
/// Economy classification string matching upstream `EconomyType`.
pub type EconomyType = String;
/// Round end reason matching upstream `RoundEndReason`.
pub type RoundEndReason = i32;

/// Weapon constants matching `@akiver/cs-demo-analyzer` `WeaponName`.
pub mod weapon_name {
    pub const KNIFE: &str = "Knife";
    pub const ZEUS: &str = "Zeus x27";
    pub const AK47: &str = "AK-47";
    pub const AUG: &str = "AUG";
    pub const AWP: &str = "AWP";
    pub const CZ75: &str = "CZ75 Auto";
    pub const DEAGLE: &str = "Desert Eagle";
    pub const DUAL_BERETTAS: &str = "Dual Berettas";
    pub const FAMAS: &str = "FAMAS";
    pub const FIVE_SEVEN: &str = "Five-SeveN";
    pub const G3SG1: &str = "G3SG1";
    pub const GALIL_AR: &str = "Galil AR";
    pub const GLOCK: &str = "Glock-18";
    pub const M249: &str = "M249";
    pub const M4A1: &str = "M4A1";
    pub const M4A4: &str = "M4A4";
    pub const MAG7: &str = "MAG-7";
    pub const MP5: &str = "MP5-SD";
    pub const MP7: &str = "MP7";
    pub const MAC10: &str = "MAC-10";
    pub const NEGEV: &str = "Negev";
    pub const NOVA: &str = "Nova";
    pub const P2000: &str = "P2000";
    pub const P250: &str = "P250";
    pub const P90: &str = "P90";
    pub const PP_BIZON: &str = "PP-Bizon";
    pub const REVOLVER: &str = "R8 Revolver";
    pub const SG553: &str = "SG 553";
    pub const SAWED_OFF: &str = "Sawed-Off";
    pub const SCAR20: &str = "SCAR-20";
    pub const SCOUT: &str = "SSG 08";
    pub const TEC9: &str = "Tec-9";
    pub const UMP45: &str = "UMP-45";
    pub const USP: &str = "USP-S";
    pub const XM1014: &str = "XM1014";
    pub const DECOY: &str = "Decoy Grenade";
    pub const FLASHBANG: &str = "Flashbang";
    pub const HE_GRENADE: &str = "HE Grenade";
    pub const INCENDIARY: &str = "Incendiary Grenade";
    pub const MOLOTOV: &str = "Molotov";
    pub const SMOKE: &str = "Smoke Grenade";
}

/// Button style variant matching upstream `ButtonVariant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ButtonVariant {
    #[default]
    Default,
    Primary,
    Danger,
}

/// Heatmap event matching upstream `HeatmapEvent`.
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

/// Radar level matching upstream `RadarLevel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RadarLevel {
    #[default]
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

/// Search event matching upstream `SearchEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum SearchEvent {
    #[serde(rename = "kills")]
    Kills,
    #[default]
    #[serde(rename = "five-kill")]
    FiveKill,
    #[serde(rename = "four-kill")]
    FourKill,
    #[serde(rename = "one-vs-five")]
    OneVsFive,
    #[serde(rename = "one-vs-four")]
    OneVsFour,
    #[serde(rename = "one-vs-three")]
    OneVsThree,
    #[serde(rename = "ninja-defuse")]
    NinjaDefuse,
    #[serde(rename = "round-start")]
    RoundStart,
}

impl SearchEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kills => "kills",
            Self::FiveKill => "five-kill",
            Self::FourKill => "four-kill",
            Self::OneVsFive => "one-vs-five",
            Self::OneVsFour => "one-vs-four",
            Self::OneVsThree => "one-vs-three",
            Self::NinjaDefuse => "ninja-defuse",
            Self::RoundStart => "round-start",
        }
    }
}

/// Tri-state filter matching upstream `TriStateFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TriStateFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

/// Route paths referenced by team tabs and navigation actions.
pub mod route_path {
    pub const TEAM_OVERVIEW: &str = "";
    pub const TEAM_MAPS: &str = "maps";
    pub const TEAM_HEATMAP: &str = "heatmap";
    pub const TEAM_PERFORMANCE: &str = "performance";
    pub const TEAM_MATCHES: &str = "matches";
}

/// Renderer client message names referenced by `ui_rest_part_7`.
pub mod renderer_client_message_name {
    pub const FETCH_TEAM: &str = "fetch-team";
    pub const FETCH_TEAM_HEATMAP_POINTS: &str = "fetch-team-heatmap-points";
    pub const SEARCH_EVENT: &str = "search-event";
    pub const SEARCH_MAPS: &str = "search-maps";
    pub const SEARCH_PLAYERS: &str = "search-players";
    pub const UPDATE_CHECKSUM_TAGS: &str = "update-checksum-tags";
    pub const UPDATE_STEAM_ACCOUNT_NAME: &str = "update-steam-account-name";
}

/// Toast notification model matching `useShowToast`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastMessage {
    pub id: Option<String>,
    pub kind: String,
    pub content: String,
}

/// Select option model matching `SelectOption<T>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption<T> {
    pub label: String,
    pub value: T,
}

/// Date range model matching `csdm/common/date/date-range.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DateRange {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

/// Tag entity matching `csdm/common/types/tag.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Player search result matching `csdm/common/types/search/player-result.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PlayerResult {
    pub steam_id: String,
    pub name: String,
}

/// Map metadata needed for team heatmap `thresholdZ` resolution.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MapInfo {
    pub name: String,
    pub game: Game,
    pub threshold_z: Option<f64>,
}

/// 2D heatmap point matching `csdm/common/types/point.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Team economy statistics matching `csdm/common/types/team-economy-stats.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamEconomyStats {
    pub team_name: String,
    pub pistol_count: u32,
    pub pistol_won_count: u32,
    pub pistol_lost_count: u32,
    pub pistol_won_as_ct_count: u32,
    pub pistol_lost_as_ct_count: u32,
    pub pistol_won_as_t_count: u32,
    pub pistol_lost_as_t_count: u32,
    pub eco_count: u32,
    pub eco_won_count: u32,
    pub eco_lost_count: u32,
    pub eco_won_as_ct_count: u32,
    pub eco_lost_as_ct_count: u32,
    pub eco_won_as_t_count: u32,
    pub eco_lost_as_t_count: u32,
    pub semi_count: u32,
    pub semi_won_count: u32,
    pub semi_lost_count: u32,
    pub semi_won_as_ct_count: u32,
    pub semi_lost_as_ct_count: u32,
    pub semi_won_as_t_count: u32,
    pub semi_lost_as_t_count: u32,
    pub force_buy_count: u32,
    pub force_buy_won_count: u32,
    pub force_buy_lost_count: u32,
    pub force_buy_won_as_ct_count: u32,
    pub force_buy_lost_as_ct_count: u32,
    pub force_buy_won_as_t_count: u32,
    pub force_buy_lost_as_t_count: u32,
    pub full_count: u32,
    pub full_won_count: u32,
    pub full_lost_count: u32,
    pub full_won_as_ct_count: u32,
    pub full_lost_as_ct_count: u32,
    pub full_won_as_t_count: u32,
    pub full_lost_as_t_count: u32,
}

/// Team match side statistics matching `csdm/common/types/team-match-side-stats.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamMatchSideStats {
    pub match_count: u32,
    pub match_count_started_as_t: u32,
    pub match_count_started_as_ct: u32,
    pub match_won_count_started_as_t: u32,
    pub match_won_count_started_as_ct: u32,
    pub match_tie_count_started_as_t: u32,
    pub match_tie_count_started_as_ct: u32,
}

/// Team bombs statistics matching `csdm/common/types/team-bombs-stats.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamBombsStats {
    pub plant_count: u32,
    pub plant_count_site_a: u32,
    pub plant_count_site_b: u32,
    pub rounds_won_due_to_bomb_explosion: u32,
    pub rounds_won_by_player_deaths: u32,
    pub rounds_lost_due_to_defusal: u32,
    pub rounds_lost_due_to_bomb_explosion: u32,
    pub rounds_won_due_to_defusal: u32,
    pub rounds_lost_due_to_player_deaths: u32,
}

/// Clutch event matching `csdm/common/types/clutch.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Clutch {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: u32,
    pub opponent_count: u32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: u32,
}

/// Last match entry matching `csdm/common/types/last-match.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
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

/// Map statistics matching `csdm/common/types/map-stats.ts`.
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

/// Match table player entry matching `MatchTablePlayer`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

/// Match table row matching `csdm/common/types/match-table.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MatchTable {
    pub checksum: String,
    pub game: Game,
    pub assist_count: u32,
    pub demo_file_path: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub collateral_kill_count: u32,
    pub name: String,
    pub map_name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub match_type: DemoType,
    pub client_name: String,
    pub duration: f64,
    pub tick_count: u64,
    pub tickrate: u32,
    pub frame_rate: f64,
    pub server_name: String,
    pub analyze_date: String,
    pub game_mode: GameMode,
    pub is_ranked: bool,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub date: String,
    pub banned_player_count: u32,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: u32,
    pub team_b_score: u32,
    pub five_kill_count: u32,
    pub four_kill_count: u32,
    pub three_kill_count: u32,
    pub hltv_rating_2: f64,
    pub players: Vec<MatchTablePlayer>,
}

/// Team profile aggregate matching `csdm/common/types/team-profile.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TeamProfile {
    pub name: String,
    pub assist_count: u32,
    pub average_damage_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_kills_per_round: f64,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub death_count: u32,
    pub five_kill_count: u32,
    pub four_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub hostage_rescued_count: u32,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kill_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub kill_death_ratio: f64,
    pub lost_match_count: u32,
    pub match_count: u32,
    pub one_kill_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub three_kill_count: u32,
    pub tied_match_count: u32,
    pub two_kill_count: u32,
    pub won_match_count: u32,
    pub clutches: Vec<Clutch>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTable>,
    pub economy_stats: TeamEconomyStats,
    pub side_stats: TeamMatchSideStats,
    pub bombs_stats: TeamBombsStats,
}

/// Team profile filter settings matching `defaultSettings.teamProfile` / `playerProfile`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamProfileSettings {
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub game_modes: Vec<GameMode>,
    pub demo_types: Vec<DemoType>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Team filters payload matching `csdm/node/database/team/team-filters.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TeamFilters {
    pub name: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub demo_types: Vec<DemoType>,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
}

/// Partial team filter overrides matching `Partial<TeamFilters>`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PartialTeamFilters {
    pub name: Option<String>,
    /// Outer `Option` tracks whether `startDate` was explicitly present in the patch object.
    pub start_date: Option<Option<String>>,
    /// Outer `Option` tracks whether `endDate` was explicitly present in the patch object.
    pub end_date: Option<Option<String>>,
    pub demo_sources: Option<Vec<DemoSource>>,
    pub games: Option<Vec<Game>>,
    pub demo_types: Option<Vec<DemoType>>,
    pub game_modes: Option<Vec<GameMode>>,
    pub tag_ids: Option<Vec<String>>,
    pub max_rounds: Option<Vec<u32>>,
}

/// Team heatmap filter payload matching `TeamHeatmapFilter`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TeamHeatmapFilter {
    pub demo_types: Vec<DemoType>,
    pub end_date: Option<String>,
    pub event: HeatmapEvent,
    pub game_modes: Vec<GameMode>,
    pub games: Vec<Game>,
    pub map_name: String,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub start_date: Option<String>,
    pub tag_ids: Vec<String>,
    pub team_name: String,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub players: Vec<PlayerResult>,
}

/// Partial team heatmap filter overrides matching `Partial<TeamHeatmapFilter>`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PartialTeamHeatmapFilter {
    pub map_name: Option<String>,
    pub event: Option<HeatmapEvent>,
    pub radar_level: Option<RadarLevel>,
    pub sides: Option<Vec<TeamNumber>>,
    pub players: Option<Vec<PlayerResult>>,
}

/// Kill event matching `csdm/common/types/kill.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Kill {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: u32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub killer_team_name: String,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_team_name: String,
    pub assister_steam_id: String,
    pub assister_name: String,
    pub is_headshot: bool,
    pub penetrated_objects: u32,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub time_to_kill: Option<f64>,
    pub weapon_name: WeaponName,
}

/// Search kill result matching `csdm/common/types/search/kill-result.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct KillResult {
    pub id: String,
    pub side: TeamNumber,
    pub tick: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub round_number: u32,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
    pub match_checksum: String,
    pub kills: Vec<Kill>,
    pub round_comment: String,
}

/// Search multi-kill result matching `csdm/common/types/search/multi-kill-result.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MultiKillResult {
    pub id: String,
    pub match_checksum: String,
    pub match_tickrate: u32,
    pub demo_path: String,
    pub game: Game,
    pub tick: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub round_number: u32,
    pub map_name: String,
    pub date: String,
    pub side: TeamNumber,
    pub kills: Vec<Kill>,
    pub round_comment: String,
}

/// Search clutch result matching `csdm/common/types/search/clutch-result.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ClutchResult {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: u32,
    pub opponent_count: u32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: u32,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub round_comment: String,
}

/// Search ninja defuse result matching `csdm/common/types/search/ninja-defuse-result.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct NinjaDefuseResult {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: u32,
    pub site: String,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: u32,
    pub t_alive_count: u32,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
    pub round_comment: String,
}

/// Search round result matching `csdm/common/types/search/round-result.ts`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct RoundResult {
    pub id: String,
    pub match_checksum: String,
    pub number: u32,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub end_officially_tick: i64,
    pub team_a_score: u32,
    pub team_b_score: u32,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_economy_type: EconomyType,
    pub team_b_economy_type: EconomyType,
    pub duration: f64,
    pub end_reason: RoundEndReason,
    pub winner_team_name: String,
    pub winner_side: TeamNumber,
    pub tag_ids: Vec<String>,
    pub comment: String,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
}

/// Union item representing any element of upstream `SearchResult`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SearchResultItem {
    Kill(KillResult),
    MultiKill(MultiKillResult),
    Clutch(ClutchResult),
    NinjaDefuse(NinjaDefuseResult),
    Round(RoundResult),
}

/// Cross-domain `round/commentUpdated` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundCommentUpdatedPayload {
    pub checksum: String,
    pub number: u32,
    pub comment: String,
}

/// Cross-domain `comment/commentUpdated` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentUpdatedPayload {
    pub checksum: String,
    pub comment: String,
}

/// Cross-domain `matches/deleteSuccess` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteMatchesSuccessPayload {
    pub deleted_checksums: Vec<String>,
}

/// Cross-domain `matches/matchesTypeUpdated` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchesTypeUpdatedPayload {
    pub checksums: Vec<String>,
    pub match_type: DemoType,
}

/// Cross-domain `demos/renamed` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoRenamedPayload {
    pub checksum: String,
    pub name: String,
}

/// Cross-domain `player/steamAccountNameUpdated` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccountNameUpdatedPayload {
    pub steam_id: String,
    pub name: String,
}

/// Exact port of `csdm/common/counter-strike/is-defuse-map-from-name.ts`.
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

/// Exact port of `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    let Some(places) = places.filter(|&p| p > 0) else {
        return (number + 0.5).floor();
    };

    let precision = 10_f64.powi(places as i32);
    ((number + f64::EPSILON) * precision + 0.5).floor() / precision
}

/// Exact port of `csdm/common/math/round-number-percentage.ts`.
pub fn round_number_percentage(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    round_number(number * 100.0, places)
}

/// Exact port of `csdm/common/array/are-arrays-values-the-same.ts`.
///
/// Mirrors JS semantics: same length and every value in `a` appears in `b`.
pub fn are_arrays_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().all(|value| b.contains(value))
}

/// Exact port of `formatDate` from `csdm/common/date/date-range.ts` (`fr-CA` -> `YYYY-MM-DD`).
pub fn format_date(date: Option<NaiveDate>) -> Option<String> {
    date.map(|d| format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day()))
}

/// Exact port of `isCounterStrikeStartable` from `ui/hooks/use-counter-strike.tsx`.
pub fn is_counter_strike_startable(game: Game, is_mac: bool) -> bool {
    if is_mac { game == Game::Csgo } else { true }
}

/// Matches `isCtrlOrCmdEvent` from `ui/keyboard/keyboard.ts`.
pub fn is_ctrl_or_cmd_event(ctrl_key: bool, meta_key: bool, is_mac: bool) -> bool {
    if is_mac { meta_key } else { ctrl_key }
}

/// Exact port of `lastArrayItem` from `csdm/common/array/last-array-item.ts`.
pub fn last_array_item<T>(items: &[T]) -> Option<&T> {
    items.last()
}
