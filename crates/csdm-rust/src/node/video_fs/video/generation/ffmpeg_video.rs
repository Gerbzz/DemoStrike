// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/generate-video-with-ffmpeg.ts

//! FFmpeg command builders and runners for HLAE video muxing, audio transcoding, and TGA encoding.

use super::super::super::filesystem::move_path;
use super::super::super::types::{
    AbortSignal, Game, RecordingOutput, RecordingSystem, Sequence, VideoContainer,
};
use super::super::errors::VideoError;
use super::super::ffmpeg::execute_ffmpeg;
use super::raw_files::{GetSequenceRawFilesOptions, RawFiles, get_sequence_raw_files};
use super::sequence_paths::{get_sequence_name, get_sequence_output_file_path};
use std::fs;
use std::path::{Path, PathBuf};

/// Maps an FFmpeg audio codec name to its output container extension, matching `convertGameAudioFile`.
pub fn audio_codec_extension(audio_codec: &str) -> &'static str {
    const CODECS: &[(&str, &str)] = &[
        ("mp3", ".mp3"),
        ("aac", ".m4a"),
        ("alac", ".m4a"),
        ("opus", ".opus"),
        ("flac", ".flac"),
        ("vorbis", ".ogg"),
        ("ac3", ".ac3"),
    ];
    for &(name, ext) in CODECS {
        if audio_codec.contains(name) {
            return ext;
        }
    }
    ".wav"
}

/// Replaces a trailing `.wav` suffix with `extension` (matching `wavFilePath.replace(/\.wav$/, extension)`).
pub fn replace_wav_extension(wav_file_path: &Path, extension: &str) -> PathBuf {
    let s = wav_file_path.to_string_lossy();
    if let Some(prefix) = s.strip_suffix(".wav") {
        PathBuf::from(format!("{prefix}{extension}"))
    } else {
        PathBuf::from(s.into_owned())
    }
}

/// Builds FFmpeg CLI arguments for transcoding PCM game `.wav` audio into `audio_codec`.
pub fn build_convert_game_audio_args(
    wav_file_path: &Path,
    audio_codec: &str,
    audio_bitrate: u32,
    tmp_file_path: &Path,
) -> Vec<String> {
    vec![
        "-y".to_string(),
        "-i".to_string(),
        format!("\"{}\"", wav_file_path.to_string_lossy()),
        "-acodec".to_string(),
        audio_codec.to_string(),
        "-b:a".to_string(),
        format!("{audio_bitrate}K"),
        format!("\"{}\"", tmp_file_path.to_string_lossy()),
    ]
}

/// Converts PCM game WAV audio using FFmpeg and moves it alongside the original WAV path.
pub fn convert_game_audio_file(
    ffmpeg_executable_path: &Path,
    wav_file_path: &Path,
    audio_codec: &str,
    audio_bitrate: u32,
    signal: &AbortSignal,
) -> Result<PathBuf, VideoError> {
    let extension = audio_codec_extension(audio_codec);
    let tmp_file_path = std::env::temp_dir().join(format!("csdm-audio{extension}"));
    let args = build_convert_game_audio_args(
        wav_file_path,
        audio_codec,
        audio_bitrate,
        &tmp_file_path,
    );
    execute_ffmpeg(ffmpeg_executable_path, &args, signal)?;

    let audio_file_path = replace_wav_extension(wav_file_path, extension);
    move_path(&tmp_file_path, &audio_file_path, true)?;
    Ok(audio_file_path)
}

/// Builds FFmpeg CLI arguments for muxing an HLAE-encoded video stream with optional converted audio.
pub fn build_hlae_video_mux_args(
    video_file_path: &Path,
    audio_file_path: Option<&Path>,
    output_path: &Path,
    input_parameters: &str,
    output_parameters: &str,
) -> Vec<String> {
    let mut args = vec!["-y".to_string()];
    if !input_parameters.is_empty() {
        args.push(input_parameters.to_string());
    }
    args.push(format!("-i \"{}\"", video_file_path.to_string_lossy()));

    if let Some(audio) = audio_file_path {
        args.push(format!("-i \"{}\"", audio.to_string_lossy()));
    }

    args.push("-c copy".to_string());
    args.push("-map 0:v:0".to_string());

    if audio_file_path.is_some() {
        args.push("-map 1:a:0".to_string());
    }

    args.push(format!("\"{}\"", output_path.to_string_lossy()));
    if !output_parameters.is_empty() {
        args.push(output_parameters.to_string());
    }
    args
}

/// Builds the FFmpeg printf-style `.tga` input sequence pattern for HLAE, CS:GO, or CS2.
///
/// - HLAE: `<rawFolder>/%05d.tga`
/// - CS:GO `startmovie`: `<rawFolder>/<sequenceName>%04d.tga`
/// - CS2 `startmovie`: `<rawFolder>/<sequenceName>%08d.tga`
pub fn build_raw_tga_pattern(
    recording_system: RecordingSystem,
    game: Game,
    sequence: &Sequence,
    sequence_raw_files_folder_path: &Path,
) -> PathBuf {
    if recording_system == RecordingSystem::Hlae {
        sequence_raw_files_folder_path.join("%05d.tga")
    } else {
        let sequence_name = get_sequence_name(sequence);
        let pattern = if game == Game::Csgo {
            format!("{sequence_name}%04d.tga")
        } else {
            format!("{sequence_name}%08d.tga")
        };
        sequence_raw_files_folder_path.join(pattern)
    }
}

/// Settings required to encode a sequence with FFmpeg.
#[derive(Debug, Clone)]
pub struct GenerateVideoWithFfmpegSettings {
    pub ffmpeg_executable_path: PathBuf,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub game: Game,
    pub output_folder_path: PathBuf,
    pub recording_folder_path: Option<PathBuf>,
    pub framerate: u32,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub constant_rate_factor: u32,
    pub audio_bitrate: u32,
    pub sequence: Sequence,
    pub input_parameters: String,
    pub output_parameters: String,
    pub record_audio: bool,
}

/// Builds FFmpeg CLI arguments for encoding raw TGA image sequences (+ optional WAV) into video.
pub fn build_tga_to_video_ffmpeg_args(
    settings: &GenerateVideoWithFfmpegSettings,
    raw_files_path_pattern: &Path,
    wav_file_path: Option<&Path>,
    output_path: &Path,
) -> Vec<String> {
    let mut args = vec![
        "-y".to_string(),
        format!("-framerate {}", settings.framerate),
    ];

    if !settings.input_parameters.is_empty() {
        args.push(settings.input_parameters.clone());
    }
    args.push(format!("-i \"{}\"", raw_files_path_pattern.to_string_lossy()));

    let has_audio = settings.record_audio && wav_file_path.is_some();
    if let Some(wav) = wav_file_path.filter(|_| settings.record_audio) {
        args.push(format!("-i \"{}\"", wav.to_string_lossy()));
    }

    args.push(format!("-vcodec {}", settings.video_codec));

    if has_audio {
        args.push(format!("-acodec {}", settings.audio_codec));
        args.push(format!("-b:a {}K", settings.audio_bitrate));
    }

    if !settings.output_parameters.is_empty() {
        args.push(settings.output_parameters.clone());
    } else {
        args.push("-pix_fmt yuv420p".to_string());
        args.push(format!("-crf {}", settings.constant_rate_factor));
    }

    args.push(format!("\"{}\"", output_path.to_string_lossy()));
    args
}

/// Generates a video file for one sequence using FFmpeg given discovered raw files.
pub fn generate_video_with_ffmpeg_from_raw(
    settings: &GenerateVideoWithFfmpegSettings,
    raw_files: &RawFiles,
    signal: &AbortSignal,
) -> Result<PathBuf, VideoError> {
    fs::create_dir_all(&settings.output_folder_path)?;

    let output_path = get_sequence_output_file_path(
        &settings.output_folder_path,
        &settings.sequence,
        settings.video_container,
    );

    if settings.recording_system == RecordingSystem::Hlae
        && settings.recording_output == RecordingOutput::Video
    {
        let Some(video_file_path) = &raw_files.video_file_path else {
            return Err(VideoError::RawFilesNotFound);
        };

        let converted_audio = if settings.record_audio {
            if let Some(wav_path) = &raw_files.wav_file_path {
                Some(convert_game_audio_file(
                    &settings.ffmpeg_executable_path,
                    wav_path,
                    &settings.audio_codec,
                    settings.audio_bitrate,
                    signal,
                )?)
            } else {
                None
            }
        } else {
            None
        };

        let args = build_hlae_video_mux_args(
            video_file_path,
            converted_audio.as_deref(),
            &output_path,
            &settings.input_parameters,
            &settings.output_parameters,
        );
        execute_ffmpeg(&settings.ffmpeg_executable_path, &args, signal)?;
        return Ok(output_path);
    }

    let first_tga = raw_files
        .tga_files
        .first()
        .ok_or(VideoError::RawFilesNotFound)?;
    let raw_folder = first_tga.parent().ok_or(VideoError::RawFilesNotFound)?;
    let pattern = build_raw_tga_pattern(
        settings.recording_system,
        settings.game,
        &settings.sequence,
        raw_folder,
    );

    let existing_wav = raw_files
        .wav_file_path
        .as_deref()
        .filter(|p| p.exists());

    let args = build_tga_to_video_ffmpeg_args(settings, &pattern, existing_wav, &output_path);
    execute_ffmpeg(&settings.ffmpeg_executable_path, &args, signal)?;
    Ok(output_path)
}

/// Discovers raw files for `settings.sequence` and encodes the video via FFmpeg.
pub fn generate_video_with_ffmpeg(
    settings: &GenerateVideoWithFfmpegSettings,
    signal: &AbortSignal,
) -> Result<PathBuf, VideoError> {
    let raw_files = get_sequence_raw_files(&GetSequenceRawFilesOptions {
        recording_system: settings.recording_system,
        recording_output: settings.recording_output,
        sequence: &settings.sequence,
        game: settings.game,
        output_folder_path: &settings.output_folder_path,
        recording_folder_path: settings.recording_folder_path.as_deref(),
        video_container: settings.video_container,
        record_audio: settings.record_audio,
    })?;
    generate_video_with_ffmpeg_from_raw(settings, &raw_files, signal)
}
