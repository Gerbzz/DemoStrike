// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/get-windows-exe-version.ts

//! Parses embedded `VS_VERSION_INFO` / `VS_FIXEDFILEINFO` resources from Windows PE executables.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use thiserror::Error;

/// Maximum prefix read from an executable when scanning for `VS_VERSION_INFO` (512 KiB).
pub const EXE_VERSION_SCAN_BUFFER_SIZE: usize = 1024 * 512;

/// UTF-16LE encoding of `"VS_VERSION_INFO"` (15 characters × 2 bytes = 30 bytes).
const VS_VERSION_INFO_UTF16LE: [u8; 30] = [
    b'V', 0, b'S', 0, b'_', 0, b'V', 0, b'E', 0, b'R', 0, b'S', 0, b'I', 0, b'O', 0, b'N', 0,
    b'_', 0, b'I', 0, b'N', 0, b'F', 0, b'O', 0,
];

/// Errors raised while reading or parsing a Windows executable's version info.
#[derive(Debug, Error)]
pub enum WindowsExeVersionError {
    #[error("Version info not found")]
    VersionInfoNotFound,
    #[error("Truncated VS_FIXEDFILEINFO structure")]
    TruncatedVersionInfo,
    #[error("I/O error while reading executable: {0}")]
    Io(#[from] io::Error),
}

/// Parses a `major.minor.patch.build` version string from raw PE executable bytes containing
/// an embedded `VS_VERSION_INFO` resource.
///
/// Layout relative to the `"VS_VERSION_INFO"` UTF-16LE key match:
/// - `+0..30`: `"VS_VERSION_INFO"` in UTF-16LE
/// - `+30..32`: UTF-16LE null terminator
/// - `+32..34`: 2 bytes DWORD-alignment padding
/// - `+34`: `VS_FIXEDFILEINFO` start (`dwSignature`, `dwStrucVersion`, `dwFileVersionMS`, `dwFileVersionLS`)
pub fn parse_windows_exe_version_from_bytes(
    buffer: &[u8],
) -> Result<String, WindowsExeVersionError> {
    let index = buffer
        .windows(VS_VERSION_INFO_UTF16LE.len())
        .position(|w| w == VS_VERSION_INFO_UTF16LE)
        .ok_or(WindowsExeVersionError::VersionInfoNotFound)?;

    let base = index + VS_VERSION_INFO_UTF16LE.len() + 2 + 2;
    if base + 16 > buffer.len() {
        return Err(WindowsExeVersionError::TruncatedVersionInfo);
    }

    let file_version_ms = u32::from_le_bytes([
        buffer[base + 8],
        buffer[base + 9],
        buffer[base + 10],
        buffer[base + 11],
    ]);
    let file_version_ls = u32::from_le_bytes([
        buffer[base + 12],
        buffer[base + 13],
        buffer[base + 14],
        buffer[base + 15],
    ]);

    let major = (file_version_ms >> 16) & 0xffff;
    let minor = file_version_ms & 0xffff;
    let patch = (file_version_ls >> 16) & 0xffff;
    let build = file_version_ls & 0xffff;

    Ok(format!("{major}.{minor}.{patch}.{build}"))
}

/// Reads up to 512 KiB from `executable_path` and parses its embedded `VS_VERSION_INFO`.
pub fn get_windows_exe_version(executable_path: &Path) -> Result<String, WindowsExeVersionError> {
    let mut file = File::open(executable_path)?;
    let mut buffer = vec![0u8; EXE_VERSION_SCAN_BUFFER_SIZE];
    let mut total_read = 0usize;
    while total_read < buffer.len() {
        let n = file.read(&mut buffer[total_read..])?;
        if n == 0 {
            break;
        }
        total_read += n;
    }
    buffer.truncate(total_read);
    parse_windows_exe_version_from_bytes(&buffer)
}
