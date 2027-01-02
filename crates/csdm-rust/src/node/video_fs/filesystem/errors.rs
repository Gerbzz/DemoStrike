// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/errors/file-not-found.ts

//! Filesystem errors matching CS Demo Manager's filesystem and validation error classes.

use super::super::types::ErrorCode;
use std::io;
use thiserror::Error;

/// Errors raised by filesystem helpers in `video_fs::filesystem`.
#[derive(Debug, Error)]
pub enum FilesystemError {
    #[error("File not found: {0}")]
    FileNotFound(String),
    #[error("Invalid file extension")]
    InvalidFileExtension,
    #[error("Invalid JSON")]
    InvalidJson,
    #[error("Unsupported image format. Only PNG and JPG are supported")]
    UnsupportedImageFormat,
    #[error("Unsupported image format: {0}")]
    UnsupportedImageExtension(String),
    #[error("Invalid PNG file")]
    InvalidPngFile,
    #[error("Invalid JPEG file")]
    InvalidJpegFile,
    #[error("Invalid JPEG structure")]
    InvalidJpegStructure,
    #[error("Base64 decode error: {0}")]
    InvalidBase64(String),
    #[error("Gzip decompression error: {0}")]
    GzipError(String),
    #[error("Archive download/extract error: {0}")]
    ArchiveError(String),
    #[error("Filesystem I/O error: {0}")]
    Io(#[from] io::Error),
}

impl FilesystemError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::FileNotFound(_) => ErrorCode::FileNotFound,
            Self::InvalidFileExtension => ErrorCode::InvalidFileExtension,
            Self::InvalidJson => ErrorCode::InvalidJson,
            _ => ErrorCode::UnknownError,
        }
    }
}
