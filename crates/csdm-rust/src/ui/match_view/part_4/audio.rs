//! 2D viewer audio offset persistence and audio source loading descriptors.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/audio/audio-offset.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/audio/load-audio.ts

use super::types::LocalStorageMap;
use serde::{Deserialize, Serialize};

pub const AUDIO_OFFSET_STORAGE_PREFIX: &str = "2d-audio-offset";

pub fn audio_offset_storage_key(checksum: &str) -> String {
    format!("{AUDIO_OFFSET_STORAGE_PREFIX}-{checksum}")
}

/// Returns the stored audio offset in seconds (can be negative or positive), defaulting to `0.0`.
pub fn get_demo_audio_offset(storage: &LocalStorageMap, checksum: &str) -> f64 {
    storage
        .get_item(&audio_offset_storage_key(checksum))
        .and_then(|raw| raw.parse::<f64>().ok())
        .filter(|val| val.is_finite())
        .unwrap_or(0.0)
}

pub fn delete_demo_audio_offset(storage: &mut LocalStorageMap, checksum: &str) {
    storage.remove_item(&audio_offset_storage_key(checksum));
}

pub fn persist_demo_audio_offset(storage: &mut LocalStorageMap, checksum: &str, offset_seconds: f64) {
    storage.set_item(audio_offset_storage_key(checksum), offset_seconds.to_string());
}

/// Converts a local audio file path to the browser `file://` URL used by `loadAudio`,
/// percent-encoding `#` so fragment separators do not truncate filenames.
pub fn build_audio_file_url(audio_file_path: &str) -> String {
    format!("file://{}", audio_file_path.replace('#', "%23"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioLoadRequest {
    pub file_path: String,
    pub source_url: String,
}

pub fn load_audio_descriptor(audio_file_path: &str) -> AudioLoadRequest {
    AudioLoadRequest {
        file_path: audio_file_path.to_string(),
        source_url: build_audio_file_url(audio_file_path),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_offset_round_trip_and_delete() {
        let mut storage = LocalStorageMap::default();
        assert_eq!(get_demo_audio_offset(&storage, "abc"), 0.0);

        persist_demo_audio_offset(&mut storage, "abc", -1.75);
        assert_eq!(get_demo_audio_offset(&storage, "abc"), -1.75);
        assert_eq!(
            storage.get_item("2d-audio-offset-abc"),
            Some("-1.75")
        );

        persist_demo_audio_offset(&mut storage, "abc", 3.5);
        assert_eq!(get_demo_audio_offset(&storage, "abc"), 3.5);

        delete_demo_audio_offset(&mut storage, "abc");
        assert_eq!(get_demo_audio_offset(&storage, "abc"), 0.0);
    }

    #[test]
    fn audio_file_url_encodes_hash() {
        let req = load_audio_descriptor("/demos/match#1#final.wav");
        assert_eq!(req.source_url, "file:///demos/match%231%23final.wav");
    }
}
