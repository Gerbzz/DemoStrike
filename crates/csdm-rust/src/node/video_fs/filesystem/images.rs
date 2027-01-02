// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/image.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-image-information.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-png-information.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-jpg-information.ts

//! Image format detection and binary PNG/JPEG header dimension parsers.

use super::super::types::{ImageInformation, base64_encode};
use super::errors::FilesystemError;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Supported image formats matching `ImageFormat = 'png' | 'jpeg'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageFormat {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "jpeg")]
    Jpeg,
}

impl ImageFormat {
    pub const fn file_extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }
}

/// PNG 8-byte file signature (`\x89PNG\r\n\x1a\n`).
pub const PNG_HEADER_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Returns `true` if `value` starts with `data:image/png;base64,`.
pub fn is_png_base64_string(value: &str) -> bool {
    value.starts_with("data:image/png;base64,")
}

/// Detects the image format from a Base64 data URI prefix.
pub fn get_image_format_from_base64(base64: &str) -> Option<ImageFormat> {
    if base64.starts_with("data:image/png;base64,") {
        return Some(ImageFormat::Png);
    }
    if base64.starts_with("data:image/jpeg;base64,")
        || base64.starts_with("data:image/jpg;base64,")
    {
        return Some(ImageFormat::Jpeg);
    }
    None
}

/// Strips any `data:image/(png|jpeg|jpg);base64,` prefix from a Base64 string.
pub fn strip_image_data_uri_prefix(base64: &str) -> &str {
    for prefix in [
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/jpg;base64,",
    ] {
        if let Some(rest) = base64.strip_prefix(prefix) {
            return rest;
        }
    }
    base64
}

/// Reads an image file after verifying its extension is `.png`, `.jpg`, or `.jpeg`.
pub fn read_image_file(file_path: &Path) -> Result<Vec<u8>, FilesystemError> {
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();
    if !matches!(ext.as_str(), ".png" | ".jpg" | ".jpeg") {
        return Err(FilesystemError::UnsupportedImageExtension(ext));
    }
    Ok(fs::read(file_path)?)
}

/// Parses width, height, and data URI from raw PNG bytes.
pub fn parse_png_information(buffer: &[u8]) -> Result<ImageInformation, FilesystemError> {
    if buffer.len() < 24 || buffer[..8] != PNG_HEADER_SIGNATURE {
        return Err(FilesystemError::InvalidPngFile);
    }
    let width = u32::from_be_bytes([buffer[16], buffer[17], buffer[18], buffer[19]]);
    let height = u32::from_be_bytes([buffer[20], buffer[21], buffer[22], buffer[23]]);
    Ok(ImageInformation {
        width,
        height,
        base64: format!("data:image/png;base64, {}", base64_encode(buffer)),
    })
}

/// Reads a PNG file from disk and parses its dimensions and Base64 data URI.
pub fn get_png_information(file_path: &Path) -> Result<ImageInformation, FilesystemError> {
    let buffer = fs::read(file_path)?;
    parse_png_information(&buffer)
}

/// Parses width, height, and data URI from raw JPEG bytes by locating its SOF segment.
pub fn parse_jpg_information(buffer: &[u8]) -> Result<ImageInformation, FilesystemError> {
    // JPEG signature is 0xFF 0xD8 (SOI marker).
    if buffer.len() < 2 || buffer[0] != 0xff || buffer[1] != 0xd8 {
        return Err(FilesystemError::InvalidJpegFile);
    }

    let mut offset = 2usize;
    let mut width = 0u32;
    let mut height = 0u32;

    while offset < buffer.len() {
        if buffer[offset] != 0xff {
            return Err(FilesystemError::InvalidJpegStructure);
        }
        if offset + 1 >= buffer.len() {
            break;
        }
        let marker_type = buffer[offset + 1];
        offset += 2;

        // SOF markers are in 0xC0..=0xCF excluding 0xC4 (DHT), 0xC8 (JPG), and 0xCC (DAC).
        let is_sof = matches!(
            marker_type,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf
        );
        if is_sof {
            if offset + 7 > buffer.len() {
                return Err(FilesystemError::InvalidJpegStructure);
            }
            height = u16::from_be_bytes([buffer[offset + 3], buffer[offset + 4]]) as u32;
            width = u16::from_be_bytes([buffer[offset + 5], buffer[offset + 6]]) as u32;
            break;
        }

        if offset + 2 > buffer.len() {
            break;
        }
        let segment_length = u16::from_be_bytes([buffer[offset], buffer[offset + 1]]) as usize;
        if segment_length < 2 {
            return Err(FilesystemError::InvalidJpegStructure);
        }
        offset = offset.saturating_add(segment_length);
    }

    Ok(ImageInformation {
        width,
        height,
        base64: format!("data:image/jpeg;base64,{}", base64_encode(buffer)),
    })
}

/// Reads a JPEG file from disk and parses its dimensions and Base64 data URI.
pub fn get_jpg_information(file_path: &Path) -> Result<ImageInformation, FilesystemError> {
    let buffer = fs::read(file_path)?;
    parse_jpg_information(&buffer)
}

/// Reads a PNG or JPG image from disk and parses its dimensions and Base64 data URI.
pub fn get_image_information(file_path: &Path) -> Result<ImageInformation, FilesystemError> {
    let lower = file_path.to_string_lossy().to_ascii_lowercase();
    if lower.ends_with(".png") {
        return get_png_information(file_path);
    }
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        return get_jpg_information(file_path);
    }
    Err(FilesystemError::UnsupportedImageFormat)
}
