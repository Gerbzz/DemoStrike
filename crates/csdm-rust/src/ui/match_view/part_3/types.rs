//! Shared self-contained domain types, UI descriptor primitives, and upstream
//! helper functions used by `ui/match_view/part_3` video/sequence view models.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Mirrors `csdm/common/types/recording-system`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

impl RecordingSystem {
    pub const ALL: &'static [Self] = &[Self::Hlae, Self::CounterStrike];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::CounterStrike => "CS",
            Self::Hlae => "HLAE",
        }
    }

    pub fn is_valid(value: &str) -> bool {
        matches!(value, "CS" | "HLAE")
    }
}

/// Mirrors `csdm/common/types/recording-output`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingOutput {
    #[serde(rename = "images")]
    Images,
    #[serde(rename = "images-and-video")]
    ImagesAndVideo,
    #[serde(rename = "video")]
    Video,
}

impl RecordingOutput {
    pub const ALL: &'static [Self] = &[Self::Images, Self::ImagesAndVideo, Self::Video];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Images => "images",
            Self::ImagesAndVideo => "images-and-video",
            Self::Video => "video",
        }
    }

    pub fn is_valid(value: &str) -> bool {
        matches!(value, "images" | "images-and-video" | "video")
    }
}

/// Mirrors `csdm/common/types/encoder-software`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

impl EncoderSoftware {
    pub const ALL: &'static [Self] = &[Self::VirtualDub, Self::FFmpeg];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::VirtualDub => "VirtualDub",
            Self::FFmpeg => "FFmpeg",
        }
    }

    pub fn is_valid(value: &str) -> bool {
        matches!(value, "VirtualDub" | "FFmpeg")
    }
}

/// Mirrors `csdm/common/types/video-filename-placeholders`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoFilenamePlaceholder {
    #[serde(rename = "{map}")]
    Map,
    #[serde(rename = "{checksum}")]
    Checksum,
    #[serde(rename = "{game}")]
    Game,
    #[serde(rename = "{date}")]
    Date,
    #[serde(rename = "{time}")]
    Time,
    #[serde(rename = "{encoder}")]
    Encoder,
    #[serde(rename = "{resolution}")]
    Resolution,
    #[serde(rename = "{framerate}")]
    Framerate,
}

impl VideoFilenamePlaceholder {
    pub const ALL: &'static [Self] = &[
        Self::Map,
        Self::Checksum,
        Self::Game,
        Self::Date,
        Self::Time,
        Self::Encoder,
        Self::Resolution,
        Self::Framerate,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Map => "{map}",
            Self::Checksum => "{checksum}",
            Self::Game => "{game}",
            Self::Date => "{date}",
            Self::Time => "{time}",
            Self::Encoder => "{encoder}",
            Self::Resolution => "{resolution}",
            Self::Framerate => "{framerate}",
        }
    }
}

/// Mirrors `csdm/common/types/player-sequence-event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerSequenceEvent {
    Kills,
    Deaths,
    Rounds,
}

impl PlayerSequenceEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kills => "kills",
            Self::Deaths => "deaths",
            Self::Rounds => "rounds",
        }
    }
}

/// Mirrors `csdm/common/types/perspective`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Perspective {
    Player,
    Enemy,
}

/// Mirrors `csdm/common/types/counter-strike` (`Game`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2LT")]
    Cs2Lt,
}

impl Game {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2LT",
        }
    }
}

/// Mirrors `csdm/common/types/counter-strike` (`WeaponType`) relevant to camera generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponType {
    Pistol,
    Smg,
    Rifle,
    Sniper,
    Shotgun,
    MachineGun,
    Knife,
    Grenade,
    Equipment,
    World,
    Unknown,
}

/// Mirrors `csdm/common/error-code` entries referenced in `ui/match/video`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Error)]
pub enum DemoLocationErrorCode {
    #[error("checksums mismatch")]
    ChecksumsMismatch,
    #[error("unknown error")]
    Unknown,
}

/// Mirrors `csdm/common/types/sequence-player-options`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayerOptions {
    /// Editable only on Windows with HLAE.
    pub player_name: String,
    pub steam_id: String,
    /// Editable only on Windows with HLAE.
    pub show_kill: bool,
    /// Editable only on Windows with HLAE.
    pub highlight_kill: bool,
    pub is_voice_enabled: bool,
}

/// Mirrors `csdm/common/types/player-camera-focus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraFocus {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
}

/// Mirrors `csdm/common/types/custom-camera-focus`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraFocus {
    pub tick: i64,
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Mirrors `csdm/common/types/camera` for map cameras lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraDefinition {
    pub id: String,
    pub name: String,
    pub color: String,
    pub game: Game,
    pub map_name: String,
}

/// Mirrors `csdm/common/types/sequence`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    pub number: i64,
    pub start_tick: i64,
    pub end_tick: i64,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub players_options: Vec<SequencePlayerOptions>,
    pub player_cameras: Vec<PlayerCameraFocus>,
    pub cameras: Vec<CustomCameraFocus>,
    pub player_voices_enabled: bool,
    pub record_audio: bool,
    /// Requires HLAE on Windows.
    pub death_notices_duration: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg: Option<String>,
}

/// Subset of `VideoSettings` used by `ui/match/video`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: f64,
    pub constant_rate_factor: f64,
}

impl Default for FfmpegSettings {
    fn default() -> Self {
        Self {
            audio_bitrate: 192_000.0,
            constant_rate_factor: 23.0,
        }
    }
}

/// Mirrors `csdm/node/settings/settings` (`VideoSettings`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: f64,
    pub width: f64,
    pub height: f64,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub output_folder_path: String,
    pub keep_raw_files_on_game_error: bool,
    pub true_view: bool,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub show_only_death_notices: bool,
    pub death_notices_duration: i64,
    pub record_audio: bool,
    pub player_voices_enabled: bool,
    pub ffmpeg_settings: FfmpegSettings,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            recording_system: RecordingSystem::Hlae,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            framerate: 60.0,
            width: 1920.0,
            height: 1080.0,
            concatenate_sequences: false,
            output_file_name: String::from("output"),
            output_folder_path: String::new(),
            keep_raw_files_on_game_error: false,
            true_view: false,
            show_x_ray: false,
            show_assists: true,
            show_only_death_notices: false,
            death_notices_duration: 5,
            record_audio: true,
            player_voices_enabled: false,
            ffmpeg_settings: FfmpegSettings::default(),
        }
    }
}

/// Partial update patch applied to [`VideoSettings`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettingsPatch {
    pub recording_system: Option<RecordingSystem>,
    pub recording_output: Option<RecordingOutput>,
    pub encoder_software: Option<EncoderSoftware>,
    pub output_file_name: Option<String>,
    pub output_folder_path: Option<String>,
    pub keep_raw_files_on_game_error: Option<bool>,
    pub true_view: Option<bool>,
}

impl VideoSettings {
    /// Applies a partial settings update patch in place.
    pub fn apply_patch(&mut self, patch: VideoSettingsPatch) {
        if let Some(v) = patch.recording_system {
            self.recording_system = v;
        }
        if let Some(v) = patch.recording_output {
            self.recording_output = v;
        }
        if let Some(v) = patch.encoder_software {
            self.encoder_software = v;
        }
        if let Some(v) = patch.output_file_name {
            self.output_file_name = v;
        }
        if let Some(v) = patch.output_folder_path {
            self.output_folder_path = v;
        }
        if let Some(v) = patch.keep_raw_files_on_game_error {
            self.keep_raw_files_on_game_error = v;
        }
        if let Some(v) = patch.true_view {
            self.true_view = v;
        }
    }
}

/// Minimal `MatchPlayer` snapshot needed by video sequence view models.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayer {
    pub steam_id: String,
    pub name: String,
}

/// Minimal `Round` snapshot needed by timeline and sequence builders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundSnapshot {
    pub number: i64,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub comment: String,
}

/// Minimal `Kill` snapshot needed by timeline and sequence builders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillSnapshot {
    pub tick: i64,
    pub round_number: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
}

/// Minimal `BombPlanted` snapshot for the match timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantedSnapshot {
    pub tick: i64,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub site: String,
}

/// Minimal `BombDefused` snapshot for the match timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefusedSnapshot {
    pub tick: i64,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub site: String,
}

/// Minimal `BombExploded` snapshot for the match timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombExplodedSnapshot {
    pub tick: i64,
    pub planter_steam_id: String,
    pub site: String,
}

/// Minimal `Match` snapshot used by all `ui/match/video` view models and reducers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSnapshot {
    pub demo_file_path: String,
    pub checksum: String,
    pub game: Game,
    pub map_name: String,
    pub tickrate: f64,
    pub tick_count: i64,
    pub players: Vec<MatchPlayer>,
    pub rounds: Vec<RoundSnapshot>,
    pub kills: Vec<KillSnapshot>,
    pub bombs_planted: Vec<BombPlantedSnapshot>,
    pub bombs_defused: Vec<BombDefusedSnapshot>,
    pub bombs_exploded: Vec<BombExplodedSnapshot>,
}

/// Generic option descriptor for `<Select>` controls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
}

/// Sort direction for table column defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Descriptor for table columns mirroring `csdm/ui/components/table/table-types`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnDef {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    pub width: u32,
    pub cell_kind: String,
    pub allow_sort: bool,
    pub allow_resize: bool,
    pub allow_move: bool,
}

/// Descriptor for sorted column configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableSortConfig {
    pub id: String,
    pub direction: SortDirection,
}

/// Descriptor for a button control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ButtonVariant {
    Default,
    Primary,
}

/// Descriptor for a checkbox control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckboxDescriptor {
    pub label: String,
    pub is_checked: bool,
    pub is_disabled: bool,
}

/// Descriptor for a text or number input control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InputDescriptor {
    pub label: String,
    pub placeholder: String,
    pub value: String,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub is_disabled: bool,
}

/// Descriptor for a context menu entry or separator.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ContextMenuEntry<A> {
    Item {
        label: String,
        is_disabled: bool,
        action: A,
    },
    SubMenu {
        label: String,
        items: Vec<ContextMenuEntry<A>>,
    },
    Separator,
}

/// Mirrors `csdm/common/math/round-number`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() || !number.is_finite() {
        return 0.0;
    }

    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Mirrors `csdm/common/video/sequences/get-next-sequence-number`.
pub fn get_next_sequence_number(sequences: &[Sequence]) -> i64 {
    sequences
        .iter()
        .map(|s| s.number)
        .max()
        .map(|highest| highest + 1)
        .unwrap_or(1)
}

/// Mirrors `csdm/common/video/sequences/sort-sequences-by-number`.
pub fn sort_sequences_by_number(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by_key(|s| s.number);
    sorted
}

/// Mirrors `csdm/common/video/sort-sequences-by-start-tick`.
pub fn sort_sequences_by_start_tick(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by(|a, b| a.start_tick.cmp(&b.start_tick).then_with(|| a.number.cmp(&b.number)));
    sorted
}

/// Mirrors `csdm/common/video/sequences/build-players-options`.
pub fn build_players_options(
    players: &[MatchPlayer],
    highlighted_steam_ids: &[String],
    voice_steam_ids: Option<&[String]>,
    player_voices_enabled: bool,
) -> Vec<SequencePlayerOptions> {
    let enabled_voices: Vec<&str> = match voice_steam_ids {
        Some(ids) => ids.iter().map(String::as_str).collect(),
        None if player_voices_enabled => players.iter().map(|p| p.steam_id.as_str()).collect(),
        None => Vec::new(),
    };

    players
        .iter()
        .map(|player| SequencePlayerOptions {
            steam_id: player.steam_id.clone(),
            player_name: player.name.clone(),
            show_kill: true,
            highlight_kill: highlighted_steam_ids.iter().any(|id| id == &player.steam_id),
            is_voice_enabled: enabled_voices.iter().any(|id| *id == player.steam_id),
        })
        .collect()
}

fn find_player_name(players: &[MatchPlayer], steam_id: &str) -> String {
    players
        .iter()
        .find(|p| p.steam_id == steam_id)
        .map(|p| p.name.clone())
        .unwrap_or_default()
}

fn get_steam_id_to_focus(
    kill: &KillSnapshot,
    event: PlayerSequenceEvent,
    perspective: Perspective,
) -> &str {
    let default_id = match event {
        PlayerSequenceEvent::Kills => kill.killer_steam_id.as_str(),
        PlayerSequenceEvent::Deaths => kill.victim_steam_id.as_str(),
        PlayerSequenceEvent::Rounds => kill.killer_steam_id.as_str(),
    };

    if event == PlayerSequenceEvent::Kills
        && perspective == Perspective::Enemy
        && !kill.victim_steam_id.is_empty()
    {
        return kill.victim_steam_id.as_str();
    }
    if event == PlayerSequenceEvent::Deaths
        && perspective == Perspective::Enemy
        && !kill.killer_steam_id.is_empty()
    {
        return kill.killer_steam_id.as_str();
    }

    default_id
}

/// Parameters for [`build_players_event_sequences`].
#[derive(Debug, Clone)]
pub struct BuildPlayersEventSequencesParams<'a> {
    pub event: PlayerSequenceEvent,
    pub match_data: &'a MatchSnapshot,
    pub steam_ids: &'a [String],
    pub rounds: &'a [i64],
    pub perspective: Perspective,
    pub weapons: &'a [String],
    pub settings: &'a VideoSettings,
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub first_sequence_number: i64,
    pub voice_steam_ids: Option<&'a [String]>,
}

/// Mirrors `csdm/common/video/sequences/build-players-event-sequences`.
pub fn build_players_event_sequences(params: BuildPlayersEventSequencesParams<'_>) -> Vec<Sequence> {
    let mut player_events: Vec<&KillSnapshot> = params
        .match_data
        .kills
        .iter()
        .filter(|kill| {
            if !params.rounds.is_empty() && !params.rounds.contains(&kill.round_number) {
                return false;
            }
            let target_id = match params.event {
                PlayerSequenceEvent::Kills => kill.killer_steam_id.as_str(),
                PlayerSequenceEvent::Deaths => kill.victim_steam_id.as_str(),
                PlayerSequenceEvent::Rounds => return false,
            };
            params.steam_ids.iter().any(|id| id == target_id)
        })
        .collect();

    if !params.weapons.is_empty() {
        player_events.retain(|kill| params.weapons.iter().any(|w| w == &kill.weapon_name));
    }

    if player_events.is_empty() {
        return Vec::new();
    }

    const MINIMUM_SECONDS_BETWEEN_TWO_EVENTS: f64 = 2.0;
    const MAX_SECONDS_BETWEEN_EVENTS: f64 = 10.0;

    let players_options = build_players_options(
        &params.match_data.players,
        params.steam_ids,
        params.voice_steam_ids,
        params.settings.player_voices_enabled,
    );
    let player_voices_enabled = players_options.iter().any(|opt| opt.is_voice_enabled);
    let mut sequences: Vec<Sequence> = Vec::new();

    let ticks_required_between_two = (params.match_data.tickrate * MINIMUM_SECONDS_BETWEEN_TWO_EVENTS).round() as i64;
    let additional_ticks_before = (params.match_data.tickrate * params.start_seconds_before_event).round() as i64;
    let additional_ticks_after = (params.match_data.tickrate * params.end_seconds_after_event).round() as i64;
    let max_ticks_between = (params.match_data.tickrate * MAX_SECONDS_BETWEEN_EVENTS).round() as i64;

    for (index, kill) in player_events.iter().enumerate() {
        let steam_id_to_focus = get_steam_id_to_focus(kill, params.event, params.perspective);
        let sequence_start_tick = 1.max(kill.tick - additional_ticks_before);
        let mut sequence_end_tick = params.match_data.tick_count.min(kill.tick + additional_ticks_after);
        if let Some(next_kill) = player_events.get(index + 1)
            && kill.tick + max_ticks_between >= next_kill.tick
        {
            sequence_end_tick = params
                .match_data
                .tick_count
                .min(next_kill.tick + additional_ticks_after);
        }

        if let Some(previous_sequence) = sequences.last_mut()
            && previous_sequence.end_tick + ticks_required_between_two >= sequence_start_tick
        {
            previous_sequence.end_tick = sequence_end_tick;
            let previous_kill = player_events[index - 1];
            let midpoint_tick = ((previous_kill.tick + kill.tick) as f64 / 2.0).round() as i64;
            previous_sequence.player_cameras.push(PlayerCameraFocus {
                tick: midpoint_tick,
                player_steam_id: steam_id_to_focus.to_string(),
                player_name: find_player_name(&params.match_data.players, steam_id_to_focus),
            });
            continue;
        }

        sequences.push(Sequence {
            number: params.first_sequence_number + sequences.len() as i64,
            start_tick: sequence_start_tick,
            end_tick: sequence_end_tick,
            show_only_death_notices: params.settings.show_only_death_notices,
            death_notices_duration: params.settings.death_notices_duration,
            show_x_ray: params.settings.show_x_ray,
            show_assists: params.settings.show_assists,
            record_audio: params.settings.record_audio,
            player_voices_enabled,
            players_options: players_options.clone(),
            player_cameras: vec![PlayerCameraFocus {
                tick: sequence_start_tick,
                player_steam_id: steam_id_to_focus.to_string(),
                player_name: find_player_name(&params.match_data.players, steam_id_to_focus),
            }],
            cameras: Vec::new(),
            cfg: None,
        });
    }

    sequences
}

/// Parameters for [`build_players_rounds_sequences`].
#[derive(Debug, Clone)]
pub struct BuildPlayersRoundsSequencesParams<'a> {
    pub match_data: &'a MatchSnapshot,
    pub steam_ids: &'a [String],
    pub rounds: &'a [i64],
    pub start_seconds_before_event: f64,
    pub end_seconds_after_event: f64,
    pub settings: &'a VideoSettings,
    pub first_sequence_number: i64,
    pub voice_steam_ids: Option<&'a [String]>,
}

/// Mirrors `csdm/common/video/sequences/build-players-rounds-sequences`.
pub fn build_players_rounds_sequences(params: BuildPlayersRoundsSequencesParams<'_>) -> Vec<Sequence> {
    let mut sequences = Vec::new();
    let players_options = build_players_options(
        &params.match_data.players,
        params.steam_ids,
        params.voice_steam_ids,
        params.settings.player_voices_enabled,
    );
    let player_voices_enabled = players_options.iter().any(|opt| opt.is_voice_enabled);

    for steam_id in params.steam_ids {
        for round in &params.match_data.rounds {
            if !params.rounds.is_empty() && !params.rounds.contains(&round.number) {
                continue;
            }
            let player_death = params
                .match_data
                .kills
                .iter()
                .find(|kill| kill.round_number == round.number && &kill.victim_steam_id == steam_id);
            let end_tick = player_death.map(|k| k.tick).unwrap_or(round.end_tick);
            let start_tick = round.freezetime_end_tick
                - (params.match_data.tickrate * params.start_seconds_before_event) as i64;
            let padded_end_tick =
                end_tick + (params.match_data.tickrate * params.end_seconds_after_event) as i64;

            sequences.push(Sequence {
                number: params.first_sequence_number + sequences.len() as i64,
                start_tick,
                end_tick: padded_end_tick,
                show_only_death_notices: params.settings.show_only_death_notices,
                death_notices_duration: params.settings.death_notices_duration,
                show_x_ray: params.settings.show_x_ray,
                show_assists: params.settings.show_assists,
                record_audio: params.settings.record_audio,
                player_voices_enabled,
                players_options: players_options.clone(),
                player_cameras: vec![PlayerCameraFocus {
                    tick: start_tick,
                    player_steam_id: steam_id.clone(),
                    player_name: find_player_name(&params.match_data.players, steam_id),
                }],
                cameras: Vec::new(),
                cfg: None,
            });
        }
    }

    sequences
}
