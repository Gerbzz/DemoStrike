//! Sequence creation/editing form state, validation, player table columns, and controls.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::sequences::{SequencesAction, compute_required_bytes};
use super::types::{
    CameraDefinition, CheckboxDescriptor, CustomCameraFocus, Game, InputDescriptor, MatchSnapshot,
    PlayerCameraFocus, Sequence, SequencePlayerOptions, TableColumnDef, VideoSettings,
    round_number,
};
use super::video_settings::{
    player_voices_checkbox, record_audio_checkbox, show_only_death_notices_checkbox,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-form.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceForm {
    pub number: String,
    pub start_tick: String,
    pub end_tick: String,
    pub players_options: Vec<SequencePlayerOptions>,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<CustomCameraFocus>,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    /// Requires HLAE on Windows.
    pub death_notices_duration: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg: Option<String>,
}

impl SequenceForm {
    /// Parses numeric fields into a [`Sequence`] (matching `AddSequenceDialog` / `EditSequenceDialog`).
    pub fn to_sequence(&self) -> Result<Sequence, SequenceValidationError> {
        let number = parse_js_int(&self.number)
            .filter(|&n| n >= 1)
            .ok_or(SequenceValidationError::InvalidSequenceNumber)?;
        let start_tick = parse_js_int(&self.start_tick).unwrap_or(0);
        let end_tick = parse_js_int(&self.end_tick).unwrap_or(0);

        Ok(Sequence {
            number,
            start_tick,
            end_tick,
            show_x_ray: self.show_x_ray,
            show_assists: self.show_assists,
            show_only_death_notices: self.show_only_death_notices,
            players_options: self.players_options.clone(),
            player_cameras: self.player_cameras.clone(),
            cameras: self.cameras.clone(),
            player_voices_enabled: self.player_voices_enabled,
            record_audio: self.record_audio,
            death_notices_duration: self.death_notices_duration,
            cfg: self.cfg.clone(),
        })
    }
}

/// Partial update patch for [`SequenceForm`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceFormPatch {
    pub number: Option<String>,
    pub start_tick: Option<String>,
    pub end_tick: Option<String>,
    pub players_options: Option<Vec<SequencePlayerOptions>>,
    pub player_cameras: Option<Vec<PlayerCameraFocus>>,
    pub cameras: Option<Vec<CustomCameraFocus>>,
    pub show_x_ray: Option<bool>,
    pub show_assists: Option<bool>,
    pub show_only_death_notices: Option<bool>,
    pub player_voices_enabled: Option<bool>,
    pub record_audio: Option<bool>,
    pub death_notices_duration: Option<i64>,
    pub cfg: Option<Option<String>>,
}

/// Parses an integer string similar to JS `Number.parseInt(s)` (returns `None` on empty/non-numeric).
fn parse_js_int(raw: &str) -> Option<i64> {
    let trimmed = raw.trim_start();
    let mut end = 0;
    for (i, ch) in trimmed.char_indices() {
        if i == 0 && (ch == '-' || ch == '+') {
            end = i + ch.len_utf8();
        } else if ch.is_ascii_digit() {
            end = i + ch.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    trimmed[..end].parse::<i64>().ok()
}

/// Parses a strict number string similar to JS `Number(s)` for validation.
fn parse_js_number(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Some(0.0);
    }
    trimmed.parse::<f64>().ok().filter(|n| n.is_finite())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-form-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/use-sequence-form.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceFormState {
    pub sequence: SequenceForm,
    pub initial_number: i64,
}

impl SequenceFormState {
    /// Initializes form state from a [`Sequence`].
    /// Mirrors upstream `SequenceFormProvider`, which defaults `playerVoicesEnabled: true`.
    pub fn from_sequence(initial_sequence: &Sequence) -> Self {
        Self {
            initial_number: initial_sequence.number,
            sequence: SequenceForm {
                number: initial_sequence.number.to_string(),
                start_tick: initial_sequence.start_tick.to_string(),
                end_tick: initial_sequence.end_tick.to_string(),
                players_options: initial_sequence.players_options.clone(),
                player_cameras: initial_sequence.player_cameras.clone(),
                cameras: initial_sequence.cameras.clone(),
                show_x_ray: initial_sequence.show_x_ray,
                show_assists: initial_sequence.show_assists,
                show_only_death_notices: initial_sequence.show_only_death_notices,
                player_voices_enabled: true,
                record_audio: initial_sequence.record_audio,
                death_notices_duration: initial_sequence.death_notices_duration,
                cfg: initial_sequence.cfg.clone(),
            },
        }
    }

    pub fn update_sequence(&mut self, patch: SequenceFormPatch) {
        if let Some(v) = patch.number {
            self.sequence.number = v;
        }
        if let Some(v) = patch.start_tick {
            self.sequence.start_tick = v;
        }
        if let Some(v) = patch.end_tick {
            self.sequence.end_tick = v;
        }
        if let Some(v) = patch.players_options {
            self.sequence.players_options = v;
        }
        if let Some(v) = patch.player_cameras {
            self.sequence.player_cameras = v;
        }
        if let Some(v) = patch.cameras {
            self.sequence.cameras = v;
        }
        if let Some(v) = patch.show_x_ray {
            self.sequence.show_x_ray = v;
        }
        if let Some(v) = patch.show_assists {
            self.sequence.show_assists = v;
        }
        if let Some(v) = patch.show_only_death_notices {
            self.sequence.show_only_death_notices = v;
        }
        if let Some(v) = patch.player_voices_enabled {
            self.sequence.player_voices_enabled = v;
        }
        if let Some(v) = patch.record_audio {
            self.sequence.record_audio = v;
        }
        if let Some(v) = patch.death_notices_duration {
            self.sequence.death_notices_duration = v;
        }
        if let Some(v) = patch.cfg {
            self.sequence.cfg = v;
        }
    }

    pub fn set_start_tick(&mut self, tick: i64) {
        self.sequence.start_tick = tick.to_string();
    }

    pub fn set_end_tick(&mut self, tick: i64) {
        self.sequence.end_tick = tick.to_string();
    }

    pub fn set_camera_at_tick(
        &mut self,
        camera_id: &str,
        tick: i64,
        old_tick: Option<i64>,
        available_cameras: &[CameraDefinition],
        match_data: &MatchSnapshot,
    ) -> bool {
        let Some(camera) = available_cameras
            .iter()
            .find(|c| c.id == camera_id && c.game == match_data.game && c.map_name == match_data.map_name)
        else {
            return false;
        };

        self.sequence
            .cameras
            .retain(|c| c.tick != tick && Some(c.tick) != old_tick);
        self.sequence.cameras.push(CustomCameraFocus {
            tick,
            id: camera.id.clone(),
            name: camera.name.clone(),
            color: camera.color.clone(),
        });
        true
    }

    pub fn set_camera_on_player_at_tick(
        &mut self,
        player_steam_id: &str,
        tick: i64,
        old_tick: Option<i64>,
        match_data: &MatchSnapshot,
    ) -> bool {
        let Some(player) = match_data
            .players
            .iter()
            .find(|p| p.steam_id == player_steam_id)
        else {
            return false;
        };

        self.sequence
            .player_cameras
            .retain(|c| c.tick != tick && Some(c.tick) != old_tick);
        self.sequence.player_cameras.push(PlayerCameraFocus {
            tick,
            player_steam_id: player_steam_id.to_string(),
            player_name: player.name.clone(),
        });
        true
    }

    pub fn remove_camera_at_tick(&mut self, tick: i64) {
        self.sequence.player_cameras.retain(|c| c.tick != tick);
        self.sequence.cameras.retain(|c| c.tick != tick);
    }

    pub fn clear_player_cameras(&mut self) {
        self.sequence.player_cameras.clear();
    }

    pub fn clear_custom_cameras(&mut self) {
        self.sequence.cameras.clear();
    }

    /// Context accessor mirroring `useSequenceForm`.
    pub fn use_sequence_form(&self) -> &SequenceFormState {
        self
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/copy-steamid-button.tsx
    pub fn copy_steam_id_for_row(&self, row_index: usize) -> Option<&str> {
        self.sequence
            .players_options
            .get(row_index)
            .map(|opt| opt.steam_id.as_str())
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/enable-player-voices-checkbox.tsx
    pub fn set_player_voice_enabled(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.sequence.players_options.get_mut(row_index) {
            opt.is_voice_enabled = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/highlight-player-kills-checkbox.tsx
    pub fn set_player_highlight_kill(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.sequence.players_options.get_mut(row_index) {
            opt.highlight_kill = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/show-player-kills-checkbox.tsx
    pub fn set_player_show_kill(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.sequence.players_options.get_mut(row_index) {
            opt.show_kill = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/player-name-input.tsx
    pub fn set_player_name(&mut self, row_index: usize, player_name: String) -> bool {
        if let Some(opt) = self.sequence.players_options.get_mut(row_index) {
            opt.player_name = player_name;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-number-input.tsx
    pub fn sequence_number_input(&self) -> InputDescriptor {
        InputDescriptor {
            label: String::from("Number"),
            placeholder: String::from("Number"),
            value: self.sequence.number.clone(),
            min: Some(1),
            max: None,
            is_disabled: false,
        }
    }

    pub fn on_sequence_number_blur(&mut self, raw_value: &str) {
        if parse_js_int(raw_value).is_none() {
            self.sequence.number = self.initial_number.to_string();
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/start-tick-input.tsx
    pub fn start_tick_input(&self) -> InputDescriptor {
        InputDescriptor {
            label: String::from("Start tick"),
            placeholder: String::from("Start tick"),
            value: self.sequence.start_tick.clone(),
            min: Some(1),
            max: None,
            is_disabled: false,
        }
    }

    pub fn on_start_tick_blur(&mut self, raw_value: &str) {
        if parse_js_int(raw_value).is_none() {
            self.sequence.start_tick = String::from("1");
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/end-tick-input.tsx
    pub fn end_tick_input(&self) -> InputDescriptor {
        InputDescriptor {
            label: String::from("End tick"),
            placeholder: String::from("End tick"),
            value: self.sequence.end_tick.clone(),
            min: Some(1),
            max: None,
            is_disabled: false,
        }
    }

    pub fn on_end_tick_blur(&mut self, raw_value: &str, tickrate: f64) {
        if parse_js_int(raw_value).is_none() {
            let rounded_tickrate = tickrate.round() as i64;
            let start_tick = parse_js_number(&self.sequence.start_tick).unwrap_or(0.0) as i64;
            self.sequence.end_tick = (start_tick + rounded_tickrate).to_string();
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-assists-checkbox.tsx
    pub fn assists_checkbox(&self) -> CheckboxDescriptor {
        CheckboxDescriptor {
            label: String::from("Show assists"),
            is_checked: self.sequence.show_assists,
            is_disabled: false,
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-x-ray-checkbox.tsx
    pub fn x_ray_checkbox(&self) -> CheckboxDescriptor {
        CheckboxDescriptor {
            label: String::from("Show X-Ray"),
            is_checked: self.sequence.show_x_ray,
            is_disabled: false,
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-player-voices-checkbox.tsx
    pub fn player_voices_checkbox(&self) -> CheckboxDescriptor {
        player_voices_checkbox(self.sequence.player_voices_enabled)
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-record-audio-checkbox.tsx
    pub fn record_audio_checkbox(&self) -> CheckboxDescriptor {
        record_audio_checkbox(self.sequence.record_audio)
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/show-only-death-notices-checkbox.tsx
    pub fn show_only_death_notices_checkbox(&self) -> CheckboxDescriptor {
        show_only_death_notices_checkbox(self.sequence.show_only_death_notices)
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-cfg-input.tsx
    pub fn cfg_input(&self) -> InputDescriptor {
        InputDescriptor {
            label: String::from("CFG"),
            placeholder: String::new(),
            value: self.sequence.cfg.clone().unwrap_or_default(),
            min: None,
            max: None,
            is_disabled: false,
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-death-notices-duration-input.tsx
    pub fn death_notices_duration_input(&self) -> InputDescriptor {
        InputDescriptor {
            label: String::from("Death notices duration"),
            placeholder: String::new(),
            value: self.sequence.death_notices_duration.to_string(),
            min: Some(0),
            max: None,
            is_disabled: false,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/get-sequence-player-color.ts
pub const SEQUENCE_PLAYER_COLORS: &[&str] = &[
    "#f7f52f",
    "#a01bef",
    "#04b462",
    "#fe9a28",
    "#5ba7fe",
    "#eb4b4b",
    "#e879f9",
    "#92400e",
    "#22d3ee",
    "#84cc16",
];

pub fn get_sequence_player_color(player_index: usize) -> &'static str {
    SEQUENCE_PLAYER_COLORS
        .get(player_index)
        .copied()
        .unwrap_or("red")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/players-colors.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerColorBadge {
    pub steam_id: String,
    pub name: String,
    pub color: String,
}

pub fn build_players_colors(match_data: &MatchSnapshot) -> Vec<PlayerColorBadge> {
    match_data
        .players
        .iter()
        .enumerate()
        .map(|(index, player)| PlayerColorBadge {
            steam_id: player.steam_id.clone(),
            name: player.name.clone(),
            color: get_sequence_player_color(index).to_string(),
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/save-sequence-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SequenceValidationError {
    #[error("End tick must be greater than start tick")]
    EndTickNotGreaterThanStartTick,
    #[error("Sequence number must be greater than 0")]
    InvalidSequenceNumber,
    #[error("A sequence with the number {0} already exists")]
    DuplicateSequenceNumber(i64),
}

pub fn validate_sequence_form(
    form: &SequenceForm,
    initial_number: i64,
    existing_sequences: &[Sequence],
) -> Result<(), SequenceValidationError> {
    let start_tick = parse_js_number(&form.start_tick);
    let end_tick = parse_js_number(&form.end_tick);
    if let (Some(start), Some(end)) = (start_tick, end_tick)
        && end <= start
    {
        return Err(SequenceValidationError::EndTickNotGreaterThanStartTick);
    }

    let sequence_number = parse_js_number(&form.number).unwrap_or(f64::NAN);
    if !sequence_number.is_finite()
        || sequence_number.fract() != 0.0
        || sequence_number < 1.0
    {
        return Err(SequenceValidationError::InvalidSequenceNumber);
    }
    let sequence_number_int = sequence_number as i64;

    let is_number_already_used = existing_sequences
        .iter()
        .any(|seq| seq.number == sequence_number_int && seq.number != initial_number);
    if is_number_already_used {
        return Err(SequenceValidationError::DuplicateSequenceNumber(
            sequence_number_int,
        ));
    }

    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/edit-sequence-dialog.tsx
pub fn build_update_sequence_action(
    demo_file_path: &str,
    form: &SequenceForm,
    previous_sequence: &Sequence,
) -> Result<SequencesAction, SequenceValidationError> {
    let sequence = form.to_sequence()?;
    Ok(SequencesAction::UpdateSequence {
        demo_file_path: demo_file_path.to_string(),
        sequence,
        previous_number: previous_sequence.number,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-disk-space.tsx
pub const SEQUENCE_DISK_SPACE_WARNING_GB: f64 = 10.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceDiskSpaceViewModel {
    pub required_gb: f64,
    pub label: String,
    pub is_warning: bool,
}

pub fn build_sequence_disk_space(
    form: &SequenceForm,
    tickrate: f64,
    settings: &VideoSettings,
) -> SequenceDiskSpaceViewModel {
    let start_tick = parse_js_number(&form.start_tick).unwrap_or(0.0);
    let end_tick = parse_js_number(&form.end_tick).unwrap_or(0.0);
    let bytes = compute_required_bytes(start_tick, end_tick, tickrate, settings);
    let required_gb = round_number(bytes / (1024.0 * 1024.0 * 1024.0), Some(2));
    SequenceDiskSpaceViewModel {
        required_gb,
        label: format!("~{required_gb}GB"),
        is_warning: required_gb >= SEQUENCE_DISK_SPACE_WARNING_GB,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-duration.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceDurationViewModel {
    pub seconds: f64,
    pub label: String,
}

pub fn build_sequence_duration(form: &SequenceForm, tickrate: f64) -> SequenceDurationViewModel {
    let start_tick = parse_js_number(&form.start_tick).unwrap_or(0.0);
    let end_tick = parse_js_number(&form.end_tick).unwrap_or(0.0);
    let seconds = if end_tick > start_tick && tickrate > 0.0 {
        round_number((end_tick - start_tick) / tickrate, None)
    } else {
        0.0
    };

    SequenceDurationViewModel {
        seconds,
        label: format!("{seconds} seconds"),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-players.tsx
pub fn sequence_player_row_id(row: &SequencePlayerOptions) -> &str {
    &row.steam_id
}

pub fn sequence_players_columns(is_windows: bool, game: Game) -> Vec<TableColumnDef> {
    let mut columns = vec![TableColumnDef {
        id: String::from("player-name"),
        accessor: String::from("playerName"),
        header_text: String::from("Player"),
        header_tooltip: String::from("Player's name"),
        width: 350,
        cell_kind: String::from("PlayerNameInput"),
        allow_sort: false,
        allow_resize: false,
        allow_move: false,
    }];

    if is_windows {
        columns.push(TableColumnDef {
            id: String::from("show-kills"),
            accessor: String::from("showKill"),
            header_text: String::from("K"),
            header_tooltip: String::from("Show kills"),
            width: 40,
            cell_kind: String::from("ShowPlayerKillsCheckbox"),
            allow_sort: false,
            allow_resize: false,
            allow_move: false,
        });
        columns.push(TableColumnDef {
            id: String::from("highlight-kills"),
            accessor: String::from("highlightKill"),
            header_text: String::from("H"),
            header_tooltip: String::from("Highlight kills"),
            width: 40,
            cell_kind: String::from("HighlightPlayerKillsCheckbox"),
            allow_sort: false,
            allow_resize: false,
            allow_move: false,
        });
    }

    if game != Game::Csgo {
        columns.push(TableColumnDef {
            id: String::from("voice"),
            accessor: String::from("isVoiceEnabled"),
            header_text: String::from("V"),
            header_tooltip: String::from("Voice"),
            width: 40,
            cell_kind: String::from("EnablePlayerVoicesCheckbox"),
            allow_sort: false,
            allow_resize: false,
            allow_move: false,
        });
    }

    columns.push(TableColumnDef {
        id: String::from("actions"),
        accessor: String::from("steamId"),
        header_text: String::from("Actions"),
        header_tooltip: String::from("Actions"),
        width: 130,
        cell_kind: String::from("CopySteamIdButton"),
        allow_sort: false,
        allow_resize: false,
        allow_move: false,
    });

    columns
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequence/sequence-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceDialogDescriptor {
    pub is_visible: bool,
    pub show_death_notices_duration: bool,
    pub show_players_table: bool,
    pub closes_on_escape: bool,
    pub players_table_columns: Vec<TableColumnDef>,
    pub player_color_badges: Vec<PlayerColorBadge>,
}

pub fn build_sequence_dialog_descriptor(
    is_visible: bool,
    is_windows: bool,
    can_edit_players_options: bool,
    match_data: &MatchSnapshot,
) -> SequenceDialogDescriptor {
    SequenceDialogDescriptor {
        is_visible,
        show_death_notices_duration: is_windows,
        show_players_table: can_edit_players_options,
        closes_on_escape: true,
        players_table_columns: sequence_players_columns(is_windows, match_data.game),
        player_color_badges: build_players_colors(match_data),
    }
}
