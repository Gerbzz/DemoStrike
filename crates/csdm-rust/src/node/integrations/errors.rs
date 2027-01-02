// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/abort-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/base-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/invalid-file-extension.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/invalid-json.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/network-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/errors/player-not-found.ts

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error code numeric identifiers matching `src/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u16)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    PlayerNotFound = 406,
    DownloadFolderNotExists = 411,
    DownloadFolderNotDefined = 412,
    DecodeShareCodeError = 413,
    MatchAlreadyInDownloadQueue = 414,
    MatchAlreadyDownloaded = 415,
    DemoLinkExpired = 416,
    WriteDemoInfoFileError = 417,
    BoilerNoMatchesFound = 806,
    InvalidShareCode = 850,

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

    SteamAccountNotFound = 2001,
    InvalidSteamCommunityUrl = 2002,

    InvalidFileExtension = 4101,
    InvalidJson = 4102,
}

impl ErrorCode {
    pub const fn as_u16(self) -> u16 {
        self as u16
    }
}

/// Ported from `node/errors/abort-error.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("AbortError")]
pub struct AbortError;

impl AbortError {
    pub const NAME: &'static str = "AbortError";

    pub const fn new() -> Self {
        Self
    }
}

impl Default for AbortError {
    fn default() -> Self {
        Self::new()
    }
}

/// Lightweight cooperative cancellation token mirroring `AbortSignal`.
#[derive(Debug, Clone, Default)]
pub struct AbortSignal {
    aborted: Arc<AtomicBool>,
}

impl AbortSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn abort(&self) {
        self.aborted.store(true, Ordering::SeqCst);
    }

    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::SeqCst)
    }
}

/// Ported from `throwIfAborted(signal?: AbortSignal)` in `node/errors/abort-error.ts`.
pub fn throw_if_aborted(signal: Option<&AbortSignal>) -> Result<(), AbortError> {
    if let Some(sig) = signal
        && sig.is_aborted()
    {
        return Err(AbortError);
    }
    Ok(())
}

/// Ported from `node/errors/base-error.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct BaseError {
    pub code: ErrorCode,
    pub message: String,
    pub cause: Option<String>,
}

impl BaseError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            cause: None,
        }
    }

    pub fn with_cause(code: ErrorCode, message: impl Into<String>, cause: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            cause: Some(cause.into()),
        }
    }
}

/// Core node-level errors ported from `node/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum NodeError {
    #[error("AbortError")]
    Abort(#[from] AbortError),

    #[error("Invalid file extension")]
    InvalidFileExtension,

    #[error("Invalid JSON")]
    InvalidJson,

    #[error("Network error")]
    NetworkError,

    #[error("Player not found")]
    PlayerNotFound,

    #[error("{0}")]
    Base(#[from] BaseError),
}

impl NodeError {
    pub fn code(&self) -> Option<ErrorCode> {
        match self {
            Self::Abort(_) => None,
            Self::InvalidFileExtension => Some(ErrorCode::InvalidFileExtension),
            Self::InvalidJson => Some(ErrorCode::InvalidJson),
            Self::NetworkError => Some(ErrorCode::NetworkError),
            Self::PlayerNotFound => Some(ErrorCode::PlayerNotFound),
            Self::Base(base) => Some(base.code),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abort_signal_triggers_abort_error() {
        let signal = AbortSignal::new();
        assert!(throw_if_aborted(None).is_ok());
        assert!(throw_if_aborted(Some(&signal)).is_ok());
        signal.abort();
        assert_eq!(throw_if_aborted(Some(&signal)), Err(AbortError));
    }

    #[test]
    fn node_error_codes_and_messages_match_upstream() {
        assert_eq!(NodeError::InvalidFileExtension.code(), Some(ErrorCode::InvalidFileExtension));
        assert_eq!(NodeError::InvalidFileExtension.to_string(), "Invalid file extension");
        assert_eq!(NodeError::InvalidJson.code(), Some(ErrorCode::InvalidJson));
        assert_eq!(NodeError::InvalidJson.to_string(), "Invalid JSON");
        assert_eq!(NodeError::NetworkError.code(), Some(ErrorCode::NetworkError));
        assert_eq!(NodeError::NetworkError.to_string(), "Network error");
        assert_eq!(NodeError::PlayerNotFound.code(), Some(ErrorCode::PlayerNotFound));
        assert_eq!(NodeError::PlayerNotFound.to_string(), "Player not found");

        let base = BaseError::with_cause(ErrorCode::UnknownError, "boom", "inner");
        assert_eq!(base.code.as_u16(), 1);
        assert_eq!(base.cause.as_deref(), Some("inner"));
    }
}
