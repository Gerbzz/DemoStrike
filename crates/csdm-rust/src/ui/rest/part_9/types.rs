// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/match-result.ts

//! Shared self-contained types, enums, DTOs, filters, and formatting helpers for the downloads UI slice.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use thiserror::Error;

/// Counter-Strike game identifier matching upstream `@akiver/cs-demo-analyzer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

impl Game {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 LT",
        }
    }
}

/// Team side number matching upstream `@akiver/cs-demo-analyzer` (`0..=3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    Ct = 3,
}

impl TeamNumber {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Unassigned),
            1 => Some(Self::Spectator),
            2 => Some(Self::T),
            3 => Some(Self::Ct),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

impl Serialize for TeamNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for TeamNumber {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u8::deserialize(deserializer)?;
        Self::from_u8(value)
            .ok_or_else(|| de::Error::custom(format!("unknown TeamNumber value: {value}")))
    }
}

/// Async request status matching upstream `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

/// Demo download lifecycle status matching upstream `csdm/common/types/download-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadStatus {
    #[default]
    NotDownloaded,
    Downloaded,
    Downloading,
    Error,
    Expired,
    Corrupted,
}

impl DownloadStatus {
    pub fn is_pending(self) -> bool {
        matches!(self, Self::NotDownloaded | Self::Downloading)
    }

    pub fn is_terminal_failure(self) -> bool {
        matches!(self, Self::Error | Self::Expired | Self::Corrupted)
    }
}

/// Outcome relative to the active user account (`src/ui/downloads/match-result.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchResult {
    Unplayed,
    Defeat,
    Victory,
    Tied,
}

/// Source platform for a demo download matching upstream `DownloadSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadSource {
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "faceit")]
    Faceit,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "renown")]
    Renown,
}

impl DownloadSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Valve => "valve",
            Self::Faceit => "faceit",
            Self::FiveEPlay => "5eplay",
            Self::Renown => "renown",
        }
    }
}

/// Valve match outcome code matching upstream `ValveMatchResult` (`0..=2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ValveMatchResult {
    Tied = 0,
    TWon = 1,
    CtWon = 2,
}

impl ValveMatchResult {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::Tied),
            1 => Some(Self::TWon),
            2 => Some(Self::CtWon),
            _ => None,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }
}

impl Serialize for ValveMatchResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for ValveMatchResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = u8::deserialize(deserializer)?;
        Self::from_u8(value)
            .ok_or_else(|| de::Error::custom(format!("unknown ValveMatchResult value: {value}")))
    }
}

/// Numeric error codes matching upstream `csdm/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorCode {
    UnknownError,
    NetworkError,
    DownloadFolderNotExists,
    DownloadFolderNotDefined,
    DecodeShareCodeError,
    MatchAlreadyInDownloadQueue,
    MatchAlreadyDownloaded,
    DemoLinkExpired,
    BoilerInvalidArgs,
    BoilerCommunicationFailure,
    BoilerAlreadyConnected,
    BoilerSteamRestartRequired,
    BoilerSteamNotRunningOrLoggedIn,
    BoilerUserNotConnected,
    BoilerNoMatchesFound,
    BoilerWriteFileFailure,
    BoilerMatchesFileNotFound,
    BoilerUnknownError,
    InvalidShareCode,
    FaceItApiForbidden,
    FaceItApiError,
    FaceItApiResourceNotFound,
    FaceItApiUnauthorized,
    FaceItApiInvalidRequest,
    FiveEPlayApiError,
    FiveEPlayApiResourceNotFound,
    FiveEPlayApiInvalidRequest,
    RenownApiError,
    RenownApiResourceNotFound,
    RenownTooManyRequests,
    RenownInvalidRequest,
    SteamNotRunning,
    Other(u32),
}

impl ErrorCode {
    pub fn code(self) -> u32 {
        match self {
            Self::UnknownError => 1,
            Self::NetworkError => 2,
            Self::DownloadFolderNotExists => 411,
            Self::DownloadFolderNotDefined => 412,
            Self::DecodeShareCodeError => 413,
            Self::MatchAlreadyInDownloadQueue => 414,
            Self::MatchAlreadyDownloaded => 415,
            Self::DemoLinkExpired => 416,
            Self::BoilerInvalidArgs => 800,
            Self::BoilerCommunicationFailure => 801,
            Self::BoilerAlreadyConnected => 802,
            Self::BoilerSteamRestartRequired => 803,
            Self::BoilerSteamNotRunningOrLoggedIn => 804,
            Self::BoilerUserNotConnected => 805,
            Self::BoilerNoMatchesFound => 806,
            Self::BoilerWriteFileFailure => 807,
            Self::BoilerMatchesFileNotFound => 808,
            Self::BoilerUnknownError => 809,
            Self::InvalidShareCode => 850,
            Self::FaceItApiForbidden => 1100,
            Self::FaceItApiError => 1101,
            Self::FaceItApiResourceNotFound => 1102,
            Self::FaceItApiUnauthorized => 1103,
            Self::FaceItApiInvalidRequest => 1104,
            Self::FiveEPlayApiError => 1200,
            Self::FiveEPlayApiResourceNotFound => 1201,
            Self::FiveEPlayApiInvalidRequest => 1202,
            Self::RenownApiError => 1300,
            Self::RenownApiResourceNotFound => 1301,
            Self::RenownTooManyRequests => 1302,
            Self::RenownInvalidRequest => 1303,
            Self::SteamNotRunning => 4000,
            Self::Other(code) => code,
        }
    }

    pub fn from_code(code: u32) -> Self {
        match code {
            1 => Self::UnknownError,
            2 => Self::NetworkError,
            411 => Self::DownloadFolderNotExists,
            412 => Self::DownloadFolderNotDefined,
            413 => Self::DecodeShareCodeError,
            414 => Self::MatchAlreadyInDownloadQueue,
            415 => Self::MatchAlreadyDownloaded,
            416 => Self::DemoLinkExpired,
            800 => Self::BoilerInvalidArgs,
            801 => Self::BoilerCommunicationFailure,
            802 => Self::BoilerAlreadyConnected,
            803 => Self::BoilerSteamRestartRequired,
            804 => Self::BoilerSteamNotRunningOrLoggedIn,
            805 => Self::BoilerUserNotConnected,
            806 => Self::BoilerNoMatchesFound,
            807 => Self::BoilerWriteFileFailure,
            808 => Self::BoilerMatchesFileNotFound,
            809 => Self::BoilerUnknownError,
            850 => Self::InvalidShareCode,
            1100 => Self::FaceItApiForbidden,
            1101 => Self::FaceItApiError,
            1102 => Self::FaceItApiResourceNotFound,
            1103 => Self::FaceItApiUnauthorized,
            1104 => Self::FaceItApiInvalidRequest,
            1200 => Self::FiveEPlayApiError,
            1201 => Self::FiveEPlayApiResourceNotFound,
            1202 => Self::FiveEPlayApiInvalidRequest,
            1300 => Self::RenownApiError,
            1301 => Self::RenownApiResourceNotFound,
            1302 => Self::RenownTooManyRequests,
            1303 => Self::RenownInvalidRequest,
            4000 => Self::SteamNotRunning,
            other => Self::Other(other),
        }
    }

    pub fn is_known(self) -> bool {
        !matches!(self, Self::Other(_))
    }
}

impl Serialize for ErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u32(self.code())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u32::deserialize(deserializer)?;
        Ok(Self::from_code(code))
    }
}

/// Errors produced by strict download selectors and state guards.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DownloadsError {
    #[error("Current player SteamID not found for Valve downloads")]
    MissingCurrentValveSteamId,
    #[error("Selected Valve match id not defined")]
    MissingSelectedValveMatchId,
    #[error("Selected Valve match not defined")]
    MissingSelectedValveMatch,
    #[error("Selected SteamID not defined")]
    MissingSelectedSteamId,
    #[error("No player selected")]
    MissingSelectedValvePlayer,
    #[error("Selected match not found")]
    SelectedMatchNotFound,
    #[error("Unknown match result")]
    UnknownMatchResult,
    #[error("Download folder path is required")]
    DownloadFolderRequired,
}

/// Common account DTO used by FACEIT and Renown (`ThirdPartyAccount`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThirdPartyAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

pub type FaceitAccount = ThirdPartyAccount;
pub type RenownAccount = ThirdPartyAccount;

/// 5EPlay account DTO extending `ThirdPartyAccount` with `domainId`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
    pub domain_id: String,
}

/// Valve per-round player stats DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// Valve match player DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

/// Valve matchmaking demo DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: u32,
    #[serde(rename = "scoreTeamStartedCT")]
    pub score_team_started_ct: i32,
    #[serde(rename = "scoreTeamStartedT")]
    pub score_team_started_t: i32,
    pub result: ValveMatchResult,
    #[serde(rename = "teamNameStartedCT")]
    pub team_name_started_ct: String,
    #[serde(rename = "teamNameStartedT")]
    pub team_name_started_t: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    #[serde(default)]
    pub protobuf_bytes: Vec<u8>,
}

/// FACEIT player scoreboard DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

impl FaceitPlayer {
    pub fn kill_death_diff(&self) -> i64 {
        i64::from(self.kill_count) - i64::from(self.death_count)
    }
}

/// FACEIT team summary DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitTeam {
    pub id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
}

/// FACEIT match DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u32,
    pub demo_url: String,
    pub map_name: String,
    pub game_mode: String,
    pub url: String,
    pub players: Vec<FaceitPlayer>,
    pub teams: Vec<FaceitTeam>,
    pub winner_id: String,
    pub winner_name: String,
    pub download_status: DownloadStatus,
}

/// 5EPlay player scoreboard DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayPlayer {
    pub id: String,
    pub domain_id: String,
    pub uid: i64,
    pub name: String,
    pub avatar_url: String,
    pub has_won: bool,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub average_damage_per_round: f64,
}

impl FiveEPlayPlayer {
    pub fn kill_death_diff(&self) -> i64 {
        i64::from(self.kill_count) - i64::from(self.death_count)
    }
}

/// 5EPlay team summary DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayTeam {
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub player_ids: Vec<i64>,
}

/// 5EPlay match DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u32,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub players: Vec<FiveEPlayPlayer>,
    pub teams: Vec<FiveEPlayTeam>,
    pub download_status: DownloadStatus,
}

/// Renown team summary DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownTeam {
    pub name: String,
    pub score: i32,
}

/// Renown player scoreboard DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownPlayer {
    pub steam_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_name: String,
    pub adr: f64,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub kill_death_ratio: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub damage_dealt: f64,
    pub utility_damage: f64,
    pub elo_before: Option<f64>,
    pub elo_change: Option<f64>,
    pub leetify_rating: Option<f64>,
}

impl RenownPlayer {
    pub fn kill_death_diff(&self) -> i64 {
        i64::from(self.kill_count) - i64::from(self.death_count)
    }
}

/// Renown match DTO.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u32,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub download_status: DownloadStatus,
    pub players: Vec<RenownPlayer>,
    pub team1: RenownTeam,
    pub team2: RenownTeam,
    pub winner_team_name: String,
    pub leetify_match_url: Option<String>,
}

/// Minimal demo payload carried by `downloads/demoDownloadedInCurrentFolderLoaded`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoSummary {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: String,
    pub demo_type: String,
    pub date: String,
    pub network_protocol: u32,
    pub build_number: u32,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valve_match: Option<ValveMatch>,
    pub analyze_date: Option<String>,
}

/// Valve download entry matching upstream `ValveDownload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: ValveMatch,
}

/// FACEIT download entry matching upstream `FaceitDownload`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FaceitMatch,
}

/// 5EPlay download entry matching upstream `FiveEPlayDownload`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FiveEPlayMatch,
}

/// Renown download entry matching upstream `RenownDownload`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownDownload {
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: RenownMatch,
}

/// Discriminated union of all supported demo downloads (`Download` in upstream TS).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "source")]
pub enum Download {
    #[serde(rename = "valve")]
    Valve(ValveDownload),
    #[serde(rename = "faceit")]
    Faceit(FaceitDownload),
    #[serde(rename = "5eplay")]
    FiveEPlay(FiveEPlayDownload),
    #[serde(rename = "renown")]
    Renown(RenownDownload),
}

impl Download {
    pub fn source(&self) -> DownloadSource {
        match self {
            Self::Valve(_) => DownloadSource::Valve,
            Self::Faceit(_) => DownloadSource::Faceit,
            Self::FiveEPlay(_) => DownloadSource::FiveEPlay,
            Self::Renown(_) => DownloadSource::Renown,
        }
    }

    pub fn game(&self) -> Game {
        match self {
            Self::Valve(d) => d.game,
            Self::Faceit(d) => d.game,
            Self::FiveEPlay(d) => d.game,
            Self::Renown(d) => d.game,
        }
    }

    pub fn match_id(&self) -> &str {
        match self {
            Self::Valve(d) => &d.match_id,
            Self::Faceit(d) => &d.match_id,
            Self::FiveEPlay(d) => &d.match_id,
            Self::Renown(d) => &d.match_id,
        }
    }

    pub fn file_name(&self) -> &str {
        match self {
            Self::Valve(d) => &d.file_name,
            Self::Faceit(d) => &d.file_name,
            Self::FiveEPlay(d) => &d.file_name,
            Self::Renown(d) => &d.file_name,
        }
    }

    pub fn demo_url(&self) -> &str {
        match self {
            Self::Valve(d) => &d.demo_url,
            Self::Faceit(d) => &d.demo_url,
            Self::FiveEPlay(d) => &d.demo_url,
            Self::Renown(d) => &d.demo_url,
        }
    }

    pub fn map_name(&self) -> &str {
        match self {
            Self::Valve(d) => &d.match_data.map_name,
            Self::Faceit(d) => &d.match_data.map_name,
            Self::FiveEPlay(d) => &d.match_data.map_name,
            Self::Renown(d) => &d.match_data.map_name,
        }
    }

    pub fn duration_in_seconds(&self) -> u32 {
        match self {
            Self::Valve(d) => d.match_data.duration_in_seconds,
            Self::Faceit(d) => d.match_data.duration_in_seconds,
            Self::FiveEPlay(d) => d.match_data.duration_in_seconds,
            Self::Renown(d) => d.match_data.duration_in_seconds,
        }
    }

    pub fn date(&self) -> &str {
        match self {
            Self::Valve(d) => &d.match_data.date,
            Self::Faceit(d) => &d.match_data.date,
            Self::FiveEPlay(d) => &d.match_data.date,
            Self::Renown(d) => &d.match_data.date,
        }
    }
}

/// Payload for `downloads/downloadDemoSuccess`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoSuccess {
    pub download: Download,
    pub demo_checksum: String,
}

/// Payload for `downloads/downloadProgress`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoProgressPayload {
    pub match_id: String,
    pub progress: f64,
}

/// Subset of `initializeAppSuccess` consumed by downloads reducers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeAppSuccessPayload {
    #[serde(default)]
    pub downloads: Vec<Download>,
    #[serde(default)]
    pub faceit_accounts: Vec<FaceitAccount>,
    #[serde(default)]
    pub five_eplay_accounts: Vec<FiveEPlayAccount>,
    #[serde(default)]
    pub renown_accounts: Vec<RenownAccount>,
}

/// Routes used by downloads tab navigation (`RoutePath`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadsRoute {
    Valve,
    Faceit,
    Renown,
    FiveEPlay,
    Pending,
}

impl DownloadsRoute {
    pub fn path(self) -> &'static str {
        match self {
            Self::Valve => "",
            Self::Faceit => "faceit",
            Self::Renown => "renown",
            Self::FiveEPlay => "5eplay",
            Self::Pending => "pending",
        }
    }
}

/// Renderer-to-server IPC command models invoked by downloads actions and buttons.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", content = "payload")]
pub enum DownloadsClientMessage {
    #[serde(rename = "add-download")]
    AddDownload(Download),
    #[serde(rename = "add-downloads")]
    AddDownloads(Vec<Download>),
    #[serde(rename = "add-download-from-share-code")]
    AddDownloadFromShareCode(String),
    #[serde(rename = "abort-download")]
    AbortDownload(String),
    #[serde(rename = "abort-downloads")]
    AbortDownloads,
    #[serde(rename = "fetch-last-valve-matches")]
    FetchLastValveMatches,
    #[serde(rename = "fetch-last-faceit-matches")]
    FetchLastFaceitMatches(String),
    #[serde(rename = "update-current-faceit-account")]
    UpdateCurrentFaceitAccount(String),
    #[serde(rename = "fetch-last-5eplay-matches")]
    FetchLastFiveEPlayMatches(String),
    #[serde(rename = "update-current-5eplay-account")]
    UpdateCurrentFiveEPlayAccount(String),
    #[serde(rename = "fetch-last-renown-matches")]
    FetchLastRenownMatches(String),
    #[serde(rename = "update-current-renown-account")]
    UpdateCurrentRenownAccount(String),
}

/// Toast notification level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastType {
    Error,
    Warning,
    Info,
    Success,
}

/// Toast notification descriptor emitted by downloads UI interactions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastModel {
    pub id: String,
    pub content: String,
    pub toast_type: ToastType,
}

/// Select dropdown option DTO.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

/// Table text alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    Right,
    Center,
}

/// Table sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Active sort descriptor for scoreboard tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortSpec {
    pub id: String,
    pub direction: SortDirection,
}

/// Formatter kind for numeric scoreboard columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColumnFormatter {
    None,
    Round1Decimal,
}

/// Cell renderer descriptor for scoreboard tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScoreboardCellKind {
    Default,
    Avatar,
    KillDeathDiff,
    LeetifyRatingDiff,
}

/// Sort strategy descriptor for scoreboard columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ColumnSortKind {
    Default,
    KillDeathDiff,
}

/// Pure-Rust scoreboard column metadata mirroring upstream `Column<T>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnDef {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visibility_text: Option<String>,
    pub width: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_align: Option<TextAlign>,
    pub cell_kind: ScoreboardCellKind,
    pub sort_kind: ColumnSortKind,
    pub formatter: ColumnFormatter,
    pub no_padding: bool,
    pub allow_move: bool,
    pub allow_resize: bool,
    pub allow_sort: bool,
}

impl ColumnDef {
    pub fn basic(id: &str, accessor: &str, header_text: &str, header_tooltip: &str) -> Self {
        Self {
            id: id.to_owned(),
            accessor: accessor.to_owned(),
            header_text: header_text.to_owned(),
            header_tooltip: header_tooltip.to_owned(),
            visibility_text: None,
            width: 50,
            max_width: Some(100),
            text_align: Some(TextAlign::Right),
            cell_kind: ScoreboardCellKind::Default,
            sort_kind: ColumnSortKind::Default,
            formatter: ColumnFormatter::None,
            no_padding: false,
            allow_move: true,
            allow_resize: true,
            allow_sort: true,
        }
    }
}

/// Reusable status/source/map filter for pending queue and match lists.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadsFilter {
    #[serde(default)]
    pub statuses: Vec<DownloadStatus>,
    #[serde(default)]
    pub sources: Vec<DownloadSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_query: Option<String>,
    #[serde(default)]
    pub only_pending: bool,
}

impl DownloadsFilter {
    pub fn matches(&self, source: DownloadSource, status: DownloadStatus, map_name: &str) -> bool {
        if self.only_pending && !status.is_pending() {
            return false;
        }
        if !self.statuses.is_empty() && !self.statuses.contains(&status) {
            return false;
        }
        if !self.sources.is_empty() && !self.sources.contains(&source) {
            return false;
        }
        if let Some(query) = self.map_query.as_deref() {
            let trimmed = query.trim();
            if !trimmed.is_empty()
                && !map_name
                    .to_ascii_lowercase()
                    .contains(&trimmed.to_ascii_lowercase())
            {
                return false;
            }
        }
        true
    }
}

/// Numeric rounding helper matching upstream `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Parses an ISO/RFC3339 or naive UTC date string into `DateTime<Utc>`.
pub fn parse_utc_datetime(raw: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S") {
        return Some(naive.and_utc());
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S") {
        return Some(naive.and_utc());
    }
    None
}

/// Formats seconds as `mm:ss` or `hh:mm:ss` for match entries.
pub fn format_duration_seconds(total_seconds: u32) -> String {
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Default table row height used for avatar columns in scoreboard views.
pub const DEFAULT_TABLE_ROW_HEIGHT: u32 = 32;
