//! Shared self-contained domain types and pure helpers used by `ui_rest_part_3`.
//!
//! No dependencies outside `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

/// Error type for `ui_rest_part_3` operations.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum Part3Error {
    #[error("useMatchesTable must be used within a MatchesTableContext.Provider")]
    MissingMatchesTableContext,
    #[error("Demo not defined in state")]
    DemoNotDefined,
    #[error("No player selected")]
    NoPlayerSelected,
    #[error("Current demo path not found")]
    CurrentDemoPathNotFound,
    #[error("WebSocket JSON error: {0}")]
    JsonError(String),
}

/// Port of upstream `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

/// Port of upstream `csdm/common/types/ranking-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RankingFilter {
    #[default]
    All,
    Ranked,
    Unranked,
}

/// Port of upstream `csdm/common/types/theme-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    #[default]
    Dark,
    Light,
}

/// Port of upstream `csdm/node/settings/table/table-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TableName {
    #[serde(rename = "analyses")]
    Analyses,
    #[serde(rename = "demos")]
    Demos,
    #[serde(rename = "matches")]
    Matches,
    #[serde(rename = "match-scoreboard")]
    MatchScoreboard,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "teams")]
    Teams,
}

impl TableName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Analyses => "analyses",
            Self::Demos => "demos",
            Self::Matches => "matches",
            Self::MatchScoreboard => "match-scoreboard",
            Self::Players => "players",
            Self::Teams => "teams",
        }
    }
}

/// Counter-Strike game identifier matching upstream `Game`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[default]
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2LT")]
    Cs2Lt,
}

/// Demo source matching upstream `DemoSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DemoSource {
    Challengermode,
    Ebot,
    Esea,
    Esl,
    Esplay,
    Esportal,
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    Popflash,
    Pracc,
    Renown,
    #[default]
    Valve,
    Xplay,
    Unknown,
}

/// Demo type matching upstream `DemoType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum DemoType {
    #[default]
    GOTV,
    POV,
}

/// Game mode matching upstream `GameMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GameMode {
    #[default]
    #[serde(rename = "competitive")]
    Competitive,
    #[serde(rename = "scrimcomp2v2")]
    Wingman,
    #[serde(rename = "casual")]
    Casual,
    #[serde(rename = "premier")]
    Premier,
    #[serde(rename = "deathmatch")]
    Deathmatch,
    #[serde(rename = "other")]
    Other,
}

/// Team number matching upstream `TeamNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum TeamNumber {
    #[default]
    Unassigned = 0,
    Spectator = 1,
    Terrorist = 2,
    CounterTerrorist = 3,
}

/// Download status matching upstream `DownloadStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadStatus {
    #[default]
    NotDownloaded,
    Downloading,
    Downloaded,
    Expired,
    Error,
}

/// Numeric error code matching upstream `csdm/common/error-code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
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
    DuplicateTeamName = 507,
}

impl ErrorCode {
    pub const fn as_u16(self) -> u16 {
        self as u16
    }

    pub const fn from_u16(code: u16) -> Option<Self> {
        match code {
            1 => Some(Self::UnknownError),
            2 => Some(Self::NetworkError),
            403 => Some(Self::RoundNotFound),
            404 => Some(Self::DemoNotFound),
            405 => Some(Self::MatchNotFound),
            406 => Some(Self::PlayerNotFound),
            424 => Some(Self::TeamNotFound),
            426 => Some(Self::TeamsNotFound),
            507 => Some(Self::DuplicateTeamName),
            _ => None,
        }
    }
}

/// Mirrors `SupportedDemoSourcesPerGame` from `csdm/common/counter-strike/supported-demo-sources`.
pub fn supported_demo_sources_per_game(game: Game) -> &'static [DemoSource] {
    match game {
        Game::Csgo => &[
            DemoSource::Challengermode,
            DemoSource::Ebot,
            DemoSource::Esea,
            DemoSource::Esl,
            DemoSource::Esportal,
            DemoSource::FaceIt,
            DemoSource::Fastcup,
            DemoSource::FiveEPlay,
            DemoSource::PerfectWorld,
            DemoSource::Popflash,
            DemoSource::Valve,
        ],
        Game::Cs2 => &[
            DemoSource::Challengermode,
            DemoSource::Ebot,
            DemoSource::Esl,
            DemoSource::Esplay,
            DemoSource::Esportal,
            DemoSource::Esportligaen,
            DemoSource::FaceIt,
            DemoSource::Fastcup,
            DemoSource::FiveEPlay,
            DemoSource::MatchZy,
            DemoSource::PerfectWorld,
            DemoSource::Pracc,
            DemoSource::Renown,
            DemoSource::Valve,
            DemoSource::Xplay,
        ],
        Game::Cs2Lt => &[
            DemoSource::Challengermode,
            DemoSource::FaceIt,
            DemoSource::Valve,
        ],
    }
}

pub fn is_demo_source_supported(game: Game, source: DemoSource) -> bool {
    supported_demo_sources_per_game(game).contains(&source)
}

/// Mirrors `isCounterStrikeStartable` from `csdm/ui/hooks/use-counter-strike`.
pub const fn is_counter_strike_startable(game: Game, is_mac: bool) -> bool {
    if is_mac {
        matches!(game, Game::Csgo)
    } else {
        true
    }
}

/// Port of upstream `ValveMatchResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ValveMatchResult {
    #[default]
    Tied = 0,
    TWon = 1,
    CtWon = 2,
}

/// Port of upstream `ValvePlayerRound`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: u32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub headshot_count: u32,
    pub mvp_count: u32,
    pub has_won: bool,
    pub team_number: TeamNumber,
}

/// Port of upstream `ValvePlayer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayer {
    pub start_match_team_number: TeamNumber,
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub score: i32,
    pub mvp: u32,
    pub headshot_count: u32,
    pub rounds: Vec<ValvePlayerRound>,
}

/// Port of upstream `ValveMatch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: u32,
    #[serde(rename = "scoreTeamStartedCT")]
    pub score_team_started_ct: u32,
    pub score_team_started_t: u32,
    pub result: ValveMatchResult,
    #[serde(rename = "teamNameStartedCT")]
    pub team_name_started_ct: String,
    pub team_name_started_t: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    pub protobuf_bytes: Vec<u8>,
}

/// Port of upstream `Demo` from `csdm/common/types/demo`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: String,
    pub network_protocol: i32,
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: u32,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    pub valve_match: Option<ValveMatch>,
    pub analyze_date: Option<String>,
}

/// Port of upstream `MatchTablePlayer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

/// Port of upstream `MatchTable` from `csdm/common/types/match-table`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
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
    pub demo_type: DemoType,
    pub client_name: String,
    pub duration: f64,
    pub tick_count: u32,
    pub tickrate: f64,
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
    #[serde(rename = "teamAName")]
    pub team_a_name: String,
    #[serde(rename = "teamBName")]
    pub team_b_name: String,
    #[serde(rename = "teamAScore")]
    pub team_a_score: i32,
    #[serde(rename = "teamBScore")]
    pub team_b_score: i32,
    pub five_kill_count: u32,
    pub four_kill_count: u32,
    pub three_kill_count: u32,
    pub hltv_rating2: f64,
    pub players: Vec<MatchTablePlayer>,
}

/// Matches filter settings matching `defaultSettings.matches`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MatchesSettings {
    pub game_modes: Vec<GameMode>,
    pub demo_types: Vec<DemoType>,
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub ranking: RankingFilter,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

pub fn default_matches_settings() -> MatchesSettings {
    MatchesSettings {
        game_modes: Vec::new(),
        demo_types: Vec::new(),
        demo_sources: Vec::new(),
        games: Vec::new(),
        ranking: RankingFilter::All,
        tag_ids: Vec::new(),
        max_rounds: Vec::new(),
        start_date: None,
        end_date: None,
    }
}

/// Port of `FetchMatchesTablePayload` (`MatchFilters`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FetchMatchesTablePayload {
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub game_modes: Vec<GameMode>,
    pub demo_types: Vec<DemoType>,
    pub ranking: RankingFilter,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Pair of updated team names for a match checksum.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TeamNames {
    pub team_name_a: String,
    pub team_name_b: String,
}

/// Port of `MatchesTeamNamesUpdatedPayload` (`TeamNamesPerChecksum`).
pub type TeamNamesPerChecksum = BTreeMap<String, TeamNames>;

/// Minimal analysis payload referenced by `demosAddedToAnalyses`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisRef {
    pub demo_checksum: String,
}

/// Minimal match-insert payload referenced by `demoReducer` (`insertMatchSuccess`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct InsertedMatchPatch {
    pub checksum: String,
    pub analyze_date: Option<String>,
    pub comment: Option<String>,
    pub name: Option<String>,
    pub source: Option<DemoSource>,
    #[serde(rename = "type")]
    pub demo_type: Option<DemoType>,
    pub tag_ids: Option<Vec<String>>,
    pub share_code: Option<String>,
}

/// Shared WebSocket server message names from `csdm/server/messages/shared-server-message-name`.
pub const SHARED_MSG_REPLY: &str = "reply";
pub const SHARED_MSG_REPLY_ERROR: &str = "reply-error";
pub const SHARED_MSG_NEW_BANNED_ACCOUNTS: &str = "new-banned-accounts";
pub const SHARED_MSG_NEW_BANNED_ACCOUNTS_ERROR: &str = "new-banned-accounts-error";

/// Renderer client message names referenced by `ui_rest_part_3`.
pub const MSG_FETCH_MATCHES_TABLE: &str = "fetch-matches-table";
pub const MSG_UPDATE_MATCHES_TEAM_NAMES: &str = "update-matches-team-names";
pub const MSG_ABORT_CURRENT_TASK: &str = "abort-current-task";
pub const MSG_LOAD_DEMO_BY_PATH: &str = "load-demo-by-path";
pub const MSG_RENAME_DEMO: &str = "rename-demo";

/// Server push message names referenced by `ui_rest_part_3`.
pub const PUSH_TEAM_NAMES_UPDATED: &str = "team-names-updated";

/// Port of upstream `DateRange` from `csdm/common/date/date-range`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DateRange {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

/// Mirrors `formatDate` from `csdm/common/date/date-range` (`fr-CA` -> `YYYY-MM-DD`).
pub fn format_date_range_endpoint(date: Option<NaiveDate>) -> Option<String> {
    date.map(|d| d.format("%Y-%m-%d").to_string())
}

/// Mirrors `roundNumber` from `csdm/common/math/round-number`.
pub fn round_number(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None => number.round(),
        Some(p) if p <= 0 => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Mirrors `isBlankString` from `csdm/common/string/is-empty-string` (`!/\S/.test(value)`).
pub fn is_blank_string(value: &str) -> bool {
    value.chars().all(char::is_whitespace)
}

/// Mirrors `areArraysValuesTheSame` from `csdm/common/array/are-arrays-values-the-same`.
pub fn are_arrays_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().all(|value| b.contains(value))
}

/// Mirrors `uniqueArray` from `csdm/common/array/unique-array`, preserving first-seen order.
pub fn unique_array<T: PartialEq + Clone>(items: &[T]) -> Vec<T> {
    let mut out = Vec::new();
    for item in items {
        if !out.contains(item) {
            out.push(item.clone());
        }
    }
    out
}
