//! Video sequences state, reducers, actions, selectors, timeline layout, and edit dialogs.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::types::{
    BuildPlayersEventSequencesParams, BuildPlayersRoundsSequencesParams, ButtonVariant,
    ContextMenuEntry, EncoderSoftware, Game, MatchSnapshot, Perspective, PlayerCameraFocus,
    PlayerSequenceEvent, RecordingOutput, RecordingSystem, Sequence, SequencePlayerOptions,
    TableColumnDef, VideoSettings, build_players_event_sequences, build_players_rounds_sequences,
    get_next_sequence_number, round_number, sort_sequences_by_number, sort_sequences_by_start_tick,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/player-sequences-options-reducer.ts
/// Last options used in the "Generate player's sequences" dialog, restored per demo path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSequencesOptions {
    pub event: PlayerSequenceEvent,
    pub steam_ids: Vec<String>,
    pub rounds: Vec<i64>,
    pub perspective: Perspective,
    pub weapons: Vec<String>,
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub preserve_existing_sequences: bool,
    pub voice_steam_ids: Vec<String>,
}

pub type PlayerSequencesOptionsByDemoFilePath = BTreeMap<String, PlayerSequencesOptions>;

pub fn reduce_player_sequences_options(
    state: &mut PlayerSequencesOptionsByDemoFilePath,
    demo_file_path: String,
    options: PlayerSequencesOptions,
) {
    state.insert(demo_file_path, options);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-actions.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayersEventPayload {
    pub steam_ids: Vec<String>,
    pub match_data: MatchSnapshot,
    pub rounds: Vec<i64>,
    pub perspective: Perspective,
    pub weapons: Vec<String>,
    pub settings: VideoSettings,
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub preserve_existing_sequences: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_steam_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayersRoundsPayload {
    pub steam_ids: Vec<String>,
    pub match_data: MatchSnapshot,
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub settings: VideoSettings,
    pub rounds: Vec<i64>,
    pub preserve_existing_sequences: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_steam_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SequencesAction {
    AddSequence {
        demo_file_path: String,
        sequence: Sequence,
    },
    UpdateSequence {
        demo_file_path: String,
        sequence: Sequence,
        previous_number: i64,
    },
    SwapSequences {
        demo_file_path: String,
        current_number: i64,
        new_number: i64,
    },
    DeleteSequence {
        demo_file_path: String,
        sequence_number: i64,
    },
    ReplaceSequences {
        demo_file_path: String,
        sequences: Vec<Sequence>,
    },
    DeleteSequences {
        demo_file_path: String,
    },
    GeneratePlayersKillsSequences(Box<GeneratePlayersEventPayload>),
    GeneratePlayersDeathsSequences(Box<GeneratePlayersEventPayload>),
    GeneratePlayersRoundsSequences(Box<GeneratePlayersRoundsPayload>),
    PlayerSequencesOptionsChanged {
        demo_file_path: String,
        options: PlayerSequencesOptions,
    },
}

impl SequencesAction {
    pub fn action_type_name(&self) -> &'static str {
        match self {
            Self::AddSequence { .. } => "match/video/sequences/add",
            Self::UpdateSequence { .. } => "match/video/sequences/update",
            Self::SwapSequences { .. } => "match/video/sequences/swap",
            Self::DeleteSequence { .. } => "match/video/sequences/delete",
            Self::ReplaceSequences { .. } => "match/video/sequences/replace",
            Self::DeleteSequences { .. } => "match/video/sequences/deleteAll",
            Self::GeneratePlayersKillsSequences(_) => "match/video/sequences/generatePlayersKills",
            Self::GeneratePlayersDeathsSequences(_) => "match/video/sequences/generatePlayersDeaths",
            Self::GeneratePlayersRoundsSequences(_) => "match/video/sequences/generatePlayersRounds",
            Self::PlayerSequencesOptionsChanged { .. } => {
                "match/video/sequences/playerSequencesOptionsChanged"
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-reducer.ts
pub type SequencesByDemoFilePath = BTreeMap<String, Vec<Sequence>>;

/// Container slice matching `video.sequencesByDemoFilePath` for selector parity.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSequencesSlice {
    pub sequences_by_demo_file_path: SequencesByDemoFilePath,
}

/// Applies a [`SequencesAction`] to `state` (mirrors `sequencesReducer`).
pub fn reduce_sequences(state: &mut SequencesByDemoFilePath, action: SequencesAction) {
    match action {
        SequencesAction::AddSequence {
            demo_file_path,
            sequence,
        } => {
            let entry = state.entry(demo_file_path).or_default();
            entry.push(sequence);
            *entry = sort_sequences_by_number(entry);
        }
        SequencesAction::DeleteSequence {
            demo_file_path,
            sequence_number,
        } => {
            let filtered = state
                .get(&demo_file_path)
                .map(|seqs| {
                    seqs.iter()
                        .filter(|s| s.number != sequence_number)
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            state.insert(demo_file_path, filtered);
        }
        SequencesAction::UpdateSequence {
            demo_file_path,
            sequence,
            previous_number,
        } => {
            if let Some(seqs) = state.get_mut(&demo_file_path)
                && let Some(index) = seqs.iter().position(|s| s.number == previous_number)
            {
                seqs[index] = sequence;
                *seqs = sort_sequences_by_number(seqs);
            }
        }
        SequencesAction::SwapSequences {
            demo_file_path,
            current_number,
            new_number,
        } => {
            if let Some(seqs) = state.get_mut(&demo_file_path) {
                let first_idx = seqs.iter().position(|s| s.number == current_number);
                let second_idx = seqs.iter().position(|s| s.number == new_number);
                if let (Some(i), Some(j)) = (first_idx, second_idx)
                    && i != j
                {
                    seqs[i].number = new_number;
                    seqs[j].number = current_number;
                    *seqs = sort_sequences_by_number(seqs);
                }
            }
        }
        SequencesAction::DeleteSequences { demo_file_path } => {
            state.insert(demo_file_path, Vec::new());
        }
        SequencesAction::ReplaceSequences {
            demo_file_path,
            sequences,
        } => {
            state.insert(demo_file_path, sort_sequences_by_number(&sequences));
        }
        SequencesAction::GeneratePlayersKillsSequences(payload) => {
            apply_generated_event_sequences(state, PlayerSequenceEvent::Kills, *payload);
        }
        SequencesAction::GeneratePlayersDeathsSequences(payload) => {
            apply_generated_event_sequences(state, PlayerSequenceEvent::Deaths, *payload);
        }
        SequencesAction::GeneratePlayersRoundsSequences(payload) => {
            let demo_file_path = payload.match_data.demo_file_path.clone();
            let existing = state.get(&demo_file_path).cloned().unwrap_or_default();
            let first_sequence_number = if payload.preserve_existing_sequences {
                get_next_sequence_number(&existing)
            } else {
                1
            };
            let generated = build_players_rounds_sequences(BuildPlayersRoundsSequencesParams {
                match_data: &payload.match_data,
                steam_ids: &payload.steam_ids,
                rounds: &payload.rounds,
                start_seconds_before_event: payload.start_seconds_before_event,
                end_seconds_after_event: payload.end_seconds_after_event,
                settings: &payload.settings,
                first_sequence_number,
                voice_steam_ids: payload.voice_steam_ids.as_deref(),
            });
            let next = if payload.preserve_existing_sequences {
                let mut combined = existing;
                combined.extend(generated);
                sort_sequences_by_number(&combined)
            } else {
                generated
            };
            state.insert(demo_file_path, next);
        }
        SequencesAction::PlayerSequencesOptionsChanged { .. } => {}
    }
}

fn apply_generated_event_sequences(
    state: &mut SequencesByDemoFilePath,
    event: PlayerSequenceEvent,
    payload: GeneratePlayersEventPayload,
) {
    let demo_file_path = payload.match_data.demo_file_path.clone();
    let existing = state.get(&demo_file_path).cloned().unwrap_or_default();
    let first_sequence_number = if payload.preserve_existing_sequences {
        get_next_sequence_number(&existing)
    } else {
        1
    };
    let generated = build_players_event_sequences(BuildPlayersEventSequencesParams {
        event,
        match_data: &payload.match_data,
        steam_ids: &payload.steam_ids,
        rounds: &payload.rounds,
        perspective: payload.perspective,
        weapons: &payload.weapons,
        settings: &payload.settings,
        start_seconds_before_event: payload.start_seconds_before_event,
        end_seconds_after_event: payload.end_seconds_after_event,
        first_sequence_number,
        voice_steam_ids: payload.voice_steam_ids.as_deref(),
    });
    let next = if payload.preserve_existing_sequences {
        let mut combined = existing;
        combined.extend(generated);
        sort_sequences_by_number(&combined)
    } else {
        generated
    };
    state.insert(demo_file_path, next);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-sequences-by-demo-file-path.ts
pub fn select_sequences_by_demo_file_path(video: &VideoSequencesSlice) -> &SequencesByDemoFilePath {
    &video.sequences_by_demo_file_path
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-current-match-sequences.ts
pub fn select_current_match_sequences<'a>(
    video: &'a VideoSequencesSlice,
    demo_file_path: &str,
) -> &'a [Sequence] {
    video
        .sequences_by_demo_file_path
        .get(demo_file_path)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/get-sequences-duration.ts
pub fn get_sequences_duration(sequences: &[Sequence], tickrate: f64) -> f64 {
    if tickrate <= 0.0 {
        return 0.0;
    }
    let mut duration = 0.0;
    for sequence in sequences {
        duration += (sequence.end_tick - sequence.start_tick) as f64 / tickrate;
    }

    round_number(duration, None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-duration.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencesDurationViewModel {
    pub duration_seconds: f64,
    pub label: String,
}

pub fn build_sequences_duration_view_model(
    sequences: &[Sequence],
    tickrate: f64,
) -> SequencesDurationViewModel {
    let duration_seconds = get_sequences_duration(sequences, tickrate);
    let label = if duration_seconds == 0.0 {
        String::from("0 seconds")
    } else if (duration_seconds - 1.0).abs() < f64::EPSILON {
        String::from("1 second")
    } else {
        format!("{duration_seconds} seconds")
    };

    SequencesDurationViewModel {
        duration_seconds,
        label,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-compute-require-bytes.ts
/// Maps CRF (0..=51) to an approximate libx264 bitrate factor via piecewise linear interpolation.
pub fn get_crf_factor(crf: f64) -> f64 {
    const CRF_MAP: &[(f64, f64)] = &[
        (0.0, 5.8),
        (10.0, 1.4),
        (23.0, 0.2),
        (32.0, 0.05),
        (44.0, 0.02),
        (51.0, 0.01),
    ];

    if crf <= CRF_MAP[0].0 {
        return CRF_MAP[0].1;
    }

    let last = CRF_MAP[CRF_MAP.len() - 1];
    if crf >= last.0 {
        return last.1;
    }

    for pair in CRF_MAP.windows(2) {
        let (lower_crf, lower_factor) = pair[0];
        let (upper_crf, upper_factor) = pair[1];
        if (crf - upper_crf).abs() == 0.0 {
            return upper_factor;
        }
        if crf < upper_crf {
            let ratio = (crf - lower_crf) / (upper_crf - lower_crf);
            return lower_factor + ratio * (upper_factor - lower_factor);
        }
    }

    0.2
}

/// Computes estimated bytes required to record `[start_tick, end_tick]`.
pub fn compute_required_bytes(
    start_tick: f64,
    end_tick: f64,
    tickrate: f64,
    settings: &VideoSettings,
) -> f64 {
    if tickrate <= 0.0
        || settings.framerate <= 0.0
        || start_tick <= 0.0
        || end_tick <= 0.0
        || end_tick <= start_tick
    {
        return 0.0;
    }

    let tick_count = end_tick - start_tick;
    let seconds = tick_count / tickrate;

    if settings.recording_system == RecordingSystem::Hlae
        && settings.recording_output == RecordingOutput::Video
        && settings.encoder_software == EncoderSoftware::FFmpeg
    {
        let crf_factor = get_crf_factor(settings.ffmpeg_settings.constant_rate_factor);
        let video = (settings.width * settings.height * settings.framerate * crf_factor) / 8.0;
        let audio = settings.ffmpeg_settings.audio_bitrate / 8.0;
        return (video + audio) * seconds;
    }

    let tga_file_count = seconds * settings.framerate;
    let image_size = (settings.width * settings.height * 24.0) / 8.0;
    tga_file_count * image_size
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-get-sequences-required-disk-space.ts
pub fn compute_sequences_required_disk_space(
    sequences: &[Sequence],
    tickrate: f64,
    settings: &VideoSettings,
) -> f64 {
    let mut bytes = 0.0;
    for sequence in sequences {
        bytes += compute_required_bytes(
            sequence.start_tick as f64,
            sequence.end_tick as f64,
            tickrate,
            settings,
        );
    }
    bytes
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/use-sequences-required-disk-space.ts
pub fn select_sequences_required_disk_space(
    video: &VideoSequencesSlice,
    match_data: &MatchSnapshot,
    settings: &VideoSettings,
) -> f64 {
    let sequences = select_current_match_sequences(video, &match_data.demo_file_path);
    compute_sequences_required_disk_space(sequences, match_data.tickrate, settings)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/required-disk-space.tsx
pub const SEQUENCES_DISK_SPACE_WARNING_GB: f64 = 20.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RequiredDiskSpaceViewModel {
    pub bytes: f64,
    pub megabytes: f64,
    pub gigabytes: f64,
    pub label: String,
    pub is_warning: bool,
}

pub fn build_required_disk_space_view_model(bytes: f64) -> RequiredDiskSpaceViewModel {
    let mb = bytes / 1024.0 / 1024.0;
    let gb = mb / 1024.0;
    let label = if gb > 1.0 {
        format!("~{}GB", round_number(gb, Some(2)))
    } else {
        format!("~{}MB", round_number(mb, Some(2)))
    };

    RequiredDiskSpaceViewModel {
        bytes,
        megabytes: round_number(mb, Some(2)),
        gigabytes: round_number(gb, Some(2)),
        label,
        is_warning: gb >= SEQUENCES_DISK_SPACE_WARNING_GB,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-disk-space.tsx
pub fn build_sequences_disk_space_view_model(
    video: &VideoSequencesSlice,
    match_data: &MatchSnapshot,
    settings: &VideoSettings,
) -> RequiredDiskSpaceViewModel {
    let bytes = select_sequences_required_disk_space(video, match_data, settings);
    build_required_disk_space_view_model(bytes)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/add-new-sequence-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddNewSequenceButtonViewModel {
    pub label: String,
    pub variant: ButtonVariant,
    pub is_dialog_visible: bool,
}

pub fn build_add_new_sequence_button(
    existing_sequences: &[Sequence],
    is_dialog_visible: bool,
) -> AddNewSequenceButtonViewModel {
    let variant = if !existing_sequences.is_empty() {
        ButtonVariant::Default
    } else {
        ButtonVariant::Primary
    };

    AddNewSequenceButtonViewModel {
        label: String::from("Add new sequence"),
        variant,
        is_dialog_visible,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/add-sequence-dialog.tsx
/// Builds the initial [`Sequence`] for `AddSequenceDialog`, inheriting flags from
/// the last sequence when present, otherwise falling back to `VideoSettings`.
pub fn build_initial_new_sequence(
    match_data: &MatchSnapshot,
    existing_sequences: &[Sequence],
    settings: &VideoSettings,
) -> Sequence {
    let default_players_options: Vec<SequencePlayerOptions> = match_data
        .players
        .iter()
        .map(|player| SequencePlayerOptions {
            steam_id: player.steam_id.clone(),
            player_name: player.name.clone(),
            show_kill: true,
            highlight_kill: false,
            is_voice_enabled: true,
        })
        .collect();

    let sequence_number = get_next_sequence_number(existing_sequences);
    let last_sequence = existing_sequences.last();

    let (
        players_options,
        show_x_ray,
        show_assists,
        record_audio,
        player_voices_enabled,
        show_only_death_notices,
        death_notices_duration,
    ) = match last_sequence {
        Some(last) => (
            last.players_options.clone(),
            last.show_x_ray,
            last.show_assists,
            last.record_audio,
            last.player_voices_enabled,
            last.show_only_death_notices,
            last.death_notices_duration,
        ),
        None => (
            default_players_options,
            settings.show_x_ray,
            settings.show_assists,
            settings.record_audio,
            settings.player_voices_enabled,
            settings.show_only_death_notices,
            settings.death_notices_duration,
        ),
    };

    let rounded_tickrate = match_data.tickrate.round() as i64;
    let (start_tick, end_tick) = match match_data.rounds.first() {
        Some(first_round) => (first_round.freezetime_end_tick, first_round.end_tick),
        None => (rounded_tickrate, rounded_tickrate + 10),
    };

    Sequence {
        number: sequence_number,
        start_tick,
        end_tick,
        show_only_death_notices,
        death_notices_duration,
        players_options,
        player_cameras: Vec::new(),
        cameras: Vec::new(),
        show_x_ray,
        show_assists,
        player_voices_enabled,
        record_audio,
        cfg: None,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/edit-sequences-settings-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditSequencesSettingsClickOutcome {
    ShowWarningToast { id: String, message: String },
    OpenDialog,
}

pub fn on_edit_sequences_settings_click(sequences: &[Sequence]) -> EditSequencesSettingsClickOutcome {
    if sequences.is_empty() {
        EditSequencesSettingsClickOutcome::ShowWarningToast {
            id: String::from("no-sequences"),
            message: String::from("No sequences to edit"),
        }
    } else {
        EditSequencesSettingsClickOutcome::OpenDialog
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/edit-sequences-settings-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditSequencesSettingsState {
    pub show_only_death_notices: bool,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub player_voices_enabled: bool,
    pub record_audio_enabled: bool,
    pub player_focus_steam_id: Option<String>,
    pub death_notices_duration_input: Option<i64>,
    pub cfg: Option<String>,
    pub override_player_focus_steam_id: bool,
    pub override_death_notices_duration: bool,
    pub override_player_options: bool,
    pub override_cfg: bool,
}

impl EditSequencesSettingsState {
    pub fn from_sequences(sequences: &[Sequence]) -> Self {
        Self {
            show_only_death_notices: sequences.iter().all(|s| s.show_only_death_notices),
            show_x_ray: sequences.iter().all(|s| s.show_x_ray),
            show_assists: sequences.iter().all(|s| s.show_assists),
            player_voices_enabled: sequences.iter().all(|s| s.player_voices_enabled),
            record_audio_enabled: sequences.iter().all(|s| s.record_audio),
            player_focus_steam_id: None,
            death_notices_duration_input: None,
            cfg: None,
            override_player_focus_steam_id: false,
            override_death_notices_duration: false,
            override_player_options: false,
            override_cfg: false,
        }
    }

    /// Produces updated sequences matching `EditSequenceSettingsDialog.onConfirm`.
    pub fn apply_to_sequences(
        &self,
        sequences: &[Sequence],
        match_data: &MatchSnapshot,
        player_options: &[SequencePlayerOptions],
    ) -> Vec<Sequence> {
        let focus_player_name = self
            .player_focus_steam_id
            .as_deref()
            .and_then(|steam_id| {
                match_data
                    .players
                    .iter()
                    .find(|p| p.steam_id == steam_id)
                    .map(|p| p.name.clone())
            })
            .unwrap_or_default();

        sequences
            .iter()
            .map(|sequence| {
                let death_notices_duration = match (
                    self.override_death_notices_duration,
                    self.death_notices_duration_input,
                ) {
                    (true, Some(duration)) => duration,
                    _ => sequence.death_notices_duration,
                };
                let player_cameras = match (
                    self.override_player_focus_steam_id,
                    self.player_focus_steam_id.as_deref(),
                ) {
                    (true, Some(steam_id)) if !steam_id.is_empty() => vec![PlayerCameraFocus {
                        tick: sequence.start_tick,
                        player_steam_id: steam_id.to_string(),
                        player_name: focus_player_name.clone(),
                    }],
                    _ => sequence.player_cameras.clone(),
                };
                let cfg = if self.override_cfg {
                    self.cfg.clone()
                } else {
                    sequence.cfg.clone()
                };
                let players_options = if self.override_player_options {
                    player_options.to_vec()
                } else {
                    sequence.players_options.clone()
                };

                Sequence {
                    number: sequence.number,
                    start_tick: sequence.start_tick,
                    end_tick: sequence.end_tick,
                    show_x_ray: self.show_x_ray,
                    show_assists: self.show_assists,
                    show_only_death_notices: self.show_only_death_notices,
                    death_notices_duration,
                    player_voices_enabled: self.player_voices_enabled,
                    record_audio: self.record_audio_enabled,
                    player_cameras,
                    cameras: sequence.cameras.clone(),
                    cfg,
                    players_options,
                }
            })
            .collect()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/players-options-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/use-players-options.ts
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayersOptionsState {
    pub options: Vec<SequencePlayerOptions>,
}

impl SequencePlayersOptionsState {
    pub fn from_match(match_data: &MatchSnapshot) -> Self {
        let options = match_data
            .players
            .iter()
            .map(|player| SequencePlayerOptions {
                steam_id: player.steam_id.clone(),
                player_name: player.name.clone(),
                show_kill: true,
                highlight_kill: false,
                is_voice_enabled: true,
            })
            .collect();
        Self { options }
    }

    pub fn update(&mut self, options: Vec<SequencePlayerOptions>) {
        self.options = options;
    }

    /// Context accessor mirroring `usePlayersOptions`.
    pub fn use_players_options(&self) -> &[SequencePlayerOptions] {
        &self.options
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/enable-player-voices-checkbox.tsx
    pub fn set_player_voice_enabled(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.options.get_mut(row_index) {
            opt.is_voice_enabled = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/highlight-player-kills-checkbox.tsx
    pub fn set_player_highlight_kill(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.options.get_mut(row_index) {
            opt.highlight_kill = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/show-player-kills-checkbox.tsx
    pub fn set_player_show_kill(&mut self, row_index: usize, is_checked: bool) -> bool {
        if let Some(opt) = self.options.get_mut(row_index) {
            opt.show_kill = is_checked;
            true
        } else {
            false
        }
    }

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/player-name-input.tsx
    pub fn set_player_name(&mut self, row_index: usize, player_name: String) -> bool {
        if let Some(opt) = self.options.get_mut(row_index) {
            opt.player_name = player_name;
            true
        } else {
            false
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/edit-sequences/player-options/sequence-players-options.tsx
pub fn bulk_sequence_player_row_id(row: &SequencePlayerOptions) -> &str {
    &row.steam_id
}

/// Column definitions for the bulk edit sequences player options table.
/// Matches upstream behavior: `show-kills`, `highlight-kills`, and (for non-CSGO)
/// `voice` are only included when `is_windows` is `true`.
pub fn bulk_sequence_players_options_columns(is_windows: bool, game: Game) -> Vec<TableColumnDef> {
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
    }

    columns
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-timelines/sequence-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SequenceItemAction {
    Edit {
        sequence_number: i64,
    },
    MoveEarlier {
        current_number: i64,
        new_number: i64,
    },
    MoveLater {
        current_number: i64,
        new_number: i64,
    },
    Delete {
        sequence_number: i64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceItemViewModel {
    pub number: i64,
    pub start_tick: i64,
    pub end_tick: i64,
    pub duration_seconds: i64,
    pub camera_count: usize,
    pub focus_player_name: Option<String>,
    pub number_label: String,
    pub duration_label: String,
    pub ticks_label: String,
    pub camera_count_tooltip: Option<String>,
    pub focus_player_tooltip: Option<String>,
    pub context_menu: Vec<ContextMenuEntry<SequenceItemAction>>,
}

pub fn build_sequence_item_view_model(
    sequence: &Sequence,
    all_sequences: &[Sequence],
    ticks_per_second: f64,
) -> SequenceItemViewModel {
    let sequence_index = all_sequences
        .iter()
        .position(|current| current.number == sequence.number);
    let previous_number = sequence_index
        .and_then(|idx| idx.checked_sub(1))
        .and_then(|prev_idx| all_sequences.get(prev_idx))
        .map(|s| s.number);
    let next_number = sequence_index
        .and_then(|idx| all_sequences.get(idx + 1))
        .map(|s| s.number);

    let duration_seconds = if ticks_per_second > 0.0 {
        ((sequence.end_tick - sequence.start_tick) as f64 / ticks_per_second).round() as i64
    } else {
        0
    };
    let camera_count = sequence.player_cameras.len();
    let focus_player_name = sequence.player_cameras.first().map(|c| c.player_name.clone());

    let camera_count_tooltip = if camera_count == 1 {
        Some(String::from("1 camera focus point"))
    } else if camera_count > 1 {
        Some(format!("{camera_count} camera focus points"))
    } else {
        None
    };
    let focus_player_tooltip = focus_player_name
        .as_ref()
        .map(|name| format!("First camera focus point on {name}"));

    let context_menu = vec![
        ContextMenuEntry::Item {
            label: String::from("Edit"),
            is_disabled: false,
            action: SequenceItemAction::Edit {
                sequence_number: sequence.number,
            },
        },
        ContextMenuEntry::Item {
            label: String::from("Move earlier in video"),
            is_disabled: previous_number.is_none(),
            action: SequenceItemAction::MoveEarlier {
                current_number: sequence.number,
                new_number: previous_number.unwrap_or(sequence.number),
            },
        },
        ContextMenuEntry::Item {
            label: String::from("Move later in video"),
            is_disabled: next_number.is_none(),
            action: SequenceItemAction::MoveLater {
                current_number: sequence.number,
                new_number: next_number.unwrap_or(sequence.number),
            },
        },
        ContextMenuEntry::Item {
            label: String::from("Delete"),
            is_disabled: false,
            action: SequenceItemAction::Delete {
                sequence_number: sequence.number,
            },
        },
    ];

    SequenceItemViewModel {
        number: sequence.number,
        start_tick: sequence.start_tick,
        end_tick: sequence.end_tick,
        duration_seconds,
        camera_count,
        focus_player_name,
        number_label: format!("#{}", sequence.number),
        duration_label: format!("{duration_seconds}s"),
        ticks_label: format!("{}-{}", sequence.start_tick, sequence.end_tick),
        camera_count_tooltip,
        focus_player_tooltip,
        context_menu,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/video/sequences/sequences-timelines/sequences-timeline.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequenceTimelineItemLayout {
    pub start_tick: i64,
    pub end_tick: i64,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub item: SequenceItemViewModel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencesTimelineGroupLayout {
    pub id: String,
    pub height: f64,
    pub items: Vec<SequenceTimelineItemLayout>,
}

pub fn build_sequences_timeline_group(
    sequences: &[Sequence],
    pixels_per_tick: f64,
    ticks_per_second: f64,
) -> SequencesTimelineGroupLayout {
    const ITEM_HEIGHT: f64 = 120.0;
    let sorted_sequences = sort_sequences_by_start_tick(sequences);
    let mut items = Vec::with_capacity(sorted_sequences.len());
    let mut current_y = 0.0;
    let mut group_height = ITEM_HEIGHT;

    for (index, sequence) in sorted_sequences.iter().enumerate() {
        let x = sequence.start_tick as f64 * pixels_per_tick;
        let width = (sequence.end_tick - sequence.start_tick) as f64 * pixels_per_tick;
        if index > 0 {
            let prev = &sorted_sequences[index - 1];
            let prev_width = (prev.end_tick - prev.start_tick) as f64 * pixels_per_tick;
            let prev_x = prev.start_tick as f64 * pixels_per_tick;
            if x < prev_x + prev_width {
                current_y += ITEM_HEIGHT;
                if current_y >= group_height {
                    group_height = current_y + ITEM_HEIGHT;
                }
            } else {
                current_y = 0.0;
            }
        }

        items.push(SequenceTimelineItemLayout {
            start_tick: sequence.start_tick,
            end_tick: sequence.end_tick,
            x,
            y: current_y,
            width,
            height: ITEM_HEIGHT,
            item: build_sequence_item_view_model(sequence, sequences, ticks_per_second),
        });
    }

    SequencesTimelineGroupLayout {
        id: String::from("sequences"),
        height: group_height,
        items,
    }
}
