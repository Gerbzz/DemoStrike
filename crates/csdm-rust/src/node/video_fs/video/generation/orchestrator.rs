// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/generate-video.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/watch-video-sequences.ts

//! High-level orchestrators for recording/encoding videos and watching video sequences in CS.

use super::super::super::os::TargetPlatform;
use super::super::super::types::{
    AbortSignal, Camera, DisplayMode, EncoderSoftware, FfmpegPresetSettings, FfmpegSettings, Game,
    PlayerWatchInfo, RecordingOutput, RecordingSystem, Sequence, is_blank_string,
    sort_sequences_by_start_tick,
};
use super::super::errors::VideoError;
use super::super::ffmpeg::get_ffmpeg_executable_path;
use super::concatenate::{ConcatenateVideosOptions, concatenate_videos_from_sequences};
use super::cs2_video_json::{
    CreateCs2VideoJsonOptions, VideoJsonActionType, create_cs2_video_json_file,
};
use super::csgo_video_json::{CreateCsgoVideoJsonOptions, create_csgo_video_json_file};
use super::ffmpeg_video::{GenerateVideoWithFfmpegSettings, generate_video_with_ffmpeg};
use super::filename_placeholders::{FilenamePlaceholderValues, replace_filename_placeholders};
use super::move_raw_files::{
    move_hlae_raw_files_to_output_folder, move_start_movie_files_to_output_folder,
};
use super::raw_files::{DeleteSequencesRawFilesParams, delete_sequences_raw_files};
use super::validation::{
    AssertVideoGenerationParams, VideoGenerationCheckContext, assert_video_generation_is_possible,
};
use super::virtual_dub_video::{
    GenerateVideoWithVirtualDubSettings, generate_video_with_virtual_dub,
};
use std::path::{Path, PathBuf};

/// Launch parameters forwarded to either HLAE or native Counter-Strike.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameLaunchRequest {
    pub demo_path: String,
    pub game: Game,
    pub width: u32,
    pub height: u32,
    pub display_mode: DisplayMode,
    pub uninstall_plugin_on_exit: bool,
    pub register_ffmpeg_location: bool,
    pub exec_user_cfg: bool,
}

/// Self-contained host integration hooks for `generate_video` and `watch_video_sequences`.
pub trait VideoGenerationHooks {
    fn check_environment(&self) -> VideoGenerationCheckContext;
    fn fetch_cameras(&self, game: Game) -> Result<Vec<Camera>, VideoError>;
    fn fetch_match_players_slots(&self, checksum: &str) -> Result<Vec<PlayerWatchInfo>, VideoError>;
    fn delete_playback_files(&self, demo_path: &str) -> Result<(), VideoError>;
    fn launch_with_hlae(
        &mut self,
        request: &GameLaunchRequest,
        signal: &AbortSignal,
    ) -> Result<(), VideoError>;
    fn launch_counter_strike(
        &mut self,
        request: &GameLaunchRequest,
        signal: &AbortSignal,
    ) -> Result<(), VideoError>;
    fn uninstall_server_plugin(&mut self, game: Game) -> Result<(), VideoError>;
    fn on_move_files_start(&mut self) {}
    fn on_sequence_start(&mut self, _sequence_number: u32, _sequence_position: usize) {}
    fn on_concatenate_sequences_start(&mut self) {}
}

/// Full parameter set matching `Parameters` in `generate-video.ts`.
#[derive(Debug, Clone)]
pub struct GenerateVideoParameters {
    pub video_id: String,
    pub checksum: String,
    pub game: Game,
    pub map_name: String,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub true_view: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: PathBuf,
    pub app_folder_path: PathBuf,
    pub csgo_folder_path: Option<PathBuf>,
    pub recording_folder_path: Option<PathBuf>,
    pub demo_path: String,
    pub sequences: Vec<Sequence>,
    pub signal: AbortSignal,
}

fn resolve_ffmpeg_exe(params: &GenerateVideoParameters) -> PathBuf {
    if !is_blank_string(&params.ffmpeg_settings.custom_executable_location) {
        PathBuf::from(&params.ffmpeg_settings.custom_executable_location)
    } else {
        get_ffmpeg_executable_path(
            &params.ffmpeg_settings,
            &params.app_folder_path,
            TargetPlatform::current(),
        )
    }
}

/// Encodes each sequence with FFmpeg or VirtualDub, then optionally concatenates them.
pub fn build_videos(
    params: &GenerateVideoParameters,
    sorted_sequences: &[Sequence],
    hooks: &mut dyn VideoGenerationHooks,
) -> Result<(), VideoError> {
    if params.signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    for (index, sequence) in sorted_sequences.iter().enumerate() {
        hooks.on_sequence_start(sequence.number, index + 1);
        if params.encoder_software == EncoderSoftware::FFmpeg {
            generate_video_with_ffmpeg(
                &GenerateVideoWithFfmpegSettings {
                    ffmpeg_executable_path: resolve_ffmpeg_exe(params),
                    recording_system: params.recording_system,
                    recording_output: params.recording_output,
                    game: params.game,
                    output_folder_path: params.output_folder_path.clone(),
                    recording_folder_path: params.recording_folder_path.clone(),
                    framerate: params.framerate,
                    video_container: params.ffmpeg_settings.video_container,
                    video_codec: params.ffmpeg_settings.video_codec.clone(),
                    audio_codec: params.ffmpeg_settings.audio_codec.clone(),
                    constant_rate_factor: params.ffmpeg_settings.constant_rate_factor,
                    audio_bitrate: params.ffmpeg_settings.audio_bitrate,
                    sequence: sequence.clone(),
                    input_parameters: params.ffmpeg_settings.input_parameters.clone(),
                    output_parameters: params.ffmpeg_settings.output_parameters.clone(),
                    record_audio: sequence.record_audio,
                },
                &params.signal,
            )?;
        } else {
            generate_video_with_virtual_dub(
                &GenerateVideoWithVirtualDubSettings {
                    recording_system: params.recording_system,
                    game: params.game,
                    output_folder_path: params.output_folder_path.clone(),
                    recording_folder_path: params.recording_folder_path.clone(),
                    framerate: params.framerate,
                    sequence: sequence.clone(),
                    record_audio: sequence.record_audio,
                },
                &params.app_folder_path,
                &params.signal,
            )?;
        }
    }

    let should_concatenate = params.concatenate_sequences && sorted_sequences.len() > 1;
    if should_concatenate {
        hooks.on_concatenate_sequences_start();
        let processed_file_name = replace_filename_placeholders(
            &params.output_file_name,
            &FilenamePlaceholderValues {
                map_name: params.map_name.clone(),
                checksum: params.checksum.clone(),
                game: params.game,
                encoder_software: params.encoder_software,
                width: params.width,
                height: params.height,
                framerate: params.framerate,
            },
        );
        concatenate_videos_from_sequences(
            &ConcatenateVideosOptions {
                ffmpeg_executable_path: resolve_ffmpeg_exe(params),
                sequences: sorted_sequences.to_vec(),
                output_folder_path: params.output_folder_path.clone(),
                video_container: params.ffmpeg_settings.video_container,
                file_name: processed_file_name,
            },
            &params.app_folder_path,
            &params.signal,
        )?;
    }

    Ok(())
}

fn cleanup_video_files(
    params: &GenerateVideoParameters,
    sequences: &[Sequence],
    hooks: &dyn VideoGenerationHooks,
) -> Result<(), VideoError> {
    hooks.delete_playback_files(&params.demo_path)?;
    delete_sequences_raw_files(&DeleteSequencesRawFilesParams {
        sequences,
        game: params.game,
        recording_system: params.recording_system,
        output_folder_path: &params.output_folder_path,
        csgo_folder_path: params.csgo_folder_path.as_deref(),
        recording_output: params.recording_output,
    })?;
    Ok(())
}

/// Executes the end-to-end video generation workflow matching `generateVideo`.
pub fn generate_video(
    params: &GenerateVideoParameters,
    hooks: &mut dyn VideoGenerationHooks,
) -> Result<(), VideoError> {
    if params.signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    let sequences = sort_sequences_by_start_tick(&params.sequences);
    let env_ctx = hooks.check_environment();
    assert_video_generation_is_possible(
        &AssertVideoGenerationParams {
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            tickrate: params.tickrate,
            sequences: &sequences,
        },
        &env_ctx,
    )?;

    if params.signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    cleanup_video_files(params, &sequences, hooks)?;

    let cameras = hooks.fetch_cameras(params.game)?;
    let output_folder_str = params.output_folder_path.to_string_lossy().into_owned();
    let preset_settings = FfmpegPresetSettings::from(&params.ffmpeg_settings);

    if params.game == Game::Csgo {
        create_csgo_video_json_file(&CreateCsgoVideoJsonOptions {
            action_type: VideoJsonActionType::Record,
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            output_folder_path: output_folder_str,
            framerate: params.framerate,
            demo_path: params.demo_path.clone(),
            sequences: sequences.clone(),
            close_game_after_recording: params.close_game_after_recording,
            tickrate: params.tickrate,
            ffmpeg_settings: preset_settings,
        })?;
    } else {
        let players = hooks.fetch_match_players_slots(&params.checksum)?;
        create_cs2_video_json_file(&CreateCs2VideoJsonOptions {
            action_type: VideoJsonActionType::Record,
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            output_folder_path: output_folder_str,
            framerate: params.framerate,
            demo_path: params.demo_path.clone(),
            sequences: sequences.clone(),
            close_game_after_recording: params.close_game_after_recording,
            true_view: params.true_view,
            tickrate: params.tickrate,
            players,
            cameras,
            ffmpeg_settings: preset_settings,
        })?;
    }

    if params.signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    let should_generate_video = params.recording_output != RecordingOutput::Images;
    let launch_req = GameLaunchRequest {
        demo_path: params.demo_path.clone(),
        game: params.game,
        width: params.width,
        height: params.height,
        display_mode: DisplayMode::Windowed,
        uninstall_plugin_on_exit: false,
        register_ffmpeg_location: should_generate_video,
        exec_user_cfg: false,
    };

    let run_result = (|| -> Result<(), VideoError> {
        if params.recording_system == RecordingSystem::Hlae {
            hooks.launch_with_hlae(&launch_req, &params.signal)?;
        } else {
            hooks.launch_counter_strike(&launch_req, &params.signal)?;
        }

        if params.signal.is_aborted() {
            return Err(VideoError::Aborted);
        }

        if should_generate_video {
            build_videos(params, &sequences, hooks)?;
            if params.recording_output == RecordingOutput::Video {
                delete_sequences_raw_files(&DeleteSequencesRawFilesParams {
                    sequences: &sequences,
                    game: params.game,
                    recording_system: params.recording_system,
                    output_folder_path: &params.output_folder_path,
                    csgo_folder_path: params.csgo_folder_path.as_deref(),
                    recording_output: params.recording_output,
                })?;
            }
        }

        let should_keep_raw_files = params.recording_output != RecordingOutput::Video;
        if should_keep_raw_files {
            hooks.on_move_files_start();
            if params.recording_system == RecordingSystem::CounterStrike {
                let rec_dir = params
                    .recording_folder_path
                    .as_deref()
                    .unwrap_or_else(|| Path::new("."));
                move_start_movie_files_to_output_folder(
                    &sequences,
                    &params.output_folder_path,
                    params.game,
                    rec_dir,
                )?;
            } else {
                move_hlae_raw_files_to_output_folder(
                    &sequences,
                    &params.output_folder_path,
                    params.game,
                )?;
            }
        }

        cleanup_video_files(params, &sequences, hooks)?;
        Ok(())
    })();

    let final_result = match run_result {
        Ok(()) => Ok(()),
        Err(err) => {
            if params.signal.is_aborted() {
                let _ = cleanup_video_files(params, &sequences, hooks);
                Err(VideoError::Aborted)
            } else if params.keep_raw_files_on_game_error && matches!(err, VideoError::GameError(_))
            {
                let _ = hooks.delete_playback_files(&params.demo_path);
                Err(err)
            } else {
                let _ = cleanup_video_files(params, &sequences, hooks);
                Err(err)
            }
        }
    };

    let _ = hooks.uninstall_server_plugin(params.game);
    final_result
}

/// Parameters for previewing video sequences in-game without recording (`watch-video-sequences.ts`).
#[derive(Debug, Clone)]
pub struct WatchVideoSequencesParameters {
    pub checksum: String,
    pub game: Game,
    pub tickrate: f64,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: PathBuf,
    pub demo_path: String,
    pub sequences: Vec<Sequence>,
    pub true_view: bool,
}

/// Generates a `watch`-mode JSON actions file and launches Counter-Strike (or HLAE) to preview sequences.
pub fn watch_video_sequences(
    params: &WatchVideoSequencesParameters,
    hooks: &mut dyn VideoGenerationHooks,
) -> Result<(), VideoError> {
    let sequences = sort_sequences_by_start_tick(&params.sequences);
    let env_ctx = hooks.check_environment();
    assert_video_generation_is_possible(
        &AssertVideoGenerationParams {
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            tickrate: params.tickrate,
            sequences: &sequences,
        },
        &env_ctx,
    )?;

    let cameras = hooks.fetch_cameras(params.game)?;
    let output_folder_str = params.output_folder_path.to_string_lossy().into_owned();
    let preset_settings = FfmpegPresetSettings::from(&params.ffmpeg_settings);

    if params.game == Game::Csgo {
        create_csgo_video_json_file(&CreateCsgoVideoJsonOptions {
            action_type: VideoJsonActionType::Watch,
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            output_folder_path: output_folder_str,
            framerate: params.framerate,
            demo_path: params.demo_path.clone(),
            sequences,
            close_game_after_recording: params.close_game_after_recording,
            tickrate: params.tickrate,
            ffmpeg_settings: preset_settings,
        })?;
    } else {
        let players = hooks.fetch_match_players_slots(&params.checksum)?;
        create_cs2_video_json_file(&CreateCs2VideoJsonOptions {
            action_type: VideoJsonActionType::Watch,
            recording_system: params.recording_system,
            recording_output: params.recording_output,
            encoder_software: params.encoder_software,
            output_folder_path: output_folder_str,
            framerate: params.framerate,
            demo_path: params.demo_path.clone(),
            sequences,
            close_game_after_recording: params.close_game_after_recording,
            true_view: params.true_view,
            tickrate: params.tickrate,
            players,
            cameras,
            ffmpeg_settings: preset_settings,
        })?;
    }

    let launch_req = GameLaunchRequest {
        demo_path: params.demo_path.clone(),
        game: params.game,
        width: params.width,
        height: params.height,
        display_mode: DisplayMode::Windowed,
        uninstall_plugin_on_exit: true,
        register_ffmpeg_location: false,
        exec_user_cfg: true,
    };
    let signal = AbortSignal::new();

    if params.recording_system == RecordingSystem::Hlae {
        hooks.launch_with_hlae(&launch_req, &signal)
    } else {
        hooks.launch_counter_strike(&launch_req, &signal)
    }
}
