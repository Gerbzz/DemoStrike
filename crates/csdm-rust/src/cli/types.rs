//! Self-contained domain and protocol contracts used by the CLI module.
//! Mirrors types from `csdm/common/*`, `csdm/node/settings/*`, and `csdm/server/messages/*`
//! so `crate::cli` compiles independently without external workspace coupling.

use serde::{Deserialize, Serialize};
use std::fmt;

/// Upstream CS Demo Manager version from `package.json`.
pub const CSDM_VERSION: &str = "3.21.1";

/// Numeric error codes matching `csdm/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u32)]
pub enum CliErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    RoundNotFound = 403,
    DemoNotFound = 404,
    MatchNotFound = 405,
    PlayerNotFound = 406,
    CounterStrikeExecutableNotFound = 407,
    NoKillsFound = 408,
    NoDeathsFound = 409,
    FileNotFound = 410,
    DownloadFolderNotExists = 411,
    DownloadFolderNotDefined = 412,
    DecodeShareCodeError = 413,
    MatchAlreadyInDownloadQueue = 414,
    MatchAlreadyDownloaded = 415,
    DemoLinkExpired = 416,
    WriteDemoInfoFileError = 417,
    InvalidDemoHeader = 418,
    StartCounterStrikeError = 419,
    UnsupportedGame = 420,
    GameError = 421,
    NoRoundsFound = 422,
    AccessDenied = 423,
    TeamNotFound = 424,
    TeamsNotFound = 426,
    MissingPlayerSlot = 427,
    CustomCounterStrikeExecutableNotFound = 428,
    CounterStrikeAlreadyRunning = 429,
    CounterStrikeNotRunning = 430,
    CounterStrikeNotConnected = 431,
    CounterStrikeNoResponse = 432,
    CounterStrikeVideoConfigNotFound = 433,
    InvalidDemoPath = 505,
    ChecksumsMismatch = 506,
    DuplicateTeamName = 507,
    MapAlreadyExists = 600,
    DatabaseSchemaVersionMismatch = 701,
    EmbeddedDatabaseBinariesNotFound = 702,
    EmbeddedDatabaseInitializationFailed = 703,
    EmbeddedDatabaseStartFailed = 704,
    EmbeddedDatabaseVersionMismatch = 705,
    BoilerInvalidArgs = 800,
    BoilerCommunicationFailure = 801,
    BoilerAlreadyConnected = 802,
    BoilerSteamRestartRequired = 803,
    BoilerSteamNotRunningOrLoggedIn = 804,
    BoilerUserNotConnected = 805,
    BoilerNoMatchesFound = 806,
    BoilerWriteFileFailure = 807,
    BoilerMatchesFileNotFound = 808,
    BoilerUnknownError = 809,
    CsVoiceExtractorInvalidArgs = 820,
    CsVoiceExtractorLoadCsgoLibError = 821,
    CsVoiceExtractorParsingError = 822,
    CsVoiceExtractorUnsupportedAudioCodec = 823,
    CsVoiceExtractorNoVoiceDataFound = 824,
    CsVoiceExtractorDecodingError = 825,
    CsVoiceExtractorCreateAudioFileError = 826,
    CsVoiceExtractorOpenDemoError = 827,
    CsVoiceExtractorUnsupportedDemoFormat = 828,
    CsVoiceExtractorMissingLibraryFiles = 829,
    BadCpuType = 830,
    InvalidShareCode = 850,
    HlaeNotInstalled = 900,
    NoSequencesFound = 901,
    FfmpegNotInstalled = 902,
    FfmpegError = 903,
    VirtualDubNotInstalled = 904,
    VirtualDubError = 905,
    WavFileNotFound = 906,
    RawFilesNotFound = 907,
    HlaeError = 908,
    InvalidFfmpegExecutable = 909,
    InvalidHlaeExecutable = 910,
    SteamApiForbidden = 1000,
    SteamApiError = 1001,
    SteamApiTooManyRequests = 1002,
    FaceItApiForbidden = 1100,
    FaceItApiError = 1101,
    FaceItApiResourceNotFound = 1102,
    FaceItApiUnauthorized = 1103,
    FaceItApiInvalidRequest = 1104,
    FiveEPlayApiError = 1200,
    FiveEPlayApiResourceNotFound = 1201,
    FiveEPlayApiInvalidRequest = 1202,
    RenownApiError = 1300,
    RenownApiResourceNotFound = 1301,
    RenownTooManyRequests = 1302,
    RenownInvalidRequest = 1303,
    SteamAccountAlreadyIgnored = 2000,
    SteamAccountNotFound = 2001,
    InvalidSteamCommunityUrl = 2002,
    SteamAccountNameTooLong = 2003,
    TagNameAlreadyTaken = 3000,
    TagNameTooShort = 3001,
    TagNameTooLong = 3002,
    InvalidTagColor = 3003,
    TagNotFound = 3004,
    CameraAlreadyExists = 3010,
    InvalidDemoName = 3100,
    InvalidMatchDate = 3101,
    AnalyzeCorruptedDemo = 3200,
    InsertMatchDuplicatedChecksum = 3201,
    InsertRoundsError = 3210,
    SteamNotRunning = 4000,
    InvalidBackupFile = 4100,
    InvalidFileExtension = 4101,
    InvalidJson = 4102,
}

impl CliErrorCode {
    pub const fn as_u32(self) -> u32 {
        self as u32
    }

    pub const fn from_u32(code: u32) -> Option<Self> {
        match code {
            1 => Some(Self::UnknownError),
            2 => Some(Self::NetworkError),
            403 => Some(Self::RoundNotFound),
            404 => Some(Self::DemoNotFound),
            405 => Some(Self::MatchNotFound),
            406 => Some(Self::PlayerNotFound),
            407 => Some(Self::CounterStrikeExecutableNotFound),
            408 => Some(Self::NoKillsFound),
            409 => Some(Self::NoDeathsFound),
            410 => Some(Self::FileNotFound),
            411 => Some(Self::DownloadFolderNotExists),
            412 => Some(Self::DownloadFolderNotDefined),
            413 => Some(Self::DecodeShareCodeError),
            414 => Some(Self::MatchAlreadyInDownloadQueue),
            415 => Some(Self::MatchAlreadyDownloaded),
            416 => Some(Self::DemoLinkExpired),
            417 => Some(Self::WriteDemoInfoFileError),
            418 => Some(Self::InvalidDemoHeader),
            419 => Some(Self::StartCounterStrikeError),
            420 => Some(Self::UnsupportedGame),
            421 => Some(Self::GameError),
            422 => Some(Self::NoRoundsFound),
            423 => Some(Self::AccessDenied),
            424 => Some(Self::TeamNotFound),
            426 => Some(Self::TeamsNotFound),
            427 => Some(Self::MissingPlayerSlot),
            428 => Some(Self::CustomCounterStrikeExecutableNotFound),
            429 => Some(Self::CounterStrikeAlreadyRunning),
            430 => Some(Self::CounterStrikeNotRunning),
            431 => Some(Self::CounterStrikeNotConnected),
            432 => Some(Self::CounterStrikeNoResponse),
            433 => Some(Self::CounterStrikeVideoConfigNotFound),
            505 => Some(Self::InvalidDemoPath),
            506 => Some(Self::ChecksumsMismatch),
            507 => Some(Self::DuplicateTeamName),
            600 => Some(Self::MapAlreadyExists),
            701 => Some(Self::DatabaseSchemaVersionMismatch),
            702 => Some(Self::EmbeddedDatabaseBinariesNotFound),
            703 => Some(Self::EmbeddedDatabaseInitializationFailed),
            704 => Some(Self::EmbeddedDatabaseStartFailed),
            705 => Some(Self::EmbeddedDatabaseVersionMismatch),
            800 => Some(Self::BoilerInvalidArgs),
            801 => Some(Self::BoilerCommunicationFailure),
            802 => Some(Self::BoilerAlreadyConnected),
            803 => Some(Self::BoilerSteamRestartRequired),
            804 => Some(Self::BoilerSteamNotRunningOrLoggedIn),
            805 => Some(Self::BoilerUserNotConnected),
            806 => Some(Self::BoilerNoMatchesFound),
            807 => Some(Self::BoilerWriteFileFailure),
            808 => Some(Self::BoilerMatchesFileNotFound),
            809 => Some(Self::BoilerUnknownError),
            820 => Some(Self::CsVoiceExtractorInvalidArgs),
            821 => Some(Self::CsVoiceExtractorLoadCsgoLibError),
            822 => Some(Self::CsVoiceExtractorParsingError),
            823 => Some(Self::CsVoiceExtractorUnsupportedAudioCodec),
            824 => Some(Self::CsVoiceExtractorNoVoiceDataFound),
            825 => Some(Self::CsVoiceExtractorDecodingError),
            826 => Some(Self::CsVoiceExtractorCreateAudioFileError),
            827 => Some(Self::CsVoiceExtractorOpenDemoError),
            828 => Some(Self::CsVoiceExtractorUnsupportedDemoFormat),
            829 => Some(Self::CsVoiceExtractorMissingLibraryFiles),
            830 => Some(Self::BadCpuType),
            850 => Some(Self::InvalidShareCode),
            900 => Some(Self::HlaeNotInstalled),
            901 => Some(Self::NoSequencesFound),
            902 => Some(Self::FfmpegNotInstalled),
            903 => Some(Self::FfmpegError),
            904 => Some(Self::VirtualDubNotInstalled),
            905 => Some(Self::VirtualDubError),
            906 => Some(Self::WavFileNotFound),
            907 => Some(Self::RawFilesNotFound),
            908 => Some(Self::HlaeError),
            909 => Some(Self::InvalidFfmpegExecutable),
            910 => Some(Self::InvalidHlaeExecutable),
            1000 => Some(Self::SteamApiForbidden),
            1001 => Some(Self::SteamApiError),
            1002 => Some(Self::SteamApiTooManyRequests),
            1100 => Some(Self::FaceItApiForbidden),
            1101 => Some(Self::FaceItApiError),
            1102 => Some(Self::FaceItApiResourceNotFound),
            1103 => Some(Self::FaceItApiUnauthorized),
            1104 => Some(Self::FaceItApiInvalidRequest),
            1200 => Some(Self::FiveEPlayApiError),
            1201 => Some(Self::FiveEPlayApiResourceNotFound),
            1202 => Some(Self::FiveEPlayApiInvalidRequest),
            1300 => Some(Self::RenownApiError),
            1301 => Some(Self::RenownApiResourceNotFound),
            1302 => Some(Self::RenownTooManyRequests),
            1303 => Some(Self::RenownInvalidRequest),
            2000 => Some(Self::SteamAccountAlreadyIgnored),
            2001 => Some(Self::SteamAccountNotFound),
            2002 => Some(Self::InvalidSteamCommunityUrl),
            2003 => Some(Self::SteamAccountNameTooLong),
            3000 => Some(Self::TagNameAlreadyTaken),
            3001 => Some(Self::TagNameTooShort),
            3002 => Some(Self::TagNameTooLong),
            3003 => Some(Self::InvalidTagColor),
            3004 => Some(Self::TagNotFound),
            3010 => Some(Self::CameraAlreadyExists),
            3100 => Some(Self::InvalidDemoName),
            3101 => Some(Self::InvalidMatchDate),
            3200 => Some(Self::AnalyzeCorruptedDemo),
            3201 => Some(Self::InsertMatchDuplicatedChecksum),
            3210 => Some(Self::InsertRoundsError),
            4000 => Some(Self::SteamNotRunning),
            4100 => Some(Self::InvalidBackupFile),
            4101 => Some(Self::InvalidFileExtension),
            4102 => Some(Self::InvalidJson),
            _ => None,
        }
    }
}

impl fmt::Display for CliErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_u32())
    }
}

/// Mirrors `BaseError` from `csdm/node/errors/base-error.ts`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct BaseError {
    pub code: CliErrorCode,
    pub message: String,
    pub name: String,
}

impl BaseError {
    pub fn new(code: CliErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            name: "BaseError".to_string(),
        }
    }

    pub fn with_name(code: CliErrorCode, name: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            name: name.into(),
        }
    }
}

/// Supported Counter-Strike game editions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

/// Demo sources matching `@akiver/cs-demo-analyzer`.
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

impl DemoSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cevo => "cevo",
            Self::Challengermode => "challengermode",
            Self::Ebot => "ebot",
            Self::Esea => "esea",
            Self::Esl => "esl",
            Self::Esplay => "esplay",
            Self::Esportal => "esportal",
            Self::Esportligaen => "esportligaen",
            Self::FaceIt => "faceit",
            Self::Fastcup => "fastcup",
            Self::FiveEPlay => "5eplay",
            Self::Gamersclub => "gamersclub",
            Self::MatchZy => "matchzy",
            Self::PerfectWorld => "perfectworld",
            Self::Popflash => "popflash",
            Self::Pracc => "pracc",
            Self::Renown => "renown",
            Self::Unknown => "unknown",
            Self::Valve => "valve",
            Self::Xplay => "xplay",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "cevo" => Some(Self::Cevo),
            "challengermode" => Some(Self::Challengermode),
            "ebot" => Some(Self::Ebot),
            "esea" => Some(Self::Esea),
            "esl" => Some(Self::Esl),
            "esplay" => Some(Self::Esplay),
            "esportal" => Some(Self::Esportal),
            "esportligaen" => Some(Self::Esportligaen),
            "faceit" => Some(Self::FaceIt),
            "fastcup" => Some(Self::Fastcup),
            "5eplay" => Some(Self::FiveEPlay),
            "gamersclub" => Some(Self::Gamersclub),
            "matchzy" => Some(Self::MatchZy),
            "perfectworld" => Some(Self::PerfectWorld),
            "popflash" => Some(Self::Popflash),
            "pracc" => Some(Self::Pracc),
            "renown" => Some(Self::Renown),
            "unknown" => Some(Self::Unknown),
            "valve" => Some(Self::Valve),
            "xplay" => Some(Self::Xplay),
            _ => None,
        }
    }
}

impl fmt::Display for DemoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Exact `SupportedDemoSources` list from `@akiver/cs-demo-analyzer`.
pub const SUPPORTED_DEMO_SOURCES: &[&str] = &[
    "challengermode",
    "ebot",
    "esea",
    "esl",
    "esplay",
    "esportal",
    "esportligaen",
    "faceit",
    "5eplay",
    "fastcup",
    "gamersclub",
    "matchzy",
    "perfectworld",
    "popflash",
    "pracc",
    "renown",
    "valve",
    "xplay",
];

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
    pub error_code: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyze_positions: Option<bool>,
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
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

impl EncoderSoftware {
    pub const ALL: &'static [&'static str] = &["VirtualDub", "FFmpeg"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VirtualDub => "VirtualDub",
            Self::FFmpeg => "FFmpeg",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "VirtualDub" => Some(Self::VirtualDub),
            "FFmpeg" => Some(Self::FFmpeg),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

impl RecordingSystem {
    pub const ALL: &'static [&'static str] = &["CS", "HLAE"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CounterStrike => "CS",
            Self::Hlae => "HLAE",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "CS" => Some(Self::CounterStrike),
            "HLAE" => Some(Self::Hlae),
            _ => None,
        }
    }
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

impl RecordingOutput {
    pub const ALL: &'static [&'static str] = &["images", "images-and-video", "video"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Images => "images",
            Self::ImagesAndVideo => "images-and-video",
            Self::Video => "video",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "images" => Some(Self::Images),
            "images-and-video" => Some(Self::ImagesAndVideo),
            "video" => Some(Self::Video),
            _ => None,
        }
    }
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

impl VideoContainer {
    pub const ALL: &'static [&'static str] = &["avi", "mp4", "mkv", "mov"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Avi => "avi",
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "avi" => Some(Self::Avi),
            "mp4" => Some(Self::Mp4),
            "mkv" => Some(Self::Mkv),
            "mov" => Some(Self::Mov),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerSequenceEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "rounds")]
    Rounds,
}

impl PlayerSequenceEvent {
    pub const ALL: &'static [&'static str] = &["kills", "deaths", "rounds"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kills => "kills",
            Self::Deaths => "deaths",
            Self::Rounds => "rounds",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "kills" => Some(Self::Kills),
            "deaths" => Some(Self::Deaths),
            "rounds" => Some(Self::Rounds),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

impl Perspective {
    pub const ALL: &'static [&'static str] = &["player", "enemy"];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Enemy => "enemy",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "player" => Some(Self::Player),
            "enemy" => Some(Self::Enemy),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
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
    pub const ALL: &'static [SheetName] = &[
        Self::General,
        Self::Players,
        Self::Rounds,
        Self::Kills,
        Self::Weapons,
        Self::Clutches,
        Self::Utility,
        Self::PlayersFlashbangMatrix,
    ];

    pub const ALL_NAMES: &'static [&'static str] = &[
        "general",
        "players",
        "rounds",
        "kills",
        "weapons",
        "clutches",
        "utility",
        "players-flashbang-matrix",
    ];

    pub const fn as_str(self) -> &'static str {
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

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "general" => Some(Self::General),
            "players" => Some(Self::Players),
            "rounds" => Some(Self::Rounds),
            "kills" => Some(Self::Kills),
            "weapons" => Some(Self::Weapons),
            "clutches" => Some(Self::Clutches),
            "utility" => Some(Self::Utility),
            "players-flashbang-matrix" => Some(Self::PlayersFlashbangMatrix),
            _ => None,
        }
    }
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
pub struct DaemonStatus {
    pub version: String,
    pub busy: bool,
    pub client_count: usize,
    pub is_dev: bool,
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

impl Default for FfmpegSettings {
    fn default() -> Self {
        Self {
            audio_bitrate: 256,
            constant_rate_factor: 23,
            custom_location_enabled: false,
            custom_executable_location: String::new(),
            video_container: VideoContainer::Mp4,
            video_codec: "libx264".to_string(),
            audio_codec: "libmp3lame".to_string(),
            input_parameters: String::new(),
            output_parameters: String::new(),
        }
    }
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
    pub tick: u64,
    pub player_steam_id: String,
    pub player_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraFocus {
    pub tick: u64,
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    pub number: u32,
    pub start_tick: u64,
    pub end_tick: u64,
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
    pub error_code: Option<u32>,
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
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoQueueState {
    pub videos: Vec<Video>,
    pub is_paused: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddDemoPathsToAnalysesPayload {
    pub demo_paths: Vec<String>,
    pub force: bool,
    pub analyze_positions: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<DemoSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedDemo {
    pub checksum: String,
    pub demo_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UnsupportedDemoReason {
    Source,
    Pov,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedDemo {
    pub demo_path: String,
    pub source: DemoSource,
    pub reason: UnsupportedDemoReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddDemoPathsToAnalysesResult {
    pub added_demos: Vec<AddedDemo>,
    pub skipped_demo_paths: Vec<String>,
    pub unsupported_demos: Vec<UnsupportedDemo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickCommand {
    pub tick: u64,
    pub cmd: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoPayload {
    pub demo_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub focus_steam_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_tick: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_arguments: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commands: Option<Vec<TickCommand>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoFromCliResult {
    pub has_started_game: bool,
}

/// Message names sent from the CLI process to the WebSocket daemon server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CliClientMessageName {
    #[serde(rename = "get-daemon-status")]
    GetDaemonStatus,
    #[serde(rename = "shutdown-daemon")]
    ShutdownDaemon,
    #[serde(rename = "cli-get-database-connection-settings")]
    GetDatabaseConnectionSettings,
    #[serde(rename = "cli-ensure-database-connection")]
    EnsureDatabaseConnection,
    #[serde(rename = "cli-add-demo-paths-to-analyses")]
    AddDemoPathsToAnalyses,
    #[serde(rename = "cli-add-video-to-queue")]
    AddVideoToQueue,
    #[serde(rename = "cli-pause-video-queue")]
    PauseVideoQueue,
    #[serde(rename = "cli-resume-video-queue")]
    ResumeVideoQueue,
    #[serde(rename = "cli-get-video-queue")]
    GetVideoQueue,
    #[serde(rename = "cli-install-hlae")]
    InstallHlae,
    #[serde(rename = "cli-install-virtual-dub")]
    InstallVirtualDub,
    #[serde(rename = "cli-install-ffmpeg")]
    InstallFfmpeg,
    #[serde(rename = "cli-watch-demo")]
    WatchDemo,
}

impl CliClientMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetDaemonStatus => "get-daemon-status",
            Self::ShutdownDaemon => "shutdown-daemon",
            Self::GetDatabaseConnectionSettings => "cli-get-database-connection-settings",
            Self::EnsureDatabaseConnection => "cli-ensure-database-connection",
            Self::AddDemoPathsToAnalyses => "cli-add-demo-paths-to-analyses",
            Self::AddVideoToQueue => "cli-add-video-to-queue",
            Self::PauseVideoQueue => "cli-pause-video-queue",
            Self::ResumeVideoQueue => "cli-resume-video-queue",
            Self::GetVideoQueue => "cli-get-video-queue",
            Self::InstallHlae => "cli-install-hlae",
            Self::InstallVirtualDub => "cli-install-virtual-dub",
            Self::InstallFfmpeg => "cli-install-ffmpeg",
            Self::WatchDemo => "cli-watch-demo",
        }
    }
}

impl fmt::Display for CliClientMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Shared WebSocket server reply/push message names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SharedServerMessageName {
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl SharedServerMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
        }
    }
}

/// Server push message names relevant to CLI clients (full upstream catalog).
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

impl ServerPushMessageName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SettingsUpdated => "settings-updated",
            Self::OptimizeDatabaseSuccess => "optimize-database-success",
            Self::FetchDemosProgress => "demos-to-fetch-progress",
            Self::NavigateToDemo => "navigate-to-demo",
            Self::NavigateToMatch => "navigate-to-match",
            Self::DemosAddedToAnalyses => "demos-added-to-analyses",
            Self::DemosRemovedFromAnalyses => "demos-removed-from-analyses",
            Self::VideoAddedToQueue => "video-added-to-queue",
            Self::VideosRemovedFromQueue => "videos-removed-from-queue",
            Self::VideoUpdated => "video-updated",
            Self::VideoQueuePaused => "video-queue-paused",
            Self::VideoQueueResumed => "video-queue-resumed",
            Self::AnalysisUpdated => "analysis-status-changed",
            Self::InsertingMatchPositions => "inserting-match-positions",
            Self::MatchInserted => "match-inserted",
            Self::FetchLastValveMatchesStart => "fetch-last-valve-matches-start",
            Self::FetchLastValveMatchesSuccess => "fetch-last-valve-matches-success",
            Self::FetchLastValveMatchesError => "fetch-last-valve-matches-error",
            Self::FetchLastValveMatchesSteamIdDetected => "fetch-last-valve-matches-steam-id-detected",
            Self::DownloadsAdded => "downloads-added",
            Self::DownloadDemoExpired => "download-demo-expired",
            Self::DownloadDemoProgress => "download-demo-progress",
            Self::DownloadDemoCorrupted => "download-demo-corrupted",
            Self::DownloadDemoError => "download-error",
            Self::DownloadDemoSuccess => "download-demo-success",
            Self::DownloadDemoInCurrentFolderLoaded => "downloaded-demo-in-current-folder-loaded",
            Self::ExportToXlsxProgress => "export-to-xslx-progress",
            Self::ExportToXlsxSheetProgress => "export-to-xslx-sheet-progress",
            Self::ExportToXlsxSuccess => "export-to-xslx-success",
            Self::ExportToXlsxError => "export-to-xslx-error",
            Self::ExportDemoPlayersVoiceProgress => "export-demo-players-voice-progress",
            Self::ExportDemoPlayersVoiceDone => "export-demo-players-voice-done",
            Self::ExportDemoPlayersVoiceError => "export-demo-players-voice-error",
            Self::StartingCounterStrike => "starting-counter-strike",
            Self::CounterStrikeError => "counter-strike-error",
            Self::ResetTablesStateSuccess => "reset-tables-state-success",
            Self::IgnoredSteamAccountsChanged => "ignored-steam-accounts-changed",
            Self::TeamNamesUpdated => "team-names-updated",
            Self::AddVideoSequence => "add-video-sequence",
        }
    }
}

/// Subset of app video settings used as CLI defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoDefaults {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub show_only_death_notices: bool,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub player_voices_enabled: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub death_notices_duration: f64,
    pub true_view: bool,
}

impl Default for VideoDefaults {
    fn default() -> Self {
        Self {
            recording_system: RecordingSystem::CounterStrike,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            framerate: 60,
            width: 1280,
            height: 720,
            close_game_after_recording: true,
            keep_raw_files_on_game_error: false,
            show_only_death_notices: true,
            show_x_ray: false,
            show_assists: true,
            record_audio: true,
            concatenate_sequences: false,
            output_file_name: String::new(),
            player_voices_enabled: true,
            ffmpeg_settings: FfmpegSettings::default(),
            output_folder_path: String::new(),
            death_notices_duration: 5.0,
            true_view: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoHeaderSummary {
    pub checksum: String,
    pub game: Game,
    pub map_name: String,
    pub tickrate: u32,
}
