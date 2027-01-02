//! Ported `node/csgo-voice-extractor` helpers (14 TypeScript source files).

pub mod errors;
pub mod export_voice_mode;
pub mod runner;

pub use errors::{VoiceExtractorError, exit_codes};
pub use export_voice_mode::ExportVoiceMode;
pub use runner::{
    CsgoVoiceExtractorOptions, VoiceExtractorCommandSpec, build_csgo_voice_extractor_command,
    start_csgo_voice_extractor,
};
