//! Top-level video recording settings controls, descriptors, and summaries.

use chrono::DateTime;
use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::sequences::{
    RequiredDiskSpaceViewModel, SequencesDurationViewModel, build_required_disk_space_view_model,
    build_sequences_duration_view_model, compute_sequences_required_disk_space,
};
use super::types::{
    ButtonVariant, CheckboxDescriptor, DemoLocationErrorCode, EncoderSoftware, InputDescriptor,
    MatchSnapshot, RecordingOutput, RecordingSystem, SelectOption, Sequence,
    VideoFilenamePlaceholder, VideoSettings, VideoSettingsPatch,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/keep-raw-files-on-game-error-checkbox.tsx
pub fn keep_raw_files_on_game_error_checkbox(settings: &VideoSettings) -> CheckboxDescriptor {
    CheckboxDescriptor {
        label: String::from("Keep recorded files if the game crashes"),
        is_checked: settings.keep_raw_files_on_game_error,
        is_disabled: false,
    }
}

pub fn keep_raw_files_on_game_error_patch(is_checked: bool) -> VideoSettingsPatch {
    VideoSettingsPatch {
        keep_raw_files_on_game_error: Some(is_checked),
        ..Default::default()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/output-file-name-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilenamePlaceholderHelpItem {
    pub placeholder: VideoFilenamePlaceholder,
    pub token: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputFileNameInputViewModel {
    pub input: InputDescriptor,
    pub placeholders_heading: String,
    pub placeholders: Vec<FilenamePlaceholderHelpItem>,
}

pub fn get_video_filename_placeholder_description(
    placeholder: VideoFilenamePlaceholder,
) -> &'static str {
    match placeholder {
        VideoFilenamePlaceholder::Map => "Map name (e.g., de_dust2)",
        VideoFilenamePlaceholder::Checksum => "Match checksum/ID",
        VideoFilenamePlaceholder::Game => "Game (CS2 or CSGO)",
        VideoFilenamePlaceholder::Date => "Current date (YYYY-MM-DD)",
        VideoFilenamePlaceholder::Time => "Current time (HH-MM-SS)",
        VideoFilenamePlaceholder::Encoder => "Encoder software",
        VideoFilenamePlaceholder::Resolution => "Resolution (e.g., 1920x1080)",
        VideoFilenamePlaceholder::Framerate => "Framerate (e.g., 30)",
    }
}

pub fn is_output_file_name_input_visible(settings: &VideoSettings) -> bool {
    settings.encoder_software == EncoderSoftware::FFmpeg
        && settings.recording_output != RecordingOutput::Images
        && settings.concatenate_sequences
}

pub fn build_output_file_name_input(
    settings: &VideoSettings,
) -> Option<OutputFileNameInputViewModel> {
    if !is_output_file_name_input_visible(settings) {
        return None;
    }

    let placeholders = VideoFilenamePlaceholder::ALL
        .iter()
        .copied()
        .map(|placeholder| FilenamePlaceholderHelpItem {
            placeholder,
            token: placeholder.token().to_string(),
            description: get_video_filename_placeholder_description(placeholder).to_string(),
        })
        .collect();

    Some(OutputFileNameInputViewModel {
        input: InputDescriptor {
            label: String::from("Output filename"),
            placeholder: String::from("output"),
            value: settings.output_file_name.clone(),
            min: None,
            max: None,
            is_disabled: false,
        },
        placeholders_heading: String::from("Available placeholders"),
        placeholders,
    })
}

pub fn output_file_name_blur_patch(raw_value: &str) -> VideoSettingsPatch {
    VideoSettingsPatch {
        output_file_name: Some(raw_value.trim().to_string()),
        ..Default::default()
    }
}

/// Resolves supported filename placeholders using an explicit UTC timestamp.
pub fn resolve_output_file_name_placeholders(
    template: &str,
    match_data: &MatchSnapshot,
    settings: &VideoSettings,
    now_utc: DateTime<Utc>,
) -> String {
    let resolution = format!("{}x{}", settings.width.round() as i64, settings.height.round() as i64);
    let framerate = format!("{}", settings.framerate.round() as i64);
    let date = now_utc.format("%Y-%m-%d").to_string();
    let time = now_utc.format("%H-%M-%S").to_string();

    template
        .replace(VideoFilenamePlaceholder::Map.token(), &match_data.map_name)
        .replace(VideoFilenamePlaceholder::Checksum.token(), &match_data.checksum)
        .replace(VideoFilenamePlaceholder::Game.token(), match_data.game.as_str())
        .replace(VideoFilenamePlaceholder::Date.token(), &date)
        .replace(VideoFilenamePlaceholder::Time.token(), &time)
        .replace(
            VideoFilenamePlaceholder::Encoder.token(),
            settings.encoder_software.as_str(),
        )
        .replace(VideoFilenamePlaceholder::Resolution.token(), &resolution)
        .replace(VideoFilenamePlaceholder::Framerate.token(), &framerate)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/output-folder-path.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputFolderPathViewModel {
    pub name: String,
    pub input_type: String,
    pub label: String,
    pub placeholder: String,
    pub dialog_title: String,
    pub path: String,
}

pub fn build_output_folder_path(settings: &VideoSettings) -> OutputFolderPathViewModel {
    OutputFolderPathViewModel {
        name: String::from("output-folder"),
        input_type: String::from("folder"),
        label: String::from("Output folder"),
        placeholder: String::from("Output folder"),
        dialog_title: String::from("Select output folder"),
        path: settings.output_folder_path.clone(),
    }
}

pub fn output_folder_path_patch(folder_path: String) -> VideoSettingsPatch {
    VideoSettingsPatch {
        output_folder_path: Some(folder_path),
        ..Default::default()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/player-voices-checkbox.tsx
pub fn player_voices_checkbox(default_checked: bool) -> CheckboxDescriptor {
    CheckboxDescriptor {
        label: String::from("Player voices"),
        is_checked: default_checked,
        is_disabled: false,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/record-audio-checkbox.tsx
pub fn record_audio_checkbox(default_checked: bool) -> CheckboxDescriptor {
    CheckboxDescriptor {
        label: String::from("Record Audio"),
        is_checked: default_checked,
        is_disabled: false,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-output.tsx
pub fn recording_output_label(output: RecordingOutput) -> &'static str {
    match output {
        RecordingOutput::Video => "Video",
        RecordingOutput::Images => "Images",
        RecordingOutput::ImagesAndVideo => "Images + video",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-output-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingOutputSelectViewModel {
    pub label: String,
    pub value: RecordingOutput,
    pub options: Vec<SelectOption<RecordingOutput>>,
}

pub fn build_recording_output_select(settings: &VideoSettings) -> RecordingOutputSelectViewModel {
    let options = RecordingOutput::ALL
        .iter()
        .copied()
        .map(|output| SelectOption {
            value: output,
            label: recording_output_label(output).to_string(),
        })
        .collect();

    RecordingOutputSelectViewModel {
        label: String::from("Output"),
        value: settings.recording_output,
        options,
    }
}

pub fn recording_output_patch(recording_output: RecordingOutput) -> VideoSettingsPatch {
    VideoSettingsPatch {
        recording_output: Some(recording_output),
        ..Default::default()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/recording-system-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingSystemSelectViewModel {
    pub label: String,
    pub value: RecordingSystem,
    pub options: Vec<SelectOption<RecordingSystem>>,
}

pub fn build_recording_system_select(settings: &VideoSettings) -> RecordingSystemSelectViewModel {
    let options = vec![
        SelectOption {
            value: RecordingSystem::Hlae,
            label: String::from("HLAE"),
        },
        SelectOption {
            value: RecordingSystem::CounterStrike,
            label: String::from("Counter-Strike"),
        },
    ];

    RecordingSystemSelectViewModel {
        label: String::from("Recording system"),
        value: settings.recording_system,
        options,
    }
}

pub fn recording_system_patch(recording_system: RecordingSystem) -> VideoSettingsPatch {
    VideoSettingsPatch {
        recording_system: Some(recording_system),
        ..Default::default()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences-summary.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencesSummaryViewModel {
    pub sequence_count: usize,
    pub count_label: String,
    pub duration: SequencesDurationViewModel,
    pub disk_space: RequiredDiskSpaceViewModel,
}

pub fn build_sequences_summary(
    sequences: &[Sequence],
    tickrate: f64,
    settings: &VideoSettings,
) -> SequencesSummaryViewModel {
    let sequence_count = sequences.len();
    let count_label = if sequence_count == 1 {
        String::from("1 sequence")
    } else {
        format!("{sequence_count} sequences")
    };
    let duration = build_sequences_duration_view_model(sequences, tickrate);
    let required_bytes = compute_sequences_required_disk_space(sequences, tickrate, settings);
    let disk_space = build_required_disk_space_view_model(required_bytes);

    SequencesSummaryViewModel {
        sequence_count,
        count_label,
        duration,
        disk_space,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/show-only-death-notices-checkbox.tsx
pub fn show_only_death_notices_checkbox(is_checked: bool) -> CheckboxDescriptor {
    CheckboxDescriptor {
        label: String::from("Show only death notices"),
        is_checked,
        is_disabled: false,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/software-browse-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareBrowseButtonViewModel {
    pub label: String,
    pub is_disabled: bool,
}

pub fn build_software_browse_button(is_disabled: bool) -> SoftwareBrowseButtonViewModel {
    SoftwareBrowseButtonViewModel {
        label: String::from("Browse"),
        is_disabled,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/software.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareViewModel {
    pub name: String,
    pub website_link: String,
    pub version: Option<String>,
    pub status_label: String,
}

pub fn build_software_view_model(
    name: impl Into<String>,
    website_link: impl Into<String>,
    version: Option<String>,
) -> SoftwareViewModel {
    let status_label = version
        .clone()
        .unwrap_or_else(|| String::from("Not installed"));

    SoftwareViewModel {
        name: name.into(),
        website_link: website_link.into(),
        version,
        status_label,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/toggle-true-view.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggleTrueViewViewModel {
    pub checkbox: CheckboxDescriptor,
    pub warning_tooltip: String,
}

pub fn build_toggle_true_view(settings: &VideoSettings) -> ToggleTrueViewViewModel {
    ToggleTrueViewViewModel {
        checkbox: CheckboxDescriptor {
            label: String::from("Enable TrueView mode"),
            is_checked: settings.true_view,
            is_disabled: false,
        },
        warning_tooltip: String::from("Enabling TrueView may lead to lags in recordings!"),
    }
}

pub fn toggle_true_view_patch(true_view: bool) -> VideoSettingsPatch {
    VideoSettingsPatch {
        true_view: Some(true_view),
        ..Default::default()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/update-demo-location.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemoLocationState {
    pub checksum: String,
    pub demo_file_path: String,
    pub error_message: Option<String>,
    pub button_label: String,
    pub button_variant: ButtonVariant,
}

impl UpdateDemoLocationState {
    pub fn new(checksum: impl Into<String>, demo_file_path: impl Into<String>) -> Self {
        Self {
            checksum: checksum.into(),
            demo_file_path: demo_file_path.into(),
            error_message: None,
            button_label: String::from("Update demo location"),
            button_variant: ButtonVariant::Primary,
        }
    }

    pub fn missing_demo_message(&self) -> String {
        format!(
            "The demo located at {} doesn't exists.",
            self.demo_file_path
        )
    }

    /// Applies the outcome of an update-demo-location operation, returning the
    /// new path when updated (or `None` if canceled/failed).
    pub fn apply_update_result(
        &mut self,
        result: Result<Option<String>, DemoLocationErrorCode>,
    ) -> Option<String> {
        match result {
            Ok(Some(new_demo_path)) if !new_demo_path.is_empty() => {
                self.error_message = None;
                self.demo_file_path = new_demo_path.clone();
                Some(new_demo_path)
            }
            Ok(_) => None,
            Err(DemoLocationErrorCode::ChecksumsMismatch) => {
                self.error_message = Some(String::from(
                    "This demo checksum doesn't match the one associated with the match.",
                ));
                None
            }
            Err(DemoLocationErrorCode::Unknown) => {
                self.error_message = Some(String::from("An error occurred."));
                None
            }
        }
    }
}
