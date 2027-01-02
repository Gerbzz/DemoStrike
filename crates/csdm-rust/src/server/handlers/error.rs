// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/handle-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/throw-error-message.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/throw-error-code-or-message.ts

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use thiserror::Error;

use super::types::Game;

/// Exact numeric error codes mirrored from `csdm/common/error-code.ts`.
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

    pub const fn from_u16(value: u16) -> Option<Self> {
        match value {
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
        struct ErrorCodeVisitor;
        impl<'de> Visitor<'de> for ErrorCodeVisitor {
            type Value = ErrorCode;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a valid numeric CSDM ErrorCode")
            }

            fn visit_u64<E: de::Error>(self, v: u64) -> Result<Self::Value, E> {
                u16::try_from(v)
                    .ok()
                    .and_then(ErrorCode::from_u16)
                    .ok_or_else(|| E::custom(format!("unknown ErrorCode: {v}")))
            }

            fn visit_i64<E: de::Error>(self, v: i64) -> Result<Self::Value, E> {
                u16::try_from(v)
                    .ok()
                    .and_then(ErrorCode::from_u16)
                    .ok_or_else(|| E::custom(format!("unknown ErrorCode: {v}")))
            }
        }
        deserializer.deserialize_u16(ErrorCodeVisitor)
    }
}

/// Underlying domain error raised by runtime services before handler normalization.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RuntimeError {
    #[error("{message}")]
    Coded {
        code: ErrorCode,
        message: String,
        game: Option<Game>,
    },
    #[error("{0}")]
    Unexpected(String),
}

impl RuntimeError {
    pub fn coded(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            game: None,
        }
    }

    pub fn coded_with_game(code: ErrorCode, game: Game, message: impl Into<String>) -> Self {
        Self::Coded {
            code,
            message: message.into(),
            game: Some(game),
        }
    }

    pub fn unexpected(message: impl Into<String>) -> Self {
        Self::Unexpected(message.into())
    }

    /// Mirrors `getErrorCodeFromError` (`BaseError` -> `error.code`, else `ErrorCode::UnknownError`).
    pub fn error_code(&self) -> ErrorCode {
        match self {
            Self::Coded { code, .. } => *code,
            Self::Unexpected(_) => ErrorCode::UnknownError,
        }
    }

    pub fn game(&self) -> Option<Game> {
        match self {
            Self::Coded { game, .. } => *game,
            Self::Unexpected(_) => None,
        }
    }

    pub fn message_or_unknown(&self) -> String {
        let msg = self.to_string();
        if msg.is_empty() {
            "Unknown error".to_string()
        } else {
            msg
        }
    }
}

/// Normalized error thrown/returned by a handler to the WebSocket dispatcher.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum HandlerError {
    #[error("error code {}", .0.as_u16())]
    Code(ErrorCode),
    #[error("{0}")]
    Message(String),
    #[error("unknown message name: {0}")]
    UnknownMessage(String),
    #[error("invalid payload for message `{message}`: {details}")]
    InvalidPayload { message: String, details: String },
}

/// Wire representation of `SharedServerMessageName.ReplyError` payload (either numeric `ErrorCode` or string).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ErrorReplyPayload {
    Code(ErrorCode),
    Message(String),
}

impl HandlerError {
    pub fn to_wire_payload(&self) -> ErrorReplyPayload {
        match self {
            Self::Code(code) => ErrorReplyPayload::Code(*code),
            Self::Message(msg) => ErrorReplyPayload::Message(msg.clone()),
            Self::UnknownMessage(name) => {
                ErrorReplyPayload::Message(format!("Unknown message name: {name}"))
            }
            Self::InvalidPayload { message, details } => {
                ErrorReplyPayload::Message(format!("Invalid payload for {message}: {details}"))
            }
        }
    }
}

pub type HandlerResult<T> = Result<T, HandlerError>;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/handle-error.ts
/// Maps any runtime error to its `ErrorCode` (`ErrorCode::UnknownError` if uncoded).
/// Returns `HandlerError::Code(code)`, matching `handleError(error, message): never`.
pub fn handle_error(error: &RuntimeError, _log_message: &str) -> HandlerError {
    HandlerError::Code(error.error_code())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/throw-error-message.ts
/// Maps any runtime error to its display message (or `"Unknown error"`),
/// matching `throwErrorMessage(error, logMessage): never`.
pub fn throw_error_message(error: &RuntimeError, _log_message: &str) -> HandlerError {
    HandlerError::Message(error.message_or_unknown())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/throw-error-code-or-message.ts
/// Returns `HandlerError::Code(code)` when the error carries a known `ErrorCode != UnknownError`,
/// or `HandlerError::Message(message)` otherwise.
pub fn throw_error_code_or_message(error: &RuntimeError, _log_message: &str) -> HandlerError {
    let code = error.error_code();
    if code != ErrorCode::UnknownError {
        HandlerError::Code(code)
    } else {
        HandlerError::Message(error.message_or_unknown())
    }
}

/// Payload pushed on `ServerPushMessageName::CounterStrikeError` and returned by `startCounterStrikeHandler`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterStrikeErrorPayload {
    pub error_code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
}

/// Payload returned by `watchDemoHandler`, `watchPlayer*Handler`, and pushed on `CounterStrikeError`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoErrorPayload {
    pub error_code: ErrorCode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    pub demo_path: String,
}

pub fn build_counter_strike_error_payload(error: &RuntimeError) -> CounterStrikeErrorPayload {
    CounterStrikeErrorPayload {
        error_code: error.error_code(),
        game: error.game(),
    }
}

pub fn build_watch_demo_error_payload(
    error: &RuntimeError,
    demo_path: impl Into<String>,
) -> WatchDemoErrorPayload {
    WatchDemoErrorPayload {
        error_code: error.error_code(),
        game: error.game(),
        demo_path: demo_path.into(),
    }
}
