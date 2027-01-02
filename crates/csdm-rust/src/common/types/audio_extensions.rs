// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/audio-extensions.ts
pub const SUPPORTED_AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "aac", "m4a", "ogg"];

pub fn is_supported_audio_extension(extension: &str) -> bool {
    let normalized = extension.trim_start_matches('.').to_ascii_lowercase();
    SUPPORTED_AUDIO_EXTENSIONS.contains(&normalized.as_str())
}
