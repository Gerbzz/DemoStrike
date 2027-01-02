//! Self-contained shared types and utilities for the `video_fs` module.
//!
//! Mirrors the upstream CS Demo Manager TypeScript contracts using only
//! `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Canonical CS Demo Manager numeric error codes matching `src/common/error-code.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u32)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    DemoNotFound = 404,
    FileNotFound = 410,
    GameError = 421,
    CsVoiceExtractorInvalidArgs = 820,
    CsVoiceExtractorLoadCsgoLibError = 821,
    CsVoiceExtractorParsingError = 822,
    CsVoiceExtractorUnsupportedAudioCodec = 823,
    CsVoiceExtractorNoVoiceDataFound = 824,
    CsVoiceExtractorDecodingError = 825,
    CsVoiceExtractorCreateAudioFileError = 826,
    CsVoiceExtractorOpenDemoError = 827,
    CsVoiceExtractorUnsupportedDemoFormat = 828,
    CsVoiceExtractorMissingLibraryFiles = 829,
    BadCpuType = 830,
    HlaeNotInstalled = 900,
    NoSequencesFound = 901,
    FfmpegNotInstalled = 902,
    FfmpegError = 903,
    VirtualDubNotInstalled = 904,
    VirtualDubError = 905,
    WavFileNotFound = 906,
    RawFilesNotFound = 907,
    HlaeError = 908,
    InvalidFfmpegExecutable = 909,
    InvalidHlaeExecutable = 910,
    SteamNotRunning = 4000,
    InvalidFileExtension = 4101,
    InvalidJson = 4102,
}

impl ErrorCode {
    pub const fn as_u32(self) -> u32 {
        self as u32
    }
}

/// Counter-Strike game variant matching `@akiver/cs-demo-analyzer`'s `Game`.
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
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2LT",
        }
    }

    pub const fn folder_name(self) -> &'static str {
        match self {
            Self::Csgo => "csgo",
            Self::Cs2 | Self::Cs2Lt => "cs2",
        }
    }
}

impl fmt::Display for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Recording backend used to capture frames from Counter-Strike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    Hlae,
}

impl RecordingSystem {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CounterStrike => "CS",
            Self::Hlae => "HLAE",
        }
    }
}

impl fmt::Display for RecordingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Desired output mode for a video recording session.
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
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Images => "images",
            Self::ImagesAndVideo => "images-and-video",
            Self::Video => "video",
        }
    }
}

impl fmt::Display for RecordingOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Video encoding software backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    FFmpeg,
}

impl EncoderSoftware {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VirtualDub => "VirtualDub",
            Self::FFmpeg => "FFmpeg",
        }
    }
}

impl fmt::Display for EncoderSoftware {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Video container extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoContainer {
    #[serde(rename = "avi")]
    Avi,
    #[serde(rename = "mp4")]
    Mp4,
    #[serde(rename = "mkv")]
    Mkv,
    #[serde(rename = "mov")]
    Mov,
}

impl VideoContainer {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Avi => "avi",
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Mov => "mov",
        }
    }
}

impl fmt::Display for VideoContainer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Counter-Strike window display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DisplayMode {
    #[serde(rename = "windowed")]
    Windowed,
    #[serde(rename = "fullscreen")]
    Fullscreen,
    #[serde(rename = "fullscreen-windowed")]
    FullscreenWindowed,
}

/// Per-player recording overrides within a sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayerOptions {
    pub player_name: String,
    pub steam_id: String,
    pub show_kill: bool,
    pub highlight_kill: bool,
    pub is_voice_enabled: bool,
}

/// Player spectator camera change at a specific tick.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCameraFocus {
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
}

/// Custom free-camera focus reference at a specific tick.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraFocus {
    pub tick: i64,
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Saved map camera coordinates and metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub comment: String,
    pub color: String,
    pub image_path: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Player slot and user ID metadata for CS2 spectate/voice commands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWatchInfo {
    pub steam_id: String,
    pub slot: i32,
    pub user_id: i32,
    pub side: i32,
}

/// Recording sequence definition matching `src/common/types/sequence.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sequence {
    pub number: u32,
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
    pub death_notices_duration: f64,
    pub cfg: Option<String>,
}

/// FFmpeg configuration matching `FfmpegSettings` in `src/node/settings/settings.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    pub constant_rate_factor: u32,
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
}

/// Minimal FFmpeg preset parameters needed for CS2/CS:GO JSON generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegPresetSettings {
    pub constant_rate_factor: u32,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub output_parameters: String,
}

impl From<&FfmpegSettings> for FfmpegPresetSettings {
    fn from(s: &FfmpegSettings) -> Self {
        Self {
            constant_rate_factor: s.constant_rate_factor,
            video_container: s.video_container,
            video_codec: s.video_codec.clone(),
            output_parameters: s.output_parameters.clone(),
        }
    }
}

/// HLAE configuration matching `HlaeSettings` in `src/node/settings/settings.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HlaeSettings {
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub config_folder_enabled: bool,
    pub config_folder_path: String,
    pub parameters: Option<String>,
}

/// Top-level video settings matching `VideoSettings` in `src/node/settings/settings.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoSettings {
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub framerate: u32,
    pub width: u32,
    pub height: u32,
    pub close_game_after_recording: bool,
    pub keep_raw_files_on_game_error: bool,
    pub show_only_death_notices: bool,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub concatenate_sequences: bool,
    pub output_file_name: String,
    pub player_voices_enabled: bool,
    pub ffmpeg_settings: FfmpegSettings,
    pub output_folder_path: String,
    pub death_notices_duration: f64,
    pub hlae: HlaeSettings,
    pub true_view: bool,
}

/// Parsed image dimensions and Base64 data URI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageInformation {
    pub width: u32,
    pub height: u32,
    pub base64: String,
}

/// 3D vector used in map bomb damage data.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Bomb site bounds and lethal shockwave reach.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageSite {
    pub letter: String,
    pub min: Vector3,
    pub max: Vector3,
    pub lethal_reach: f64,
}

/// Per-level bomb damage height/distance grid layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageLayer {
    pub level: String,
    pub floor_z: String,
    pub distances: Vec<String>,
}

/// Grid geometry for baked CS2 bomb damage data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageGrid {
    pub origin_x: f64,
    pub origin_y: f64,
    pub cell_size: f64,
    pub columns: u32,
    pub rows: u32,
}

/// Parsed contents of `<mapName>.json.gz` bomb damage files.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamage {
    pub version: u32,
    pub source_sha256: String,
    pub min_network_protocol: u32,
    pub grid: MapBombDamageGrid,
    pub sites: Vec<MapBombDamageSite>,
    pub layers: Vec<MapBombDamageLayer>,
}

/// Minimal GitHub release asset payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubAssetResponse {
    pub name: String,
    pub browser_download_url: String,
}

/// Minimal GitHub release payload used by FFmpeg and HLAE updaters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubReleaseResponse {
    pub tag_name: String,
    #[serde(default)]
    pub assets: Vec<GitHubAssetResponse>,
}

/// Cooperative cancellation token mirroring Web/Node `AbortSignal`.
#[derive(Debug, Clone, Default)]
pub struct AbortSignal {
    aborted: Arc<AtomicBool>,
}

impl AbortSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn abort(&self) {
        self.aborted.store(true, Ordering::SeqCst);
    }

    pub fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::SeqCst)
    }
}

/// Compares two dot-separated version strings identically to `src/common/compare-versions.ts`.
pub fn compare_versions(version1: &str, version2: &str) -> i64 {
    let v1_parts: Vec<i64> = version1
        .split('.')
        .map(|p| p.parse::<i64>().unwrap_or(0))
        .collect();
    let v2_parts: Vec<i64> = version2
        .split('.')
        .map(|p| p.parse::<i64>().unwrap_or(0))
        .collect();

    let max_len = v1_parts.len().max(v2_parts.len());
    for i in 0..max_len {
        let part1 = v1_parts.get(i).copied().unwrap_or(0);
        let part2 = v2_parts.get(i).copied().unwrap_or(0);
        if part1 != part2 {
            return part1 - part2;
        }
    }
    0
}

/// Sorts sequences by ascending `start_tick`, breaking ties by ascending `number`.
pub fn sort_sequences_by_start_tick(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by(|a, b| {
        a.start_tick
            .cmp(&b.start_tick)
            .then_with(|| a.number.cmp(&b.number))
    });
    sorted
}

/// Sorts sequences by ascending `number`.
pub fn sort_sequences_by_number(sequences: &[Sequence]) -> Vec<Sequence> {
    let mut sorted = sequences.to_vec();
    sorted.sort_by_key(|s| s.number);
    sorted
}

/// Generates CS2 `tv_listen_voice_indices` / `tv_listen_voice_indices_h` bitmasks.
///
/// Mirrors `src/node/counter-strike/launcher/generate-player-voices-values.ts` using
/// 32-bit signed bitwise OR semantics matching JavaScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerVoicesValues {
    pub value_low: i32,
    pub value_high: i32,
}

pub fn generate_player_voices_values(user_ids: &[i32]) -> PlayerVoicesValues {
    let mut value_low: i32 = 0;
    let mut value_high: i32 = 0;
    for &user_id in user_ids {
        if (0..32).contains(&user_id) {
            value_low |= 1_i32.wrapping_shl(user_id as u32);
        } else if (32..64).contains(&user_id) {
            value_high |= 1_i32.wrapping_shl((user_id - 32) as u32);
        }
    }
    PlayerVoicesValues {
        value_low,
        value_high,
    }
}

/// Single command action executed by the CS server plugin at `tick`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonAction {
    pub tick: i64,
    pub cmd: String,
}

/// A sequence of tick-scheduled commands in the generated `<demoPath>.json` file.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct JsonActionSequence {
    pub actions: Vec<JsonAction>,
}

/// Formats floats like JavaScript `Number.toString()` (no trailing `.0` for exact integers).
pub(crate) fn format_js_number(value: f64) -> String {
    if value.fract() == 0.0 && value.is_finite() {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// Pure-Rust port of `JSONActionsFileGenerator` used by CS2 and CS:GO video JSON scripts.
#[derive(Debug, Clone)]
pub struct JsonActionsFileGenerator {
    file_path: String,
    current_sequence: JsonActionSequence,
    sequences: Vec<JsonActionSequence>,
    game: Game,
}

impl JsonActionsFileGenerator {
    /// Minimum tick enforced by CS Demo Manager (issue #1343).
    pub const MIN_VALID_TICK: i64 = 96;

    pub fn new(demo_path: &str, game: Game) -> Self {
        let file_path = format!("{demo_path}.json").replace('\\', "/");
        Self {
            file_path,
            current_sequence: JsonActionSequence::default(),
            sequences: Vec::new(),
            game,
        }
    }

    pub fn file_path(&self) -> &str {
        &self.file_path
    }

    pub fn get_valid_tick(tick: i64) -> i64 {
        tick.max(Self::MIN_VALID_TICK)
    }

    pub fn add_go_to_tick(&mut self, start_tick: i64, to_tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: format!("demo_gototick {}", Self::get_valid_tick(to_tick)),
            tick: Self::get_valid_tick(start_tick),
        });
        self
    }

    pub fn add_spec_player(&mut self, tick: i64, player_id: impl fmt::Display) -> &mut Self {
        let action_tick = Self::get_valid_tick(tick);
        let id_str = player_id.to_string();
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_lock_to_accountid {id_str}"),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_player_by_accountid {id_str}"),
                tick: action_tick,
            });
        } else {
            self.current_sequence.actions.push(JsonAction {
                cmd: "spec_mode 1".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: format!("spec_player {id_str}"),
                tick: action_tick,
            });
        }
        self
    }

    pub fn add_focus_camera(&mut self, tick: i64, camera: &Camera) -> &mut Self {
        let action_tick = Self::get_valid_tick(tick);
        if self.game == Game::Cs2 {
            self.current_sequence.actions.push(JsonAction {
                cmd: "cl_demo_freecam 0".to_string(),
                tick: action_tick,
            });
        }
        self.current_sequence.actions.push(JsonAction {
            cmd: format!(
                "spec_goto {} {} {} {} {}",
                format_js_number(camera.x),
                format_js_number(camera.y),
                format_js_number(camera.z),
                format_js_number(camera.pitch),
                format_js_number(camera.yaw),
            ),
            tick: action_tick,
        });
        self
    }

    pub fn add_stop_playback(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: "disconnect".to_string(),
            tick: Self::get_valid_tick(tick),
        });
        self
    }

    pub fn add_pause_playback(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: "pause_playback".to_string(),
            tick: Self::get_valid_tick(tick),
        });
        self
    }

    pub fn add_exec_command(&mut self, tick: i64, cmd: impl Into<String>) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            cmd: cmd.into(),
            tick: Self::get_valid_tick(tick),
        });
        self
    }

    pub fn enable_player_voices(&mut self, tick: i64) -> &mut Self {
        let action_tick = Self::get_valid_tick(tick);
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: "voice_enable 1".to_string(),
                tick: action_tick,
            });
        } else {
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices -1".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices_h -1".to_string(),
                tick: action_tick,
            });
        }
        self
    }

    pub fn disable_player_voices(&mut self, tick: i64) -> &mut Self {
        let action_tick = Self::get_valid_tick(tick);
        if self.game == Game::Csgo {
            self.current_sequence.actions.push(JsonAction {
                cmd: "voice_enable 0".to_string(),
                tick: action_tick,
            });
        } else {
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices 0".to_string(),
                tick: action_tick,
            });
            self.current_sequence.actions.push(JsonAction {
                cmd: "tv_listen_voice_indices_h 0".to_string(),
                tick: action_tick,
            });
        }
        self
    }

    pub fn add_go_to_next_sequence(&mut self, tick: i64) -> &mut Self {
        self.current_sequence.actions.push(JsonAction {
            tick: Self::get_valid_tick(tick),
            cmd: "go_to_next_sequence".to_string(),
        });
        let finished = std::mem::take(&mut self.current_sequence);
        self.sequences.push(finished);
        self
    }

    /// Returns all finalized action sequences (including any unflushed current sequence).
    pub fn sequences_snapshot(&self) -> Vec<JsonActionSequence> {
        let mut all = self.sequences.clone();
        if !self.current_sequence.actions.is_empty() {
            all.push(self.current_sequence.clone());
        }
        all
    }

    /// Serializes all finalized action sequences to pretty-printed JSON.
    pub fn to_json_pretty(&self) -> Result<Option<String>, serde_json::Error> {
        let all = self.sequences_snapshot();
        if all.is_empty() {
            return Ok(None);
        }
        serde_json::to_string_pretty(&all).map(Some)
    }

    /// Writes `<demoPath>.json` to disk when at least one sequence exists.
    pub fn write(&mut self) -> io::Result<PathBuf> {
        if !self.current_sequence.actions.is_empty() {
            let finished = std::mem::take(&mut self.current_sequence);
            self.sequences.push(finished);
        }
        let path = PathBuf::from(&self.file_path);
        if self.sequences.is_empty() {
            return Ok(path);
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.sequences)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        fs::write(&path, content)?;
        Ok(path)
    }
}

/// Pure-Rust standard Base64 encoder (RFC 4648).
pub fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for chunk in chunks {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        out.push(TABLE[(n & 0x3f) as usize] as char);
    }
    match rem.len() {
        1 => {
            let n = (rem[0] as u32) << 16;
            out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
            out.push('=');
            out.push('=');
        }
        2 => {
            let n = ((rem[0] as u32) << 16) | ((rem[1] as u32) << 8);
            out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

/// Pure-Rust standard Base64 decoder (RFC 4648), ignoring ASCII whitespace.
pub fn base64_decode(input: &str) -> Result<Vec<u8>, String> {
    fn decode_val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' | b'-' => Some(62),
            b'/' | b'_' => Some(63),
            _ => None,
        }
    }

    let mut clean: Vec<u8> = Vec::with_capacity(input.len());
    for b in input.bytes() {
        if !b.is_ascii_whitespace() {
            clean.push(b);
        }
    }
    if clean.is_empty() {
        return Ok(Vec::new());
    }

    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    let mut i = 0;
    while i < clean.len() {
        let mut group = [0u8; 4];
        let mut count = 0usize;
        let mut pad = 0usize;
        while count < 4 && i < clean.len() {
            let ch = clean[i];
            i += 1;
            if ch == b'=' {
                pad += 1;
                group[count] = 0;
                count += 1;
            } else if let Some(v) = decode_val(ch) {
                if pad > 0 {
                    return Err("Invalid base64 padding".to_string());
                }
                group[count] = v;
                count += 1;
            } else {
                return Err(format!("Invalid base64 character: 0x{ch:02x}"));
            }
        }
        if count == 1 {
            return Err("Truncated base64 input".to_string());
        }
        let n = ((group[0] as u32) << 18)
            | ((group[1] as u32) << 12)
            | ((group[2] as u32) << 6)
            | (group[3] as u32);
        out.push(((n >> 16) & 0xff) as u8);
        if count >= 3 && pad < 2 {
            out.push(((n >> 8) & 0xff) as u8);
        }
        if count == 4 && pad == 0 {
            out.push((n & 0xff) as u8);
        }
    }
    Ok(out)
}

/// Checks whether a string is empty or contains only whitespace (matching `isBlankString`).
pub fn is_blank_string(value: &str) -> bool {
    value.trim().is_empty()
}

/// Helper to return a `Path` as a UTF-8 string lossily.
pub(crate) fn path_to_string(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}
