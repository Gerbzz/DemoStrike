// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/assert-video-generation-is-possible.ts

//! Pre-flight checks verifying sequences, HLAE, VirtualDub, FFmpeg, and Steam availability.

use super::super::super::types::{EncoderSoftware, RecordingOutput, RecordingSystem, Sequence};
use super::super::errors::VideoError;

/// Inputs checked before launching Counter-Strike / HLAE for video generation.
#[derive(Debug, Clone)]
pub struct AssertVideoGenerationParams<'a> {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub tickrate: f64,
    pub sequences: &'a [Sequence],
}

/// Environment readiness flags injected into `assert_video_generation_is_possible`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoGenerationCheckContext {
    pub hlae_installed: bool,
    pub virtual_dub_installed: bool,
    pub ffmpeg_installed: bool,
    pub steam_running: bool,
}

/// Validates that all dependencies required for the requested video generation configuration
/// are present and ready, in the exact order checked by upstream CS Demo Manager.
pub fn assert_video_generation_is_possible(
    params: &AssertVideoGenerationParams<'_>,
    ctx: &VideoGenerationCheckContext,
) -> Result<(), VideoError> {
    if params.sequences.is_empty() {
        return Err(VideoError::NoSequencesFound);
    }

    let should_generate_video = params.recording_output != RecordingOutput::Images;

    if params.recording_system == RecordingSystem::Hlae {
        if !ctx.hlae_installed {
            return Err(VideoError::HlaeNotInstalled);
        }

        if should_generate_video
            && params.encoder_software == EncoderSoftware::VirtualDub
            && !ctx.virtual_dub_installed
        {
            return Err(VideoError::VirtualDubNotInstalled);
        }
    }

    if should_generate_video
        && params.encoder_software == EncoderSoftware::FFmpeg
        && !ctx.ffmpeg_installed
    {
        return Err(VideoError::FfmpegNotInstalled);
    }

    if !ctx.steam_running {
        return Err(VideoError::SteamNotRunning);
    }

    Ok(())
}
