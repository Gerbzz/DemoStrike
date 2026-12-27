//! Wave 3A FilmStrike staged CLI assembler and timeline readback (`PROJECT.md` §5.1–§5.6).
//!
//! Produces a populated 5-video-track `.fcproj` v20 project exclusively through
//! `filmcraft-cli` staged JSONL scripts, keeping every script on disk as an audit
//! artifact. DemoStrike never serializes `.fcproj` v20 directly.
//!
//! Enforced traps:
//! - T-08: uses per-role `observed_start_tick` source-in frame offsets.
//! - T-09: disables `syncLock` on all tracks before `clip.insertFrameHoldSegment`.
//! - T-16: passes numeric zero-based track indices (`4` for V5, `3` for V4) to
//!   `graphics.template.apply`.
//! - T-19: creates a new unique output folder per assembly; never overwrites an
//!   existing `.fcproj`.
//! - T-20: passes explicit sequence names on `file.exportMedia`, uses an empty
//!   `--data-dir`, checks `offlineMedia` is empty, and saves scripts as UTF-8 without BOM.
//! - T-58: checks `graphics.fonts.used` in a fresh CLI process for missing fonts.

use crate::edit_handoff::{
    EDITOR_FRAME_RATE, EditMediaBindings, OfflineEditPlan, frame_at_ms, source_ms,
};
use crate::filmstrike_locator::sha256_file;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashSet};
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const FILMCRAFT_TICKS_PER_SECOND: i64 = 254_016_000_000;
pub const FILMCRAFT_TICKS_PER_FRAME_60: i64 = 4_233_600_000;
pub const VIDEO_FPS: u32 = EDITOR_FRAME_RATE;
pub const AUDIO_SAMPLE_RATE: u32 = 48_000;
pub const GUIDE_WIDTH: u32 = 1920;
pub const GUIDE_HEIGHT: u32 = 1080;
pub const SHORT_WIDTH: u32 = 1080;
pub const SHORT_HEIGHT: u32 = 1920;

pub const GUIDE_VIDEO_TRACKS: [&str; 5] = ["V1", "V2", "V3", "V4", "V5"];
pub const GUIDE_AUDIO_TRACKS: [&str; 3] = ["A1", "A2", "A3"];
pub const SHORT_ACTION_TRACKS: [&str; 3] = ["V1", "V2", "A1"];

pub const V2_INSET_SCALE: i64 = 30;
pub const V2_INSET_POSITION: [i64; 2] = [320, 194];
pub const V4_RADAR_POSITION: [i64; 2] = [1632, 288];
pub const AUDIO_FADE_FRAMES: i64 = 3;

pub const SHORT_BG_BLURRINESS: i64 = 60;
pub const SHORT_BG_SCALE: i64 = 178;
pub const SHORT_ACTION_SCALE: f64 = 56.25;
pub const SHORT_RADAR_POSITION: [i64; 2] = [540, 376];

/// Zero-based video track index for V5 (`G1` lower third) in 16:9 guide sequences (Trap T-16).
pub const GUIDE_TITLE_TRACK_INDEX: u32 = 4;
/// Zero-based video track index for V4 (title card) in `Short 9x16` (Trap T-16).
pub const SHORT_TITLE_TRACK_INDEX: u32 = 3;

/// Frame offset for the 4-second intro in multi-throw `Guide 16x9` sequences (§5.6).
pub const GUIDE_INTRO_FRAMES: i64 = 240;
/// Upstream FilmCraft limit for `timeline.place` `items` array (§5.6).
pub const MAX_GUIDE_THROWS: usize = 10_000;

pub const SEQUENCE_SHORT_ACTION: &str = "Short action";
pub const SEQUENCE_SHORT_9X16: &str = "Short 9x16";
pub const SEQUENCE_GUIDE_16X9: &str = "Guide 16x9";

pub const PRESET_GUIDE_16X9: &str = "YouTube 1080p Full HD";
/// Exact upstream preset name containing UTF-8 multiplication sign `×` (`U+00D7`).
pub const PRESET_SHORT_9X16: &str = "YouTube Shorts 1080\u{00D7}1920";

pub const TARGET_LOUDNESS_LUFS: f64 = -14.0;
pub const TARGET_TRUE_PEAK_DBTP: f64 = -1.0;

/// Strict duration reconciliation gate between exported MP4 and edited timeline (§1, §5.6).
pub const LONGFORM_DURATION_GATE_SECONDS: f64 = 0.05;

static ASSEMBLY_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TitleMetadata {
    /// Unknown facts remain empty strings; never guessed (§5.3).
    #[serde(default)]
    pub callout: String,
    #[serde(default)]
    pub player: String,
    #[serde(default)]
    pub team: String,
    #[serde(default)]
    pub throw_label: String,
    /// Optional provenance marker (for example `"manual"` from the review card).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

impl TitleMetadata {
    fn to_template_values(&self) -> Value {
        json!({
            "Callout": self.callout,
            "Player": self.player,
            "Team": self.team,
            "Throw": self.throw_label,
        })
    }
}

/// Deterministic 60 fps timing values derived from an `OfflineEditPlan`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ThrowAssemblyTiming {
    pub event_id: i64,
    pub project_name: String,
    pub sequence_name: String,
    pub pov_start_frame: i64,
    pub pov_uncut_duration_frames: i64,
    pub pov_source_in_frame: i64,
    pub third_start_frame: i64,
    pub third_uncut_duration_frames: i64,
    pub third_source_in_frame: i64,
    pub hold_start_frame: i64,
    pub hold_end_frame: i64,
    pub hold_frames: i64,
    pub hold_seconds: f64,
    pub release_frame: i64,
    pub detonation_frame: i64,
    pub projectile_start_frame: i64,
    pub projectile_duration_frames: i64,
    pub projectile_source_in_frame: i64,
    pub a1_setup_frame: i64,
    pub a1_setup_source_in_seconds: f64,
    pub a1_setup_duration_frames: i64,
    pub a1_release_frame: i64,
    pub a1_release_source_in_seconds: f64,
    pub a1_release_duration_frames: i64,
    pub a1_projectile_frame: i64,
    pub a1_projectile_source_in_seconds: f64,
    pub a1_projectile_duration_frames: i64,
    pub total_frames: i64,
}

fn round_seconds(value: f64) -> f64 {
    (value * 1_000_000.0).round() / 1_000_000.0
}

fn frames_to_seconds(frames: i64) -> f64 {
    round_seconds(frames as f64 / f64::from(VIDEO_FPS))
}

fn json_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn jsonl_from_commands(commands: &[Value]) -> String {
    let mut out = String::new();
    for command in commands {
        out.push_str(&serde_json::to_string(command).expect("JSON command serialization"));
        out.push('\n');
    }
    out
}

impl ThrowAssemblyTiming {
    /// Derives exact frame and audio-second coordinates for a throw edit plan (§5.2–§5.3).
    pub fn from_edit_plan(plan: &OfflineEditPlan) -> Result<Self, String> {
        if !plan.is_supported_version() {
            return Err(format!(
                "unsupported capture-edit-plan version {}",
                plan.version
            ));
        }
        if plan.editor_frame_rate != VIDEO_FPS {
            return Err(format!(
                "unsupported editor frame rate {}; expected {VIDEO_FPS}",
                plan.editor_frame_rate
            ));
        }
        let req = &plan.capture_request;
        let pov_take = req
            .takes
            .iter()
            .find(|take| take.camera_role == "player_pov")
            .ok_or("edit plan missing player_pov take")?;
        let third_take = req
            .takes
            .iter()
            .find(|take| take.camera_role == "third_person_reference")
            .ok_or("edit plan missing third_person_reference take")?;

        let hold_span = plan
            .spans
            .iter()
            .find(|span| span.camera_role == "player_pov" && span.kind == "hold")
            .ok_or("edit plan missing player_pov hold span")?;
        let third_hold = plan
            .spans
            .iter()
            .find(|span| span.camera_role == "third_person_reference" && span.kind == "hold")
            .ok_or("edit plan missing third_person_reference hold span")?;
        if hold_span.timeline_start_frame != third_hold.timeline_start_frame
            || hold_span.timeline_end_frame != third_hold.timeline_end_frame
        {
            return Err("POV and third-person hold spans are not synchronized".into());
        }

        let hold_start_frame = hold_span.timeline_start_frame;
        let hold_end_frame = hold_span.timeline_end_frame;
        let hold_frames = hold_end_frame - hold_start_frame;
        if hold_frames != plan.lineup_hold_frames || hold_frames <= 0 {
            return Err(format!(
                "hold span length {hold_frames} does not match lineup_hold_frames {}",
                plan.lineup_hold_frames
            ));
        }

        let pov_start_frame = frame_at_ms(source_ms(
            plan.timeline_origin_tick,
            pov_take.start_tick,
            req.tick_rate,
        )?)?;
        let pov_end_uncut = frame_at_ms(source_ms(
            plan.timeline_origin_tick,
            pov_take.end_tick,
            req.tick_rate,
        )?)?;
        let pov_uncut_duration_frames = pov_end_uncut - pov_start_frame;
        if pov_uncut_duration_frames <= 0 {
            return Err("POV uncut duration must be positive".into());
        }

        let third_start_frame = frame_at_ms(source_ms(
            plan.timeline_origin_tick,
            third_take.start_tick,
            req.tick_rate,
        )?)?;
        let third_end_uncut = frame_at_ms(source_ms(
            plan.timeline_origin_tick,
            third_take.end_tick,
            req.tick_rate,
        )?)?;
        let third_uncut_duration_frames = third_end_uncut - third_start_frame;
        if third_uncut_duration_frames <= 0 {
            return Err("third-person uncut duration must be positive".into());
        }

        let projectile_span = plan
            .spans
            .iter()
            .find(|span| span.camera_role == "projectile")
            .ok_or("edit plan missing projectile span")?;
        let release_frame = plan.throw_timeline_frame;
        if projectile_span.timeline_start_frame != release_frame {
            return Err("projectile span does not start on release frame".into());
        }
        let projectile_duration_frames =
            projectile_span.timeline_end_frame - projectile_span.timeline_start_frame;
        if projectile_duration_frames <= 0 {
            return Err("projectile duration must be positive".into());
        }

        let pov_source_in_frame = plan.source_in_frame_for_role("player_pov")?;
        let third_source_in_frame = plan.source_in_frame_for_role("third_person_reference")?;
        let projectile_source_in_frame = plan.source_in_frame_for_role("projectile")?;

        let a1_setup_duration_frames = hold_start_frame - pov_start_frame;
        let a1_release_duration_frames = release_frame - hold_end_frame;
        if a1_setup_duration_frames <= 0 || a1_release_duration_frames <= 0 {
            return Err("A1 setup and release audio spans must be positive".into());
        }

        let detonation_frame = plan.detonation_timeline_frame()?;
        let total_frames = plan.total_timeline_frames()?;
        let hold_seconds = round_seconds(plan.lineup_hold_ms as f64 / 1_000.0);

        Ok(Self {
            event_id: req.event_id,
            project_name: format!(
                "{}-r{}-{}-{}",
                req.map, req.round, req.utility_type, req.event_id
            ),
            sequence_name: format!("Throw {}", req.event_id),
            pov_start_frame,
            pov_uncut_duration_frames,
            pov_source_in_frame,
            third_start_frame,
            third_uncut_duration_frames,
            third_source_in_frame,
            hold_start_frame,
            hold_end_frame,
            hold_frames,
            hold_seconds,
            release_frame,
            detonation_frame,
            projectile_start_frame: release_frame,
            projectile_duration_frames,
            projectile_source_in_frame,
            a1_setup_frame: pov_start_frame,
            a1_setup_source_in_seconds: frames_to_seconds(pov_source_in_frame),
            a1_setup_duration_frames,
            a1_release_frame: hold_end_frame,
            a1_release_source_in_seconds: frames_to_seconds(
                pov_source_in_frame + a1_setup_duration_frames,
            ),
            a1_release_duration_frames,
            a1_projectile_frame: release_frame,
            a1_projectile_source_in_seconds: frames_to_seconds(projectile_source_in_frame),
            a1_projectile_duration_frames: projectile_duration_frames,
            total_frames,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage01Ids {
    pub throw_seq: u64,
    pub pov_item: u64,
    pub third_item: u64,
    pub projectile_item: u64,
    pub radar_item: u64,
    pub pov_wav_item: u64,
    pub projectile_wav_item: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage02Ids {
    pub pov_clip: u64,
    pub third_clip: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage03Ids {
    pub radar_clip: u64,
    pub a1_setup_clip: u64,
    pub a1_release_clip: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage05Ids {
    pub action_seq: u64,
    pub action_pov_clip: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage06Ids {
    pub action_a1_setup_clip: u64,
    pub action_a1_release_clip: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Stage07Ids {
    pub short_seq: u64,
    pub background_clip: u64,
    pub action_clip: u64,
    pub short_radar_clip: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ExportScriptRequest {
    pub guide_output_path: PathBuf,
    /// Explicit sequence name to export (Trap T-20 — never rely on active sequence).
    pub guide_sequence: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_output_path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_sequence: Option<String>,
}

/// Stage 01 (`01-import.jsonl`): project, 16:9 sequence (5 video / 3 audio), and 6 media imports.
pub fn build_stage_01_import(
    timing: &ThrowAssemblyTiming,
    media: &EditMediaBindings,
) -> Result<String, String> {
    let ordered = media.ordered_import_paths()?;
    let paths: Vec<String> = ordered.into_iter().map(json_path).collect();
    let commands = [
        json!({
            "id": "file.newProject",
            "params": { "name": timing.project_name }
        }),
        json!({
            "id": "file.newSequence",
            "params": {
                "name": timing.sequence_name,
                "width": GUIDE_WIDTH,
                "height": GUIDE_HEIGHT,
                "fps": VIDEO_FPS,
                "sampleRate": AUDIO_SAMPLE_RATE,
                "video": GUIDE_VIDEO_TRACKS.len(),
                "audio": GUIDE_AUDIO_TRACKS.len()
            }
        }),
        json!({
            "id": "file.import",
            "params": { "paths": paths }
        }),
    ];
    Ok(jsonl_from_commands(&commands))
}

/// Stage 01 for multi-throw projects (§5.6): one `file.newProject`, followed by a
/// `file.newSequence` and `file.import` per throw.
pub fn build_multi_throw_stage_01_import(
    project_name: &str,
    throws: &[(&ThrowAssemblyTiming, &EditMediaBindings)],
) -> Result<String, String> {
    if project_name.trim().is_empty() {
        return Err("multi-throw project name cannot be empty".into());
    }
    if throws.is_empty() || throws.len() > MAX_GUIDE_THROWS {
        return Err(format!(
            "multi-throw project requires 1..={MAX_GUIDE_THROWS} throws, got {}",
            throws.len()
        ));
    }
    let mut commands = Vec::with_capacity(1 + throws.len() * 2);
    commands.push(json!({
        "id": "file.newProject",
        "params": { "name": project_name }
    }));
    for (timing, media) in throws {
        let ordered = media.ordered_import_paths()?;
        let paths: Vec<String> = ordered.into_iter().map(json_path).collect();
        commands.push(json!({
            "id": "file.newSequence",
            "params": {
                "name": timing.sequence_name,
                "width": GUIDE_WIDTH,
                "height": GUIDE_HEIGHT,
                "fps": VIDEO_FPS,
                "sampleRate": AUDIO_SAMPLE_RATE,
                "video": GUIDE_VIDEO_TRACKS.len(),
                "audio": GUIDE_AUDIO_TRACKS.len()
            }
        }));
        commands.push(json!({
            "id": "file.import",
            "params": { "paths": paths }
        }));
    }
    Ok(jsonl_from_commands(&commands))
}

/// Stage 02 (`02-place.jsonl`): turns `syncLock: false` on ALL 8 tracks (V1–V5, A1–A3,
/// Trap T-09) and places uncut V1 POV and V2 third-person clips with observed source-in offsets.
pub fn build_stage_02_place(
    timing: &ThrowAssemblyTiming,
    ids: &Stage01Ids,
    open_sequence: bool,
) -> String {
    let mut commands = Vec::new();
    if open_sequence {
        commands.push(json!({
            "id": "sequence.open",
            "params": { "item": ids.throw_seq }
        }));
    }
    for track in GUIDE_VIDEO_TRACKS
        .into_iter()
        .chain(GUIDE_AUDIO_TRACKS.into_iter())
    {
        commands.push(json!({
            "id": "timeline.setTrack",
            "params": { "track": track, "syncLock": false }
        }));
    }
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": ids.pov_item,
            "track": "V1",
            "frame": timing.pov_start_frame,
            "sourceIn": { "frame": timing.pov_source_in_frame },
            "duration": { "frame": timing.pov_uncut_duration_frames },
            "audio": false
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": ids.third_item,
            "track": "V2",
            "frame": timing.third_start_frame,
            "sourceIn": { "frame": timing.third_source_in_frame },
            "duration": { "frame": timing.third_uncut_duration_frames },
            "audio": false
        }
    }));
    jsonl_from_commands(&commands)
}

/// Stage 03 (`03-hold.jsonl`): scales/positions V2 inset BEFORE hold, inserts synchronized
/// frame holds on V1 and V2 using `frame` + `seconds`, then places V3 projectile, continuous
/// V4 radar, and split A1 game audio around the silent lineup pause.
pub fn build_stage_03_hold(
    timing: &ThrowAssemblyTiming,
    s1: &Stage01Ids,
    s2: &Stage02Ids,
    open_sequence: bool,
) -> String {
    let mut commands = Vec::new();
    if open_sequence {
        commands.push(json!({
            "id": "sequence.open",
            "params": { "item": s1.throw_seq }
        }));
    }
    commands.push(json!({
        "id": "effects.setParam",
        "params": {
            "clip": s2.third_clip,
            "effect": "motion",
            "param": "scale",
            "value": V2_INSET_SCALE
        }
    }));
    commands.push(json!({
        "id": "effects.setParam",
        "params": {
            "clip": s2.third_clip,
            "effect": "motion",
            "param": "position",
            "value": V2_INSET_POSITION
        }
    }));
    commands.push(json!({
        "id": "clip.insertFrameHoldSegment",
        "params": {
            "clip": s2.pov_clip,
            "frame": timing.hold_start_frame,
            "seconds": timing.hold_seconds
        }
    }));
    commands.push(json!({
        "id": "clip.insertFrameHoldSegment",
        "params": {
            "clip": s2.third_clip,
            "frame": timing.hold_start_frame,
            "seconds": timing.hold_seconds
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.projectile_item,
            "track": "V3",
            "frame": timing.projectile_start_frame,
            "sourceIn": { "frame": timing.projectile_source_in_frame },
            "duration": { "frame": timing.projectile_duration_frames },
            "audio": false
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.radar_item,
            "track": "V4",
            "frame": 0,
            "audio": false
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.pov_wav_item,
            "track": "A1",
            "frame": timing.a1_setup_frame,
            "sourceIn": { "seconds": timing.a1_setup_source_in_seconds },
            "duration": { "frame": timing.a1_setup_duration_frames }
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.pov_wav_item,
            "track": "A1",
            "frame": timing.a1_release_frame,
            "sourceIn": { "seconds": timing.a1_release_source_in_seconds },
            "duration": { "frame": timing.a1_release_duration_frames }
        }
    }));
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.projectile_wav_item,
            "track": "A1",
            "frame": timing.a1_projectile_frame,
            "sourceIn": { "seconds": timing.a1_projectile_source_in_seconds },
            "duration": { "frame": timing.a1_projectile_duration_frames }
        }
    }));
    jsonl_from_commands(&commands)
}

/// Stage 04 (`04-finish.jsonl`): positions V4 radar inset, adds 3-frame `constant_power`
/// fades around A1 pause silence, applies lower-third template to numeric track `4` (V5,
/// Trap T-16), and adds timeline markers last so holds never shift them.
pub fn build_stage_04_finish(
    timing: &ThrowAssemblyTiming,
    s1: &Stage01Ids,
    s3: &Stage03Ids,
    lower_third_template: &Path,
    title: &TitleMetadata,
    open_sequence: bool,
) -> String {
    let mut commands = Vec::new();
    if open_sequence {
        commands.push(json!({
            "id": "sequence.open",
            "params": { "item": s1.throw_seq }
        }));
    }
    commands.push(json!({
        "id": "effects.setParam",
        "params": {
            "clip": s3.radar_clip,
            "effect": "motion",
            "param": "position",
            "value": V4_RADAR_POSITION
        }
    }));
    commands.push(json!({
        "id": "effects.apply",
        "params": {
            "effect": "constant_power",
            "clip": s3.a1_setup_clip,
            "edge": "out",
            "frames": AUDIO_FADE_FRAMES
        }
    }));
    commands.push(json!({
        "id": "effects.apply",
        "params": {
            "effect": "constant_power",
            "clip": s3.a1_release_clip,
            "edge": "in",
            "frames": AUDIO_FADE_FRAMES
        }
    }));
    commands.push(json!({
        "id": "graphics.template.apply",
        "params": {
            "template": json_path(lower_third_template),
            "values": title.to_template_values(),
            "frame": 0,
            "track": GUIDE_TITLE_TRACK_INDEX
        }
    }));
    commands.push(json!({
        "id": "markers.add",
        "params": { "frame": timing.hold_start_frame, "name": "Lineup pause begins" }
    }));
    commands.push(json!({
        "id": "markers.add",
        "params": { "frame": timing.hold_end_frame, "name": "Lineup pause ends" }
    }));
    commands.push(json!({
        "id": "markers.add",
        "params": { "frame": timing.release_frame, "name": "Grenade release" }
    }));
    commands.push(json!({
        "id": "markers.add",
        "params": { "frame": timing.detonation_frame, "name": "Detonation" }
    }));
    jsonl_from_commands(&commands)
}

/// Stage 05 (`05-short-action.jsonl`): creates 1920x1080 `Short action` sequence,
/// disables `syncLock` on V1, V2, A1, and places uncut POV on V1 (§5.4).
pub fn build_stage_05_short_action(timing: &ThrowAssemblyTiming, s1: &Stage01Ids) -> String {
    let mut commands = vec![json!({
        "id": "file.newSequence",
        "params": {
            "name": SEQUENCE_SHORT_ACTION,
            "width": GUIDE_WIDTH,
            "height": GUIDE_HEIGHT,
            "fps": VIDEO_FPS,
            "sampleRate": AUDIO_SAMPLE_RATE,
            "video": 2,
            "audio": 1
        }
    })];
    for track in SHORT_ACTION_TRACKS {
        commands.push(json!({
            "id": "timeline.setTrack",
            "params": { "track": track, "syncLock": false }
        }));
    }
    commands.push(json!({
        "id": "timeline.place",
        "params": {
            "item": s1.pov_item,
            "track": "V1",
            "frame": timing.pov_start_frame,
            "sourceIn": { "frame": timing.pov_source_in_frame },
            "duration": { "frame": timing.pov_uncut_duration_frames },
            "audio": false
        }
    }));
    jsonl_from_commands(&commands)
}

/// Stage 06 (`06-short-hold.jsonl`): opens `Short action`, inserts the lineup frame hold
/// on V1, places V2 projectile at release, and places the three split A1 audio clips (§5.4).
pub fn build_stage_06_short_hold(
    timing: &ThrowAssemblyTiming,
    s1: &Stage01Ids,
    s5: &Stage05Ids,
) -> String {
    let commands = [
        json!({
            "id": "sequence.open",
            "params": { "item": s5.action_seq }
        }),
        json!({
            "id": "clip.insertFrameHoldSegment",
            "params": {
                "clip": s5.action_pov_clip,
                "frame": timing.hold_start_frame,
                "seconds": timing.hold_seconds
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s1.projectile_item,
                "track": "V2",
                "frame": timing.projectile_start_frame,
                "sourceIn": { "frame": timing.projectile_source_in_frame },
                "duration": { "frame": timing.projectile_duration_frames },
                "audio": false
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s1.pov_wav_item,
                "track": "A1",
                "frame": timing.a1_setup_frame,
                "sourceIn": { "seconds": timing.a1_setup_source_in_seconds },
                "duration": { "frame": timing.a1_setup_duration_frames }
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s1.pov_wav_item,
                "track": "A1",
                "frame": timing.a1_release_frame,
                "sourceIn": { "seconds": timing.a1_release_source_in_seconds },
                "duration": { "frame": timing.a1_release_duration_frames }
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s1.projectile_wav_item,
                "track": "A1",
                "frame": timing.a1_projectile_frame,
                "sourceIn": { "seconds": timing.a1_projectile_source_in_seconds },
                "duration": { "frame": timing.a1_projectile_duration_frames }
            }
        }),
    ];
    jsonl_from_commands(&commands)
}

/// Stage 07 (`07-short-stack.jsonl`): creates 1080x1920 `Short 9x16` and nests `Short action`
/// on V1 (blurred background, no audio) and V2+A1 (sharp foreground with audio), plus V3 radar.
pub fn build_stage_07_short_stack(s1: &Stage01Ids, s5: &Stage05Ids) -> String {
    let commands = [
        json!({
            "id": "file.newSequence",
            "params": {
                "name": SEQUENCE_SHORT_9X16,
                "width": SHORT_WIDTH,
                "height": SHORT_HEIGHT,
                "fps": VIDEO_FPS,
                "sampleRate": AUDIO_SAMPLE_RATE,
                "video": 4,
                "audio": 1
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s5.action_seq,
                "track": "V1",
                "frame": 0,
                "audio": false
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s5.action_seq,
                "track": "V2",
                "audioTrack": "A1",
                "frame": 0
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "item": s1.radar_item,
                "track": "V3",
                "frame": 0,
                "audio": false
            }
        }),
    ];
    jsonl_from_commands(&commands)
}

/// Stage 08 (`08-short-finish.jsonl`): applies 3-frame audio fades inside `Short action`,
/// then opens `Short 9x16` to blur/scale V1 (`178`), explicitly scale V2 (`56.25`),
/// position V3 radar (`[540, 376]`), and apply the 9:16 title to numeric track `3` (V4, Trap T-16).
pub fn build_stage_08_short_finish(
    s5: &Stage05Ids,
    s6: &Stage06Ids,
    s7: &Stage07Ids,
    short_title_template: &Path,
    title: &TitleMetadata,
) -> String {
    let commands = [
        json!({
            "id": "sequence.open",
            "params": { "item": s5.action_seq }
        }),
        json!({
            "id": "effects.apply",
            "params": {
                "effect": "constant_power",
                "clip": s6.action_a1_setup_clip,
                "edge": "out",
                "frames": AUDIO_FADE_FRAMES
            }
        }),
        json!({
            "id": "effects.apply",
            "params": {
                "effect": "constant_power",
                "clip": s6.action_a1_release_clip,
                "edge": "in",
                "frames": AUDIO_FADE_FRAMES
            }
        }),
        json!({
            "id": "sequence.open",
            "params": { "item": s7.short_seq }
        }),
        json!({
            "id": "effects.apply",
            "params": {
                "effect": "gaussian_blur",
                "clips": [s7.background_clip]
            }
        }),
        json!({
            "id": "effects.setParam",
            "params": {
                "clip": s7.background_clip,
                "effect": "gaussian_blur",
                "param": "blurriness",
                "value": SHORT_BG_BLURRINESS
            }
        }),
        json!({
            "id": "effects.setParam",
            "params": {
                "clip": s7.background_clip,
                "effect": "motion",
                "param": "scale",
                "value": SHORT_BG_SCALE
            }
        }),
        json!({
            "id": "effects.setParam",
            "params": {
                "clip": s7.action_clip,
                "effect": "motion",
                "param": "scale",
                "value": SHORT_ACTION_SCALE
            }
        }),
        json!({
            "id": "effects.setParam",
            "params": {
                "clip": s7.short_radar_clip,
                "effect": "motion",
                "param": "position",
                "value": SHORT_RADAR_POSITION
            }
        }),
        json!({
            "id": "graphics.template.apply",
            "params": {
                "template": json_path(short_title_template),
                "values": title.to_template_values(),
                "frame": 0,
                "track": SHORT_TITLE_TRACK_INDEX
            }
        }),
    ];
    jsonl_from_commands(&commands)
}

/// Stage 09 (`09-export.jsonl`): exports 16:9 guide with explicit `-14.0 LUFS / -1.0 dBTP`
/// loudness settings and optional 9:16 Short with `YouTube Shorts 1080×1920` (UTF-8 `×`, no BOM),
/// always naming each sequence explicitly (Trap T-20).
pub fn build_stage_09_export(request: &ExportScriptRequest) -> Result<String, String> {
    if request.guide_sequence.trim().is_empty() {
        return Err("16:9 export requires an explicit sequence name (Trap T-20)".into());
    }
    if request.guide_output_path.as_os_str().is_empty() {
        return Err("16:9 export output path cannot be empty".into());
    }
    let mut commands = vec![json!({
        "id": "file.exportMedia",
        "params": {
            "path": json_path(&request.guide_output_path),
            "sequence": request.guide_sequence,
            "preset": PRESET_GUIDE_16X9,
            "settings": {
                "effects": {
                    "loudness": {
                        "enabled": true,
                        "targetLufs": TARGET_LOUDNESS_LUFS,
                        "truePeakDbtp": TARGET_TRUE_PEAK_DBTP
                    }
                }
            },
            "range": "entire"
        }
    })];
    if let Some(short_path) = &request.short_output_path {
        let short_seq = request
            .short_sequence
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .ok_or("9:16 export requires an explicit sequence name (Trap T-20)")?;
        if short_path.as_os_str().is_empty() {
            return Err("9:16 export output path cannot be empty".into());
        }
        commands.push(json!({
            "id": "file.exportMedia",
            "params": {
                "path": json_path(short_path),
                "sequence": short_seq,
                "preset": PRESET_SHORT_9X16,
                "range": "entire"
            }
        }));
    }
    Ok(jsonl_from_commands(&commands))
}

/// Multi-throw `Guide 16x9` nesting script (§5.6): creates `Guide 16x9` and places all
/// `Throw <event_id>` sequences back to back starting at `frame: 240` (after the 4 s intro).
pub fn build_guide_16x9_nest_script(throw_sequence_items: &[u64]) -> Result<String, String> {
    if throw_sequence_items.is_empty() {
        return Err("Guide 16x9 requires at least one throw sequence item ID".into());
    }
    if throw_sequence_items.len() > MAX_GUIDE_THROWS {
        return Err(format!(
            "Guide 16x9 supports at most {MAX_GUIDE_THROWS} throw items, got {}",
            throw_sequence_items.len()
        ));
    }
    let commands = [
        json!({
            "id": "file.newSequence",
            "params": {
                "name": SEQUENCE_GUIDE_16X9,
                "width": GUIDE_WIDTH,
                "height": GUIDE_HEIGHT,
                "fps": VIDEO_FPS,
                "sampleRate": AUDIO_SAMPLE_RATE,
                "video": 2,
                "audio": 2
            }
        }),
        json!({
            "id": "timeline.place",
            "params": {
                "items": throw_sequence_items,
                "track": "V1",
                "audioTrack": "A1",
                "frame": GUIDE_INTRO_FRAMES
            }
        }),
    ];
    Ok(jsonl_from_commands(&commands))
}

/// Builds `filmcraft-cli` command arguments with an explicit empty `--data-dir` (Trap T-20).
pub fn build_cli_run_args(
    empty_data_dir: &Path,
    script_path: &Path,
    project_path: &Path,
    is_initial_create: bool,
    save: bool,
) -> Vec<OsString> {
    let mut args = vec![
        OsString::from("--data-dir"),
        empty_data_dir.as_os_str().to_os_string(),
        OsString::from("run"),
        script_path.as_os_str().to_os_string(),
    ];
    if is_initial_create {
        args.push(OsString::from("--save-as"));
        args.push(project_path.as_os_str().to_os_string());
    } else {
        args.push(OsString::from("--project"));
        args.push(project_path.as_os_str().to_os_string());
        if save {
            args.push(OsString::from("--save"));
        }
    }
    args
}

/// Builds `filmcraft-cli` inspect arguments with an explicit empty `--data-dir`.
pub fn build_cli_inspect_args(
    empty_data_dir: &Path,
    project_path: &Path,
    target: &str,
) -> Vec<OsString> {
    vec![
        OsString::from("--data-dir"),
        empty_data_dir.as_os_str().to_os_string(),
        OsString::from("inspect"),
        OsString::from(target),
        OsString::from("--project"),
        project_path.as_os_str().to_os_string(),
    ]
}

fn sanitize_slug(slug: &str) -> String {
    let mut clean: String = slug
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect();
    while clean.contains("--") {
        clean = clean.replace("--", "-");
    }
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() {
        "assembly".into()
    } else {
        trimmed.to_string()
    }
}

/// Creates a brand-new unique assembly folder using atomic `fs::create_dir` (Trap T-19).
/// Never overwrites or reuses an existing `.fcproj` directory.
pub fn create_unique_assembly_dir(parent: &Path, slug: &str) -> Result<PathBuf, String> {
    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "cannot create assembly parent directory {}: {error}",
            parent.display()
        )
    })?;
    let safe_slug = sanitize_slug(slug);
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_millis();
    for _ in 0..10_000 {
        let seq = ASSEMBLY_DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!("{safe_slug}-{now_ms}-{seq:04}"));
        match fs::create_dir(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "cannot create unique assembly folder {}: {error}",
                    candidate.display()
                ));
            }
        }
    }
    Err("could not allocate a unique assembly directory without collision".into())
}

/// Writes a `.jsonl` audit script as UTF-8 without a BOM using `create_new(true)`.
pub fn write_utf8_nobom_noclobber(path: &Path, content: &str) -> Result<(), String> {
    let bytes = content.as_bytes();
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(format!(
            "refusing to write UTF-8 BOM to script {}",
            path.display()
        ));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("cannot create script {}: {error}", path.display()))?;
    file.write_all(bytes)
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("cannot finish writing script {}: {error}", path.display()))
}

fn collect_offline_media(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::Array(items)) = map.get("offlineMedia") {
                for item in items {
                    found.push(match item {
                        Value::String(s) => s.clone(),
                        other => other.to_string(),
                    });
                }
            }
            for child in map.values() {
                collect_offline_media(child, found);
            }
        }
        Value::Array(items) => {
            for child in items {
                collect_offline_media(child, found);
            }
        }
        _ => {}
    }
}

/// Verifies that no `offlineMedia` array in `filmcraft-cli` JSON output is non-empty (Trap T-20).
pub fn check_cli_output_offline_media(output_json: &Value) -> Result<(), String> {
    let mut offline = Vec::new();
    collect_offline_media(output_json, &mut offline);
    if !offline.is_empty() {
        return Err(format!(
            "filmcraft-cli reported offline media (Trap T-20): {}",
            offline.join(", ")
        ));
    }
    Ok(())
}

/// Verifies `graphics.fonts.used` output from a fresh CLI process has no missing fonts (Trap T-58).
///
/// Supports both `filmcraft-cli exec graphics.fonts.used` top-level JSON arrays
/// (`[{"family": "Inter", "style": "Bold", "missing": false, "uses": 9}]`) and
/// object wrappers (`{"missingFonts": [...], "fonts": [...]}`).
pub fn check_missing_fonts(fonts_used_json: &Value) -> Result<(), String> {
    fn collect_from_font_entries(entries: &[Value], missing: &mut Vec<String>) {
        for item in entries {
            if let Some(name) = item.as_str() {
                missing.push(name.to_string());
                continue;
            }
            let is_missing = item
                .get("missing")
                .and_then(Value::as_bool)
                .unwrap_or(false)
                || item
                    .get("available")
                    .and_then(Value::as_bool)
                    .map(|available| !available)
                    .unwrap_or(false);
            if is_missing {
                let family = item
                    .get("family")
                    .or_else(|| item.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or("<unknown-font>");
                let label = match item
                    .get("style")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    Some(style) => format!("{family} ({style})"),
                    None => family.to_string(),
                };
                missing.push(label);
            }
        }
    }

    let mut missing = Vec::new();
    if let Some(arr) = fonts_used_json.as_array() {
        collect_from_font_entries(arr, &mut missing);
    } else {
        if let Some(arr) = fonts_used_json
            .get("missingFonts")
            .and_then(Value::as_array)
        {
            for item in arr {
                missing.push(match item {
                    Value::String(name) => name.clone(),
                    other => other.to_string(),
                });
            }
        }
        if let Some(arr) = fonts_used_json.get("fonts").and_then(Value::as_array) {
            collect_from_font_entries(arr, &mut missing);
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "missing template font(s) in fresh process (Trap T-58): {}",
            missing.join(", ")
        ));
    }
    Ok(())
}

fn value_as_i64(value: &Value, keys: &[&str]) -> Option<i64> {
    for key in keys {
        if let Some(raw) = value.get(*key) {
            if let Some(n) = raw.as_i64() {
                return Some(n);
            }
            if let Some(n) = raw.get("frame").and_then(Value::as_i64) {
                return Some(n);
            }
        }
    }
    None
}

fn value_as_u64(value: &Value, keys: &[&str]) -> Option<u64> {
    for key in keys {
        if let Some(n) = value.get(*key).and_then(Value::as_u64) {
            return Some(n);
        }
    }
    None
}

fn find_track_clips<'a>(inspect_json: &'a Value, track_name: &str) -> Option<&'a Vec<Value>> {
    let root = inspect_json.get("sequence").unwrap_or(inspect_json);
    if let Some(tracks) = root.get("tracks").and_then(Value::as_array) {
        for track in tracks {
            let name = track
                .get("name")
                .or_else(|| track.get("id"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if name.eq_ignore_ascii_case(track_name) {
                return track
                    .get("clips")
                    .or_else(|| track.get("items"))
                    .and_then(Value::as_array);
            }
        }
    }
    if let Some(rest) = track_name
        .strip_prefix('V')
        .or_else(|| track_name.strip_prefix('v'))
        && let Ok(one_based) = rest.parse::<usize>()
        && one_based >= 1
        && let Some(video_tracks) = root
            .get("videoTracks")
            .or_else(|| root.get("video"))
            .and_then(Value::as_array)
        && let Some(track) = video_tracks.get(one_based - 1)
    {
        return track
            .get("clips")
            .or_else(|| track.get("items"))
            .and_then(Value::as_array);
    }
    if let Some(rest) = track_name
        .strip_prefix('A')
        .or_else(|| track_name.strip_prefix('a'))
        && let Ok(one_based) = rest.parse::<usize>()
        && one_based >= 1
        && let Some(audio_tracks) = root
            .get("audioTracks")
            .or_else(|| root.get("audio"))
            .and_then(Value::as_array)
        && let Some(track) = audio_tracks.get(one_based - 1)
    {
        return track
            .get("clips")
            .or_else(|| track.get("items"))
            .and_then(Value::as_array);
    }
    None
}

/// Verifies from `sequence.inspect` JSON that V1 and V2 holds match `expected_hold_frames`
/// (exact 72 frames for 1200 ms, Trap T-09) and V3 release aligns within 1 frame.
pub fn verify_hold_alignment_from_inspect(
    inspect_json: &Value,
    expected_hold_frames: i64,
    expected_hold_start_frame: i64,
    expected_release_frame: i64,
) -> Result<(), String> {
    for track_name in ["V1", "V2"] {
        let clips = find_track_clips(inspect_json, track_name)
            .ok_or_else(|| format!("inspect output missing {track_name} clips"))?;
        let hold_clip = clips
            .iter()
            .find(|clip| {
                clip.get("isFrameHold")
                    .or_else(|| clip.get("frameHold"))
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                    || value_as_i64(clip, &["startFrame", "start"])
                        == Some(expected_hold_start_frame)
            })
            .ok_or_else(|| {
                format!("{track_name} missing hold segment at frame {expected_hold_start_frame}")
            })?;
        let duration = value_as_i64(hold_clip, &["durationFrames", "duration"])
            .ok_or_else(|| format!("{track_name} hold segment missing duration"))?;
        if duration != expected_hold_frames {
            return Err(format!(
                "{track_name} hold duration is {duration} frames, expected {expected_hold_frames} (Trap T-09 syncLock ripple?)"
            ));
        }
    }
    let v3_clips = find_track_clips(inspect_json, "V3")
        .ok_or_else(|| "inspect output missing V3 clips".to_string())?;
    let projectile = v3_clips
        .first()
        .ok_or_else(|| "V3 has no projectile clip".to_string())?;
    let proj_start = value_as_i64(projectile, &["startFrame", "start"])
        .ok_or_else(|| "V3 projectile clip missing startFrame".to_string())?;
    if (proj_start - expected_release_frame).abs() > 1 {
        return Err(format!(
            "V3 projectile starts at frame {proj_start}, expected {expected_release_frame} (±1)"
        ));
    }
    Ok(())
}

/// Mapping saved at assembly time tying a `Throw <event_id>` sequence item ID to its event (§5.6).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThrowSequenceBinding {
    pub item_id: u64,
    pub event_id: i64,
    pub sequence_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LongformCard {
    pub start_frame: i64,
    pub end_frame: i64,
    pub start_seconds: f64,
    pub duration_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LongformCards {
    pub intro: LongformCard,
    pub outro: LongformCard,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LongformEventTiming {
    pub event_id: i64,
    pub item_id: u64,
    pub sequence_name: String,
    pub start_frame: i64,
    pub end_frame: i64,
    pub start_seconds: f64,
    pub duration_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GuideTimelineReadback {
    pub sequence_name: String,
    pub fps: u32,
    pub total_frames: i64,
    pub total_seconds: f64,
    pub cards: LongformCards,
    pub events: Vec<LongformEventTiming>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LongformPlayer {
    pub display_name: String,
    pub steamid64: String,
    pub team_at_match_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LongformMap {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LongformMatch {
    pub match_id: i64,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_number: Option<u32>,
    pub demo_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LongformOutput {
    pub path: PathBuf,
    pub sha256: String,
    pub duration_seconds: f64,
    pub timeline_duration_seconds: f64,
    pub drift_seconds: f64,
}

/// Website deep-link manifest read back from the saved `Guide 16x9` timeline (§5.6).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LongformProject {
    pub version: u32,
    pub sequence_name: String,
    pub fps: u32,
    pub total_frames: i64,
    pub player: LongformPlayer,
    pub map: LongformMap,
    #[serde(rename = "match")]
    pub match_info: LongformMatch,
    pub cards: LongformCards,
    pub events: Vec<LongformEventTiming>,
    pub output: LongformOutput,
}

/// Reads back `Guide 16x9` throw start/end timings from `sequence.inspect` JSON (§5.6).
///
/// Rules enforced:
/// - Matches clips by saved `item_id` (cross-checking `sequence_name` when present).
/// - Intro = `0..first_throw.start_frame`; each throw lasts until the next throw starts
///   (counting gaps/inserts); outro = `last_throw.end_frame..total_frames`.
/// - Adjacent pieces of the same throw (from a cut) merge and count once.
/// - Non-adjacent repeated throws are refused because the website exporter rejects repeats.
pub fn parse_guide_timeline_from_inspect(
    inspect_json: &Value,
    bindings: &[ThrowSequenceBinding],
) -> Result<GuideTimelineReadback, String> {
    if bindings.is_empty() {
        return Err("timeline readback requires at least one ThrowSequenceBinding".into());
    }
    let by_item: BTreeMap<u64, &ThrowSequenceBinding> = bindings
        .iter()
        .map(|binding| (binding.item_id, binding))
        .collect();

    let root = inspect_json.get("sequence").unwrap_or(inspect_json);
    let sequence_name = root
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(SEQUENCE_GUIDE_16X9)
        .to_string();

    let v1_clips = find_track_clips(inspect_json, "V1")
        .ok_or("Guide 16x9 inspect output missing V1 track clips")?;

    let mut raw_clips = Vec::new();
    for clip in v1_clips {
        let Some(item_id) = value_as_u64(clip, &["sourceItem", "itemId", "item", "sourceItemId"])
        else {
            continue;
        };
        let Some(binding) = by_item.get(&item_id).copied() else {
            continue;
        };
        if let Some(clip_name) = clip
            .get("sourceName")
            .or_else(|| clip.get("sequenceName"))
            .and_then(Value::as_str)
            && !clip_name.is_empty()
            && clip_name != binding.sequence_name
        {
            return Err(format!(
                "Guide 16x9 item {} name mismatch: inspect reported '{}', expected '{}'",
                item_id, clip_name, binding.sequence_name
            ));
        }
        let start_frame = value_as_i64(clip, &["startFrame", "start"])
            .ok_or_else(|| format!("Guide 16x9 clip for item {item_id} missing start frame"))?;
        let duration_frames = value_as_i64(clip, &["durationFrames", "duration"])
            .ok_or_else(|| format!("Guide 16x9 clip for item {item_id} missing duration"))?;
        if start_frame < 0 || duration_frames <= 0 {
            return Err(format!(
                "Guide 16x9 clip for item {item_id} has invalid range ({start_frame}..+{duration_frames})"
            ));
        }
        raw_clips.push((binding, start_frame, start_frame + duration_frames));
    }

    if raw_clips.is_empty() {
        return Err("Guide 16x9 V1 contains no bound throw clips".into());
    }
    raw_clips.sort_by_key(|(_, start, _)| *start);

    // Merge adjacent split pieces of the same throw; refuse non-adjacent repeats (§5.6 step 4).
    let mut merged: Vec<(&ThrowSequenceBinding, i64, i64)> = Vec::new();
    let mut seen_events: HashSet<i64> = HashSet::new();
    for (binding, start, end) in raw_clips {
        if let Some(last) = merged.last_mut()
            && last.0.event_id == binding.event_id
        {
            last.2 = last.2.max(end);
            continue;
        }
        if !seen_events.insert(binding.event_id) {
            return Err(format!(
                "duplicate non-adjacent throw event {} in Guide 16x9; website exporter rejects repeats (§5.6)",
                binding.event_id
            ));
        }
        merged.push((binding, start, end));
    }

    let last_clip_end = merged.last().map(|(_, _, end)| *end).unwrap_or(0);
    let total_frames = value_as_i64(root, &["durationFrames", "totalFrames", "duration"])
        .unwrap_or(last_clip_end)
        .max(last_clip_end);

    let intro_end = merged[0].1;
    let intro = LongformCard {
        start_frame: 0,
        end_frame: intro_end,
        start_seconds: 0.0,
        duration_seconds: frames_to_seconds(intro_end),
    };

    let mut events = Vec::with_capacity(merged.len());
    for idx in 0..merged.len() {
        let (binding, start_frame, own_end_frame) = merged[idx];
        let end_frame = if idx + 1 < merged.len() {
            merged[idx + 1].1
        } else {
            own_end_frame
        };
        if end_frame <= start_frame {
            return Err(format!(
                "overlapping or zero-length throw {} in Guide 16x9",
                binding.event_id
            ));
        }
        events.push(LongformEventTiming {
            event_id: binding.event_id,
            item_id: binding.item_id,
            sequence_name: binding.sequence_name.clone(),
            start_frame,
            end_frame,
            start_seconds: frames_to_seconds(start_frame),
            duration_seconds: frames_to_seconds(end_frame - start_frame),
        });
    }

    let outro_start = events.last().map(|event| event.end_frame).unwrap_or(0);
    let outro = LongformCard {
        start_frame: outro_start,
        end_frame: total_frames,
        start_seconds: frames_to_seconds(outro_start),
        duration_seconds: frames_to_seconds(total_frames - outro_start),
    };

    Ok(GuideTimelineReadback {
        sequence_name,
        fps: VIDEO_FPS,
        total_frames,
        total_seconds: frames_to_seconds(total_frames),
        cards: LongformCards { intro, outro },
        events,
    })
}

/// Builds a SHA-256-bound `LongformProject` (`longform-project.json`) from `sequence.inspect`
/// readback and the final exported MP4, enforcing the `<= 0.05 s` duration gate (§5.6).
pub fn build_longform_project(
    inspect_json: &Value,
    bindings: &[ThrowSequenceBinding],
    player: LongformPlayer,
    map: LongformMap,
    match_info: LongformMatch,
    output_mp4: &Path,
    measured_mp4_duration_seconds: f64,
) -> Result<LongformProject, String> {
    if !measured_mp4_duration_seconds.is_finite() || measured_mp4_duration_seconds <= 0.0 {
        return Err("measured MP4 duration must be positive and finite".into());
    }
    let readback = parse_guide_timeline_from_inspect(inspect_json, bindings)?;
    let drift_seconds =
        round_seconds((measured_mp4_duration_seconds - readback.total_seconds).abs());
    if drift_seconds > LONGFORM_DURATION_GATE_SECONDS {
        return Err(format!(
            "exported MP4 duration {:.3}s differs from edited timeline {:.3}s by {:.3}s (gate <= {:.2}s)",
            measured_mp4_duration_seconds,
            readback.total_seconds,
            drift_seconds,
            LONGFORM_DURATION_GATE_SECONDS
        ));
    }
    let sha256 = sha256_file(output_mp4)?;
    Ok(LongformProject {
        version: 1,
        sequence_name: readback.sequence_name,
        fps: readback.fps,
        total_frames: readback.total_frames,
        player,
        map,
        match_info,
        cards: readback.cards,
        events: readback.events,
        output: LongformOutput {
            path: output_mp4.to_path_buf(),
            sha256,
            duration_seconds: round_seconds(measured_mp4_duration_seconds),
            timeline_duration_seconds: readback.total_seconds,
            drift_seconds,
        },
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleThrowRequest {
    pub plan: OfflineEditPlan,
    pub output_parent_dir: PathBuf,
    pub lower_third_template: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title_template: Option<PathBuf>,
    #[serde(default)]
    pub title: TitleMetadata,
    pub build_short: bool,
    pub run_export: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledProject {
    pub assembly_dir: PathBuf,
    pub project_path: PathBuf,
    pub audit_scripts: Vec<PathBuf>,
    pub throw_sequence_name: String,
    pub throw_sequence_item_id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_sequence_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide_mp4: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_mp4: Option<PathBuf>,
}

fn run_filmcraft_cli(cli_exe: &Path, args: &[OsString]) -> Result<Value, String> {
    let output = Command::new(cli_exe)
        .args(args)
        .output()
        .map_err(|error| format!("failed to run {}: {error}", cli_exe.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "filmcraft-cli exited with {}: {} {}",
            output.status,
            stderr.trim(),
            stdout.trim()
        ));
    }
    parse_cli_output(&output.stdout)
}

/// Inspect emits one (possibly pretty-printed) document. Run emits a JSON
/// document per script command, including commands before a failure.
fn parse_cli_output(stdout: &[u8]) -> Result<Value, String> {
    let mut last = None;
    for reply in serde_json::Deserializer::from_slice(stdout).into_iter::<Value>() {
        let reply = reply.map_err(|e| format!("invalid filmcraft-cli JSON: {e}"))?;
        check_cli_output_offline_media(&reply)?;
        if reply["ok"] == false
            || reply["result"]["errors"]
                .as_array()
                .is_some_and(|errors| !errors.is_empty())
        {
            return Err(format!("filmcraft-cli command failed: {reply}"));
        }
        last = Some(reply);
    }
    last.ok_or_else(|| "filmcraft-cli returned no results".into())
}

fn find_item_id_by_name(project_inspect: &Value, expected_name: &str) -> Result<u64, String> {
    fn search_entries(entries: &[Value], expected_name: &str) -> Option<u64> {
        for item in entries {
            let name = item.get("name").and_then(Value::as_str).unwrap_or("");
            let path_name = item
                .get("path")
                .and_then(Value::as_str)
                .and_then(|p| Path::new(p).file_name())
                .and_then(|f| f.to_str())
                .unwrap_or("");
            if (name == expected_name
                || path_name == expected_name
                || name.eq_ignore_ascii_case(expected_name)
                || path_name.eq_ignore_ascii_case(expected_name))
                && let Some(id) = value_as_u64(item, &["item", "id", "itemId"])
            {
                return Some(id);
            }
            if let Some(children) = item.get("children").and_then(Value::as_array)
                && let Some(found) = search_entries(children, expected_name)
            {
                return Some(found);
            }
        }
        None
    }

    if let Some(children) = project_inspect
        .get("root")
        .and_then(|root| root.get("children"))
        .and_then(Value::as_array)
    {
        if let Some(id) = search_entries(children, expected_name) {
            return Ok(id);
        }
        return Err(format!(
            "project inspect JSON missing item '{expected_name}'"
        ));
    }

    let items = project_inspect
        .get("items")
        .or_else(|| project_inspect.get("project").and_then(|p| p.get("items")))
        .and_then(Value::as_array)
        .ok_or("project inspect JSON missing 'root.children' or 'items' array")?;
    if let Some(id) = search_entries(items, expected_name) {
        return Ok(id);
    }
    Err(format!(
        "project inspect JSON missing item '{expected_name}'"
    ))
}

fn find_clip_id_on_track(
    sequence_inspect: &Value,
    track_name: &str,
    expected_start_frame: i64,
) -> Result<u64, String> {
    let clips = find_track_clips(sequence_inspect, track_name)
        .ok_or_else(|| format!("sequence inspect missing track {track_name}"))?;
    for clip in clips {
        if value_as_i64(clip, &["startFrame", "start"]) == Some(expected_start_frame)
            && let Some(id) = value_as_u64(clip, &["clip", "id", "clipId"])
        {
            return Ok(id);
        }
    }
    Err(format!(
        "sequence inspect missing clip on {track_name} at frame {expected_start_frame}"
    ))
}

fn file_name_str(path: &Path) -> Result<&str, String> {
    path.file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("invalid filename in path {}", path.display()))
}

/// HLAE uses video.mp4 and audio.wav in several take directories. The
/// FilmCraft project listing can contain only basenames, so duplicate names
/// would silently select the first camera or audio track twice.
fn unambiguous_media(
    media: &EditMediaBindings,
    assembly_dir: &Path,
) -> Result<EditMediaBindings, String> {
    let paths = media.ordered_import_paths()?;
    let mut names = HashSet::new();
    let mut collision = false;
    for path in paths {
        if !path.is_file() {
            return Err(format!("missing assembly media: {}", path.display()));
        }
        collision |= !names.insert(file_name_str(path)?.to_lowercase());
    }
    if !collision {
        return Ok(media.clone());
    }
    let dir = assembly_dir.join("media");
    fs::create_dir(&dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let link = |source: &Path, label: &str| -> Result<Option<PathBuf>, String> {
        let mut dest = dir.join(label);
        if let Some(extension) = source.extension() {
            dest.set_extension(extension);
        }
        if fs::hard_link(source, &dest).is_err() {
            fs::copy(source, &dest)
                .map_err(|e| format!("cannot stage {}: {e}", source.display()))?;
        }
        Ok(Some(dest))
    };
    Ok(EditMediaBindings {
        pov: link(paths[0], "pov")?,
        third: link(paths[1], "third")?,
        projectile: link(paths[2], "projectile")?,
        radar_pip: link(paths[3], "radar_pip")?,
        pov_wav: link(paths[4], "pov_audio")?,
        projectile_wav: link(paths[5], "projectile_audio")?,
    })
}

/// Runs the full staged `filmcraft-cli` assembly (stages 01–04, optional 05–08 Short,
/// optional 09 export) inside a brand-new unique folder, preserving every `.jsonl` script.
pub fn assemble_throw_project(
    cli_exe: &Path,
    request: &AssembleThrowRequest,
) -> Result<AssembledProject, String> {
    let timing = ThrowAssemblyTiming::from_edit_plan(&request.plan)?;
    let media = request
        .plan
        .media_bindings
        .as_ref()
        .ok_or("capture-edit-plan v3 is missing mediaBindings for assembly")?;
    media.validate_complete()?;
    if request.build_short && request.short_title_template.is_none() {
        return Err("short_title_template is required when build_short is true".into());
    }

    let assembly_dir =
        create_unique_assembly_dir(&request.output_parent_dir, &timing.project_name)?;
    let staged_media = unambiguous_media(media, &assembly_dir)?;
    let media = &staged_media;
    let empty_data_dir = assembly_dir.join("cli-data-dir");
    fs::create_dir(&empty_data_dir).map_err(|error| {
        format!(
            "cannot create empty CLI data-dir {}: {error}",
            empty_data_dir.display()
        )
    })?;
    let project_path = assembly_dir.join("project.fcproj");
    if project_path.exists() {
        return Err(format!(
            "refusing to overwrite existing project {} (Trap T-19)",
            project_path.display()
        ));
    }

    let mut audit_scripts = Vec::new();

    // Stage 01: import
    let s01_path = assembly_dir.join("01-import.jsonl");
    write_utf8_nobom_noclobber(&s01_path, &build_stage_01_import(&timing, media)?)?;
    audit_scripts.push(s01_path.clone());
    run_filmcraft_cli(
        cli_exe,
        &build_cli_run_args(&empty_data_dir, &s01_path, &project_path, true, true),
    )?;
    let proj_inspect = run_filmcraft_cli(
        cli_exe,
        &build_cli_inspect_args(&empty_data_dir, &project_path, "project"),
    )?;
    let s1 = Stage01Ids {
        throw_seq: find_item_id_by_name(&proj_inspect, &timing.sequence_name)?,
        pov_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.pov.as_deref().unwrap())?,
        )?,
        third_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.third.as_deref().unwrap())?,
        )?,
        projectile_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.projectile.as_deref().unwrap())?,
        )?,
        radar_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.radar_pip.as_deref().unwrap())?,
        )?,
        pov_wav_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.pov_wav.as_deref().unwrap())?,
        )?,
        projectile_wav_item: find_item_id_by_name(
            &proj_inspect,
            file_name_str(media.projectile_wav.as_deref().unwrap())?,
        )?,
    };

    // Stage 02: syncLock=false + place V1/V2
    let s02_path = assembly_dir.join("02-place.jsonl");
    write_utf8_nobom_noclobber(&s02_path, &build_stage_02_place(&timing, &s1, false))?;
    audit_scripts.push(s02_path.clone());
    run_filmcraft_cli(
        cli_exe,
        &build_cli_run_args(&empty_data_dir, &s02_path, &project_path, false, true),
    )?;
    let seq_inspect_02 = run_filmcraft_cli(
        cli_exe,
        &build_cli_inspect_args(&empty_data_dir, &project_path, "sequence"),
    )?;
    let s2 = Stage02Ids {
        pov_clip: find_clip_id_on_track(&seq_inspect_02, "V1", timing.pov_start_frame)?,
        third_clip: find_clip_id_on_track(&seq_inspect_02, "V2", timing.third_start_frame)?,
    };

    // Stage 03: inset + hold + V3/V4/A1
    let s03_path = assembly_dir.join("03-hold.jsonl");
    write_utf8_nobom_noclobber(&s03_path, &build_stage_03_hold(&timing, &s1, &s2, false))?;
    audit_scripts.push(s03_path.clone());
    run_filmcraft_cli(
        cli_exe,
        &build_cli_run_args(&empty_data_dir, &s03_path, &project_path, false, true),
    )?;
    let seq_inspect_03 = run_filmcraft_cli(
        cli_exe,
        &build_cli_inspect_args(&empty_data_dir, &project_path, "sequence"),
    )?;
    verify_hold_alignment_from_inspect(
        &seq_inspect_03,
        timing.hold_frames,
        timing.hold_start_frame,
        timing.release_frame,
    )?;
    let s3 = Stage03Ids {
        radar_clip: find_clip_id_on_track(&seq_inspect_03, "V4", 0)?,
        a1_setup_clip: find_clip_id_on_track(&seq_inspect_03, "A1", timing.a1_setup_frame)?,
        a1_release_clip: find_clip_id_on_track(&seq_inspect_03, "A1", timing.a1_release_frame)?,
    };

    // Stage 04: radar position, audio fades, V5 title, markers
    let s04_path = assembly_dir.join("04-finish.jsonl");
    write_utf8_nobom_noclobber(
        &s04_path,
        &build_stage_04_finish(
            &timing,
            &s1,
            &s3,
            &request.lower_third_template,
            &request.title,
            false,
        ),
    )?;
    audit_scripts.push(s04_path.clone());
    run_filmcraft_cli(
        cli_exe,
        &build_cli_run_args(&empty_data_dir, &s04_path, &project_path, false, true),
    )?;

    let mut short_sequence_name = None;
    if request.build_short {
        let short_template = request.short_title_template.as_deref().unwrap();

        // Stage 05: Short action
        let s05_path = assembly_dir.join("05-short-action.jsonl");
        write_utf8_nobom_noclobber(&s05_path, &build_stage_05_short_action(&timing, &s1))?;
        audit_scripts.push(s05_path.clone());
        run_filmcraft_cli(
            cli_exe,
            &build_cli_run_args(&empty_data_dir, &s05_path, &project_path, false, true),
        )?;
        let proj_05 = run_filmcraft_cli(
            cli_exe,
            &build_cli_inspect_args(&empty_data_dir, &project_path, "project"),
        )?;
        let seq_05 = run_filmcraft_cli(
            cli_exe,
            &build_cli_inspect_args(&empty_data_dir, &project_path, "sequence"),
        )?;
        let s5 = Stage05Ids {
            action_seq: find_item_id_by_name(&proj_05, SEQUENCE_SHORT_ACTION)?,
            action_pov_clip: find_clip_id_on_track(&seq_05, "V1", timing.pov_start_frame)?,
        };

        // Stage 06: Short hold + projectile + A1
        let s06_path = assembly_dir.join("06-short-hold.jsonl");
        write_utf8_nobom_noclobber(&s06_path, &build_stage_06_short_hold(&timing, &s1, &s5))?;
        audit_scripts.push(s06_path.clone());
        run_filmcraft_cli(
            cli_exe,
            &build_cli_run_args(&empty_data_dir, &s06_path, &project_path, false, true),
        )?;
        let seq_06 = run_filmcraft_cli(
            cli_exe,
            &build_cli_inspect_args(&empty_data_dir, &project_path, "sequence"),
        )?;
        let s6 = Stage06Ids {
            action_a1_setup_clip: find_clip_id_on_track(&seq_06, "A1", timing.a1_setup_frame)?,
            action_a1_release_clip: find_clip_id_on_track(&seq_06, "A1", timing.a1_release_frame)?,
        };

        // Stage 07: Short 9x16 stack
        let s07_path = assembly_dir.join("07-short-stack.jsonl");
        write_utf8_nobom_noclobber(&s07_path, &build_stage_07_short_stack(&s1, &s5))?;
        audit_scripts.push(s07_path.clone());
        run_filmcraft_cli(
            cli_exe,
            &build_cli_run_args(&empty_data_dir, &s07_path, &project_path, false, true),
        )?;
        let proj_07 = run_filmcraft_cli(
            cli_exe,
            &build_cli_inspect_args(&empty_data_dir, &project_path, "project"),
        )?;
        let seq_07 = run_filmcraft_cli(
            cli_exe,
            &build_cli_inspect_args(&empty_data_dir, &project_path, "sequence"),
        )?;
        let s7 = Stage07Ids {
            short_seq: find_item_id_by_name(&proj_07, SEQUENCE_SHORT_9X16)?,
            background_clip: find_clip_id_on_track(&seq_07, "V1", 0)?,
            action_clip: find_clip_id_on_track(&seq_07, "V2", 0)?,
            short_radar_clip: find_clip_id_on_track(&seq_07, "V3", 0)?,
        };

        // Stage 08: Short finish (fades, blur, scale 178 & 56.25, radar, V4 title)
        let s08_path = assembly_dir.join("08-short-finish.jsonl");
        write_utf8_nobom_noclobber(
            &s08_path,
            &build_stage_08_short_finish(&s5, &s6, &s7, short_template, &request.title),
        )?;
        audit_scripts.push(s08_path.clone());
        run_filmcraft_cli(
            cli_exe,
            &build_cli_run_args(&empty_data_dir, &s08_path, &project_path, false, true),
        )?;
        short_sequence_name = Some(SEQUENCE_SHORT_9X16.into());
    }

    // Reopen the saved project in a clean CLI process, so fonts resolved only
    // in the authoring session cannot silently disappear in the handoff.
    let fonts = run_filmcraft_cli(
        cli_exe,
        &[
            "--data-dir".into(),
            empty_data_dir.as_os_str().to_owned(),
            "--project".into(),
            project_path.as_os_str().to_owned(),
            "exec".into(),
            "graphics.fonts.used".into(),
            "{}".into(),
        ],
    )?;
    check_missing_fonts(fonts.get("result").unwrap_or(&fonts))?;

    let mut guide_mp4 = None;
    let mut short_mp4 = None;
    if request.run_export {
        let guide_path = assembly_dir.join("guide.mp4");
        let short_path = request.build_short.then(|| assembly_dir.join("short.mp4"));
        let export_script = build_stage_09_export(&ExportScriptRequest {
            guide_output_path: guide_path.clone(),
            guide_sequence: timing.sequence_name.clone(),
            short_output_path: short_path.clone(),
            short_sequence: short_sequence_name.clone(),
        })?;
        let s09_path = assembly_dir.join("09-export.jsonl");
        write_utf8_nobom_noclobber(&s09_path, &export_script)?;
        audit_scripts.push(s09_path.clone());
        // Export runs WITHOUT --save (PROJECT.md §5.4).
        run_filmcraft_cli(
            cli_exe,
            &build_cli_run_args(&empty_data_dir, &s09_path, &project_path, false, false),
        )?;
        for path in std::iter::once(&guide_path).chain(short_path.iter()) {
            if !path
                .metadata()
                .is_ok_and(|info| info.is_file() && info.len() > 0)
            {
                return Err(format!(
                    "FilmStrike did not write an export to {}",
                    path.display()
                ));
            }
        }
        guide_mp4 = Some(guide_path);
        short_mp4 = short_path;
    }

    Ok(AssembledProject {
        assembly_dir,
        project_path,
        audit_scripts,
        throw_sequence_name: timing.sequence_name,
        throw_sequence_item_id: s1.throw_seq,
        short_sequence_name,
        guide_mp4,
        short_mp4,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_request::{CaptureRequest, PlannedTake};
    use crate::domain::Vec3;
    use crate::edit_handoff::{DEFAULT_LINEUP_HOLD_MS, EditPlanOptions, build_edit_plan_v3};

    fn worked_example_plan() -> (OfflineEditPlan, EditMediaBindings) {
        let request = CaptureRequest {
            version: 1,
            demo_path: PathBuf::from("synthetic-inferno.dem"),
            demo_sha256: "b".repeat(64),
            demo_bytes: 50_000_000,
            match_id: 1001,
            event_id: 1_000_042,
            map: "de_inferno".into(),
            round: 12,
            player_steamid64: "76561198000000001".into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 77,
            observer_slot_candidate: 2,
            tick_rate: 64.0,
            throw_tick: 1_000,
            detonate_tick: 1_192, // 3.0 s flight -> detonation at frame 282 + 180 = 462
            throw_position: Vec3 {
                x: 100.0,
                y: 200.0,
                z: 0.0,
            },
            detonate_position: Vec3 {
                x: 800.0,
                y: 600.0,
                z: 0.0,
            },
            flight_samples: vec![[1000.0, 100.0, 200.0, 0.0], [1192.0, 800.0, 600.0, 0.0]],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 776, // T - 224
                    end_tick: 1032,  // T + 32
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 872, // T - 128
                    end_tick: 1032,  // T + 32
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 1000, // T
                    end_tick: 1304,   // detonate + 112 ticks (1.75 s tail)
                },
            ],
            throw_yaw: None,
            crosshair_mode: crate::capture_request::CrosshairMode::ScreenStream,
            third_person_preset: crate::capture_request::ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: crate::capture_request::TAKE_END_SPARE_TICKS,
        };

        // Recording observed exactly 3 ticks early -> 3 frames at 60 fps (Trap T-08).
        let mut observed = BTreeMap::new();
        observed.insert("player_pov".into(), 773);
        observed.insert("third_person_reference".into(), 869);
        observed.insert("projectile".into(), 997);

        let bindings = EditMediaBindings {
            pov: Some(PathBuf::from("JOB/pov.mp4")),
            third: Some(PathBuf::from("JOB/third.mp4")),
            projectile: Some(PathBuf::from("JOB/projectile.mp4")),
            radar_pip: Some(PathBuf::from("JOB/radar_pip.mp4")),
            pov_wav: Some(PathBuf::from("JOB/pov.wav")),
            projectile_wav: Some(PathBuf::from("JOB/projectile.wav")),
        };

        let plan = build_edit_plan_v3(
            request,
            DEFAULT_LINEUP_HOLD_MS,
            EditPlanOptions {
                hold_tick: None,
                observed_start_ticks: observed,
                media_bindings: Some(bindings.clone()),
            },
        )
        .unwrap();
        (plan, bindings)
    }

    #[test]
    fn cli_checks_every_script_reply_and_preserves_inspect_documents() {
        let ok = br#"{"ok":true,"line":1}
                     {"ok":true,"line":2}"#;
        assert_eq!(parse_cli_output(ok).unwrap()["line"], 2);
        assert_eq!(
            parse_cli_output(b"{\n\"tracks\": []\n}").unwrap()["tracks"],
            json!([])
        );
        for failure in [
            r#"{"ok":false}"#,
            r#"{"ok":true,"result":{"errors":["unreadable"]}}"#,
            r#"{"result":{"offlineMedia":["gone.mp4"]}}"#,
            "bad",
        ] {
            assert!(parse_cli_output(format!("{failure}\n{{\"ok\":true}}").as_bytes()).is_err());
        }
        assert!(parse_cli_output(b"").is_err());
    }

    fn parse_jsonl(script: &str) -> Vec<Value> {
        script
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    #[test]
    fn same_named_hlae_takes_keep_distinct_camera_and_audio_content() {
        let dir = tempfile::tempdir().unwrap();
        let source = |role: &str, file: &str| {
            let path = dir.path().join(role).join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, format!("{role}/{file}")).unwrap();
            Some(path)
        };
        let media = EditMediaBindings {
            pov: source("pov", "screen.mp4"),
            third: source("third", "video.mp4"),
            projectile: source("projectile", "video.mp4"),
            radar_pip: source("radar", "radar_pip.mp4"),
            pov_wav: source("pov", "audio.wav"),
            projectile_wav: source("projectile", "audio.wav"),
        };
        let staged = unambiguous_media(&media, dir.path()).unwrap();
        let mut names = HashSet::new();
        for (input, output) in media
            .ordered_import_paths()
            .unwrap()
            .into_iter()
            .zip(staged.ordered_import_paths().unwrap())
        {
            assert!(names.insert(output.file_name().unwrap()));
            assert_eq!(fs::read(input).unwrap(), fs::read(output).unwrap());
        }
    }

    #[test]
    fn worked_example_16x9_four_stages_match_section_5_3_exactly() {
        let (plan, bindings) = worked_example_plan();
        let timing = ThrowAssemblyTiming::from_edit_plan(&plan).unwrap();

        assert_eq!(timing.project_name, "de_inferno-r12-smoke-1000042");
        assert_eq!(timing.sequence_name, "Throw 1000042");
        assert_eq!(timing.pov_start_frame, 0);
        assert_eq!(timing.pov_uncut_duration_frames, 240);
        assert_eq!(timing.pov_source_in_frame, 3);
        assert_eq!(timing.third_start_frame, 90);
        assert_eq!(timing.third_uncut_duration_frames, 150);
        assert_eq!(timing.third_source_in_frame, 3);
        assert_eq!(timing.hold_start_frame, 165);
        assert_eq!(timing.hold_end_frame, 237);
        assert_eq!(timing.hold_frames, 72);
        assert_eq!(timing.hold_seconds, 1.2);
        assert_eq!(timing.release_frame, 282);
        assert_eq!(timing.detonation_frame, 462);
        assert_eq!(timing.a1_setup_source_in_seconds, 0.05);
        assert_eq!(timing.a1_setup_duration_frames, 165);
        assert_eq!(timing.a1_release_frame, 237);
        assert_eq!(timing.a1_release_source_in_seconds, 2.8);
        assert_eq!(timing.a1_release_duration_frames, 45);
        assert_eq!(timing.a1_projectile_frame, 282);
        assert_eq!(timing.a1_projectile_source_in_seconds, 0.05);

        // Stage 01
        let s01 = parse_jsonl(&build_stage_01_import(&timing, &bindings).unwrap());
        assert_eq!(s01.len(), 3);
        assert_eq!(
            s01[0],
            json!({"id":"file.newProject","params":{"name":"de_inferno-r12-smoke-1000042"}})
        );
        assert_eq!(
            s01[1],
            json!({"id":"file.newSequence","params":{"name":"Throw 1000042","width":1920,"height":1080,"fps":60,"sampleRate":48000,"video":5,"audio":3}})
        );
        assert_eq!(
            s01[2],
            json!({"id":"file.import","params":{"paths":["JOB/pov.mp4","JOB/third.mp4","JOB/projectile.mp4","JOB/radar_pip.mp4","JOB/pov.wav","JOB/projectile.wav"]}})
        );

        let ids1 = Stage01Ids {
            throw_seq: 10,
            pov_item: 11,
            third_item: 12,
            projectile_item: 13,
            radar_item: 14,
            pov_wav_item: 15,
            projectile_wav_item: 16,
        };

        // Stage 02: syncLock=false on ALL 8 tracks before placing V1/V2 (Trap T-09)
        let s02 = parse_jsonl(&build_stage_02_place(&timing, &ids1, false));
        assert_eq!(s02.len(), 10);
        let expected_tracks = ["V1", "V2", "V3", "V4", "V5", "A1", "A2", "A3"];
        for (idx, track) in expected_tracks.iter().enumerate() {
            assert_eq!(
                s02[idx],
                json!({"id":"timeline.setTrack","params":{"track":track,"syncLock":false}})
            );
        }
        assert_eq!(
            s02[8],
            json!({"id":"timeline.place","params":{"item":11,"track":"V1","frame":0,"sourceIn":{"frame":3},"duration":{"frame":240},"audio":false}})
        );
        assert_eq!(
            s02[9],
            json!({"id":"timeline.place","params":{"item":12,"track":"V2","frame":90,"sourceIn":{"frame":3},"duration":{"frame":150},"audio":false}})
        );

        let ids2 = Stage02Ids {
            pov_clip: 21,
            third_clip: 22,
        };

        // Stage 03: V2 inset scale/pos BEFORE hold, exact 1.2s (72f) hold at frame 165, then V3/V4/A1
        let s03 = parse_jsonl(&build_stage_03_hold(&timing, &ids1, &ids2, false));
        assert_eq!(s03.len(), 9);
        assert_eq!(
            s03[0],
            json!({"id":"effects.setParam","params":{"clip":22,"effect":"motion","param":"scale","value":30}})
        );
        assert_eq!(
            s03[1],
            json!({"id":"effects.setParam","params":{"clip":22,"effect":"motion","param":"position","value":[320,194]}})
        );
        assert_eq!(
            s03[2],
            json!({"id":"clip.insertFrameHoldSegment","params":{"clip":21,"frame":165,"seconds":1.2}})
        );
        assert_eq!(
            s03[3],
            json!({"id":"clip.insertFrameHoldSegment","params":{"clip":22,"frame":165,"seconds":1.2}})
        );
        assert_eq!(
            s03[4],
            json!({"id":"timeline.place","params":{"item":13,"track":"V3","frame":282,"sourceIn":{"frame":3},"duration":{"frame":timing.projectile_duration_frames},"audio":false}})
        );
        assert_eq!(
            s03[5],
            json!({"id":"timeline.place","params":{"item":14,"track":"V4","frame":0,"audio":false}})
        );
        assert_eq!(
            s03[6],
            json!({"id":"timeline.place","params":{"item":15,"track":"A1","frame":0,"sourceIn":{"seconds":0.05},"duration":{"frame":165}}})
        );
        assert_eq!(
            s03[7],
            json!({"id":"timeline.place","params":{"item":15,"track":"A1","frame":237,"sourceIn":{"seconds":2.8},"duration":{"frame":45}}})
        );
        assert_eq!(
            s03[8],
            json!({"id":"timeline.place","params":{"item":16,"track":"A1","frame":282,"sourceIn":{"seconds":0.05},"duration":{"frame":timing.projectile_duration_frames}}})
        );

        let ids3 = Stage03Ids {
            radar_clip: 31,
            a1_setup_clip: 32,
            a1_release_clip: 33,
        };
        let title = TitleMetadata {
            callout: "CT Spawn".into(),
            player: "KSCERATO".into(),
            team: String::new(), // unknown left blank, never guessed
            throw_label: "Jumpthrow Smoke".into(),
            source: Some("manual".into()),
        };

        // Stage 04: radar pos, 3-frame audio fades, numeric track=4 (V5, Trap T-16), markers last
        let s04 = parse_jsonl(&build_stage_04_finish(
            &timing,
            &ids1,
            &ids3,
            Path::new("JOB/dcn-lower-third.fcgt"),
            &title,
            false,
        ));
        assert_eq!(s04.len(), 8);
        assert_eq!(
            s04[0],
            json!({"id":"effects.setParam","params":{"clip":31,"effect":"motion","param":"position","value":[1632,288]}})
        );
        assert_eq!(
            s04[1],
            json!({"id":"effects.apply","params":{"effect":"constant_power","clip":32,"edge":"out","frames":3}})
        );
        assert_eq!(
            s04[2],
            json!({"id":"effects.apply","params":{"effect":"constant_power","clip":33,"edge":"in","frames":3}})
        );
        assert_eq!(s04[3]["id"], "graphics.template.apply");
        assert_eq!(s04[3]["params"]["track"], json!(4));
        assert!(s04[3]["params"]["track"].is_u64());
        assert_eq!(s04[3]["params"]["values"]["Team"], "");
        assert_eq!(
            s04[4],
            json!({"id":"markers.add","params":{"frame":165,"name":"Lineup pause begins"}})
        );
        assert_eq!(
            s04[5],
            json!({"id":"markers.add","params":{"frame":237,"name":"Lineup pause ends"}})
        );
        assert_eq!(
            s04[6],
            json!({"id":"markers.add","params":{"frame":282,"name":"Grenade release"}})
        );
        assert_eq!(
            s04[7],
            json!({"id":"markers.add","params":{"frame":462,"name":"Detonation"}})
        );
    }

    #[test]
    fn stacked_9x16_shorts_four_stages_match_section_5_4_exactly() {
        let (plan, _) = worked_example_plan();
        let timing = ThrowAssemblyTiming::from_edit_plan(&plan).unwrap();
        let ids1 = Stage01Ids {
            throw_seq: 10,
            pov_item: 11,
            third_item: 12,
            projectile_item: 13,
            radar_item: 14,
            pov_wav_item: 15,
            projectile_wav_item: 16,
        };
        let ids5 = Stage05Ids {
            action_seq: 50,
            action_pov_clip: 51,
        };
        let ids6 = Stage06Ids {
            action_a1_setup_clip: 61,
            action_a1_release_clip: 62,
        };
        let ids7 = Stage07Ids {
            short_seq: 70,
            background_clip: 71,
            action_clip: 72,
            short_radar_clip: 73,
        };

        let s05 = parse_jsonl(&build_stage_05_short_action(&timing, &ids1));
        assert_eq!(s05.len(), 5);
        assert_eq!(
            s05[0],
            json!({"id":"file.newSequence","params":{"name":"Short action","width":1920,"height":1080,"fps":60,"sampleRate":48000,"video":2,"audio":1}})
        );
        assert_eq!(
            s05[1],
            json!({"id":"timeline.setTrack","params":{"track":"V1","syncLock":false}})
        );
        assert_eq!(
            s05[2],
            json!({"id":"timeline.setTrack","params":{"track":"V2","syncLock":false}})
        );
        assert_eq!(
            s05[3],
            json!({"id":"timeline.setTrack","params":{"track":"A1","syncLock":false}})
        );
        assert_eq!(
            s05[4],
            json!({"id":"timeline.place","params":{"item":11,"track":"V1","frame":0,"sourceIn":{"frame":3},"duration":{"frame":240},"audio":false}})
        );

        let s06 = parse_jsonl(&build_stage_06_short_hold(&timing, &ids1, &ids5));
        assert_eq!(s06.len(), 6);
        assert_eq!(s06[0], json!({"id":"sequence.open","params":{"item":50}}));
        assert_eq!(
            s06[1],
            json!({"id":"clip.insertFrameHoldSegment","params":{"clip":51,"frame":165,"seconds":1.2}})
        );
        assert_eq!(
            s06[2],
            json!({"id":"timeline.place","params":{"item":13,"track":"V2","frame":282,"sourceIn":{"frame":3},"duration":{"frame":timing.projectile_duration_frames},"audio":false}})
        );

        let s07 = parse_jsonl(&build_stage_07_short_stack(&ids1, &ids5));
        assert_eq!(s07.len(), 4);
        assert_eq!(
            s07[0],
            json!({"id":"file.newSequence","params":{"name":"Short 9x16","width":1080,"height":1920,"fps":60,"sampleRate":48000,"video":4,"audio":1}})
        );
        assert_eq!(
            s07[1],
            json!({"id":"timeline.place","params":{"item":50,"track":"V1","frame":0,"audio":false}})
        );
        assert_eq!(
            s07[2],
            json!({"id":"timeline.place","params":{"item":50,"track":"V2","audioTrack":"A1","frame":0}})
        );
        assert_eq!(
            s07[3],
            json!({"id":"timeline.place","params":{"item":14,"track":"V3","frame":0,"audio":false}})
        );

        let s08 = parse_jsonl(&build_stage_08_short_finish(
            &ids5,
            &ids6,
            &ids7,
            Path::new("JOB/dcn-short-title.fcgt"),
            &TitleMetadata::default(),
        ));
        assert_eq!(s08.len(), 10);
        assert_eq!(s08[0], json!({"id":"sequence.open","params":{"item":50}}));
        assert_eq!(
            s08[1],
            json!({"id":"effects.apply","params":{"effect":"constant_power","clip":61,"edge":"out","frames":3}})
        );
        assert_eq!(
            s08[2],
            json!({"id":"effects.apply","params":{"effect":"constant_power","clip":62,"edge":"in","frames":3}})
        );
        assert_eq!(s08[3], json!({"id":"sequence.open","params":{"item":70}}));
        assert_eq!(
            s08[4],
            json!({"id":"effects.apply","params":{"effect":"gaussian_blur","clips":[71]}})
        );
        assert_eq!(
            s08[5],
            json!({"id":"effects.setParam","params":{"clip":71,"effect":"gaussian_blur","param":"blurriness","value":60}})
        );
        assert_eq!(
            s08[6],
            json!({"id":"effects.setParam","params":{"clip":71,"effect":"motion","param":"scale","value":178}})
        );
        assert_eq!(
            s08[7],
            json!({"id":"effects.setParam","params":{"clip":72,"effect":"motion","param":"scale","value":56.25}})
        );
        assert_eq!(
            s08[8],
            json!({"id":"effects.setParam","params":{"clip":73,"effect":"motion","param":"position","value":[540,376]}})
        );
        assert_eq!(s08[9]["id"], "graphics.template.apply");
        assert_eq!(s08[9]["params"]["track"], json!(3));
        assert!(s08[9]["params"]["track"].is_u64());
    }

    #[test]
    fn export_script_writes_utf8_nobom_with_explicit_sequences_loudness_and_times_sign() {
        let script = build_stage_09_export(&ExportScriptRequest {
            guide_output_path: PathBuf::from("JOB/guide.mp4"),
            guide_sequence: "Throw 1000042".into(),
            short_output_path: Some(PathBuf::from("JOB/short.mp4")),
            short_sequence: Some("Short 9x16".into()),
        })
        .unwrap();

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("09-export.jsonl");
        write_utf8_nobom_noclobber(&path, &script).unwrap();
        let raw = fs::read(&path).unwrap();
        assert!(
            !raw.starts_with(&[0xEF, 0xBB, 0xBF]),
            "09-export.jsonl must be UTF-8 without BOM"
        );
        // UTF-8 encoding of U+00D7 ('×') is [0xC3, 0x97].
        assert!(
            raw.windows(2).any(|w| w == [0xC3, 0x97]),
            "YouTube Shorts preset must preserve UTF-8 '×'"
        );

        let lines = parse_jsonl(&script);
        assert_eq!(lines.len(), 2);
        assert_eq!(
            lines[0],
            json!({
                "id": "file.exportMedia",
                "params": {
                    "path": "JOB/guide.mp4",
                    "sequence": "Throw 1000042",
                    "preset": "YouTube 1080p Full HD",
                    "settings": {
                        "effects": {
                            "loudness": {
                                "enabled": true,
                                "targetLufs": -14.0,
                                "truePeakDbtp": -1.0
                            }
                        }
                    },
                    "range": "entire"
                }
            })
        );
        assert_eq!(
            lines[1],
            json!({
                "id": "file.exportMedia",
                "params": {
                    "path": "JOB/short.mp4",
                    "sequence": "Short 9x16",
                    "preset": "YouTube Shorts 1080\u{00D7}1920",
                    "range": "entire"
                }
            })
        );

        // Missing sequence name must be rejected (Trap T-20).
        assert!(
            build_stage_09_export(&ExportScriptRequest {
                guide_output_path: PathBuf::from("JOB/guide.mp4"),
                guide_sequence: "   ".into(),
                short_output_path: None,
                short_sequence: None,
            })
            .is_err()
        );
    }

    #[test]
    fn noclobber_assembly_folders_never_overwrite_existing_project_trap_t19() {
        let root = tempfile::tempdir().unwrap();
        let first =
            create_unique_assembly_dir(root.path(), "de_inferno-r12-smoke-1000042").unwrap();
        let first_proj = first.join("project.fcproj");
        fs::write(&first_proj, b"edited-by-user").unwrap();

        let second =
            create_unique_assembly_dir(root.path(), "de_inferno-r12-smoke-1000042").unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read(&first_proj).unwrap(), b"edited-by-user");

        // Writing a script twice to the same path fails closed.
        let script_path = first.join("01-import.jsonl");
        write_utf8_nobom_noclobber(&script_path, "{}\n").unwrap();
        assert!(write_utf8_nobom_noclobber(&script_path, "{}\n").is_err());

        // CLI args always pass explicit --data-dir and omit --save on export.
        let empty_dd = first.join("cli-data-dir");
        let export_args = build_cli_run_args(
            &empty_dd,
            &first.join("09-export.jsonl"),
            &first_proj,
            false,
            false,
        );
        assert_eq!(export_args[0], OsString::from("--data-dir"));
        assert_eq!(export_args[1], empty_dd.as_os_str());
        assert!(
            !export_args
                .iter()
                .any(|arg| arg.to_string_lossy() == "--save")
        );

        // Non-empty offlineMedia fails closed (Trap T-20).
        let ok_out = json!({"results": [{"offlineMedia": []}]});
        assert!(check_cli_output_offline_media(&ok_out).is_ok());
        let bad_out = json!({"results": [{"offlineMedia": ["JOB/pov.mp4"]}]});
        assert!(check_cli_output_offline_media(&bad_out).is_err());

        // Missing font check fails closed (Trap T-58).
        let ok_fonts = json!({"fonts": [{"family": "Inter", "missing": false}]});
        assert!(check_missing_fonts(&ok_fonts).is_ok());
        let bad_fonts = json!({"fonts": [{"family": "Barlow", "missing": true}]});
        assert!(check_missing_fonts(&bad_fonts).is_err());
    }

    #[test]
    fn hold_alignment_check_catches_doubled_sync_lock_hold_trap_t09() {
        let good = json!({
            "tracks": [
                {"name": "V1", "clips": [{"startFrame": 0, "durationFrames": 165}, {"startFrame": 165, "durationFrames": 72, "isFrameHold": true}, {"startFrame": 237, "durationFrames": 75}]},
                {"name": "V2", "clips": [{"startFrame": 90, "durationFrames": 75}, {"startFrame": 165, "durationFrames": 72, "isFrameHold": true}, {"startFrame": 237, "durationFrames": 75}]},
                {"name": "V3", "clips": [{"startFrame": 282, "durationFrames": 240}]}
            ]
        });
        assert!(verify_hold_alignment_from_inspect(&good, 72, 165, 282).is_ok());

        let doubled = json!({
            "tracks": [
                {"name": "V1", "clips": [{"startFrame": 165, "durationFrames": 144, "isFrameHold": true}]},
                {"name": "V2", "clips": [{"startFrame": 165, "durationFrames": 72, "isFrameHold": true}]},
                {"name": "V3", "clips": [{"startFrame": 282, "durationFrames": 240}]}
            ]
        });
        let err = verify_hold_alignment_from_inspect(&doubled, 72, 165, 282).unwrap_err();
        assert!(err.contains("144"));
        assert!(err.contains("Trap T-09"));
    }

    #[test]
    fn guide_16x9_nesting_and_longform_timeline_readback_follow_section_5_6() {
        let nest = parse_jsonl(&build_guide_16x9_nest_script(&[101, 102]).unwrap());
        assert_eq!(nest.len(), 2);
        assert_eq!(
            nest[0],
            json!({"id":"file.newSequence","params":{"name":"Guide 16x9","width":1920,"height":1080,"fps":60,"sampleRate":48000,"video":2,"audio":2}})
        );
        assert_eq!(
            nest[1],
            json!({"id":"timeline.place","params":{"items":[101,102],"track":"V1","audioTrack":"A1","frame":240}})
        );
        assert!(build_guide_16x9_nest_script(&[]).is_err());

        let bindings = vec![
            ThrowSequenceBinding {
                item_id: 101,
                event_id: 1_000_001,
                sequence_name: "Throw 1000001".into(),
            },
            ThrowSequenceBinding {
                item_id: 102,
                event_id: 1_000_002,
                sequence_name: "Throw 1000002".into(),
            },
        ];

        // Throw 1 was split into two adjacent pieces (240..480 and 480..600),
        // followed by a 30-frame gap before Throw 2 (630..1080), then a 120-frame outro (1080..1200).
        let inspect = json!({
            "sequence": {
                "name": "Guide 16x9",
                "durationFrames": 1200,
                "tracks": [
                    {
                        "name": "V1",
                        "clips": [
                            {"sourceItem": 101, "sourceName": "Throw 1000001", "startFrame": 240, "durationFrames": 240},
                            {"sourceItem": 101, "sourceName": "Throw 1000001", "startFrame": 480, "durationFrames": 120},
                            {"sourceItem": 102, "sourceName": "Throw 1000002", "startFrame": 630, "durationFrames": 450}
                        ]
                    }
                ]
            }
        });

        let dir = tempfile::tempdir().unwrap();
        let mp4 = dir.path().join("guide.mp4");
        fs::write(&mp4, b"synthetic-guide-mp4").unwrap();

        let longform = build_longform_project(
            &inspect,
            &bindings,
            LongformPlayer {
                display_name: "KSCERATO".into(),
                steamid64: "76561198000000001".into(),
                team_at_match_id: "furia".into(),
            },
            LongformMap {
                id: "de_inferno".into(),
            },
            LongformMatch {
                match_id: 1001,
                display_name: "FURIA vs FALCONS".into(),
                map_number: Some(3),
                demo_sha256: "b".repeat(64),
            },
            &mp4,
            20.02, // 1200 frames = 20.00 s; drift 0.02 s <= 0.05 s gate
        )
        .unwrap();

        assert_eq!(longform.cards.intro.start_frame, 0);
        assert_eq!(longform.cards.intro.end_frame, 240);
        assert_eq!(longform.events.len(), 2);
        // Event 1 covers 240..630 (merged split + 30-frame gap before Event 2).
        assert_eq!(longform.events[0].event_id, 1_000_001);
        assert_eq!(longform.events[0].start_frame, 240);
        assert_eq!(longform.events[0].end_frame, 630);
        assert_eq!(longform.events[1].event_id, 1_000_002);
        assert_eq!(longform.events[1].start_frame, 630);
        assert_eq!(longform.events[1].end_frame, 1080);
        assert_eq!(longform.cards.outro.start_frame, 1080);
        assert_eq!(longform.cards.outro.end_frame, 1200);
        // Intro + events + outro == total timeline duration exactly.
        let summed = longform.cards.intro.duration_seconds
            + longform
                .events
                .iter()
                .map(|event| event.duration_seconds)
                .sum::<f64>()
            + longform.cards.outro.duration_seconds;
        assert!((summed - 20.0).abs() < 1e-6);
        assert_eq!(longform.output.sha256, sha256_file(&mp4).unwrap());

        // Reject > 0.05 s MP4 drift.
        assert!(
            build_longform_project(
                &inspect,
                &bindings,
                longform.player.clone(),
                longform.map.clone(),
                longform.match_info.clone(),
                &mp4,
                20.10,
            )
            .is_err()
        );

        // Reject non-adjacent repeated throw (exporter rejects repeats, §5.6 step 4).
        let repeated = json!({
            "sequence": {
                "name": "Guide 16x9",
                "durationFrames": 1500,
                "tracks": [{
                    "name": "V1",
                    "clips": [
                        {"sourceItem": 101, "startFrame": 240, "durationFrames": 300},
                        {"sourceItem": 102, "startFrame": 540, "durationFrames": 300},
                        {"sourceItem": 101, "startFrame": 840, "durationFrames": 300}
                    ]
                }]
            }
        });
        assert!(
            parse_guide_timeline_from_inspect(&repeated, &bindings)
                .unwrap_err()
                .contains("duplicate non-adjacent throw")
        );
    }

    #[test]
    fn real_filmcraft_cli_v021_inspect_and_top_level_fonts_schemas_roundtrip() {
        // Real `filmcraft-cli exec graphics.fonts.used` returns a top-level JSON array.
        let ok_array_fonts = json!([
            {"family": "Inter", "missing": false, "style": "Bold", "uses": 9},
            {"family": "Inter", "missing": false, "style": "Medium", "uses": 3},
            {"family": "Inter", "missing": false, "style": "SemiBold", "uses": 5}
        ]);
        assert!(check_missing_fonts(&ok_array_fonts).is_ok());

        let missing_array_fonts = json!([
            {"family": "Inter", "missing": false, "style": "Bold", "uses": 9},
            {"family": "Barlow", "missing": true, "style": "Condensed", "uses": 2}
        ]);
        let font_err = check_missing_fonts(&missing_array_fonts).unwrap_err();
        assert!(font_err.contains("Trap T-58"));
        assert!(font_err.contains("Barlow (Condensed)"));

        // Real `filmcraft-cli inspect project` exposes `root.children` with `"item"` IDs.
        let real_proj_inspect = json!({
            "activeSequence": 40,
            "name": "dcn-e2e-guide-16x9",
            "root": {
                "id": 0,
                "name": "dcn-e2e-guide-16x9",
                "children": [
                    {"item": 9, "name": "Throw 1000001", "type": "Sequence"},
                    {"item": 10, "name": "pov.mp4", "type": "Movie"},
                    {"item": 40, "name": "Guide 16x9", "type": "Sequence"}
                ]
            }
        });
        assert_eq!(
            find_item_id_by_name(&real_proj_inspect, "Throw 1000001").unwrap(),
            9
        );
        assert_eq!(
            find_item_id_by_name(&real_proj_inspect, "pov.mp4").unwrap(),
            10
        );

        // Real `filmcraft-cli inspect sequence` exposes top-level `video` and `audio`
        // track arrays with `items: [{clip, item, name, startFrame, durationFrames}]`.
        let real_throw_seq_inspect = json!({
            "id": 9,
            "name": "Throw 1000001",
            "durationFrames": 360,
            "video": [
                {
                    "id": 1,
                    "name": "Video 1",
                    "items": [
                        {"clip": 21, "item": 10, "name": "pov.mp4", "startFrame": 0, "durationFrames": 165},
                        {"clip": 25, "item": 10, "name": "pov.mp4", "startFrame": 165, "durationFrames": 72},
                        {"clip": 26, "item": 10, "name": "pov.mp4", "startFrame": 237, "durationFrames": 45}
                    ]
                },
                {
                    "id": 2,
                    "name": "Video 2",
                    "items": [
                        {"clip": 22, "item": 11, "name": "third.mp4", "startFrame": 90, "durationFrames": 75},
                        {"clip": 27, "item": 11, "name": "third.mp4", "startFrame": 165, "durationFrames": 72},
                        {"clip": 28, "item": 11, "name": "third.mp4", "startFrame": 237, "durationFrames": 45}
                    ]
                },
                {
                    "id": 3,
                    "name": "Video 3",
                    "items": [
                        {"clip": 29, "item": 12, "name": "projectile.mp4", "startFrame": 282, "durationFrames": 78}
                    ]
                },
                {
                    "id": 4,
                    "name": "Video 4",
                    "items": [
                        {"clip": 31, "item": 13, "name": "radar_pip.mp4", "startFrame": 0, "durationFrames": 360}
                    ]
                }
            ],
            "audio": [
                {
                    "id": 6,
                    "name": "Audio 1",
                    "items": [
                        {"clip": 32, "item": 14, "name": "pov.wav", "startFrame": 0, "durationFrames": 165},
                        {"clip": 33, "item": 14, "name": "pov.wav", "startFrame": 237, "durationFrames": 45}
                    ]
                }
            ]
        });
        assert!(verify_hold_alignment_from_inspect(&real_throw_seq_inspect, 72, 165, 282).is_ok());
        assert_eq!(
            find_clip_id_on_track(&real_throw_seq_inspect, "V1", 0).unwrap(),
            21
        );
        assert_eq!(
            find_clip_id_on_track(&real_throw_seq_inspect, "V4", 0).unwrap(),
            31
        );
        assert_eq!(
            find_clip_id_on_track(&real_throw_seq_inspect, "A1", 237).unwrap(),
            33
        );

        let real_guide_inspect = json!({
            "id": 40,
            "name": "Guide 16x9",
            "durationFrames": 840,
            "video": [
                {
                    "id": 36,
                    "name": "Video 1",
                    "items": [
                        {"clip": 43, "item": 9, "name": "Throw 1000001", "startFrame": 240, "durationFrames": 360}
                    ]
                }
            ],
            "audio": [
                {
                    "id": 38,
                    "name": "Audio 1",
                    "items": [
                        {"clip": 45, "item": 9, "name": "Throw 1000001", "startFrame": 240, "durationFrames": 360}
                    ]
                }
            ]
        });
        let bindings = vec![ThrowSequenceBinding {
            item_id: 9,
            event_id: 1_000_001,
            sequence_name: "Throw 1000001".into(),
        }];
        let readback = parse_guide_timeline_from_inspect(&real_guide_inspect, &bindings).unwrap();
        assert_eq!(readback.total_frames, 840);
        assert_eq!(readback.cards.intro.start_frame, 0);
        assert_eq!(readback.cards.intro.end_frame, 240);
        assert_eq!(readback.events.len(), 1);
        assert_eq!(readback.events[0].event_id, 1_000_001);
        assert_eq!(readback.events[0].start_frame, 240);
        assert_eq!(readback.events[0].end_frame, 600);
        assert_eq!(readback.cards.outro.start_frame, 600);
        assert_eq!(readback.cards.outro.end_frame, 840);
    }
}
