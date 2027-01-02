// Ported from: rust-candidate/upstream/cs-demo-manager/src/preload/get-demo-audio-data.ts

//! Validates and loads demo audio files alongside their stored playback offset.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::desktop::types::DesktopError;

/// Supported audio extensions (`src/common/types/audio-extensions.ts`).
pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "aac", "m4a", "ogg"];

/// Loaded demo audio bytes and synchronization offset matching `DemoAudioData`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoAudioData {
    pub audio_file_path: String,
    pub audio_bytes: Vec<u8>,
    pub offset_seconds: f64,
}

/// Return whether `audio_file_path` has a supported audio extension (case-insensitive).
pub fn is_supported_audio_extension(audio_file_path: &Path) -> bool {
    audio_file_path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .is_some_and(|ext| SUPPORTED_AUDIO_EXTENSIONS.contains(&ext.as_str()))
}

/// Port of `getDemoAudioData(checksum, audioFilePath)`.
///
/// Returns `Ok(None)` when the extension is unsupported or the audio file does not exist on disk.
/// Otherwise reads the audio bytes and queries `offset_lookup(checksum)`.
pub fn get_demo_audio_data<F>(
    checksum: &str,
    audio_file_path: &Path,
    offset_lookup: F,
) -> Result<Option<DemoAudioData>, DesktopError>
where
    F: FnOnce(&str) -> f64,
{
    if !is_supported_audio_extension(audio_file_path) {
        return Ok(None);
    }
    if !audio_file_path.exists() {
        return Ok(None);
    }

    let offset_seconds = offset_lookup(checksum);
    let audio_bytes = fs::read(audio_file_path)?;

    Ok(Some(DemoAudioData {
        audio_file_path: audio_file_path.to_string_lossy().into_owned(),
        audio_bytes,
        offset_seconds,
    }))
}
