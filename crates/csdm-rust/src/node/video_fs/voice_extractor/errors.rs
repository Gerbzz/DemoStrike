// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/audio-decoding-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/bad-cpu-type-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/create-audio-file-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/csgo-voice-extractor-unknown-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/demo-parsing-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/invalid-args.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/load-csgo-lib-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/missing-library-files.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/no-voice-data-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/open-demo-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/unsupported-audio-codec.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/errors/unsupported-demo-format.ts

//! Typed errors and exit code mapping for the `csgove` voice extractor binary.

use super::super::types::ErrorCode;
use std::io;
use thiserror::Error;

/// Exit codes returned by the `csgove` executable.
pub mod exit_codes {
    pub const SUCCESS: i32 = 0;
    pub const INVALID_ARGUMENTS: i32 = 10;
    pub const LOAD_CSGO_LIB_ERROR: i32 = 11;
    pub const DEMO_NOT_FOUND: i32 = 12;
    pub const PARSING_ERROR: i32 = 13;
    pub const UNSUPPORTED_AUDIO_CODEC: i32 = 14;
    pub const NO_VOICE_DATA_FOUND: i32 = 15;
    pub const DECODING_ERROR: i32 = 16;
    pub const WAV_FILE_CREATION_ERROR: i32 = 17;
    pub const OPEN_DEMO_ERROR: i32 = 18;
    pub const UNSUPPORTED_DEMO: i32 = 19;
    pub const MISSING_LIBRARY_FILES: i32 = 20;
}

/// Errors produced by `start_csgo_voice_extractor`, matching every upstream TS error class.
#[derive(Debug, Error)]
pub enum VoiceExtractorError {
    #[error("Audio decoding error")]
    AudioDecodingError,
    #[error("Bad CPU type")]
    BadCpuTypeError,
    #[error("Failed to create audio file")]
    CreateAudioFileError,
    #[error("An unknown error occurred while running CSGO voice extractor")]
    UnknownError,
    #[error("Error while parsing demo")]
    DemoParsingError,
    #[error("Invalid arguments")]
    InvalidArgs,
    #[error("Failed to load CSGO audio library")]
    LoadCsgoLibError,
    #[error("Missing library files")]
    MissingLibraryFiles,
    #[error("No voice data found")]
    NoVoiceDataFound,
    #[error("Failed to open the demo file")]
    OpenDemoError,
    #[error("Unsupported audio codec")]
    UnsupportedAudioCodec,
    #[error("Unsupported demo format")]
    UnsupportedDemoFormat,
    #[error("Demo not found")]
    DemoNotFound,
    #[error("I/O error while running CSGO voice extractor: {0}")]
    Io(#[from] io::Error),
}

impl VoiceExtractorError {
    /// Returns the canonical CS:DM `ErrorCode` corresponding to this error.
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::AudioDecodingError => ErrorCode::CsVoiceExtractorDecodingError,
            Self::BadCpuTypeError => ErrorCode::BadCpuType,
            Self::CreateAudioFileError => ErrorCode::CsVoiceExtractorCreateAudioFileError,
            Self::UnknownError | Self::Io(_) => ErrorCode::UnknownError,
            Self::DemoParsingError => ErrorCode::CsVoiceExtractorParsingError,
            Self::InvalidArgs => ErrorCode::CsVoiceExtractorInvalidArgs,
            Self::LoadCsgoLibError => ErrorCode::CsVoiceExtractorLoadCsgoLibError,
            Self::MissingLibraryFiles => ErrorCode::CsVoiceExtractorMissingLibraryFiles,
            Self::NoVoiceDataFound => ErrorCode::CsVoiceExtractorNoVoiceDataFound,
            Self::OpenDemoError => ErrorCode::CsVoiceExtractorOpenDemoError,
            Self::UnsupportedAudioCodec => ErrorCode::CsVoiceExtractorUnsupportedAudioCodec,
            Self::UnsupportedDemoFormat => ErrorCode::CsVoiceExtractorUnsupportedDemoFormat,
            Self::DemoNotFound => ErrorCode::DemoNotFound,
        }
    }

    /// Maps a `csgove` process exit code and stderr output into `Result<(), VoiceExtractorError>`.
    pub fn from_exit_status(code: Option<i32>, stderr: &str) -> Result<(), Self> {
        // Happens on macOS ARM64 when trying to run an x86 binary without Rosetta installed.
        if stderr.contains("Bad CPU type") {
            return Err(Self::BadCpuTypeError);
        }

        match code {
            Some(exit_codes::SUCCESS) => Ok(()),
            Some(exit_codes::INVALID_ARGUMENTS) => Err(Self::InvalidArgs),
            Some(exit_codes::MISSING_LIBRARY_FILES) => Err(Self::MissingLibraryFiles),
            Some(exit_codes::OPEN_DEMO_ERROR) => Err(Self::OpenDemoError),
            Some(exit_codes::UNSUPPORTED_DEMO) => Err(Self::UnsupportedDemoFormat),
            Some(exit_codes::LOAD_CSGO_LIB_ERROR) => Err(Self::LoadCsgoLibError),
            Some(exit_codes::DEMO_NOT_FOUND) => Err(Self::DemoNotFound),
            Some(exit_codes::PARSING_ERROR) => Err(Self::DemoParsingError),
            Some(exit_codes::UNSUPPORTED_AUDIO_CODEC) => Err(Self::UnsupportedAudioCodec),
            Some(exit_codes::NO_VOICE_DATA_FOUND) => Err(Self::NoVoiceDataFound),
            Some(exit_codes::DECODING_ERROR) => Err(Self::AudioDecodingError),
            Some(exit_codes::WAV_FILE_CREATION_ERROR) => Err(Self::CreateAudioFileError),
            _ => Err(Self::UnknownError),
        }
    }
}
