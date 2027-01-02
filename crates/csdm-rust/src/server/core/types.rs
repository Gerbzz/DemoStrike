//! Self-contained wire protocol, error code, and domain types for `server::core`.
//!
//! Uses only `std`, `serde`, `serde_json`, `thiserror`, and `chrono` so this module
//! stays 100% self-contained while faithfully matching `cs-demo-manager`'s JSON wire schema.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

static UUID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Generates a standards-formatted RFC 4122 v4 UUID string using only `std`.
pub fn generate_uuid_v4() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = UUID_COUNTER.fetch_add(1, Ordering::Relaxed) as u128;
    let pid = std::process::id() as u128;

    let mut a = (nanos as u64) ^ ((seq as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut b = ((nanos >> 64) as u64) ^ ((pid as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9)) ^ (seq as u64);

    // SplitMix64 mixing steps for strong dispersion without extra crates.
    a = splitmix64(a);
    b = splitmix64(b ^ a.rotate_left(17));

    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&a.to_be_bytes());
    bytes[8..].copy_from_slice(&b.to_be_bytes());

    // Set version 4 and RFC 4122 variant bits.
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15],
    )
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Numeric error codes shared across server, CLI, renderer, and main processes.
/// Wire representation is the exact `u16` numeric code defined in `common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum ErrorCode {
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

impl Serialize for ErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(self.as_u16())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u16::deserialize(deserializer)?;
        ErrorCode::from_u16(code)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown ErrorCode: {code}")))
    }
}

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
    pub const ALL: [Game; 3] = [Game::Csgo, Game::Cs2, Game::Cs2Lt];

    pub const fn as_str(self) -> &'static str {
        match self {
            Game::Csgo => "CSGO",
            Game::Cs2 => "CS2",
            Game::Cs2Lt => "CS2 LT",
        }
    }

    pub fn from_str_value(value: &str) -> Option<Self> {
        match value {
            "CSGO" => Some(Game::Csgo),
            "CS2" => Some(Game::Cs2),
            "CS2 LT" => Some(Game::Cs2Lt),
            _ => None,
        }
    }
}

pub fn is_valid_game(value: &str) -> bool {
    Game::from_str_value(value).is_some()
}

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

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("{message}")]
    Coded {
        code: ErrorCode,
        message: String,
        game: Option<Game>,
        cause: Option<String>,
    },
    #[error("network error: {0}")]
    Network(String),
    #[error("operation aborted: {0}")]
    Aborted(String),
    #[error("command failed ({code:?}): {message}")]
    Command {
        code: ErrorCode,
        message: String,
        output: String,
    },
    #[error("corrupted demo: {0}")]
    CorruptedDemo(String),
    #[error("invalid demo header: {0}")]
    InvalidDemoHeader(String),
    #[error("match is already in download queue")]
    MatchAlreadyInDownloadQueue,
    #[error("match is already downloaded")]
    MatchAlreadyDownloaded,
    #[error("download link expired")]
    DownloadLinkExpired,
    #[error("failed to write demo .info file: {0}")]
    WriteDemoInfoFile(String),
    #[error("Counter-Strike is not connected")]
    CounterStrikeNotConnected,
    #[error("Counter-Strike did not respond in time")]
    CounterStrikeNoResponse,
    #[error("unsupported demo archive: {0}")]
    UnsupportedDemoArchive(String),
    #[error("WebSocket server is not listening")]
    ServerNotListening,
    #[error("main process socket is not connected")]
    MainProcessNotConnected,
    #[error("missing request URL")]
    MissingRequestUrl,
    #[error("unknown error: {0}")]
    Unknown(String),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

impl ServerError {
    pub fn coded(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            game: None,
            cause: None,
        }
    }

    pub fn coded_for_game(code: ErrorCode, game: Game, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            game: Some(game),
            cause: None,
        }
    }

    pub fn error_code(&self) -> ErrorCode {
        match self {
            Self::Coded { code, .. } => *code,
            Self::Network(_) => ErrorCode::NetworkError,
            Self::Command { code, .. } => *code,
            Self::CorruptedDemo(_) => ErrorCode::AnalyzeCorruptedDemo,
            Self::InvalidDemoHeader(_) => ErrorCode::InvalidDemoHeader,
            Self::MatchAlreadyInDownloadQueue => ErrorCode::MatchAlreadyInDownloadQueue,
            Self::MatchAlreadyDownloaded => ErrorCode::MatchAlreadyDownloaded,
            Self::DownloadLinkExpired => ErrorCode::DemoLinkExpired,
            Self::WriteDemoInfoFile(_) => ErrorCode::WriteDemoInfoFileError,
            Self::CounterStrikeNotConnected => ErrorCode::CounterStrikeNotConnected,
            Self::CounterStrikeNoResponse => ErrorCode::CounterStrikeNoResponse,
            Self::Aborted(_)
            | Self::UnsupportedDemoArchive(_)
            | Self::ServerNotListening
            | Self::MainProcessNotConnected
            | Self::MissingRequestUrl
            | Self::Unknown(_)
            | Self::Json(_)
            | Self::Io(_) => ErrorCode::UnknownError,
        }
    }

    pub fn game(&self) -> Option<Game> {
        match self {
            Self::Coded { game, .. } => *game,
            _ => None,
        }
    }

    pub fn is_abort(&self) -> bool {
        matches!(self, Self::Aborted(_))
    }

    pub fn is_network(&self) -> bool {
        matches!(self, Self::Network(_))
    }

    pub fn is_corrupted_demo(&self) -> bool {
        matches!(self, Self::CorruptedDemo(_))
    }

    pub fn is_invalid_demo_header(&self) -> bool {
        matches!(self, Self::InvalidDemoHeader(_))
    }

    pub fn command_output(&self) -> Option<&str> {
        match self {
            Self::Command { output, .. } => Some(output.as_str()),
            _ => None,
        }
    }

    pub fn cause_detail(&self) -> Option<&str> {
        match self {
            Self::Coded { cause, .. } => cause.as_deref(),
            _ => None,
        }
    }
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    Ffmpeg,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    pub constant_rate_factor: u32,
    #[serde(default)]
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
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
    pub sequences: Vec<serde_json::Value>,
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
    pub sequences: Vec<serde_json::Value>,
    pub true_view: bool,
}

#[derive(Debug, Clone, Default)]
pub struct VideoUpdate {
    pub status: Option<VideoStatus>,
    pub output: Option<String>,
    pub error_code: Option<ErrorCode>,
    pub current_sequence: Option<u32>,
    pub current_sequence_position: Option<u32>,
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

impl From<DownloadSource> for DemoSource {
    fn from(source: DownloadSource) -> Self {
        match source {
            DownloadSource::Valve => DemoSource::Valve,
            DownloadSource::Faceit => DemoSource::FaceIt,
            DownloadSource::FiveEPlay => DemoSource::FiveEPlay,
            DownloadSource::Renown => DemoSource::Renown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadStatus {
    #[serde(rename = "not-downloaded")]
    NotDownloaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "corrupted")]
    Corrupted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveFormat {
    #[serde(rename = "zip")]
    Zip,
    #[serde(rename = "gz")]
    Gz,
    #[serde(rename = "bz2")]
    Bz2,
    #[serde(rename = "zst")]
    Zst,
}

impl ArchiveFormat {
    pub const ALL: [ArchiveFormat; 4] = [
        ArchiveFormat::Zip,
        ArchiveFormat::Gz,
        ArchiveFormat::Bz2,
        ArchiveFormat::Zst,
    ];

    pub const fn extension(self) -> &'static str {
        match self {
            ArchiveFormat::Zip => "zip",
            ArchiveFormat::Gz => "gz",
            ArchiveFormat::Bz2 => "bz2",
            ArchiveFormat::Zst => "zst",
        }
    }

    pub const fn is_single_stream(self) -> bool {
        !matches!(self, ArchiveFormat::Zip)
    }
}

/// Detects the archive format from a demo URL pathname (stripping query/fragment).
pub fn get_archive_format_from_demo_url(demo_url: &str) -> Option<ArchiveFormat> {
    let without_fragment = demo_url.split('#').next().unwrap_or(demo_url);
    let pathname = without_fragment
        .split('?')
        .next()
        .unwrap_or(without_fragment)
        .to_ascii_lowercase();

    ArchiveFormat::ALL
        .into_iter()
        .find(|format| pathname.ends_with(&format!(".{}", format.extension())))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoProgressPayload {
    pub match_id: String,
    pub progress: f64,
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
    pub match_data: serde_json::Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protobuf_bytes: Option<Vec<u8>>,
}

impl Download {
    pub fn from_valve_match(valve_match: &ValveMatchRecord) -> Self {
        Self {
            source: DownloadSource::Valve,
            game: valve_match.game,
            match_id: valve_match.id.clone(),
            file_name: valve_match.name.clone(),
            demo_url: valve_match.demo_url.clone(),
            match_data: serde_json::to_value(valve_match).unwrap_or(serde_json::Value::Null),
            match_date: Some(valve_match.date.clone()),
            protobuf_bytes: valve_match.protobuf_bytes.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoSuccess {
    pub download: Download,
    pub demo_checksum: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoRecord {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    pub date: String,
    pub map_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatchRecord {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protobuf_bytes: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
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
pub struct DaemonInfo {
    pub port: u16,
    pub pid: u32,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DatabaseMode {
    #[serde(rename = "embedded")]
    Embedded,
    #[serde(rename = "external")]
    External,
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_concurrent_analyses: Option<usize>,
    pub analyze_positions: bool,
    #[serde(default)]
    pub compute_time_to_damage: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_path: Option<String>,
    pub download_valve_demos_at_startup: bool,
    pub download_faceit_demos_at_startup: bool,
    pub download_renown_demos_at_startup: bool,
    pub download_valve_demos_in_background: bool,
    pub download_faceit_demos_in_background: bool,
    pub download_renown_demos_in_background: bool,
    pub download_5eplay_demos_at_startup: bool,
    pub download_5eplay_demos_in_background: bool,
    pub analyze_downloaded_demos: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosSettings {
    #[serde(default)]
    pub show_all_folders: bool,
    #[serde(default)]
    pub current_folder_path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerSettings {
    #[serde(default)]
    pub analyze: AnalyzeSettings,
    #[serde(default)]
    pub download: DownloadSettings,
    #[serde(default)]
    pub demos: DemosSettings,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExportXlsxOutputType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "folder")]
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportToXlsxSuccessPayload {
    pub output_type: ExportXlsxOutputType,
    pub output_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemoPlayersVoiceProgressPayload {
    pub demo_number: usize,
    pub total_demo_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemoPlayersVoiceErrorPayload {
    pub error_code: ErrorCode,
    pub demo_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimestampName {
    #[serde(rename = "SyncWithSteam")]
    SyncWithSteam,
    #[serde(rename = "FfmpegUpdate")]
    FfmpegUpdate,
    #[serde(rename = "HlaeUpdate")]
    HlaeUpdate,
}
