// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/command-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/ffmpeg-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/ffmpeg-not-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/hlae-not-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/invalid-ffmpeg-executable.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/invalid-hlae-executable.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/no-sequences-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/raw-files-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/virtual-dub-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/virtual-dub-not-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/errors/wav-file-not-found.ts

//! Typed error definitions for video generation, FFmpeg, HLAE, and VirtualDub.

use super::super::filesystem::FilesystemError;
use super::super::os::WindowsExeVersionError;
use super::super::types::ErrorCode;
use std::io;
use thiserror::Error;

/// Structured command execution error mirroring `CommandError`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
    pub output: String,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            output: output.into(),
        }
    }
}

/// Errors raised across `video_fs::video`.
#[derive(Debug, Error)]
pub enum VideoError {
    #[error("FFmpeg error")]
    FfmpegError(CommandError),
    #[error("FFmpeg is not installed")]
    FfmpegNotInstalled,
    #[error("HLAE is not installed")]
    HlaeNotInstalled,
    #[error("Invalid FFmpeg executable")]
    InvalidFfmpegExecutable,
    #[error("Invalid HLAE executable")]
    InvalidHlaeExecutable,
    #[error("No sequences found")]
    NoSequencesFound,
    #[error("Raw files not found")]
    RawFilesNotFound,
    #[error("VirtualDub error")]
    VirtualDubError,
    #[error("VirtualDub is not installed")]
    VirtualDubNotInstalled,
    #[error("WAV file not found")]
    WavFileNotFound,
    #[error("Steam is not running")]
    SteamNotRunning,
    #[error("Game error")]
    GameError(String),
    #[error("HLAE error: {0}")]
    HlaeError(String),
    #[error("Operation aborted")]
    Aborted,
    #[error("{0}")]
    UnsupportedPlatform(String),
    #[error("{0}")]
    External(String),
    #[error("Filesystem error: {0}")]
    Filesystem(#[from] FilesystemError),
    #[error("Windows executable version error: {0}")]
    ExeVersion(#[from] WindowsExeVersionError),
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
}

impl VideoError {
    pub fn ffmpeg_error(output: impl Into<String>) -> Self {
        Self::FfmpegError(CommandError::new(
            ErrorCode::FfmpegError,
            "FFmpeg error",
            output,
        ))
    }

    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::FfmpegError(err) => err.code,
            Self::FfmpegNotInstalled => ErrorCode::FfmpegNotInstalled,
            Self::HlaeNotInstalled => ErrorCode::HlaeNotInstalled,
            Self::InvalidFfmpegExecutable => ErrorCode::InvalidFfmpegExecutable,
            Self::InvalidHlaeExecutable => ErrorCode::InvalidHlaeExecutable,
            Self::NoSequencesFound => ErrorCode::NoSequencesFound,
            Self::RawFilesNotFound => ErrorCode::RawFilesNotFound,
            Self::VirtualDubError => ErrorCode::VirtualDubError,
            Self::VirtualDubNotInstalled => ErrorCode::VirtualDubNotInstalled,
            Self::WavFileNotFound => ErrorCode::WavFileNotFound,
            Self::SteamNotRunning => ErrorCode::SteamNotRunning,
            Self::GameError(_) => ErrorCode::GameError,
            Self::HlaeError(_) => ErrorCode::HlaeError,
            Self::Filesystem(err) => err.error_code(),
            Self::Aborted
            | Self::UnsupportedPlatform(_)
            | Self::External(_)
            | Self::ExeVersion(_)
            | Self::Io(_) => ErrorCode::UnknownError,
        }
    }

    pub fn command_output(&self) -> Option<&str> {
        match self {
            Self::FfmpegError(err) => Some(err.output.as_str()),
            _ => None,
        }
    }
}
