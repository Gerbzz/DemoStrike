//! Match video tab state, actions, reducers, selectors, and component descriptors.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/use-can-edit-video-players-options.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/use-video-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-actions-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/video.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/watch-sequences-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/width-resolution-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/x-ray-checkbox.tsx

use super::types::{
    EncoderSoftware, ErrorCode, Game, RecordingOutput, RecordingSystem,
};
use super::virtualdub::{virtual_dub_reducer, VirtualDubAction, VirtualDubState};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const VIDEO_DOCUMENTATION_URL: &str = "https://cs-demo-manager.com/docs/guides/video";
pub const MINIMAL_VIDEO_WIDTH: u32 = 800;

// ---------------------------------------------------------------------------
// video-actions.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeVideoSuccessPayload {
    pub hlae_version: Option<String>,
    pub hlae_update_available: bool,
    pub virtual_dub_version: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_update_available: bool,
    pub output_folder_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoAction {
    InitializeVideoSuccess(InitializeVideoSuccessPayload),
    VirtualDub(VirtualDubAction),
    DeleteSequences { demo_file_path: String },
}

// ---------------------------------------------------------------------------
// video-reducer.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSubState {
    pub version: Option<String>,
    pub update_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSubState {
    pub version: Option<String>,
    pub update_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoSequenceDescriptor {
    pub number: u32,
    pub start_tick: i32,
    pub end_tick: i32,
    pub show_x_ray: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoPlayerSequenceOptions {
    pub steam_id: String,
    pub show_x_ray: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct VideoState {
    pub hlae: HlaeSubState,
    pub virtual_dub: VirtualDubState,
    pub ffmpeg: FfmpegSubState,
    pub sequences_by_demo_file_path: BTreeMap<String, Vec<VideoSequenceDescriptor>>,
    pub player_sequences_options_by_demo_file_path:
        BTreeMap<String, Vec<VideoPlayerSequenceOptions>>,
}

pub fn video_reducer(state: &VideoState, action: &VideoAction) -> VideoState {
    let mut next = state.clone();
    match action {
        VideoAction::InitializeVideoSuccess(payload) => {
            next.hlae = HlaeSubState {
                version: payload.hlae_version.clone(),
                update_available: payload.hlae_update_available,
            };
            next.virtual_dub =
                virtual_dub_reducer(&next.virtual_dub, &VirtualDubAction::InitializeVideoSuccess {
                    virtual_dub_version: payload.virtual_dub_version.clone(),
                });
            next.ffmpeg = FfmpegSubState {
                version: payload.ffmpeg_version.clone(),
                update_available: payload.ffmpeg_update_available,
            };
        }
        VideoAction::VirtualDub(vd_action) => {
            next.virtual_dub = virtual_dub_reducer(&next.virtual_dub, vd_action);
        }
        VideoAction::DeleteSequences { demo_file_path } => {
            next.sequences_by_demo_file_path.remove(demo_file_path);
        }
    }
    next
}

// ---------------------------------------------------------------------------
// use-video-state.ts / use-can-edit-video-players-options.ts
// ---------------------------------------------------------------------------

pub fn select_video_state(state: &VideoState) -> &VideoState {
    state
}

pub fn can_edit_video_players_options(game: Game, is_hlae_enabled: bool, is_windows: bool) -> bool {
    if !is_hlae_enabled {
        return false;
    }
    game != Game::Csgo || is_windows
}

// ---------------------------------------------------------------------------
// video-actions-menu.tsx / watch-sequences-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    pub constant_rate_factor: u32,
    pub video_container: String,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
}

impl Default for FfmpegSettings {
    fn default() -> Self {
        Self {
            audio_bitrate: 256,
            constant_rate_factor: 23,
            video_container: "mp4".to_string(),
            video_codec: "libx264".to_string(),
            audio_codec: "libmp3lame".to_string(),
            input_parameters: String::new(),
            output_parameters: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub output_folder_path: String,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub true_view: bool,
    pub concatenate_sequences: bool,
    pub ffmpeg_settings: FfmpegSettings,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            output_folder_path: String::new(),
            recording_system: RecordingSystem::Hlae,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            width: 1280,
            height: 720,
            framerate: 30,
            close_game_after_recording: false,
            keep_raw_files_on_game_error: false,
            true_view: false,
            concatenate_sequences: false,
            ffmpeg_settings: FfmpegSettings::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoCommandConfig {
    pub demo_path: String,
    pub output_folder_path: String,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub width: u32,
    pub height: u32,
    pub framerate: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub true_view: bool,
    pub concatenate_sequences: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub sequences: Vec<VideoSequenceDescriptor>,
}

pub fn build_video_command_config(
    demo_file_path: &str,
    settings: &VideoSettings,
    sequences: &[VideoSequenceDescriptor],
) -> VideoCommandConfig {
    VideoCommandConfig {
        demo_path: demo_file_path.to_string(),
        output_folder_path: settings.output_folder_path.clone(),
        recording_system: settings.recording_system,
        recording_output: settings.recording_output,
        encoder_software: settings.encoder_software,
        width: settings.width,
        height: settings.height,
        framerate: settings.framerate,
        close_game_after_recording: settings.close_game_after_recording,
        keep_raw_files_on_game_error: settings.keep_raw_files_on_game_error,
        true_view: settings.true_view,
        concatenate_sequences: settings.concatenate_sequences,
        ffmpeg_settings: settings.ffmpeg_settings.clone(),
        sequences: sequences.to_vec(),
    }
}

pub fn video_actions_menu_export_error_message(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::InvalidJson => "The exported data is not valid JSON.",
        ErrorCode::InvalidFileExtension => "The file extension must be .json",
        _ => "An error occurred",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoActionsMenuModel {
    pub label: String,
    pub can_delete_sequences: bool,
    pub default_export_path: String,
    pub export_filter_extensions: Vec<String>,
}

pub fn build_video_actions_menu_model(sequence_count: usize) -> VideoActionsMenuModel {
    VideoActionsMenuModel {
        label: "Video actions".to_string(),
        can_delete_sequences: sequence_count > 0,
        default_export_path: "video.json".to_string(),
        export_filter_extensions: vec!["json".to_string()],
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchVideoSequencesPayload {
    pub settings: VideoSettings,
    pub checksum: String,
    pub game: Game,
    pub tickrate: f64,
    pub demo_path: String,
    pub map_name: String,
    pub sequences: Vec<VideoSequenceDescriptor>,
}

pub fn build_watch_sequences_payload(
    settings: &VideoSettings,
    checksum: &str,
    game: Game,
    tickrate: f64,
    demo_path: &str,
    map_name: &str,
    sequences: &[VideoSequenceDescriptor],
) -> WatchVideoSequencesPayload {
    WatchVideoSequencesPayload {
        settings: settings.clone(),
        checksum: checksum.to_string(),
        game,
        tickrate,
        demo_path: demo_path.to_string(),
        map_name: map_name.to_string(),
        sequences: sequences.to_vec(),
    }
}

pub fn is_watch_sequences_disabled(sequence_count: usize) -> bool {
    sequence_count == 0
}

// ---------------------------------------------------------------------------
// video-loader.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VideoLoaderView {
    Error { code: ErrorCode, message: String },
    Loading { message: String },
    UpdateDemoLocation { checksum: String, demo_file_path: String },
    Ready,
}

pub fn video_loader_error_message(error_code: ErrorCode) -> String {
    match error_code {
        ErrorCode::DemoNotFound => "Demo not found.".to_string(),
        ErrorCode::CounterStrikeExecutableNotFound => {
            "Counter-Strike executable not found.".to_string()
        }
        ErrorCode::CustomCounterStrikeExecutableNotFound => {
            "Counter-Strike executable not found, check your app playback settings.".to_string()
        }
        other => format!("An error occurred. (Code {})", other.as_u32()),
    }
}

pub fn resolve_video_loader_view(
    error_code: Option<ErrorCode>,
    is_ready: bool,
    demo_exists: bool,
    checksum: &str,
    demo_file_path: &str,
) -> VideoLoaderView {
    if let Some(code) = error_code {
        return VideoLoaderView::Error {
            code,
            message: video_loader_error_message(code),
        };
    }
    if !is_ready {
        return VideoLoaderView::Loading {
            message: "Loading video generator…".to_string(),
        };
    }
    if !demo_exists {
        return VideoLoaderView::UpdateDemoLocation {
            checksum: checksum.to_string(),
            demo_file_path: demo_file_path.to_string(),
        };
    }
    VideoLoaderView::Ready
}

// ---------------------------------------------------------------------------
// video.tsx / width-resolution-input.tsx / x-ray-checkbox.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchVideoViewModel {
    pub show_recording_system_select: bool,
    pub show_toggle_true_view: bool,
    pub show_hlae_panel: bool,
    pub show_virtual_dub_panel: bool,
    pub documentation_url: String,
}

pub fn build_match_video_view_model(
    game: Game,
    is_windows: bool,
    settings: &VideoSettings,
) -> MatchVideoViewModel {
    MatchVideoViewModel {
        show_recording_system_select: is_windows,
        show_toggle_true_view: game != Game::Csgo,
        show_hlae_panel: is_windows,
        show_virtual_dub_panel: settings.encoder_software == EncoderSoftware::VirtualDub
            && settings.recording_output != RecordingOutput::Images,
        documentation_url: VIDEO_DOCUMENTATION_URL.to_string(),
    }
}

pub fn clamp_video_width(width: u32) -> u32 {
    width.max(MINIMAL_VIDEO_WIDTH)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XRayCheckboxProps {
    pub label: String,
    pub default_checked: bool,
}

pub fn build_xray_checkbox_props(default_checked: bool) -> XRayCheckboxProps {
    XRayCheckboxProps {
        label: "Show X-Ray".to_string(),
        default_checked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn video_reducer_initializes_and_deletes_sequences() {
        let mut initial = VideoState::default();
        initial.sequences_by_demo_file_path.insert(
            "/demos/a.dem".to_string(),
            vec![VideoSequenceDescriptor {
                number: 1,
                start_tick: 100,
                end_tick: 200,
                show_x_ray: true,
            }],
        );
        let initialized = video_reducer(
            &initial,
            &VideoAction::InitializeVideoSuccess(InitializeVideoSuccessPayload {
                hlae_version: Some("2.150.0".to_string()),
                hlae_update_available: true,
                virtual_dub_version: Some("1.10.4".to_string()),
                ffmpeg_version: Some("7.0".to_string()),
                ffmpeg_update_available: false,
                output_folder_path: "/out".to_string(),
            }),
        );
        assert_eq!(initialized.hlae.version.as_deref(), Some("2.150.0"));
        assert!(initialized.hlae.update_available);
        assert_eq!(initialized.virtual_dub.version.as_deref(), Some("1.10.4"));
        assert_eq!(initialized.ffmpeg.version.as_deref(), Some("7.0"));

        let cleared = video_reducer(
            &initialized,
            &VideoAction::DeleteSequences {
                demo_file_path: "/demos/a.dem".to_string(),
            },
        );
        assert!(cleared.sequences_by_demo_file_path.is_empty());
    }

    #[test]
    fn video_selectors_loader_and_clamping() {
        assert!(!can_edit_video_players_options(Game::Cs2, false, true));
        assert!(can_edit_video_players_options(Game::Cs2, true, false));
        assert!(!can_edit_video_players_options(Game::Csgo, true, false));
        assert!(can_edit_video_players_options(Game::Csgo, true, true));

        assert_eq!(clamp_video_width(640), MINIMAL_VIDEO_WIDTH);
        assert_eq!(clamp_video_width(1920), 1920);
        assert!(is_watch_sequences_disabled(0));
        assert!(!is_watch_sequences_disabled(1));
        assert_eq!(
            resolve_video_loader_view(Some(ErrorCode::DemoNotFound), false, false, "c", "p"),
            VideoLoaderView::Error {
                code: ErrorCode::DemoNotFound,
                message: "Demo not found.".to_string()
            }
        );
        assert_eq!(
            resolve_video_loader_view(None, false, true, "c", "p"),
            VideoLoaderView::Loading {
                message: "Loading video generator…".to_string()
            }
        );
        assert_eq!(
            resolve_video_loader_view(None, true, false, "chk", "/d.dem"),
            VideoLoaderView::UpdateDemoLocation {
                checksum: "chk".to_string(),
                demo_file_path: "/d.dem".to_string()
            }
        );
        assert_eq!(
            resolve_video_loader_view(None, true, true, "chk", "/d.dem"),
            VideoLoaderView::Ready
        );
        assert!(build_xray_checkbox_props(true).default_checked);
        assert_eq!(
            build_video_actions_menu_model(2).default_export_path,
            "video.json"
        );
        let settings = VideoSettings {
            encoder_software: EncoderSoftware::VirtualDub,
            recording_output: RecordingOutput::Video,
            ..VideoSettings::default()
        };
        let vm = build_match_video_view_model(Game::Cs2, false, &settings);
        assert!(!vm.show_hlae_panel);
        assert!(vm.show_toggle_true_view);
        assert!(vm.show_virtual_dub_panel);
    }
}
