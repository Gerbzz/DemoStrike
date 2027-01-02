//! Self-contained wire and domain types mirrored from `cs-demo-manager` for `server/handlers`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use super::error::{ErrorCode, ErrorReplyPayload};

/// Context passed from the WebSocket connection to a handler.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HandlerContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

/// Identifiable client message envelope sent over WebSocket (`IdentifiableClientMessage`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentifiableClientMessage {
    pub name: String,
    #[serde(default)]
    pub payload: Option<Value>,
    pub uuid: String,
}

/// Server reply envelope matching `SharedServerMessageName.Reply` / `ReplyError`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name")]
pub enum ServerReplyEnvelope {
    #[serde(rename = "reply")]
    Reply {
        #[serde(skip_serializing_if = "Option::is_none")]
        payload: Option<Value>,
        uuid: String,
    },
    #[serde(rename = "reply-error")]
    ReplyError {
        payload: ErrorReplyPayload,
        uuid: String,
    },
}

/// Exact message names pushed from the WebSocket server to renderer/CLI clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ServerPushMessageName {
    #[serde(rename = "settings-updated")]
    SettingsUpdated,
    #[serde(rename = "optimize-database-success")]
    OptimizeDatabaseSuccess,
    #[serde(rename = "demos-to-fetch-progress")]
    FetchDemosProgress,
    #[serde(rename = "navigate-to-demo")]
    NavigateToDemo,
    #[serde(rename = "navigate-to-match")]
    NavigateToMatch,
    #[serde(rename = "demos-added-to-analyses")]
    DemosAddedToAnalyses,
    #[serde(rename = "demos-removed-from-analyses")]
    DemosRemovedFromAnalyses,
    #[serde(rename = "video-added-to-queue")]
    VideoAddedToQueue,
    #[serde(rename = "videos-removed-from-queue")]
    VideosRemovedFromQueue,
    #[serde(rename = "video-updated")]
    VideoUpdated,
    #[serde(rename = "video-queue-paused")]
    VideoQueuePaused,
    #[serde(rename = "video-queue-resumed")]
    VideoQueueResumed,
    #[serde(rename = "analysis-status-changed")]
    AnalysisUpdated,
    #[serde(rename = "inserting-match-positions")]
    InsertingMatchPositions,
    #[serde(rename = "match-inserted")]
    MatchInserted,
    #[serde(rename = "fetch-last-valve-matches-start")]
    FetchLastValveMatchesStart,
    #[serde(rename = "fetch-last-valve-matches-success")]
    FetchLastValveMatchesSuccess,
    #[serde(rename = "fetch-last-valve-matches-error")]
    FetchLastValveMatchesError,
    #[serde(rename = "fetch-last-valve-matches-steam-id-detected")]
    FetchLastValveMatchesSteamIdDetected,
    #[serde(rename = "downloads-added")]
    DownloadsAdded,
    #[serde(rename = "download-demo-expired")]
    DownloadDemoExpired,
    #[serde(rename = "download-demo-progress")]
    DownloadDemoProgress,
    #[serde(rename = "download-demo-corrupted")]
    DownloadDemoCorrupted,
    #[serde(rename = "download-error")]
    DownloadDemoError,
    #[serde(rename = "download-demo-success")]
    DownloadDemoSuccess,
    #[serde(rename = "downloaded-demo-in-current-folder-loaded")]
    DownloadDemoInCurrentFolderLoaded,
    #[serde(rename = "export-to-xslx-progress")]
    ExportToXlsxProgress,
    #[serde(rename = "export-to-xslx-sheet-progress")]
    ExportToXlsxSheetProgress,
    #[serde(rename = "export-to-xslx-success")]
    ExportToXlsxSuccess,
    #[serde(rename = "export-to-xslx-error")]
    ExportToXlsxError,
    #[serde(rename = "export-demo-players-voice-progress")]
    ExportDemoPlayersVoiceProgress,
    #[serde(rename = "export-demo-players-voice-done")]
    ExportDemoPlayersVoiceDone,
    #[serde(rename = "export-demo-players-voice-error")]
    ExportDemoPlayersVoiceError,
    #[serde(rename = "starting-counter-strike")]
    StartingCounterStrike,
    #[serde(rename = "counter-strike-error")]
    CounterStrikeError,
    #[serde(rename = "reset-tables-state-success")]
    ResetTablesStateSuccess,
    #[serde(rename = "ignored-steam-accounts-changed")]
    IgnoredSteamAccountsChanged,
    #[serde(rename = "team-names-updated")]
    TeamNamesUpdated,
    #[serde(rename = "add-video-sequence")]
    AddVideoSequence,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerPushMessage {
    pub name: ServerPushMessageName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
}

impl ServerPushMessage {
    pub fn empty(name: ServerPushMessageName) -> Self {
        Self {
            name,
            payload: None,
        }
    }

    pub fn with_payload<T: Serialize>(name: ServerPushMessageName, payload: &T) -> Self {
        Self {
            name,
            payload: serde_json::to_value(payload).ok(),
        }
    }
}

/// Counter-Strike game identifier (`@akiver/cs-demo-analyzer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

/// Demo source platform (`@akiver/cs-demo-analyzer`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

/// Exact port of `SupportedDemoSourcesPerGame`.
pub fn supported_demo_sources_for_game(game: Game) -> &'static [DemoSource] {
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
        Game::Cs2Lt => &[DemoSource::Challengermode, DemoSource::FaceIt, DemoSource::Valve],
    }
}

/// Exact port of `isDefuseMapFromName`.
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    Pov,
    #[serde(rename = "GOTV")]
    Gotv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "HE Grenade")]
    He,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
}

impl GrenadeName {
    pub const ALL: &'static [GrenadeName] = &[
        GrenadeName::Smoke,
        GrenadeName::Flashbang,
        GrenadeName::He,
        GrenadeName::Decoy,
        GrenadeName::Molotov,
        GrenadeName::Incendiary,
    ];

    pub fn from_weapon_name(name: &str) -> Option<Self> {
        match name {
            "Smoke Grenade" => Some(Self::Smoke),
            "Flashbang" => Some(Self::Flashbang),
            "HE Grenade" => Some(Self::He),
            "Decoy Grenade" => Some(Self::Decoy),
            "Molotov" => Some(Self::Molotov),
            "Incendiary Grenade" => Some(Self::Incendiary),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Smoke => "Smoke Grenade",
            Self::Flashbang => "Flashbang",
            Self::He => "HE Grenade",
            Self::Decoy => "Decoy Grenade",
            Self::Molotov => "Molotov",
            Self::Incendiary => "Incendiary Grenade",
        }
    }
}

/// Numeric team side (`0 = UNASSIGNED, 1 = SPECTATOR, 2 = T, 3 = CT`).
pub type TeamNumber = u8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    #[serde(rename = "casual")]
    Casual,
    #[serde(rename = "premier")]
    Premier,
    #[serde(rename = "competitive")]
    Competitive,
    #[serde(rename = "scrimcomp2v2")]
    Scrimmage2V2,
    #[serde(rename = "scrimcomp5v5")]
    Scrimmage5V5,
    #[serde(rename = "deathmatch")]
    Deathmatch,
    #[serde(rename = "gungameprogressive")]
    GunGameProgressive,
    #[serde(rename = "gungametrbomb")]
    GunGameBomb,
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "cooperative")]
    CoOperative,
    #[serde(rename = "coopmission")]
    CoOperativeMission,
    #[serde(rename = "skirmish")]
    Skirmish,
    #[serde(rename = "survival")]
    Survival,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DatabaseMode {
    #[serde(rename = "embedded")]
    Embedded,
    #[serde(rename = "external")]
    External,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeatmapEvent {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarLevel {
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombPlantPhase {
    #[serde(rename = "pre-plant")]
    PrePlant,
    #[serde(rename = "post-plant")]
    PostPlant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapTimeRange {
    pub start_seconds: f64,
    pub end_seconds: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SearchEvent {
    #[serde(rename = "kills")]
    Kills,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TriStateFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RankingFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ranked")]
    Ranked,
    #[serde(rename = "unranked")]
    Unranked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "analyzing")]
    Analyzing,
    #[serde(rename = "analyze-error")]
    AnalyzeError,
    #[serde(rename = "analyze-success")]
    AnalyzeSuccess,
    #[serde(rename = "inserting-match")]
    Inserting,
    #[serde(rename = "insert-error")]
    InsertError,
    #[serde(rename = "insert-success")]
    InsertSuccess,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatusFilter {
    #[serde(rename = "all")]
    All,
    #[serde(rename = "not-in-database")]
    NotInDatabase,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "in-database")]
    InDatabase,
    #[serde(rename = "error")]
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BanFilter {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "vacBanned")]
    VacBanned,
    #[serde(rename = "gameBanned")]
    GameBanned,
    #[serde(rename = "communityBanned")]
    CommunityBanned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExportVoiceMode {
    #[serde(rename = "split-compact")]
    SplitCompact,
    #[serde(rename = "split-full")]
    SplitFull,
    #[serde(rename = "single-full")]
    SingleFull,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingOutput {
    #[serde(rename = "images")]
    Images,
    #[serde(rename = "images-and-video")]
    ImagesAndVideo,
    #[serde(rename = "video")]
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoStatus {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoContainer {
    #[serde(rename = "avi")]
    Avi,
    #[serde(rename = "mp4")]
    Mp4,
    #[serde(rename = "mkv")]
    Mkv,
    #[serde(rename = "mov")]
    Mov,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LoadDemosStep {
    #[serde(rename = "scanning-archives")]
    ScanningArchives,
    #[serde(rename = "extracting-archives")]
    ExtractingArchives,
    #[serde(rename = "loading-demos")]
    LoadingDemos,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "jpeg")]
    Jpeg,
}

pub fn is_png_base64_string(value: &str) -> bool {
    value.starts_with("data:image/png;base64,")
}

pub fn get_image_format_from_base64(base64: &str) -> Option<ImageFormat> {
    if base64.starts_with("data:image/png;base64,") {
        Some(ImageFormat::Png)
    } else if base64.starts_with("data:image/jpeg;base64,")
        || base64.starts_with("data:image/jpg;base64,")
    {
        Some(ImageFormat::Jpeg)
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Daemon {
    pub version: String,
    pub busy: bool,
    pub client_count: usize,
    pub is_dev: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseConnectionSettings {
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseSettings {
    pub mode: DatabaseMode,
    pub hostname: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub database: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valve_match: Option<Value>,
    pub analyze_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub demo_path: String,
    pub demo_checksum: String,
    pub map_name: String,
    pub source: DemoSource,
    pub added_at: String,
    pub status: AnalysisStatus,
    pub output: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyze_positions: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertTagPayload {
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radar_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower_radar_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_file_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub comment: String,
    pub color: String,
    pub image_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeThrow {
    pub id: String,
    pub tick: i64,
    pub round_number: i32,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub positions: Vec<Coordinates>,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

/// Internal shot record used by `fetchMatchGrenadesThrowHandler` to build `GrenadeThrow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotRecord {
    pub id: String,
    pub tick: i64,
    pub round_number: i32,
    pub projectile_id: String,
    pub weapon_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: TeamNumber,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBounceRecord {
    pub projectile_id: String,
    pub round_number: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeProjectileDestroyRecord {
    pub projectile_id: String,
    pub round_number: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_side: TeamNumber,
    pub sender_steam_id: String,
    pub sender_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageSite {
    pub letter: String,
    pub min: Coordinates,
    pub max: Coordinates,
    pub lethal_reach: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageLayer {
    pub level: RadarLevel,
    pub floor_z: String,
    pub distances: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageGrid {
    pub origin_x: f64,
    pub origin_y: f64,
    pub cell_size: f64,
    pub columns: u32,
    pub rows: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamage {
    pub version: u32,
    pub source_sha256: String,
    pub min_network_protocol: i32,
    pub grid: MapBombDamageGrid,
    pub sites: Vec<MapBombDamageSite>,
    pub layers: Vec<MapBombDamageLayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: String,
    pub rank: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanStats {
    pub account_count: u64,
    pub banned_account_count: u64,
    pub banned_account_percentage: f64,
    pub banned_accounts: Vec<BannedSteamAccount>,
    pub average_banned_account_per_match: f64,
    pub average_banned_account_age_in_months: Option<String>,
    pub median_banned_account_age_in_months: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<String>,
}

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
    pub domain_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub source: DownloadSource,
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: Value,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadDemosProgress {
    pub step: LoadDemosStep,
    pub current: usize,
    pub total: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportToXlsxProgressPayload {
    pub count: usize,
    pub total_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportToXlsxOutputType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "folder")]
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportToXlsxSuccessPayload {
    pub output_type: ExportToXlsxOutputType,
    pub output_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    pub constant_rate_factor: u32,
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialFfmpegSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_location_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_executable_location: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartialHlaeSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_location_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_executable_location: Option<String>,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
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
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub output: String,
    pub status: VideoStatus,
    pub true_view: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_sequence: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_sequence_position: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddVideoPayload {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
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
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub true_view: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_sequence: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_sequence_position: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchVideoSequencesPayload {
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
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub sequences: Vec<Sequence>,
    pub true_view: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickCommand {
    pub tick: i64,
    pub cmd: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StartCounterStrikeMode {
    #[serde(rename = "playback")]
    Playback,
    #[serde(rename = "spectate")]
    Spectate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "game")]
pub enum CapturePlayerViewPayload {
    #[serde(rename = "CS2", rename_all = "camelCase")]
    Cs2 { screenshot_path: String },
    #[serde(rename = "CSGO", rename_all = "camelCase")]
    Csgo {
        screenshot_path: String,
        x: f64,
        y: f64,
        z: f64,
        pitch: f64,
        yaw: f64,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilters {
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub demo_sources: Vec<DemoSource>,
    #[serde(default)]
    pub demo_types: Vec<DemoType>,
    #[serde(default)]
    pub games: Vec<Game>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranking: Option<RankingFilter>,
    #[serde(default)]
    pub game_modes: Vec<GameMode>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub max_rounds: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTableFilter {
    pub sources: Vec<DemoSource>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableFilter {
    #[serde(default)]
    pub bans: Vec<BanFilter>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsTableFilter {
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamFilters {
    pub name: String,
    #[serde(flatten)]
    pub match_filters: MatchFilters,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerResult {
    pub steam_id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersFilter {
    pub steam_id_or_name: String,
    pub ignored_steam_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNamesFilter {
    pub name: String,
    pub ignored_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFilter {
    pub checksum: String,
    pub event: HeatmapEvent,
    pub rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub steam_ids: Vec<String>,
    pub team_names: Vec<String>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub time_range: HeatmapTimeRange,
    pub plant_phase: Option<BombPlantPhase>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamHeatmapFilter {
    pub demo_types: Vec<DemoType>,
    #[serde(default)]
    pub end_date: Option<String>,
    pub event: HeatmapEvent,
    pub game_modes: Vec<GameMode>,
    pub games: Vec<Game>,
    pub map_name: String,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    #[serde(default)]
    pub start_date: Option<String>,
    pub tag_ids: Vec<String>,
    pub team_name: String,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub players: Vec<PlayerResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHeatmapFilter {
    pub steam_id: String,
    pub event: HeatmapEvent,
    pub games: Vec<Game>,
    pub map_name: String,
    pub demo_types: Vec<DemoType>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    pub game_modes: Vec<GameMode>,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilter {
    #[serde(default)]
    pub steam_ids: Vec<String>,
    #[serde(default)]
    pub victim_steam_ids: Vec<String>,
    #[serde(default)]
    pub map_names: Vec<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub demo_sources: Vec<DemoSource>,
    #[serde(default)]
    pub weapon_names: Vec<String>,
    #[serde(default)]
    pub round_tag_ids: Vec<String>,
    #[serde(default)]
    pub match_tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportV2BackupOptions {
    pub backup_file_path: String,
    pub import_comments: bool,
    pub import_statuses: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportV2BackupResult {
    pub demo_to_import_count: usize,
    pub demo_found_count: usize,
    pub updated_demo_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamNamesPair {
    pub team_name_a: String,
    pub team_name_b: String,
}

pub type TeamNamesPerChecksum = BTreeMap<String, TeamNamesPair>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Migration {
    pub version: u32,
    pub date: String,
}
