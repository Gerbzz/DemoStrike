// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/audio-codec-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/constant-rate-factor-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-audio-bitrate-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-browse-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-input-parameters-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-install-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-output-parameters-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-update-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-ffmpeg-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-installed-ffmpeg-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-update-available.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-codec-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-container-select.tsx

use serde::{Deserialize, Serialize};

use super::types::{
    ButtonVariant, EncoderSoftware, FfmpegSettings, RecordingOutput, VideoContainer, VideoSettings,
};

pub const FFMPEG_DOCS_URL: &str = "https://ffmpeg.org/documentation.html";
pub const FFMPEG_AUDIO_BITRATES: [u32; 3] = [128, 256, 320];
pub const CRF_MIN: i32 = 0;
pub const CRF_MAX: i32 = 51;

// ---------------------------------------------------------------------------
// ffmpeg-actions.ts & ffmpeg-reducer.ts
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-actions.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FfmpegAction {
    InstallSuccess {
        version: String,
    },
    UpdateSuccess {
        version: String,
    },
    InitializeVideoSuccess {
        ffmpeg_version: Option<String>,
        ffmpeg_update_available: bool,
    },
    VersionChanged {
        version: Option<String>,
        is_update_available: bool,
    },
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-reducer.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegState {
    pub is_update_available: bool,
    pub version: Option<String>,
}

pub fn reduce_ffmpeg_state(state: &FfmpegState, action: FfmpegAction) -> FfmpegState {
    let mut next = state.clone();
    match action {
        FfmpegAction::InstallSuccess { version } | FfmpegAction::UpdateSuccess { version } => {
            next.version = Some(version);
            next.is_update_available = false;
        }
        FfmpegAction::InitializeVideoSuccess {
            ffmpeg_version,
            ffmpeg_update_available,
        } => {
            next.version = ffmpeg_version;
            next.is_update_available = ffmpeg_update_available;
        }
        FfmpegAction::VersionChanged {
            version,
            is_update_available,
        } => {
            next.version = version;
            next.is_update_available = is_update_available;
        }
    }
    next
}

// ---------------------------------------------------------------------------
// Selectors
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-ffmpeg-state.ts
pub fn select_ffmpeg_state(ffmpeg: &FfmpegState) -> &FfmpegState {
    ffmpeg
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-installed-ffmpeg-version.ts
pub fn select_installed_ffmpeg_version(ffmpeg: &FfmpegState) -> Option<&str> {
    select_ffmpeg_state(ffmpeg).version.as_deref()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-installed.ts
pub fn select_is_ffmpeg_installed(ffmpeg: &FfmpegState) -> bool {
    select_ffmpeg_state(ffmpeg).version.is_some()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/use-is-ffmpeg-update-available.ts
pub fn select_is_ffmpeg_update_available(ffmpeg: &FfmpegState) -> bool {
    select_ffmpeg_state(ffmpeg).is_update_available
}

// ---------------------------------------------------------------------------
// Codec, container, bitrate, CRF, and parameter inputs
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/audio-codec-input.tsx
pub fn apply_audio_codec_blur(settings: &mut VideoSettings, raw_value: &str) -> String {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return FfmpegSettings::default().audio_codec;
    }
    if trimmed != settings.ffmpeg_settings.audio_codec {
        settings.ffmpeg_settings.audio_codec = trimmed.to_string();
    }
    settings.ffmpeg_settings.audio_codec.clone()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-codec-input.tsx
pub fn apply_video_codec_blur(settings: &mut VideoSettings, raw_value: &str) -> String {
    let trimmed = raw_value.trim();
    if trimmed.is_empty() {
        return FfmpegSettings::default().video_codec;
    }
    if trimmed != settings.ffmpeg_settings.video_codec {
        settings.ffmpeg_settings.video_codec = trimmed.to_string();
    }
    settings.ffmpeg_settings.video_codec.clone()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/constant-rate-factor-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConstantRateFactorInputView {
    pub label: String,
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub default_value: i32,
    pub is_disabled: bool,
    pub lossless_compatibility_warning: Option<String>,
}

pub fn build_crf_input_view(settings: &VideoSettings) -> ConstantRateFactorInputView {
    let default_value = FfmpegSettings::default().constant_rate_factor;
    let is_disabled = settings.encoder_software == EncoderSoftware::FFmpeg
        && !settings.ffmpeg_settings.output_parameters.is_empty();
    let show_warning = !is_disabled
        && settings.ffmpeg_settings.constant_rate_factor == 0
        && settings.ffmpeg_settings.video_codec == "libx264";
    ConstantRateFactorInputView {
        label: "Quality".to_string(),
        value: settings.ffmpeg_settings.constant_rate_factor,
        min: CRF_MIN,
        max: CRF_MAX,
        default_value,
        is_disabled,
        lossless_compatibility_warning: show_warning.then(|| {
            "Quality 0 with libx264 creates a lossless video that some players can't decode."
                .to_string()
        }),
    }
}

pub fn apply_crf_blur(settings: &mut VideoSettings, raw_value: &str) -> i32 {
    let default_value = FfmpegSettings::default().constant_rate_factor;
    let trimmed = raw_value.trim();
    let mut new_crf = if trimmed.is_empty() {
        default_value
    } else {
        trimmed.parse::<i32>().unwrap_or(default_value)
    };
    if new_crf < CRF_MIN {
        new_crf = default_value;
    } else if new_crf > CRF_MAX {
        new_crf = CRF_MAX;
    }
    settings.ffmpeg_settings.constant_rate_factor = new_crf;
    new_crf
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-audio-bitrate-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegAudioBitrateSelectView {
    pub label: String,
    pub options: Vec<u32>,
    pub value: u32,
}

pub fn build_ffmpeg_audio_bitrate_select(settings: &VideoSettings) -> FfmpegAudioBitrateSelectView {
    FfmpegAudioBitrateSelectView {
        label: "Audio bitrate".to_string(),
        options: FFMPEG_AUDIO_BITRATES.to_vec(),
        value: settings.ffmpeg_settings.audio_bitrate,
    }
}

pub fn apply_ffmpeg_audio_bitrate(settings: &mut VideoSettings, bitrate: u32) {
    settings.ffmpeg_settings.audio_bitrate = bitrate;
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/video-container-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoContainerSelectView {
    pub label: String,
    pub options: Vec<VideoContainer>,
    pub value: VideoContainer,
}

pub fn build_video_container_select(settings: &VideoSettings) -> VideoContainerSelectView {
    VideoContainerSelectView {
        label: "Video container".to_string(),
        options: VideoContainer::ALL.to_vec(),
        value: settings.ffmpeg_settings.video_container,
    }
}

pub fn apply_video_container(settings: &mut VideoSettings, container: VideoContainer) {
    settings.ffmpeg_settings.video_container = container;
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-input-parameters-input.tsx
pub fn apply_ffmpeg_input_parameters_blur(settings: &mut VideoSettings, raw_value: &str) -> bool {
    if raw_value != settings.ffmpeg_settings.input_parameters {
        settings.ffmpeg_settings.input_parameters = raw_value.to_string();
        true
    } else {
        false
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-output-parameters-input.tsx
pub fn apply_ffmpeg_output_parameters_blur(settings: &mut VideoSettings, raw_value: &str) -> bool {
    if raw_value != settings.ffmpeg_settings.output_parameters {
        settings.ffmpeg_settings.output_parameters = raw_value.to_string();
        true
    } else {
        false
    }
}

// ---------------------------------------------------------------------------
// Buttons & section view
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-install-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegInstallButtonView {
    pub is_disabled: bool,
    pub is_installing: bool,
}

pub fn build_ffmpeg_install_button(
    ffmpeg: &FfmpegState,
    settings: &FfmpegSettings,
    is_installing: bool,
) -> FfmpegInstallButtonView {
    FfmpegInstallButtonView {
        is_disabled: select_is_ffmpeg_installed(ffmpeg) || settings.custom_location_enabled,
        is_installing,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-update-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegUpdateButtonView {
    pub is_disabled: bool,
    pub variant: ButtonVariant,
}

pub fn build_ffmpeg_update_button(
    ffmpeg: &FfmpegState,
    settings: &FfmpegSettings,
    is_updating: bool,
) -> FfmpegUpdateButtonView {
    let update_available = select_is_ffmpeg_update_available(ffmpeg);
    FfmpegUpdateButtonView {
        is_disabled: !update_available || is_updating || settings.custom_location_enabled,
        variant: if update_available {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Default
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg-browse-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegBrowseButtonView {
    pub is_disabled: bool,
}

pub fn build_ffmpeg_browse_button(ffmpeg: &FfmpegState) -> FfmpegBrowseButtonView {
    FfmpegBrowseButtonView {
        is_disabled: !select_is_ffmpeg_installed(ffmpeg),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/ffmpeg/ffmpeg.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSectionView {
    pub name: String,
    pub website_link: String,
    pub installed_version: Option<String>,
    pub install_button: FfmpegInstallButtonView,
    pub update_button: FfmpegUpdateButtonView,
    pub browse_button: FfmpegBrowseButtonView,
    pub audio_codec: String,
    pub audio_bitrate: FfmpegAudioBitrateSelectView,
    pub video_container: VideoContainerSelectView,
    pub video_codec: String,
    pub crf: ConstantRateFactorInputView,
    pub input_parameters: String,
    pub output_parameters: String,
}

pub fn build_ffmpeg_section(
    ffmpeg: &FfmpegState,
    settings: &VideoSettings,
    is_installing: bool,
    is_updating: bool,
) -> Option<FfmpegSectionView> {
    if settings.encoder_software != EncoderSoftware::FFmpeg
        || settings.recording_output == RecordingOutput::Images
    {
        return None;
    }
    Some(FfmpegSectionView {
        name: "FFmpeg".to_string(),
        website_link: FFMPEG_DOCS_URL.to_string(),
        installed_version: select_installed_ffmpeg_version(ffmpeg).map(str::to_string),
        install_button: build_ffmpeg_install_button(ffmpeg, &settings.ffmpeg_settings, is_installing),
        update_button: build_ffmpeg_update_button(ffmpeg, &settings.ffmpeg_settings, is_updating),
        browse_button: build_ffmpeg_browse_button(ffmpeg),
        audio_codec: settings.ffmpeg_settings.audio_codec.clone(),
        audio_bitrate: build_ffmpeg_audio_bitrate_select(settings),
        video_container: build_video_container_select(settings),
        video_codec: settings.ffmpeg_settings.video_codec.clone(),
        crf: build_crf_input_view(settings),
        input_parameters: settings.ffmpeg_settings.input_parameters.clone(),
        output_parameters: settings.ffmpeg_settings.output_parameters.clone(),
    })
}
