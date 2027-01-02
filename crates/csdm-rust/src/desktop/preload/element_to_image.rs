// Ported from: rust-candidate/upstream/cs-demo-manager/src/preload/element-to-image.ts

//! Element-to-PNG export dialog options, canvas capture layout, and pure-Rust base64 PNG writer.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::desktop::types::{DesktopError, FileFilter, SaveDialogOptions};

/// Default CSS background variable sampled when capturing an HTML element (`--gray-50`).
pub const ELEMENT_CAPTURE_BG_CSS_VAR: &str = "--gray-50";

/// Margin (in pixels) added around each side of the exported element (`10px`, totaling `+20px`).
pub const ELEMENT_CAPTURE_MARGIN_PX: u32 = 10;

/// Options mirroring `ElementToImageOptions` (with explicit pixel dimensions for headless/native Rust).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementToImageOptions {
    pub element_width: u32,
    pub element_height: u32,
    pub file_name: String,
    pub title: String,
}

/// Computed capture dimensions passed to the PNG rasterizer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementCaptureLayout {
    pub width: u32,
    pub height: u32,
    pub margin_px: u32,
    pub background_css_var: String,
}

/// Build the native save dialog options matching `element-to-image.ts`.
pub fn build_element_save_dialog_options(options: &ElementToImageOptions) -> SaveDialogOptions {
    SaveDialogOptions {
        default_path: Some(format!("{}.png", options.file_name)),
        title: Some(options.title.clone()),
        button_label: None,
        filters: vec![FileFilter {
            name: "PNG".to_string(),
            extensions: vec!["png".to_string()],
        }],
    }
}

/// Compute padded capture layout (`clientWidth + 20`, `clientHeight + 20`, `margin: 10px`).
pub fn compute_element_capture_layout(options: &ElementToImageOptions) -> ElementCaptureLayout {
    ElementCaptureLayout {
        width: options.element_width.saturating_add(ELEMENT_CAPTURE_MARGIN_PX * 2),
        height: options.element_height.saturating_add(ELEMENT_CAPTURE_MARGIN_PX * 2),
        margin_px: ELEMENT_CAPTURE_MARGIN_PX,
        background_css_var: ELEMENT_CAPTURE_BG_CSS_VAR.to_string(),
    }
}

/// Strip the `data:image/png;base64,` data URL prefix if present.
pub fn strip_png_data_url_prefix(data_url: &str) -> &str {
    data_url
        .strip_prefix("data:image/png;base64,")
        .unwrap_or(data_url)
}

/// Decode standard RFC 4648 base64 (ignoring ASCII whitespace) using only `std`.
pub fn decode_base64(input: &str) -> Result<Vec<u8>, DesktopError> {
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if cleaned.len() % 4 != 0 {
        return Err(DesktopError::InvalidBase64(
            "base64 input length must be a multiple of 4".to_string(),
        ));
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for chunk in cleaned.chunks_exact(4) {
        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        let pad_c = chunk[2] == b'=';
        let pad_d = chunk[3] == b'=';

        if pad_c && !pad_d {
            return Err(DesktopError::InvalidBase64(
                "invalid base64 padding sequence".to_string(),
            ));
        }

        let c = if pad_c { 0 } else { b64_val(chunk[2])? };
        let d = if pad_d { 0 } else { b64_val(chunk[3])? };

        out.push((a << 2) | (b >> 4));
        if !pad_c {
            out.push((b << 4) | (c >> 2));
        }
        if !pad_d {
            out.push((c << 6) | d);
        }
    }

    Ok(out)
}

fn b64_val(byte: u8) -> Result<u8, DesktopError> {
    match byte {
        b'A'..=b'Z' => Ok(byte - b'A'),
        b'a'..=b'z' => Ok(byte - b'a' + 26),
        b'0'..=b'9' => Ok(byte - b'0' + 52),
        b'+' => Ok(62),
        b'/' => Ok(63),
        other => Err(DesktopError::InvalidBase64(format!(
            "unexpected base64 byte 0x{other:02x}"
        ))),
    }
}

/// Decode a PNG data URL or raw base64 string and write the bytes to `destination`.
pub fn write_base64_png_file(destination: &Path, data_url_or_b64: &str) -> Result<usize, DesktopError> {
    let raw_b64 = strip_png_data_url_prefix(data_url_or_b64);
    let bytes = decode_base64(raw_b64)?;
    if let Some(parent) = destination.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(destination, &bytes)?;
    Ok(bytes.len())
}
