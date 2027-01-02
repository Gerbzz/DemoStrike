// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-error-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/assists-checkbox.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/cfg-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/close-game-after-recording-checkbox.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/concatenate-sequences-checkbox.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/death-notices-duration-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/encoder-software-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/focus-camera-player-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/framerate-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/generate-player-sequences-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/height-resolution-input.tsx

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::types::{
    get_playback_error_message, round_number, unique_strings, AddVideoPayload, EncoderSoftware,
    ErrorCode, Game, GeneratePlayersEventPayload, MatchData, Perspective, PlayerSequenceEvent,
    PlayerSequencesOptions, RecordingOutput, VideoSequence, VideoSettings, ROUTE_VIDEOS,
};

pub const MIN_VIDEO_HEIGHT: i32 = 600;
pub const DISK_SPACE_WARNING_GB: f64 = 40.0;
pub const BYTES_PER_GIB: f64 = 1024.0 * 1024.0 * 1024.0;
pub const CFG_PLACEHOLDER: &str =
    "CFG executed at the beginning of the sequence.\n\nExample:\ncl_draw_only_deathnotices 0";

// ---------------------------------------------------------------------------
// add-video-to-queue-button.tsx & add-video-to-queue-error-dialog.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-error-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddVideoToQueueErrorDialogView {
    pub title: String,
    pub message: String,
}

pub fn build_add_video_error_dialog(error_code: ErrorCode, game: Game) -> AddVideoToQueueErrorDialogView {
    AddVideoToQueueErrorDialogView {
        title: "Error".to_string(),
        message: get_playback_error_message(error_code, game),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/add-video-to-queue-button.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AddVideoToQueueClickOutcome {
    Disabled,
    DiskSpaceWarning {
        title: String,
        required_gb: f64,
        message: String,
    },
    Submit(AddVideoPayload),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AddVideoToQueueSendResult {
    Navigate { route: String },
    Error(AddVideoToQueueErrorDialogView),
}

pub fn build_add_video_payload(
    match_data: &MatchData,
    settings: VideoSettings,
    sequences: Vec<VideoSequence>,
) -> AddVideoPayload {
    AddVideoPayload {
        settings,
        checksum: match_data.checksum.clone(),
        game: match_data.game,
        tickrate: match_data.tickrate,
        demo_path: match_data.demo_file_path.clone(),
        map_name: match_data.map_name.clone(),
        sequences,
    }
}

pub fn evaluate_add_video_to_queue_click(
    match_data: &MatchData,
    settings: VideoSettings,
    sequences: Vec<VideoSequence>,
    required_bytes: u64,
    is_adding_video_to_queue: bool,
) -> AddVideoToQueueClickOutcome {
    if sequences.is_empty() || is_adding_video_to_queue {
        return AddVideoToQueueClickOutcome::Disabled;
    }
    let required_gb = round_number(required_bytes as f64 / BYTES_PER_GIB, 2);
    if required_gb > DISK_SPACE_WARNING_GB {
        let message = if match_data.game == Game::Csgo {
            format!(
                "You will need at least {required_gb}GB of free disk space to generate the videos."
            )
        } else {
            format!(
                "You will need at least {required_gb}GB of free disk space on the disk where CS2 is installed to generate the videos."
            )
        };
        return AddVideoToQueueClickOutcome::DiskSpaceWarning {
            title: "Disk space warning".to_string(),
            required_gb,
            message,
        };
    }
    AddVideoToQueueClickOutcome::Submit(build_add_video_payload(match_data, settings, sequences))
}

pub fn handle_add_video_send_result(
    result: Result<(), ErrorCode>,
    game: Game,
) -> AddVideoToQueueSendResult {
    match result {
        Ok(()) => AddVideoToQueueSendResult::Navigate {
            route: ROUTE_VIDEOS.to_string(),
        },
        Err(code) => AddVideoToQueueSendResult::Error(build_add_video_error_dialog(code, game)),
    }
}

// ---------------------------------------------------------------------------
// Basic checkboxes & inputs
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/assists-checkbox.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssistsCheckboxProps {
    pub label: String,
    pub default_checked: bool,
}

pub fn build_assists_checkbox(default_checked: bool) -> AssistsCheckboxProps {
    AssistsCheckboxProps {
        label: "Show assists".to_string(),
        default_checked,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/cfg-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfgInputProps {
    pub id: String,
    pub default_value: Option<String>,
    pub placeholder: String,
    pub resizable: bool,
    pub spell_check: bool,
}

pub fn build_cfg_input(cfg: Option<String>) -> CfgInputProps {
    CfgInputProps {
        id: "cfg".to_string(),
        default_value: cfg,
        placeholder: CFG_PLACEHOLDER.to_string(),
        resizable: false,
        spell_check: false,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/close-game-after-recording-checkbox.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CloseGameAfterRecordingCheckboxView {
    pub label: String,
    pub is_checked: bool,
}

pub fn build_close_game_after_recording_checkbox(
    settings: &VideoSettings,
) -> CloseGameAfterRecordingCheckboxView {
    CloseGameAfterRecordingCheckboxView {
        label: "Close the game when recording is done".to_string(),
        is_checked: settings.close_game_after_recording,
    }
}

pub fn apply_close_game_after_recording_change(settings: &mut VideoSettings, checked: bool) {
    settings.close_game_after_recording = checked;
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/concatenate-sequences-checkbox.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConcatenateSequencesCheckboxView {
    pub label: String,
    pub is_checked: bool,
}

pub fn build_concatenate_sequences_checkbox(
    settings: &VideoSettings,
) -> Option<ConcatenateSequencesCheckboxView> {
    if settings.encoder_software != EncoderSoftware::FFmpeg
        || settings.recording_output == RecordingOutput::Images
    {
        return None;
    }
    Some(ConcatenateSequencesCheckboxView {
        label: "Concatenate sequences into 1 video".to_string(),
        is_checked: settings.concatenate_sequences,
    })
}

pub fn apply_concatenate_sequences_change(settings: &mut VideoSettings, checked: bool) {
    settings.concatenate_sequences = checked;
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/death-notices-duration-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeathNoticesDurationInputState {
    pub name: String,
    pub label: String,
    pub min: u32,
    pub raw_value: String,
    pub is_visible: bool,
}

impl DeathNoticesDurationInputState {
    pub fn new(value: i32, is_hlae_enabled: bool) -> Self {
        Self {
            name: "death-notices-duration".to_string(),
            label: "Death notices duration (seconds)".to_string(),
            min: 0,
            raw_value: value.to_string(),
            is_visible: is_hlae_enabled,
        }
    }

    pub fn set_raw_value(&mut self, value: impl Into<String>) {
        self.raw_value = value.into();
    }

    pub fn commit_on_blur(&self) -> Option<i32> {
        self.raw_value.trim().parse::<i32>().ok()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/encoder-software-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncoderSoftwareOption {
    pub value: EncoderSoftware,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EncoderSoftwareSelectView {
    pub label: String,
    pub value: EncoderSoftware,
    pub options: Vec<EncoderSoftwareOption>,
}

pub fn build_encoder_software_select(
    settings: &VideoSettings,
    is_windows: bool,
) -> Option<EncoderSoftwareSelectView> {
    if !is_windows || settings.recording_output == RecordingOutput::Images {
        return None;
    }
    Some(EncoderSoftwareSelectView {
        label: "Encoder software".to_string(),
        value: settings.encoder_software,
        options: vec![
            EncoderSoftwareOption {
                value: EncoderSoftware::VirtualDub,
                label: "VirtualDub".to_string(),
            },
            EncoderSoftwareOption {
                value: EncoderSoftware::FFmpeg,
                label: "FFmpeg".to_string(),
            },
        ],
    })
}

pub fn apply_encoder_software_change(
    settings: &mut VideoSettings,
    encoder_software: EncoderSoftware,
) {
    settings.encoder_software = encoder_software;
    if encoder_software != EncoderSoftware::FFmpeg {
        settings.concatenate_sequences = false;
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/focus-camera-player-select.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusCameraOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusCameraPlayerSelectState {
    pub label: String,
    pub options: Vec<FocusCameraOption>,
    pub player_focus_steam_id: Option<String>,
    pub last_selected_steam_id: Option<String>,
}

impl FocusCameraPlayerSelectState {
    pub fn new(
        match_data: &MatchData,
        player_focus_steam_id: Option<String>,
        label: Option<String>,
    ) -> Self {
        let options = match_data
            .players
            .iter()
            .map(|p| FocusCameraOption {
                value: p.steam_id.clone(),
                label: p.name.clone(),
            })
            .collect();
        Self {
            label: label.unwrap_or_else(|| "Focus camera on player".to_string()),
            options,
            last_selected_steam_id: player_focus_steam_id.clone(),
            player_focus_steam_id,
        }
    }

    pub fn is_checked(&self) -> bool {
        self.player_focus_steam_id.is_some()
    }

    pub fn is_disabled(&self) -> bool {
        self.options.is_empty() || self.player_focus_steam_id.is_none()
    }

    pub fn toggle_checked(&mut self, checked: bool) -> Option<String> {
        let previous = self.player_focus_steam_id.clone();
        let next = if checked {
            self.last_selected_steam_id
                .clone()
                .or_else(|| self.options.first().map(|o| o.value.clone()))
        } else {
            None
        };
        self.player_focus_steam_id = next.clone();
        self.last_selected_steam_id = previous;
        next
    }

    pub fn select_player(&mut self, steam_id: impl Into<String>) {
        let id = steam_id.into();
        self.player_focus_steam_id = Some(id.clone());
        self.last_selected_steam_id = Some(id);
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/framerate-input.tsx
pub fn normalize_framerate_on_blur(raw_value: &str) -> i32 {
    let default_fps = VideoSettings::default().framerate;
    match raw_value.trim().parse::<i32>() {
        Ok(fps) if fps > 0 => fps,
        _ => default_fps,
    }
}

pub fn apply_framerate_blur(settings: &mut VideoSettings, raw_value: &str) -> i32 {
    let fps = normalize_framerate_on_blur(raw_value);
    settings.framerate = fps;
    fps
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/height-resolution-input.tsx
pub fn normalize_height_on_blur(raw_value: &str) -> i32 {
    match raw_value.trim().parse::<i32>() {
        Ok(height) if height >= MIN_VIDEO_HEIGHT => height,
        _ => MIN_VIDEO_HEIGHT,
    }
}

pub fn apply_height_blur(settings: &mut VideoSettings, raw_value: &str) -> i32 {
    let height = normalize_height_on_blur(raw_value);
    settings.height = height;
    height
}

// ---------------------------------------------------------------------------
// generate-player-sequences-button.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/generate-player-sequences-button.tsx
pub fn get_visible_weapons(
    event: PlayerSequenceEvent,
    steam_ids: &[String],
    match_data: &MatchData,
) -> Vec<String> {
    if steam_ids.is_empty() {
        return Vec::new();
    }
    let weapons = match_data
        .kills
        .iter()
        .filter(|kill| {
            let actor = match event {
                PlayerSequenceEvent::Kills => kill.killer_steam_id.as_deref(),
                PlayerSequenceEvent::Deaths | PlayerSequenceEvent::Rounds => {
                    Some(kill.victim_steam_id.as_str())
                }
            };
            actor.is_some_and(|id| steam_ids.iter().any(|s| s == id))
        })
        .map(|kill| kill.weapon_name.clone())
        .collect();
    unique_strings(weapons)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectPlayerDialogState {
    pub demo_file_path: String,
    pub game: Game,
    pub selected_steam_ids: Vec<String>,
    pub selected_event: PlayerSequenceEvent,
    pub selected_rounds: Vec<i32>,
    pub visible_weapons: Vec<String>,
    pub selected_weapons: Vec<String>,
    pub perspective: Perspective,
    pub start_seconds_before_event: i32,
    pub end_seconds_after_event: i32,
    pub preserve_existing_sequences: bool,
    pub voice_steam_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectPlayerDialogSubmission {
    pub options_changed_demo_path: String,
    pub options: PlayerSequencesOptions,
    pub event: PlayerSequenceEvent,
    pub payload: GeneratePlayersEventPayload,
}

impl SelectPlayerDialogState {
    pub fn new(
        match_data: &MatchData,
        settings: &VideoSettings,
        options_by_demo_path: &HashMap<String, PlayerSequencesOptions>,
    ) -> Self {
        let last_options = options_by_demo_path.get(&match_data.demo_file_path);
        let selected_steam_ids = last_options
            .map(|o| o.steam_ids.clone())
            .unwrap_or_else(|| {
                match_data
                    .players
                    .first()
                    .map(|p| vec![p.steam_id.clone()])
                    .unwrap_or_default()
            });
        let selected_event = last_options
            .map(|o| o.event)
            .unwrap_or(PlayerSequenceEvent::Kills);
        let selected_rounds = last_options.map(|o| o.rounds.clone()).unwrap_or_default();
        let visible_weapons = get_visible_weapons(selected_event, &selected_steam_ids, match_data);
        let selected_weapons = last_options
            .map(|o| o.weapons.clone())
            .unwrap_or_else(|| visible_weapons.clone());
        let all_steam_ids: Vec<String> = match_data
            .players
            .iter()
            .map(|p| p.steam_id.clone())
            .collect();
        let voice_steam_ids = last_options
            .map(|o| o.voice_steam_ids.clone())
            .unwrap_or_else(|| {
                if settings.player_voices_enabled {
                    all_steam_ids
                } else {
                    Vec::new()
                }
            });

        Self {
            demo_file_path: match_data.demo_file_path.clone(),
            game: match_data.game,
            selected_steam_ids,
            selected_event,
            selected_rounds,
            visible_weapons,
            selected_weapons,
            perspective: last_options.map(|o| o.perspective).unwrap_or(Perspective::Player),
            start_seconds_before_event: last_options
                .map(|o| o.start_seconds_before_event)
                .unwrap_or(2),
            end_seconds_after_event: last_options.map(|o| o.end_seconds_after_event).unwrap_or(2),
            preserve_existing_sequences: last_options
                .map(|o| o.preserve_existing_sequences)
                .unwrap_or(false),
            voice_steam_ids,
        }
    }

    pub fn has_selected_players(&self) -> bool {
        !self.selected_steam_ids.is_empty()
    }

    pub fn uses_per_player_voices(&self) -> bool {
        self.game != Game::Csgo
    }

    pub fn has_active_weapon_filter(&self) -> bool {
        !self.selected_weapons.is_empty()
            && self.selected_weapons.len() != self.visible_weapons.len()
    }

    pub fn set_selected_players(&mut self, steam_ids: Vec<String>, match_data: &MatchData) {
        self.selected_steam_ids = steam_ids;
        self.visible_weapons =
            get_visible_weapons(self.selected_event, &self.selected_steam_ids, match_data);
        self.selected_weapons = self.visible_weapons.clone();
    }

    pub fn set_selected_event(&mut self, event: PlayerSequenceEvent, match_data: &MatchData) {
        self.selected_event = event;
        self.visible_weapons = get_visible_weapons(event, &self.selected_steam_ids, match_data);
        self.selected_weapons = self.visible_weapons.clone();
    }

    pub fn set_csgo_voices_enabled(&mut self, enabled: bool, match_data: &MatchData) {
        self.voice_steam_ids = if enabled {
            match_data
                .players
                .iter()
                .map(|p| p.steam_id.clone())
                .collect()
        } else {
            Vec::new()
        };
    }

    pub fn confirm(
        &self,
        match_data: &MatchData,
        settings: VideoSettings,
    ) -> Option<SelectPlayerDialogSubmission> {
        if !self.has_selected_players() {
            return None;
        }
        let options = PlayerSequencesOptions {
            event: self.selected_event,
            steam_ids: self.selected_steam_ids.clone(),
            rounds: self.selected_rounds.clone(),
            perspective: self.perspective,
            weapons: self.selected_weapons.clone(),
            start_seconds_before_event: self.start_seconds_before_event,
            end_seconds_after_event: self.end_seconds_after_event,
            preserve_existing_sequences: self.preserve_existing_sequences,
            voice_steam_ids: self.voice_steam_ids.clone(),
        };
        let payload = match self.selected_event {
            PlayerSequenceEvent::Kills | PlayerSequenceEvent::Deaths => {
                GeneratePlayersEventPayload {
                    match_checksum: match_data.checksum.clone(),
                    steam_ids: self.selected_steam_ids.clone(),
                    perspective: Some(self.perspective),
                    rounds: self.selected_rounds.clone(),
                    weapons: self.selected_weapons.clone(),
                    settings,
                    start_seconds_before_event: self.start_seconds_before_event,
                    end_seconds_after_event: self.end_seconds_after_event,
                    preserve_existing_sequences: self.preserve_existing_sequences,
                    voice_steam_ids: Some(self.voice_steam_ids.clone()),
                }
            }
            PlayerSequenceEvent::Rounds => GeneratePlayersEventPayload {
                match_checksum: match_data.checksum.clone(),
                steam_ids: self.selected_steam_ids.clone(),
                perspective: None,
                rounds: self.selected_rounds.clone(),
                weapons: Vec::new(),
                settings,
                start_seconds_before_event: self.start_seconds_before_event,
                end_seconds_after_event: self.end_seconds_after_event,
                preserve_existing_sequences: self.preserve_existing_sequences,
                voice_steam_ids: Some(self.voice_steam_ids.clone()),
            },
        };
        Some(SelectPlayerDialogSubmission {
            options_changed_demo_path: match_data.demo_file_path.clone(),
            options,
            event: self.selected_event,
            payload,
        })
    }
}
