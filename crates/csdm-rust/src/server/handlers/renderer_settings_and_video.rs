// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/ffmpeg-version-changed-payload.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/hlae-version-changed-payload.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-ffmpeg-custom-location-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-hlae-custom-location-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-ffmpeg-custom-location-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-hlae-custom-location-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/reset-tables-state-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/add-video-to-queue-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/initialize-video-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-ffmpeg-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-hlae-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-virtual-dub-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/pause-video-queue-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/remove-videos-from-queue-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/resume-video-queue-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-ffmpeg-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-hlae-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/watch-video-sequences-handler.ts

use serde::{Deserialize, Serialize};

use super::error::{handle_error, ErrorCode, HandlerResult, RuntimeError};
use super::runtime::HandlerRuntime;
use super::types::{
    AddVideoPayload, PartialFfmpegSettings, PartialHlaeSettings, ServerPushMessage,
    ServerPushMessageName, WatchVideoSequencesPayload,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/ffmpeg-version-changed-payload.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegVersionChangedPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    pub version: String,
    pub is_update_available: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/hlae-version-changed-payload.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeVersionChangedPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub is_update_available: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-ffmpeg-custom-location-handler.ts
pub fn disable_ffmpeg_custom_location_handler(
    runtime: &mut impl HandlerRuntime,
    clear_custom_location: Option<bool>,
) -> HandlerResult<FfmpegVersionChangedPayload> {
    let default_payload = FfmpegVersionChangedPayload {
        error_code: None,
        version: "?".to_string(),
        is_update_available: false,
    };

    let mut run = || -> Result<FfmpegVersionChangedPayload, RuntimeError> {
        let ffmpeg_settings = PartialFfmpegSettings {
            custom_location_enabled: Some(false),
            custom_executable_location: if clear_custom_location.unwrap_or(false) {
                Some(String::new())
            } else {
                None
            },
        };
        runtime.update_ffmpeg_settings_and_notify(ffmpeg_settings)?;

        let default_path = runtime.default_ffmpeg_executable_path();
        if !runtime.path_exists(&default_path) {
            return Ok(default_payload.clone());
        }

        let version = runtime.get_ffmpeg_version_from_executable(&default_path)?;
        let is_update_available = if version != "?" {
            runtime.check_for_ffmpeg_update(&version)?
        } else {
            false
        };

        Ok(FfmpegVersionChangedPayload {
            error_code: None,
            version,
            is_update_available,
        })
    };

    match run() {
        Ok(payload) => Ok(payload),
        Err(err) => Ok(FfmpegVersionChangedPayload {
            error_code: Some(err.error_code()),
            ..default_payload
        }),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-hlae-custom-location-handler.ts
pub fn disable_hlae_custom_location_handler(
    runtime: &mut impl HandlerRuntime,
    clear_custom_location: Option<bool>,
) -> HandlerResult<HlaeVersionChangedPayload> {
    let default_payload = HlaeVersionChangedPayload {
        error_code: None,
        version: None,
        is_update_available: false,
    };

    let mut run = || -> Result<HlaeVersionChangedPayload, RuntimeError> {
        let hlae_settings = PartialHlaeSettings {
            custom_location_enabled: Some(false),
            custom_executable_location: if clear_custom_location.unwrap_or(false) {
                Some(String::new())
            } else {
                None
            },
        };
        runtime.update_hlae_settings_and_notify(hlae_settings)?;

        let default_path = runtime.default_hlae_executable_path();
        if !runtime.path_exists(&default_path) {
            return Ok(default_payload.clone());
        }

        let version = runtime.get_hlae_version_from_executable(&default_path)?;
        let is_update_available = match version.as_deref() {
            Some(ver) => runtime.check_for_hlae_update(ver)?,
            None => false,
        };

        Ok(HlaeVersionChangedPayload {
            error_code: None,
            version,
            is_update_available,
        })
    };

    match run() {
        Ok(payload) => Ok(payload),
        Err(err) => Ok(HlaeVersionChangedPayload {
            error_code: Some(err.error_code()),
            ..default_payload
        }),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-ffmpeg-custom-location-handler.ts
pub fn enable_ffmpeg_custom_location_handler(
    runtime: &mut impl HandlerRuntime,
    custom_executable_path: String,
) -> HandlerResult<FfmpegVersionChangedPayload> {
    let run = || -> Result<FfmpegVersionChangedPayload, RuntimeError> {
        if !runtime.path_exists(&custom_executable_path) {
            return Err(RuntimeError::coded(
                ErrorCode::FileNotFound,
                format!("File not found: {custom_executable_path}"),
            ));
        }

        let version = runtime.get_ffmpeg_version_from_executable(&custom_executable_path)?;
        if version == "?" {
            return Err(RuntimeError::coded(
                ErrorCode::InvalidFfmpegExecutable,
                "Invalid FFmpeg executable",
            ));
        }

        runtime.update_ffmpeg_settings_and_notify(PartialFfmpegSettings {
            custom_location_enabled: Some(true),
            custom_executable_location: Some(custom_executable_path),
        })?;

        Ok(FfmpegVersionChangedPayload {
            version,
            is_update_available: false,
            error_code: None,
        })
    };

    run().map_err(|err| handle_error(&err, "Error while enabling FFmpeg custom location"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-hlae-custom-location-handler.ts
pub fn enable_hlae_custom_location_handler(
    runtime: &mut impl HandlerRuntime,
    custom_executable_path: String,
) -> HandlerResult<HlaeVersionChangedPayload> {
    let run = || -> Result<HlaeVersionChangedPayload, RuntimeError> {
        if !runtime.path_exists(&custom_executable_path) {
            return Err(RuntimeError::coded(
                ErrorCode::FileNotFound,
                format!("File not found: {custom_executable_path}"),
            ));
        }

        let version = runtime.get_hlae_version_from_executable(&custom_executable_path)?;

        runtime.update_hlae_settings_and_notify(PartialHlaeSettings {
            custom_location_enabled: Some(true),
            custom_executable_location: Some(custom_executable_path),
        })?;

        let is_update_available = match version.as_deref() {
            Some(ver) => runtime.check_for_hlae_update(ver)?,
            None => false,
        };

        Ok(HlaeVersionChangedPayload {
            version,
            is_update_available,
            error_code: None,
        })
    };

    run().map_err(|err| handle_error(&err, "Error while enabling HLAE custom location"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/reset-tables-state-handler.ts
pub fn reset_tables_state_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        runtime.reset_tables_state()?;
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::ResetTablesStateSuccess,
        ));
        Ok(())
    };

    run().map_err(|err| handle_error(&err, "Error while resetting tables state"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/add-video-to-queue-handler.ts
pub fn add_video_to_queue_handler(
    runtime: &mut impl HandlerRuntime,
    payload: AddVideoPayload,
) -> HandlerResult<()> {
    let run = || -> Result<(), RuntimeError> {
        runtime.assert_video_generation_is_possible(&payload)?;
        let _ = runtime.add_video_to_queue(payload, None)?;
        Ok(())
    };

    run().map_err(|err| handle_error(&err, "Error while adding video to queue"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/initialize-video-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeVideoPayload {
    pub demo_file_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeVideoSuccessPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hlae_version: Option<String>,
    pub hlae_update_available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub virtual_dub_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_update_available: bool,
    pub output_folder_path: String,
}

pub fn initialize_video_handler(
    runtime: &impl HandlerRuntime,
    payload: InitializeVideoPayload,
) -> HandlerResult<InitializeVideoSuccessPayload> {
    let run = || -> Result<InitializeVideoSuccessPayload, RuntimeError> {
        let _settings = runtime.get_settings()?;
        let ffmpeg_version = runtime.get_installed_ffmpeg_version()?;
        let ffmpeg_update_available = runtime.is_ffmpeg_update_available()?;
        let output_folder_path = runtime.get_video_output_folder_path(&payload.demo_file_path)?;

        let (hlae_version, hlae_update_available, virtual_dub_version) = if runtime.is_windows() {
            (
                runtime.get_installed_hlae_version()?,
                runtime.is_hlae_update_available()?,
                runtime.get_installed_virtual_dub_version()?,
            )
        } else {
            (None, false, None)
        };

        Ok(InitializeVideoSuccessPayload {
            hlae_version,
            virtual_dub_version,
            hlae_update_available,
            ffmpeg_version,
            ffmpeg_update_available,
            output_folder_path,
        })
    };

    run().map_err(|err| handle_error(&err, "Error while initializing video"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-ffmpeg-handler.ts
pub fn install_ffmpeg_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .install_ffmpeg()
        .map_err(|err| handle_error(&err, "Error while installing FFmpeg"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-hlae-handler.ts
pub fn install_hlae_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .install_hlae()
        .map_err(|err| handle_error(&err, "Error while installing HLAE"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-virtual-dub-handler.ts
pub fn install_virtual_dub_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .install_virtual_dub()
        .map_err(|err| handle_error(&err, "Error while installing VirtualDub"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/pause-video-queue-handler.ts
pub fn pause_video_queue_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime.pause_video_queue();
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/remove-videos-from-queue-handler.ts
pub fn remove_videos_from_queue_handler(
    runtime: &mut impl HandlerRuntime,
    video_ids: Vec<String>,
) -> HandlerResult<()> {
    runtime.remove_videos_from_queue(&video_ids);
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/resume-video-queue-handler.ts
pub fn resume_video_queue_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime.resume_video_queue();
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-ffmpeg-handler.ts
pub fn update_ffmpeg_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .install_ffmpeg()
        .map_err(|err| handle_error(&err, "Error while updating FFmpeg"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-hlae-handler.ts
pub fn update_hlae_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<String> {
    runtime
        .update_hlae()
        .map_err(|err| handle_error(&err, "Error while updating HLAE"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/watch-video-sequences-handler.ts
pub fn watch_video_sequences_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchVideoSequencesPayload,
) -> HandlerResult<()> {
    runtime
        .watch_video_sequences(&payload)
        .map_err(|err| handle_error(&err, "Error while watching video sequences"))
}
