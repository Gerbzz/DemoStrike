// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/access-denied-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-already-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-executable-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-no-response.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-not-connected.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-not-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/custom-counter-strike-executable-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/demo-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/game-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/hlae-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/invalid-demo-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/missing-player-slot-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/no-deaths-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/no-kills-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/not-rounds-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/start-counter-strike-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/steam-not-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/unsupported-game.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/video-config-file-not-found.ts

use crate::node::cs_demo::types::{ErrorCode, Game};
use thiserror::Error;

/// Unified error type faithfully mirroring all 19 Counter-Strike launcher error classes
/// plus supporting I/O and configuration errors.
#[derive(Debug, Error)]
pub enum CounterStrikeError {
    #[error("Access denied")]
    AccessDenied,

    #[error("Counter-Strike is already running")]
    CounterStrikeAlreadyRunning { game: Game },

    #[error("CS executable not found")]
    CounterStrikeExecutableNotFound { game: Game },

    #[error("CS has not responded to the WS message")]
    CounterStrikeNoResponse,

    #[error("CS is not connected to the WS server")]
    CounterStrikeNotConnected,

    #[error("CS is not running")]
    CounterStrikeNotRunning,

    #[error("Custom CS executable not found")]
    CustomCounterStrikeExecutableNotFound { game: Game },

    #[error("Demo not found")]
    DemoNotFound,

    #[error("Game error")]
    GameError,

    #[error("HLAE error")]
    HlaeError,

    #[error("Invalid demo path")]
    InvalidDemoPath,

    #[error("Missing player slot")]
    MissingPlayerSlot,

    #[error("No deaths found")]
    NoDeathsFound,

    #[error("No kills found")]
    NoKillsFound,

    #[error("No rounds found")]
    NoRoundsFound,

    #[error("Failed to start Counter-Strike: {output}")]
    StartCounterStrikeError { output: String },

    #[error("Steam is not running")]
    SteamNotRunning,

    #[error("{game} is not supported on this platform")]
    UnsupportedGame { game: Game },

    #[error("CS video config file not found")]
    CounterStrikeVideoConfigNotFound,

    #[error("File not found: {path}")]
    FileNotFound { path: String },

    #[error("Invalid demo header: {reason}")]
    InvalidDemoHeader { reason: String },

    #[error("Raw files not found")]
    RawFilesNotFound,

    #[error("FFmpeg is not installed")]
    FfmpegNotInstalled,

    #[error("HLAE is not installed")]
    HlaeNotInstalled,

    #[error("HLAE is available only on Windows")]
    HlaeWindowsOnly,

    #[error("Operation aborted")]
    Aborted,

    #[error("No coordinates received from the game")]
    MissingCaptureCoordinates,

    #[error("VDF error: {0}")]
    Vdf(#[from] crate::node::cs_demo::vdf::VdfError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl CounterStrikeError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::AccessDenied => ErrorCode::AccessDenied,
            Self::CounterStrikeAlreadyRunning { .. } => ErrorCode::CounterStrikeAlreadyRunning,
            Self::CounterStrikeExecutableNotFound { .. } => {
                ErrorCode::CounterStrikeExecutableNotFound
            }
            Self::CounterStrikeNoResponse => ErrorCode::CounterStrikeNoResponse,
            Self::CounterStrikeNotConnected => ErrorCode::CounterStrikeNotConnected,
            Self::CounterStrikeNotRunning => ErrorCode::CounterStrikeNotRunning,
            Self::CustomCounterStrikeExecutableNotFound { .. } => {
                ErrorCode::CustomCounterStrikeExecutableNotFound
            }
            Self::DemoNotFound => ErrorCode::DemoNotFound,
            Self::GameError => ErrorCode::GameError,
            Self::HlaeError => ErrorCode::HlaeError,
            Self::InvalidDemoPath => ErrorCode::InvalidDemoPath,
            Self::MissingPlayerSlot => ErrorCode::MissingPlayerSlot,
            Self::NoDeathsFound => ErrorCode::NoDeathsFound,
            Self::NoKillsFound => ErrorCode::NoKillsFound,
            Self::NoRoundsFound => ErrorCode::NoRoundsFound,
            Self::StartCounterStrikeError { .. } => ErrorCode::StartCounterStrikeError,
            Self::SteamNotRunning => ErrorCode::SteamNotRunning,
            Self::UnsupportedGame { .. } => ErrorCode::UnsupportedGame,
            Self::CounterStrikeVideoConfigNotFound => ErrorCode::CounterStrikeVideoConfigNotFound,
            Self::FileNotFound { .. } => ErrorCode::FileNotFound,
            Self::InvalidDemoHeader { .. } => ErrorCode::InvalidDemoHeader,
            Self::RawFilesNotFound => ErrorCode::RawFilesNotFound,
            Self::FfmpegNotInstalled => ErrorCode::FfmpegNotInstalled,
            Self::HlaeNotInstalled => ErrorCode::HlaeNotInstalled,
            Self::HlaeWindowsOnly
            | Self::Aborted
            | Self::MissingCaptureCoordinates
            | Self::Vdf(_)
            | Self::Io(_)
            | Self::Json(_) => ErrorCode::UnknownError,
        }
    }

    pub const fn game(&self) -> Option<Game> {
        match self {
            Self::CounterStrikeAlreadyRunning { game }
            | Self::CounterStrikeExecutableNotFound { game }
            | Self::CustomCounterStrikeExecutableNotFound { game }
            | Self::UnsupportedGame { game } => Some(*game),
            _ => None,
        }
    }
}
