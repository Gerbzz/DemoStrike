//! Port of `src/ui/settings/video/` (17 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction, ToolVersionChangedPayload};
use super::shared::{parse_game_height, parse_game_width};
use super::types::{
    ErrorCode, FfmpegSettings, HlaeSettings, Platform, Settings, SettingsError, SettingsToast,
    VideoSettings,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/use-video-settings.ts
pub fn use_video_settings(settings: &Settings) -> &VideoSettings {
    &settings.video
}

pub fn update_video_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "video": partial }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/ffmpeg/use-ffmpeg-settings.ts
pub fn use_ffmpeg_settings(settings: &Settings) -> &FfmpegSettings {
    &use_video_settings(settings).ffmpeg_settings
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/ffmpeg/ffmpeg-location.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolLocationModel {
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub reveal_disabled: bool,
    pub change_disabled: bool,
    pub reset_disabled: bool,
}

impl ToolLocationModel {
    pub fn new(custom_location_enabled: bool, custom_executable_location: impl Into<String>) -> Self {
        let loc = custom_executable_location.into();
        let is_empty = loc.is_empty();
        Self {
            custom_location_enabled,
            reveal_disabled: is_empty,
            change_disabled: !custom_location_enabled,
            reset_disabled: is_empty && !custom_location_enabled,
            custom_executable_location: loc,
        }
    }
}

pub fn ffmpeg_location_model(settings: &Settings) -> ToolLocationModel {
    let ff = use_ffmpeg_settings(settings);
    ToolLocationModel::new(ff.custom_location_enabled, ff.custom_executable_location.clone())
}

pub fn handle_enable_ffmpeg_custom_location(
    result: Result<ToolVersionChangedPayload, ErrorCode>,
) -> Result<SettingsAction, SettingsToast> {
    match result {
        Ok(payload) => Ok(SettingsAction::FfmpegVersionChanged(payload)),
        Err(code) => {
            let msg = match code {
                ErrorCode::FileNotFound => "File not found",
                ErrorCode::InvalidFfmpegExecutable => "Invalid FFmpeg executable",
                _ => "An error occurred",
            };
            Err(SettingsToast::error(Some("ffmpeg-custom-location-error"), msg))
        }
    }
}

pub fn handle_disable_ffmpeg_custom_location(
    payload: ToolVersionChangedPayload,
    error_code: Option<ErrorCode>,
) -> (SettingsAction, Option<SettingsToast>) {
    let toast = if error_code == Some(ErrorCode::UnknownError) {
        Some(SettingsToast::error(
            Some("ffmpeg-custom-location-error"),
            "An error occurred",
        ))
    } else {
        None
    };
    (SettingsAction::FfmpegVersionChanged(payload), toast)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/use-hlae-settings.ts
pub fn use_hlae_settings(settings: &Settings) -> &HlaeSettings {
    &use_video_settings(settings).hlae
}

pub fn update_hlae_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "hlae": partial }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/hlae-location.tsx
pub fn hlae_location_model(settings: &Settings) -> ToolLocationModel {
    let hlae = use_hlae_settings(settings);
    ToolLocationModel::new(hlae.custom_location_enabled, hlae.custom_executable_location.clone())
}

pub fn handle_enable_hlae_custom_location(
    result: Result<ToolVersionChangedPayload, ErrorCode>,
) -> Result<SettingsAction, SettingsToast> {
    match result {
        Ok(payload) => Ok(SettingsAction::HlaeVersionChanged(payload)),
        Err(code) => {
            let msg = match code {
                ErrorCode::FileNotFound => "File not found",
                ErrorCode::InvalidHlaeExecutable => "Invalid HLAE executable",
                _ => "An error occurred",
            };
            Err(SettingsToast::error(Some("hlae-custom-location-error"), msg))
        }
    }
}

pub fn handle_disable_hlae_custom_location(
    payload: ToolVersionChangedPayload,
    error_code: Option<ErrorCode>,
) -> (SettingsAction, Option<SettingsToast>) {
    let toast = if error_code == Some(ErrorCode::UnknownError) {
        Some(SettingsToast::error(
            Some("hlae-custom-location-error"),
            "An error occurred",
        ))
    } else {
        None
    };
    (SettingsAction::HlaeVersionChanged(payload), toast)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/hlae/hlae-config-folder-path.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HlaeConfigFolderModel {
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
    pub reveal_disabled: bool,
    pub change_disabled: bool,
    pub reset_disabled: bool,
}

impl HlaeConfigFolderModel {
    pub fn from_settings(settings: &Settings) -> Self {
        let hlae = use_hlae_settings(settings);
        let is_empty = hlae.config_folder_path.is_empty();
        Self {
            config_folder_enabled: hlae.config_folder_enabled,
            config_folder_path: hlae.config_folder_path.clone(),
            reveal_disabled: is_empty,
            change_disabled: is_empty,
            reset_disabled: is_empty,
        }
    }
}

pub fn reset_hlae_config_folder(
    settings: &Settings,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_hlae_settings(
        settings,
        &json!({ "configFolderEnabled": false, "configFolderPath": "" }),
    )
}

pub fn set_hlae_config_folder(
    settings: &Settings,
    folder_path: &str,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_hlae_settings(
        settings,
        &json!({ "configFolderEnabled": true, "configFolderPath": folder_path }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-assists.tsx
pub fn toggle_recording_assists(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "showAssists": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-audio.tsx
pub fn toggle_recording_audio(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "recordAudio": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-death-notices-duration.tsx
pub fn update_recording_death_notices_duration(
    settings: &Settings,
    raw_value: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    let Ok(duration) = raw_value.trim().parse::<i32>() else {
        return Ok(None);
    };
    if duration < 0 {
        return Ok(None);
    }
    Ok(Some(update_video_settings(
        settings,
        &json!({ "deathNoticesDuration": duration as u32 }),
    )?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-game-height.tsx
pub fn update_recording_game_height(
    settings: &Settings,
    raw_value: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    let Some(height) = parse_game_height(raw_value) else {
        return Ok(None);
    };
    Ok(Some(update_video_settings(settings, &json!({ "height": height }))?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-game-width.tsx
pub fn update_recording_game_width(
    settings: &Settings,
    raw_value: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    let Some(width) = parse_game_width(raw_value) else {
        return Ok(None);
    };
    Ok(Some(update_video_settings(settings, &json!({ "width": width }))?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-keep-raw-files-on-game-error.tsx
pub fn toggle_recording_keep_raw_files(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "keepRawFilesOnGameError": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-player-voices.tsx
pub fn toggle_recording_player_voices(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "playerVoicesEnabled": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-show-only-death-notices.tsx
pub fn toggle_recording_show_only_death_notices(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "showOnlyDeathNotices": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/recording-x-ray.tsx
pub fn toggle_recording_x_ray(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_video_settings(settings, &json!({ "showXRay": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/recording/default-video-recording-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DefaultVideoRecordingSettingsModel {
    pub width: u32,
    pub height: u32,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub player_voices_enabled: bool,
    pub show_only_death_notices: bool,
    pub show_death_notices_duration: bool,
    pub death_notices_duration: u32,
    pub keep_raw_files_on_game_error: bool,
}

impl DefaultVideoRecordingSettingsModel {
    pub fn from_settings(settings: &Settings, platform: Platform) -> Self {
        let v = use_video_settings(settings);
        Self {
            width: v.width,
            height: v.height,
            show_x_ray: v.show_x_ray,
            show_assists: v.show_assists,
            record_audio: v.record_audio,
            player_voices_enabled: v.player_voices_enabled,
            show_only_death_notices: v.show_only_death_notices,
            show_death_notices_duration: platform.is_windows(),
            death_notices_duration: v.death_notices_duration,
            keep_raw_files_on_game_error: v.keep_raw_files_on_game_error,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/video/video-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoSettingsViewModel {
    pub show_hlae_section: bool,
    pub hlae_location: ToolLocationModel,
    pub hlae_config_folder: HlaeConfigFolderModel,
    pub ffmpeg_location: ToolLocationModel,
    pub recording: DefaultVideoRecordingSettingsModel,
}

impl VideoSettingsViewModel {
    pub fn from_settings(settings: &Settings, platform: Platform) -> Self {
        Self {
            show_hlae_section: platform.is_windows(),
            hlae_location: hlae_location_model(settings),
            hlae_config_folder: HlaeConfigFolderModel::from_settings(settings),
            ffmpeg_location: ffmpeg_location_model(settings),
            recording: DefaultVideoRecordingSettingsModel::from_settings(settings, platform),
        }
    }
}
