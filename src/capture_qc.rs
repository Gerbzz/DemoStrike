//! Native Rust FFmpeg/FFprobe media QC and muxing for three-take HLAE captures
//! (Wave 2A / ADR-3, zero PowerShell dependency).
//!
//! Technical measurements never set a human capture-review decision. Every FFmpeg
//! and FFprobe subprocess runs inside `owned_capture::run_owned_with_monitor`
//! (Windows Job Object with `KILL_ON_JOB_CLOSE`, cancellation, disk/budget guard).
//!
//! Enforces:
//! - Trap T-27: Reads `raw-pov/take0000/screen.mp4` for `player_pov` when the POV
//!   screen stream is enabled, and `raw-{third,projectile}/take0000/dsEventClean/video.mp4`
//!   for non-POV takes (or legacy `beforeUi` POV).
//! - Full independent raw video decode, raw WAV decode, lossless video copy + AAC mux,
//!   and full muxed decode.
//! - Audio signal verification via `volumedetect` requiring `mean_volume > -60 dB`.
//! - Trap T-57: Verifies `color_space`, `color_primaries`, and `color_transfer` are all `bt709`.
//! - Trap T-55: Lost-frame check requiring measured frames within ±2 frames of the observed
//!   demo tick range AND within ±1 frame of the raw WAV duration.
//! - Trap T-08: Parses observed `record_start_tick` and `record_end_tick` per role from
//!   `runtime-console.log` into `QcTake` and `media-qc.json` for Wave 3A assembly.
//! - Extracts 3 proof PNGs (`proof-lineup.png`, `proof-stance.png`, `proof-detonation.png` at
//!   detonation + 0.35 s).

use crate::capture_request::{CaptureRequest, CrosshairMode};
use crate::event_pilot::{EVENT_PILOT_MANIFEST_VERSION, EventPilotManifest};
use crate::owned_capture::{OwnedLaunch, run_owned_with_monitor};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const MIN_FREE_BYTES: u64 = 20 * 1024 * 1024 * 1024;
const MAX_INPUT_BYTES: u64 = 8 * 1024 * 1024 * 1024;
const DIAGNOSTIC_LIMIT: u64 = 8 * 1024 * 1024;
/// Batch `runtime-console.log` ceiling (256 MiB) replacing the old 16 MiB single-throw limit
/// that rejected 71-throw / 213-take batch sessions (Wave 5A / Trap T-28).
pub const MAX_BATCH_CONSOLE_LOG_BYTES: u64 = 256 * 1024 * 1024;
const MAX_SCALED_BATCH_CONSOLE_LOG_BYTES: u64 = 512 * 1024 * 1024;

/// Computes the allowed `runtime-console.log` cap for `planned_take_count` takes.
pub fn console_log_limit_for_takes(planned_take_count: usize) -> u64 {
    let scaled = u64::try_from(planned_take_count)
        .unwrap_or(u64::MAX)
        .saturating_mul(2 * 1024 * 1024);
    scaled.clamp(MAX_BATCH_CONSOLE_LOG_BYTES, MAX_SCALED_BATCH_CONSOLE_LOG_BYTES)
}
const OUTPUT_ALLOWANCE: u64 = 512 * 1024 * 1024;
const TARGET_FPS: f64 = 60.0;
const MIN_MEAN_AUDIO_DB: f64 = -60.0;
const MAX_TICK_FRAME_DRIFT: i64 = 2;
const MAX_WAV_FRAME_DRIFT: f64 = 1.0;
const DETONATION_PROOF_OFFSET_SECS: f64 = 0.35;
const PNG_MAGIC: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

#[derive(Debug, Clone)]
pub struct QcPlan {
    pub pilot_root: PathBuf,
    pub request_path: PathBuf,
    pub request_sha256: String,
    pub review_root: PathBuf,
    pub review_name: String,
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
    pub output_budget: u64,
    pub pov_screen_stream: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedTakeTicks {
    pub role: String,
    pub record_start_tick: i64,
    pub record_end_tick: i64,
    pub release_tick: Option<i64>,
    pub detonation_tick: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LostFrameMetrics {
    pub measured_frames: u64,
    pub expected_frames_from_ticks: i64,
    pub expected_frames_from_wav: f64,
    pub tick_frame_delta: i64,
    pub wav_frame_delta: f64,
}

#[derive(Debug, Clone)]
pub struct QcTake {
    pub role: String,
    pub muxed_mp4: PathBuf,
    pub hlae_wav: PathBuf,
    pub observed_record_start_tick: i64,
    pub observed_record_end_tick: i64,
    pub measured_frames: u64,
    pub proof_png: PathBuf,
}

#[derive(Debug, Clone)]
pub struct QcResult {
    pub review_root: PathBuf,
    pub takes: Vec<QcTake>,
    pub proof_pngs: Vec<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QcSummaryEntry {
    pub role: String,
    pub camera_role: String,
    pub raw_video: PathBuf,
    pub raw_audio: PathBuf,
    pub muxed: PathBuf,
    pub raw_video_sha256: String,
    pub raw_audio_sha256: String,
    pub muxed_sha256: String,
    pub muxed_bytes: u64,
    pub raw_audio_bytes: u64,
    pub video_codec: String,
    pub width: u32,
    pub height: u32,
    pub fps: String,
    pub frames: u64,
    pub color_space: String,
    pub color_primaries: String,
    pub color_transfer: String,
    pub audio_codec: String,
    pub audio_channels: u16,
    pub audio_sample_rate: u32,
    pub duration_seconds: f64,
    pub wav_duration_seconds: f64,
    pub mean_audio_db: f64,
    pub max_audio_db: f64,
    pub observed_record_start_tick: i64,
    pub observed_record_end_tick: i64,
    pub expected_frames_from_ticks: i64,
    pub expected_frames_from_wav: f64,
    pub lost_frame_check_passed: bool,
    pub proof_png: PathBuf,
    pub raw_video_full_decode: bool,
    pub raw_audio_full_decode: bool,
    pub muxed_full_decode: bool,
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    #[serde(default)]
    streams: Vec<FfprobeStream>,
    format: FfprobeFormat,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: String,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    avg_frame_rate: Option<String>,
    r_frame_rate: Option<String>,
    nb_frames: Option<String>,
    color_space: Option<String>,
    color_primaries: Option<String>,
    color_transfer: Option<String>,
    channels: Option<u16>,
    sample_rate: Option<String>,
    duration: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
}

const ROLE_SPECS: [(&str, &str, &str); 3] = [
    ("pov", "player_pov", "proof-lineup.png"),
    ("third", "third_person_reference", "proof-stance.png"),
    ("projectile", "projectile", "proof-detonation.png"),
];

fn short_name_for_role(role: &str) -> Result<&'static str, String> {
    match role {
        "player_pov" | "pov" => Ok("pov"),
        "third_person_reference" | "third" => Ok("third"),
        "projectile" => Ok("projectile"),
        other => Err(format!("unsupported camera role for QC: {other}")),
    }
}

/// Trap T-27: Resolves the expected raw HLAE video file for a take role.
/// - `player_pov` with screen stream enabled -> `raw-pov/take0000/screen.mp4`
/// - `player_pov` without screen stream -> `raw-pov/take0000/dsEventClean/video.mp4`
/// - `third_person_reference` / `projectile` -> `raw-{third,projectile}/take0000/dsEventClean/video.mp4`
pub fn expected_raw_video_path(pilot_root: &Path, role: &str, pov_screen_stream: bool) -> PathBuf {
    let short = match role {
        "player_pov" | "pov" => "pov",
        "third_person_reference" | "third" => "third",
        _ => "projectile",
    };
    let take_dir = pilot_root.join(format!("raw-{short}/take0000"));
    if short == "pov" && pov_screen_stream {
        take_dir.join("screen.mp4")
    } else {
        take_dir.join("dsEventClean/video.mp4")
    }
}

fn review_name_valid(name: &str) -> bool {
    name == "review"
        || name.strip_prefix("review-").is_some_and(|suffix| {
            !suffix.is_empty()
                && suffix.len() <= 48
                && suffix
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        })
}

#[cfg(windows)]
fn free_bytes(path: &Path) -> Result<u64, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut available = 0_u64;
    // SAFETY: `wide` is a NUL-terminated directory path and the remaining
    // pointers are valid writable u64 outputs for this call.
    if unsafe {
        GetDiskFreeSpaceExW(
            wide.as_ptr(),
            &mut available,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        )
    } == 0
    {
        return Err(format!(
            "cannot check QC disk headroom: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(available)
}

#[cfg(not(windows))]
fn free_bytes(_path: &Path) -> Result<u64, String> {
    Err("event-pilot QC requires Windows".into())
}

fn bounded_size(path: &Path, label: &str) -> Result<u64, String> {
    let size = std::fs::metadata(path)
        .map_err(|e| format!("missing {label} {}: {e}", path.display()))?
        .len();
    if size == 0 || size > MAX_INPUT_BYTES {
        return Err(format!(
            "{label} is empty or exceeds 8 GiB: {}",
            path.display()
        ));
    }
    Ok(size)
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("cannot hash {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0_u8; 256 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("cannot read {} while hashing: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Parses `DEMOSTRIKE_OBSERVE` markers for `role` from `runtime-console.log` (Trap T-08).
pub fn parse_observed_take_ticks(console: &str, role: &str) -> Result<ObservedTakeTicks, String> {
    parse_observed_take_ticks_for_event(console, None, role)
}

/// Parses `DEMOSTRIKE_OBSERVE` markers for an optional `event_id` and `role` from a single-throw
/// or multi-throw batch `runtime-console.log` (Trap T-08 / Wave 5A).
pub fn parse_observed_take_ticks_for_event(
    console: &str,
    event_id: Option<i64>,
    role: &str,
) -> Result<ObservedTakeTicks, String> {
    let mut by_kind: HashMap<String, i64> = HashMap::new();
    let role_prefix = format!("DEMOSTRIKE_OBSERVE role={role} ");
    let expected_event = event_id.map(|id| id.to_string());
    for line in console.lines() {
        let Some((_, tail)) = line.split_once(&role_prefix) else {
            continue;
        };
        let fields: HashMap<&str, &str> = tail
            .split_whitespace()
            .filter_map(|token| token.split_once('='))
            .collect();
        if let Some(ref want_id) = expected_event {
            if fields.get("eventId").copied() != Some(want_id.as_str()) {
                continue;
            }
        }
        let Some(kind) = fields.get("kind").copied() else {
            continue;
        };
        let tick_str = if kind == "record_start_command" {
            fields
                .get("recordStartTick")
                .or_else(|| fields.get("tick"))
                .copied()
        } else {
            fields.get("tick").copied()
        };
        let Some(tick_str) = tick_str else {
            return Err(format!("{role} {kind} marker has no tick"));
        };
        let tick = tick_str
            .parse::<i64>()
            .map_err(|_| format!("{role} {kind} marker tick is invalid: {tick_str}"))?;
        if let Some(prev) = by_kind.get(kind) {
            if *prev != tick {
                return Err(format!(
                    "{role} has conflicting {kind} tick observations ({prev} vs {tick})"
                ));
            }
        }
        by_kind.insert(kind.to_string(), tick);
    }

    let record_start_tick = *by_kind.get("record_start_command").ok_or_else(|| {
        format!("{role} lacks observed record_start_command tick in runtime-console.log")
    })?;
    let record_end_cmd = *by_kind.get("record_end_command").ok_or_else(|| {
        format!("{role} lacks observed record_end_command tick in runtime-console.log")
    })?;
    if let Some(&callback_tick) = by_kind.get("record_end_callback") {
        if callback_tick != record_end_cmd {
            return Err(format!(
                "{role} record_end_command tick ({record_end_cmd}) disagrees with record_end_callback ({callback_tick})"
            ));
        }
    }
    if record_start_tick >= record_end_cmd {
        return Err(format!(
            "{role} observed tick range is empty ({record_start_tick}..{record_end_cmd})"
        ));
    }
    Ok(ObservedTakeTicks {
        role: role.to_string(),
        record_start_tick,
        record_end_tick: record_end_cmd,
        release_tick: by_kind.get("release").copied(),
        detonation_tick: by_kind.get("detonation").copied(),
    })
}

/// Parses `volumedetect` log lines and returns `(mean_volume_db, max_volume_db)`.
pub fn parse_volumedetect_db(log_text: &str) -> Result<(f64, f64), String> {
    let mut mean_db = None;
    let mut max_db = None;
    for line in log_text.lines() {
        if let Some((_, tail)) = line.split_once("mean_volume:") {
            if let Some(val) = tail
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<f64>().ok())
            {
                mean_db = Some(val);
            }
        }
        if let Some((_, tail)) = line.split_once("max_volume:") {
            if let Some(val) = tail
                .split_whitespace()
                .next()
                .and_then(|s| s.parse::<f64>().ok())
            {
                max_db = Some(val);
            }
        }
    }
    let mean = mean_db.ok_or("volumedetect output is missing mean_volume")?;
    let max = max_db.ok_or("volumedetect output is missing max_volume")?;
    if !mean.is_finite() || !max.is_finite() {
        return Err("volumedetect reported non-finite dB values".into());
    }
    Ok((mean, max))
}

/// Trap T-55: Validates measured frame count against BOTH the observed demo tick
/// range (within ±2 frames) AND the raw HLAE WAV duration (within ±1 frame).
pub fn validate_lost_frame_check(
    measured_frames: u64,
    observed_start_tick: i64,
    observed_end_tick: i64,
    tick_rate: f64,
    wav_duration_secs: f64,
) -> Result<LostFrameMetrics, String> {
    if measured_frames == 0 {
        return Err("lost-frame check failed (T-55): video has 0 frames".into());
    }
    if !tick_rate.is_finite() || tick_rate <= 0.0 {
        return Err("lost-frame check failed (T-55): invalid tick rate".into());
    }
    if observed_end_tick <= observed_start_tick {
        return Err("lost-frame check failed (T-55): empty observed tick range".into());
    }
    if !wav_duration_secs.is_finite() || wav_duration_secs <= 0.0 {
        return Err("lost-frame check failed (T-55): invalid WAV duration".into());
    }
    let observed_ticks = (observed_end_tick - observed_start_tick) as f64;
    let expected_frames_from_ticks = (observed_ticks * TARGET_FPS / tick_rate).round() as i64;
    let tick_frame_delta = (measured_frames as i64) - expected_frames_from_ticks;
    if tick_frame_delta.abs() > MAX_TICK_FRAME_DRIFT {
        return Err(format!(
            "lost-frame check failed (T-55): measured {measured_frames} frames vs expected {expected_frames_from_ticks} from observed ticks {observed_start_tick}..={observed_end_tick} (delta {tick_frame_delta}, max ±{MAX_TICK_FRAME_DRIFT})"
        ));
    }
    let expected_frames_from_wav = wav_duration_secs * TARGET_FPS;
    let wav_frame_delta = (measured_frames as f64) - expected_frames_from_wav;
    if wav_frame_delta.abs() > MAX_WAV_FRAME_DRIFT + 1e-6 {
        return Err(format!(
            "lost-frame check failed (T-55): measured {measured_frames} frames vs expected {expected_frames_from_wav:.2} from WAV duration {wav_duration_secs:.4}s (delta {wav_frame_delta:+.2}, max ±{MAX_WAV_FRAME_DRIFT})"
        ));
    }
    Ok(LostFrameMetrics {
        measured_frames,
        expected_frames_from_ticks,
        expected_frames_from_wav,
        tick_frame_delta,
        wav_frame_delta,
    })
}

/// Trap T-57: Verifies that `color_space`, `color_primaries`, and `color_transfer`
/// are all explicitly labeled `bt709`.
pub fn validate_bt709_labels(
    color_space: Option<&str>,
    color_primaries: Option<&str>,
    color_transfer: Option<&str>,
    role: &str,
) -> Result<(String, String, String), String> {
    let cs = color_space.unwrap_or("unknown");
    let cp = color_primaries.unwrap_or("unknown");
    let ct = color_transfer.unwrap_or("unknown");
    if cs != "bt709" || cp != "bt709" || ct != "bt709" {
        return Err(format!(
            "BT.709 color label check failed for {role} (T-57): expected bt709/bt709/bt709, got color_space={cs}, color_primaries={cp}, color_transfer={ct}"
        ));
    }
    Ok((cs.to_string(), cp.to_string(), ct.to_string()))
}

pub fn plan_qc(
    manifest_path: &Path,
    request_path: &Path,
    review_name: &str,
    ffmpeg: &Path,
    ffprobe: &Path,
) -> Result<QcPlan, String> {
    if !review_name_valid(review_name) {
        return Err("choose review or a bounded review-* name".into());
    }
    if !manifest_path.is_absolute()
        || !request_path.is_absolute()
        || !ffmpeg.is_absolute()
        || !ffprobe.is_absolute()
        || !ffmpeg.is_file()
        || !ffprobe.is_file()
    {
        return Err("select an absolute pilot manifest, FFmpeg and FFprobe executable".into());
    }
    let bytes = std::fs::read(manifest_path).map_err(|e| format!("pilot manifest: {e}"))?;
    if bytes.len() > 1024 * 1024 {
        return Err("pilot manifest exceeds 1 MiB".into());
    }
    let manifest: EventPilotManifest =
        serde_json::from_slice(&bytes).map_err(|e| format!("invalid pilot manifest: {e}"))?;
    if request_path.canonicalize().ok() != manifest.request_path.canonicalize().ok() {
        return Err("selected capture request differs from the staged pilot request".into());
    }
    let request_bytes = std::fs::read(request_path).map_err(|e| format!("capture request: {e}"))?;
    if request_bytes.len() > 4 * 1024 * 1024
        || format!("{:x}", Sha256::digest(&request_bytes)) != manifest.request_sha256
    {
        return Err("capture request changed since pilot staging".into());
    }
    let request: CaptureRequest = serde_json::from_slice(&request_bytes)
        .map_err(|e| format!("invalid capture request: {e}"))?;
    if !request.is_supported_version() {
        return Err(format!(
            "unsupported capture request version {}",
            request.version
        ));
    }
    let resolved_pilot_root = manifest
        .output_root
        .canonicalize()
        .map_err(|e| format!("pilot root: {e}"))?;
    if !manifest.is_supported_version()
        || manifest_path
            .parent()
            .and_then(|p| p.canonicalize().ok())
            .as_deref()
            != Some(resolved_pilot_root.as_path())
    {
        return Err("QC requires a supported pilot manifest (v4/v5) in its output root".into());
    }
    let pilot_root = manifest_path
        .parent()
        .ok_or("pilot manifest has no parent")?
        .to_path_buf();
    let console = pilot_root.join("runtime-console.log");
    if manifest.runtime_console_path.canonicalize().ok().as_deref()
        != console.canonicalize().ok().as_deref()
    {
        return Err("pilot manifest points to a different runtime console".into());
    }
    if bounded_size(&console, "runtime console")? > MAX_BATCH_CONSOLE_LOG_BYTES {
        return Err("runtime console exceeds 256 MiB".into());
    }
    let review_root = pilot_root.join(review_name);
    if review_root.exists() {
        return Err("QC review folder already exists; choose a new review-* name".into());
    }

    let pov_screen_stream = manifest.pov_screen_stream
        || (manifest.version >= EVENT_PILOT_MANIFEST_VERSION
            && request.crosshair_mode == CrosshairMode::ScreenStream);

    let mut source_bytes = 0_u64;
    for (short, camera_role, _) in ROLE_SPECS {
        let video = expected_raw_video_path(&pilot_root, camera_role, pov_screen_stream);
        let wav = pilot_root.join(format!("raw-{short}/take0000/audio.wav"));
        if !video
            .canonicalize()
            .map_err(|e| format!("missing raw video {}: {e}", video.display()))?
            .starts_with(&resolved_pilot_root)
            || !wav
                .canonicalize()
                .map_err(|e| format!("missing HLAE WAV {}: {e}", wav.display()))?
                .starts_with(&resolved_pilot_root)
        {
            return Err(format!(
                "{short} raw media resolves outside the pilot folder"
            ));
        }
        let video_bytes = bounded_size(&video, "raw video")?;
        let wav_bytes = bounded_size(&wav, "HLAE WAV")?;
        source_bytes = source_bytes
            .checked_add(video_bytes)
            .and_then(|b| b.checked_add(wav_bytes))
            .ok_or("QC source sizes exceed the supported bound")?;
    }
    let budget = source_bytes
        .checked_add(OUTPUT_ALLOWANCE)
        .ok_or("QC output budget overflow")?;
    if free_bytes(&pilot_root)? < MIN_FREE_BYTES.saturating_add(budget) {
        return Err(format!(
            "QC needs its {} MiB output budget plus 20 GiB free headroom",
            budget.div_ceil(1024 * 1024)
        ));
    }
    Ok(QcPlan {
        pilot_root,
        request_path: request_path.to_path_buf(),
        request_sha256: manifest.request_sha256,
        review_root,
        review_name: review_name.into(),
        ffmpeg: ffmpeg.to_path_buf(),
        ffprobe: ffprobe.to_path_buf(),
        output_budget: budget,
        pov_screen_stream,
    })
}

fn output_size_and_stage(plan: &QcPlan) -> Result<(u64, String), String> {
    if !plan.review_root.exists() {
        return Ok((0, "Waiting for QC output folder".into()));
    }
    let mut total = 0_u64;
    let mut latest = "Checking raw takes".to_string();
    for entry in std::fs::read_dir(&plan.review_root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let meta = entry.metadata().map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("QC wrote an unexpected directory in its review folder".into());
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        if (name.ends_with(".log") || name == "qc-error.txt") && meta.len() > DIAGNOSTIC_LIMIT {
            return Err(format!("QC diagnostic exceeds 8 MiB: {name}"));
        }
        if name.ends_with(".mp4") {
            latest = format!("Muxing or decoding {name}");
        } else if name.ends_with(".png") {
            latest = format!("Extracted proof PNG {name}");
        }
        total = total
            .checked_add(meta.len())
            .ok_or("QC output size overflow")?;
        if total > plan.output_budget {
            return Err("QC output exceeded its input-bound budget".into());
        }
    }
    Ok((total, latest))
}

fn run_owned_qc_step(
    plan: &QcPlan,
    program: PathBuf,
    args: Vec<OsString>,
    environment: Vec<(OsString, OsString)>,
    label: &str,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(String),
) -> Result<(), String> {
    let launch = OwnedLaunch {
        program,
        args,
        current_dir: plan.review_root.clone(),
        environment,
    };
    let mut prior = String::new();
    let mut last_update = Instant::now();
    run_owned_with_monitor(
        launch,
        cancel,
        Duration::from_secs(10 * 60),
        label,
        progress,
        || {
            let (size, stage) = output_size_and_stage(plan)?;
            if free_bytes(&plan.pilot_root)? < MIN_FREE_BYTES {
                return Err("free space fell below the 20 GiB floor".into());
            }
            if stage != prior || last_update.elapsed() >= Duration::from_secs(5) {
                prior = stage.clone();
                last_update = Instant::now();
                return Ok(Some(format!(
                    "{stage}; {} / {} MiB output",
                    size / (1024 * 1024),
                    plan.output_budget / (1024 * 1024)
                )));
            }
            Ok(None)
        },
    )
}

fn write_qc_error(review_root: &Path, message: &str) {
    let trimmed: String = message.chars().take(4000).collect();
    let path = review_root.join("qc-error.txt");
    let _ = std::fs::write(path, trimmed.as_bytes());
}

fn parse_ffprobe_json(path: &Path, label: &str) -> Result<FfprobeOutput, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("missing {label} probe output: {e}"))?;
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(format!("{label} probe output exceeds 4 MiB"));
    }
    serde_json::from_slice(&bytes).map_err(|e| format!("invalid {label} probe JSON: {e}"))
}

fn parse_duration_secs(probe: &FfprobeOutput, label: &str) -> Result<f64, String> {
    let raw = probe
        .format
        .duration
        .as_deref()
        .or_else(|| probe.streams.first().and_then(|s| s.duration.as_deref()))
        .ok_or_else(|| format!("{label} duration missing from ffprobe output"))?;
    let val = raw
        .parse::<f64>()
        .map_err(|_| format!("{label} duration is not numeric: {raw}"))?;
    if !val.is_finite() || val <= 0.0 {
        return Err(format!("{label} duration must be positive, got {val}"));
    }
    Ok(val)
}

fn compute_lineup_hold_tick(request: &CaptureRequest) -> i64 {
    let pre_release = (request.tick_rate * 0.75).round() as i64;
    let third_start = request
        .takes
        .iter()
        .find(|t| t.camera_role == "third_person_reference")
        .map(|t| t.start_tick)
        .unwrap_or(0);
    let pov_start = request
        .takes
        .iter()
        .find(|t| t.camera_role == "player_pov")
        .map(|t| t.start_tick)
        .unwrap_or(0);
    request
        .throw_tick
        .saturating_sub(pre_release)
        .max(third_start)
        .max(pov_start)
}

fn compute_proof_seek_seconds(
    camera_role: &str,
    request: &CaptureRequest,
    observed: &ObservedTakeTicks,
    hold_tick: i64,
    clip_duration_secs: f64,
) -> f64 {
    let raw_secs = match camera_role {
        "player_pov" | "third_person_reference" => {
            (hold_tick - observed.record_start_tick) as f64 / request.tick_rate
        }
        "projectile" => {
            (request.detonate_tick - observed.record_start_tick) as f64 / request.tick_rate
                + DETONATION_PROOF_OFFSET_SECS
        }
        _ => 0.0,
    };
    let max_seek = (clip_duration_secs - (1.0 / TARGET_FPS)).max(0.0);
    raw_secs.clamp(0.0, max_seek)
}

fn verify_png_file(path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("proof PNG missing at {}: {e}", path.display()))?;
    if meta.len() < 24 || meta.len() > 32 * 1024 * 1024 {
        return Err(format!(
            "proof PNG has invalid size ({} bytes): {}",
            meta.len(),
            path.display()
        ));
    }
    let mut header = [0_u8; 8];
    File::open(path)
        .and_then(|mut f| f.read_exact(&mut header))
        .map_err(|e| format!("cannot read proof PNG header {}: {e}", path.display()))?;
    if header != PNG_MAGIC {
        return Err(format!(
            "proof image is not a valid PNG: {}",
            path.display()
        ));
    }
    Ok(())
}

/// Runs native Rust FFmpeg/FFprobe QC, muxing, BT.709 check, lost-frame check,
/// `volumedetect` (`mean_volume > -60 dB`), and 3 proof PNG extractions inside
/// owned Windows Job Objects (zero PowerShell dependency).
pub fn run_qc_with_cancel(
    plan: &QcPlan,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<QcResult, String> {
    if cancel.load(Ordering::Relaxed) {
        return Err("media QC canceled before launch".into());
    }
    if plan.review_root.exists() {
        return Err("QC review folder already exists".into());
    }

    let request_bytes =
        std::fs::read(&plan.request_path).map_err(|e| format!("capture request: {e}"))?;
    if request_bytes.len() > 4 * 1024 * 1024
        || format!("{:x}", Sha256::digest(&request_bytes)) != plan.request_sha256
    {
        return Err("capture request changed before QC".into());
    }
    let request: CaptureRequest = serde_json::from_slice(&request_bytes)
        .map_err(|e| format!("invalid capture request: {e}"))?;

    let console_path = plan.pilot_root.join("runtime-console.log");
    let console = std::fs::read_to_string(&console_path)
        .map_err(|e| format!("cannot read runtime-console.log: {e}"))?;

    let mut observed_by_role = HashMap::new();
    for (_, camera_role, _) in ROLE_SPECS {
        let obs = parse_observed_take_ticks(&console, camera_role)?;
        let planned = request
            .takes
            .iter()
            .find(|t| t.camera_role == camera_role)
            .ok_or_else(|| format!("capture request missing planned {camera_role} take"))?;
        if obs.record_start_tick > planned.start_tick || obs.record_end_tick < planned.end_tick {
            return Err(format!(
                "{camera_role} observed ticks {}..={} do not cover planned {}..={}",
                obs.record_start_tick, obs.record_end_tick, planned.start_tick, planned.end_tick
            ));
        }
        observed_by_role.insert(camera_role, obs);
    }

    std::fs::create_dir(&plan.review_root)
        .map_err(|e| format!("cannot create QC review folder: {e}"))?;

    let hold_tick = compute_lineup_hold_tick(&request);

    let pipeline_result = (|| -> Result<QcResult, String> {
        let mut summaries = Vec::with_capacity(3);
        let mut takes = Vec::with_capacity(3);
        let mut proof_pngs = Vec::with_capacity(3);

        for (short, camera_role, proof_filename) in ROLE_SPECS {
            let short = short_name_for_role(short)?;
            let observed = observed_by_role
                .get(camera_role)
                .ok_or_else(|| format!("missing observed ticks for {camera_role}"))?;
            let raw_video =
                expected_raw_video_path(&plan.pilot_root, camera_role, plan.pov_screen_stream);
            let raw_wav = plan
                .pilot_root
                .join(format!("raw-{short}/take0000/audio.wav"));
            let muxed_mp4 = plan.review_root.join(format!("{short}.mp4"));
            let proof_png = plan.review_root.join(proof_filename);

            // 1. Full raw video decode
            progress(format!("Decoding raw {short} video..."));
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-xerror"),
                    OsString::from("-i"),
                    raw_video.clone().into_os_string(),
                    OsString::from("-map"),
                    OsString::from("0:v:0"),
                    OsString::from("-f"),
                    OsString::from("null"),
                    OsString::from("-"),
                ],
                vec![(
                    OsString::from("FFREPORT"),
                    OsString::from(format!("file={short}-raw-video-decode.log:level=16")),
                )],
                &format!("QC decode raw {short} video"),
                cancel,
                &mut progress,
            )?;

            // 2. Full raw audio decode
            progress(format!("Decoding raw {short} WAV..."));
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-xerror"),
                    OsString::from("-i"),
                    raw_wav.clone().into_os_string(),
                    OsString::from("-map"),
                    OsString::from("0:a:0"),
                    OsString::from("-f"),
                    OsString::from("null"),
                    OsString::from("-"),
                ],
                vec![(
                    OsString::from("FFREPORT"),
                    OsString::from(format!("file={short}-raw-audio-decode.log:level=16")),
                )],
                &format!("QC decode raw {short} audio"),
                cancel,
                &mut progress,
            )?;

            // 3. Lossless video stream copy + AAC audio mux
            progress(format!("Muxing {short}.mp4 (lossless video copy + AAC)..."));
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-xerror"),
                    OsString::from("-y"),
                    OsString::from("-i"),
                    raw_video.clone().into_os_string(),
                    OsString::from("-i"),
                    raw_wav.clone().into_os_string(),
                    OsString::from("-map"),
                    OsString::from("0:v:0"),
                    OsString::from("-map"),
                    OsString::from("1:a:0"),
                    OsString::from("-c:v"),
                    OsString::from("copy"),
                    OsString::from("-c:a"),
                    OsString::from("aac"),
                    OsString::from("-b:a"),
                    OsString::from("192k"),
                    OsString::from("-shortest"),
                    muxed_mp4.clone().into_os_string(),
                ],
                vec![(
                    OsString::from("FFREPORT"),
                    OsString::from(format!("file={short}-mux.log:level=16")),
                )],
                &format!("QC mux {short}"),
                cancel,
                &mut progress,
            )?;

            // 4. Full muxed decode check
            progress(format!("Verifying full decode of {short}.mp4..."));
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-xerror"),
                    OsString::from("-i"),
                    muxed_mp4.clone().into_os_string(),
                    OsString::from("-map"),
                    OsString::from("0:v:0"),
                    OsString::from("-map"),
                    OsString::from("0:a:0"),
                    OsString::from("-f"),
                    OsString::from("null"),
                    OsString::from("-"),
                ],
                vec![(
                    OsString::from("FFREPORT"),
                    OsString::from(format!("file={short}-mux-decode.log:level=16")),
                )],
                &format!("QC full decode {short}.mp4"),
                cancel,
                &mut progress,
            )?;

            // 5. Audio signal level via volumedetect (`mean_volume > -60 dB`)
            progress(format!("Measuring audio level for {short}.mp4..."));
            let signal_log_name = format!("{short}-signal.log");
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("info"),
                    OsString::from("-xerror"),
                    OsString::from("-i"),
                    muxed_mp4.clone().into_os_string(),
                    OsString::from("-map"),
                    OsString::from("0:a:0"),
                    OsString::from("-af"),
                    OsString::from("volumedetect"),
                    OsString::from("-f"),
                    OsString::from("null"),
                    OsString::from("-"),
                ],
                vec![(
                    OsString::from("FFREPORT"),
                    OsString::from(format!("file={signal_log_name}:level=32")),
                )],
                &format!("QC volumedetect {short}"),
                cancel,
                &mut progress,
            )?;
            let signal_text = std::fs::read_to_string(plan.review_root.join(&signal_log_name))
                .map_err(|e| format!("cannot read volumedetect log for {short}: {e}"))?;
            let (mean_audio_db, max_audio_db) = parse_volumedetect_db(&signal_text)
                .map_err(|e| format!("{camera_role} audio measurement failed: {e}"))?;
            if mean_audio_db <= MIN_MEAN_AUDIO_DB {
                return Err(format!(
                    "{camera_role} game audio mean_volume ({mean_audio_db:.1} dB) is at or below {MIN_MEAN_AUDIO_DB:.1} dB threshold"
                ));
            }

            // 6. FFprobe muxed MP4 and raw WAV (BT.709 color + lost-frame check)
            let mux_probe_file = format!("{short}-mux-probe.json");
            let wav_probe_file = format!("{short}-wav-probe.json");
            run_owned_qc_step(
                plan,
                plan.ffprobe.clone(),
                vec![
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-show_streams"),
                    OsString::from("-show_format"),
                    OsString::from("-of"),
                    OsString::from("json"),
                    OsString::from("-o"),
                    OsString::from(&mux_probe_file),
                    muxed_mp4.clone().into_os_string(),
                ],
                Vec::new(),
                &format!("QC ffprobe {short}.mp4"),
                cancel,
                &mut progress,
            )?;
            run_owned_qc_step(
                plan,
                plan.ffprobe.clone(),
                vec![
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-show_streams"),
                    OsString::from("-show_format"),
                    OsString::from("-of"),
                    OsString::from("json"),
                    OsString::from("-o"),
                    OsString::from(&wav_probe_file),
                    raw_wav.clone().into_os_string(),
                ],
                Vec::new(),
                &format!("QC ffprobe {short} WAV"),
                cancel,
                &mut progress,
            )?;

            let mux_probe = parse_ffprobe_json(&plan.review_root.join(&mux_probe_file), short)?;
            let wav_probe = parse_ffprobe_json(
                &plan.review_root.join(&wav_probe_file),
                &format!("{short} WAV"),
            )?;

            let v_streams: Vec<_> = mux_probe
                .streams
                .iter()
                .filter(|s| s.codec_type == "video")
                .collect();
            let a_streams: Vec<_> = mux_probe
                .streams
                .iter()
                .filter(|s| s.codec_type == "audio")
                .collect();
            if v_streams.len() != 1 || a_streams.len() != 1 {
                return Err(format!(
                    "{camera_role} muxed MP4 must have 1 video and 1 audio stream (found {}v/{}a)",
                    v_streams.len(),
                    a_streams.len()
                ));
            }
            let v = v_streams[0];
            let a = a_streams[0];
            let width = v
                .width
                .ok_or_else(|| format!("{camera_role} missing video width"))?;
            let height = v
                .height
                .ok_or_else(|| format!("{camera_role} missing video height"))?;
            if width != 1920 || height != 1080 {
                return Err(format!(
                    "{camera_role} resolution is {width}x{height}, expected 1920x1080"
                ));
            }
            let fps_str = v
                .avg_frame_rate
                .as_deref()
                .filter(|r| *r != "0/0")
                .or(v.r_frame_rate.as_deref())
                .ok_or_else(|| format!("{camera_role} missing frame rate"))?;
            if fps_str != "60/1" {
                return Err(format!(
                    "{camera_role} frame rate is {fps_str}, expected 60/1"
                ));
            }
            let measured_frames = v
                .nb_frames
                .as_deref()
                .ok_or_else(|| format!("{camera_role} missing nb_frames in ffprobe"))?
                .parse::<u64>()
                .map_err(|_| format!("{camera_role} nb_frames is not an integer"))?;

            // Trap T-57: Verify BT.709 color_space / color_primaries / color_transfer
            let (color_space, color_primaries, color_transfer) = validate_bt709_labels(
                v.color_space.as_deref(),
                v.color_primaries.as_deref(),
                v.color_transfer.as_deref(),
                camera_role,
            )?;

            let duration_seconds = parse_duration_secs(&mux_probe, short)?;
            let wav_duration_seconds = parse_duration_secs(&wav_probe, &format!("{short} WAV"))?;

            // Trap T-55: Lost-frame check against observed ticks (±2 frames) & WAV duration (±1 frame)
            let lost_frame = validate_lost_frame_check(
                measured_frames,
                observed.record_start_tick,
                observed.record_end_tick,
                request.tick_rate,
                wav_duration_seconds,
            )?;

            let audio_channels = a
                .channels
                .filter(|&c| c > 0)
                .ok_or_else(|| format!("{camera_role} missing audio channels"))?;
            let audio_sample_rate = a
                .sample_rate
                .as_deref()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|&r| r > 0)
                .ok_or_else(|| format!("{camera_role} missing audio sample rate"))?;

            // 7. Extract proof PNG (lineup / stance / detonation + 0.35 s)
            let seek_secs = compute_proof_seek_seconds(
                camera_role,
                &request,
                observed,
                hold_tick,
                duration_seconds,
            );
            progress(format!("Extracting {proof_filename} at {seek_secs:.3}s..."));
            run_owned_qc_step(
                plan,
                plan.ffmpeg.clone(),
                vec![
                    OsString::from("-nostdin"),
                    OsString::from("-hide_banner"),
                    OsString::from("-v"),
                    OsString::from("error"),
                    OsString::from("-xerror"),
                    OsString::from("-ss"),
                    OsString::from(format!("{seek_secs:.6}")),
                    OsString::from("-i"),
                    muxed_mp4.clone().into_os_string(),
                    OsString::from("-frames:v"),
                    OsString::from("1"),
                    OsString::from("-y"),
                    proof_png.clone().into_os_string(),
                ],
                Vec::new(),
                &format!("QC proof PNG {proof_filename}"),
                cancel,
                &mut progress,
            )?;
            verify_png_file(&proof_png)?;

            let muxed_bytes = std::fs::metadata(&muxed_mp4)
                .map_err(|e| format!("muxed file metadata failed: {e}"))?
                .len();
            let raw_audio_bytes = std::fs::metadata(&raw_wav)
                .map_err(|e| format!("raw WAV metadata failed: {e}"))?
                .len();

            summaries.push(QcSummaryEntry {
                role: short.to_string(),
                camera_role: camera_role.to_string(),
                raw_video_sha256: sha256_file(&raw_video)?,
                raw_audio_sha256: sha256_file(&raw_wav)?,
                muxed_sha256: sha256_file(&muxed_mp4)?,
                raw_video,
                raw_audio: raw_wav.clone(),
                muxed: muxed_mp4.clone(),
                muxed_bytes,
                raw_audio_bytes,
                video_codec: v.codec_name.clone().unwrap_or_else(|| "unknown".into()),
                width,
                height,
                fps: fps_str.to_string(),
                frames: measured_frames,
                color_space,
                color_primaries,
                color_transfer,
                audio_codec: a.codec_name.clone().unwrap_or_else(|| "unknown".into()),
                audio_channels,
                audio_sample_rate,
                duration_seconds,
                wav_duration_seconds,
                mean_audio_db,
                max_audio_db,
                observed_record_start_tick: observed.record_start_tick,
                observed_record_end_tick: observed.record_end_tick,
                expected_frames_from_ticks: lost_frame.expected_frames_from_ticks,
                expected_frames_from_wav: lost_frame.expected_frames_from_wav,
                lost_frame_check_passed: true,
                proof_png: proof_png.clone(),
                raw_video_full_decode: true,
                raw_audio_full_decode: true,
                muxed_full_decode: true,
            });

            takes.push(QcTake {
                role: camera_role.to_string(),
                muxed_mp4,
                hlae_wav: raw_wav,
                observed_record_start_tick: observed.record_start_tick,
                observed_record_end_tick: observed.record_end_tick,
                measured_frames,
                proof_png: proof_png.clone(),
            });
            proof_pngs.push(proof_png);
        }

        let summary_bytes = serde_json::to_vec_pretty(&summaries)
            .map_err(|e| format!("serialize QC summary: {e}"))?;
        std::fs::write(plan.review_root.join("media-qc.json"), &summary_bytes)
            .map_err(|e| format!("write media-qc.json: {e}"))?;

        let post_request_bytes = std::fs::read(&plan.request_path)
            .map_err(|e| format!("capture request after QC: {e}"))?;
        if post_request_bytes.len() > 4 * 1024 * 1024
            || format!("{:x}", Sha256::digest(&post_request_bytes)) != plan.request_sha256
        {
            return Err(
                "capture request changed during technical QC; outputs remain unreviewed".into(),
            );
        }

        let (size, _) = output_size_and_stage(plan)?;
        if size == 0 || size > plan.output_budget {
            return Err("QC output is absent or oversized".into());
        }

        Ok(QcResult {
            review_root: plan.review_root.clone(),
            takes,
            proof_pngs,
        })
    })();

    match pipeline_result {
        Ok(result) => {
            progress("QC/mux completed. All three takes remain unreviewed; inspect the videos and listen before authoring a receipt.".into());
            Ok(result)
        }
        Err(error) => {
            write_qc_error(&plan.review_root, &error);
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_request::{
        CAPTURE_REQUEST_VERSION, PlannedTake, TAKE_END_SPARE_TICKS, ThirdPersonPreset,
    };
    use crate::domain::Vec3;
    use crate::event_pilot::{BT709_FFMPEG_PRESET_ARGS, EVENT_PILOT_MANIFEST_VERSION};
    use std::process::Command;

    fn find_local_ffmpeg_pair() -> Option<(PathBuf, PathBuf)> {
        if let Some(env_ff) = std::env::var_os("DEMOSTRIKE_FFMPEG") {
            let ff = PathBuf::from(env_ff);
            let fp = ff.with_file_name("ffprobe.exe");
            if ff.is_file() && fp.is_file() {
                return Some((ff, fp));
            }
        }
        for path in std::env::split_paths(&std::env::var_os("PATH")?) {
            let ff = path.join("ffmpeg.exe");
            let fp = path.join("ffprobe.exe");
            if ff.is_file() && fp.is_file() {
                return Some((ff, fp));
            }
        }
        None
    }

    #[test]
    fn review_output_name_is_a_single_bounded_child() {
        assert!(review_name_valid("review"));
        assert!(review_name_valid("review-second_attempt"));
        let long = format!("review-{}", "a".repeat(49));
        for name in [
            "../review",
            "review/elsewhere",
            "review-",
            "Review",
            "review-?",
            &long,
        ] {
            assert!(!review_name_valid(name));
        }
    }

    #[test]
    fn expected_raw_video_path_selects_screen_mp4_for_pov_screen_stream_and_ds_event_clean_otherwise()
     {
        let root = Path::new("job");
        // Trap T-27: POV screen stream -> screen.mp4
        assert_eq!(
            expected_raw_video_path(root, "player_pov", true),
            root.join("raw-pov/take0000/screen.mp4")
        );
        // Legacy POV without screen stream -> dsEventClean/video.mp4
        assert_eq!(
            expected_raw_video_path(root, "player_pov", false),
            root.join("raw-pov/take0000/dsEventClean/video.mp4")
        );
        // Third-person and projectile ALWAYS use dsEventClean/video.mp4
        assert_eq!(
            expected_raw_video_path(root, "third_person_reference", true),
            root.join("raw-third/take0000/dsEventClean/video.mp4")
        );
        assert_eq!(
            expected_raw_video_path(root, "projectile", true),
            root.join("raw-projectile/take0000/dsEventClean/video.mp4")
        );
    }

    #[test]
    fn lost_frame_check_enforces_tick_range_plus_minus_2_and_wav_plus_minus_1() {
        // 128 ticks at 64 tick = 2.0 s = 120 frames at 60 fps
        assert!(validate_lost_frame_check(120, 1000, 1128, 64.0, 2.0).is_ok());
        // ±1 frame against WAV & ±2 against ticks passes
        assert!(validate_lost_frame_check(121, 1000, 1128, 64.0, 2.0).is_ok());
        assert!(validate_lost_frame_check(119, 1000, 1128, 64.0, 2.0).is_ok());
        // 2 frames off from ticks when WAV matches passes (±2 tick tolerance, 0 WAV drift)
        assert!(validate_lost_frame_check(118, 1000, 1128, 64.0, 118.0 / 60.0).is_ok());
        // 3 frames off from ticks fails (Trap T-55)
        assert!(
            validate_lost_frame_check(117, 1000, 1128, 64.0, 117.0 / 60.0)
                .unwrap_err()
                .contains("T-55")
        );
        // 2 frames off from WAV duration fails even when ticks match (Trap T-55)
        assert!(
            validate_lost_frame_check(120, 1000, 1128, 64.0, 122.0 / 60.0)
                .unwrap_err()
                .contains("WAV duration")
        );
    }

    #[test]
    fn bt709_label_check_rejects_unlabeled_or_bt601_streams() {
        assert!(
            validate_bt709_labels(Some("bt709"), Some("bt709"), Some("bt709"), "player_pov")
                .is_ok()
        );
        assert!(
            validate_bt709_labels(Some("unknown"), Some("bt709"), Some("bt709"), "player_pov")
                .unwrap_err()
                .contains("T-57")
        );
        assert!(
            validate_bt709_labels(
                Some("smpte170m"),
                Some("smpte170m"),
                Some("smpte170m"),
                "projectile"
            )
            .unwrap_err()
            .contains("T-57")
        );
        assert!(validate_bt709_labels(None, None, None, "third").is_err());
    }

    #[test]
    fn canceled_qc_never_starts_subprocess_or_creates_output() {
        let dir = tempfile::tempdir().unwrap();
        let plan = QcPlan {
            pilot_root: dir.path().to_path_buf(),
            request_path: dir.path().join("request.json"),
            request_sha256: String::new(),
            review_root: dir.path().join("review"),
            review_name: "review".into(),
            ffmpeg: PathBuf::from("missing-ffmpeg"),
            ffprobe: PathBuf::from("missing-ffprobe"),
            output_budget: OUTPUT_ALLOWANCE,
            pov_screen_stream: true,
        };
        let cancel = AtomicBool::new(true);
        assert!(
            run_qc_with_cancel(&plan, &cancel, |_| {})
                .unwrap_err()
                .contains("canceled")
        );
        assert!(!plan.review_root.exists());
    }

    #[test]
    fn oversized_qc_diagnostic_stops_monitor_before_acceptance() {
        let dir = tempfile::tempdir().unwrap();
        let review_root = dir.path().join("review");
        std::fs::create_dir(&review_root).unwrap();
        let log = std::fs::File::create(review_root.join("pov-raw-video-decode.log")).unwrap();
        log.set_len(DIAGNOSTIC_LIMIT + 1).unwrap();
        let plan = QcPlan {
            pilot_root: dir.path().to_path_buf(),
            review_root,
            request_path: dir.path().join("request.json"),
            request_sha256: String::new(),
            review_name: "review".into(),
            ffmpeg: PathBuf::new(),
            ffprobe: PathBuf::new(),
            output_budget: OUTPUT_ALLOWANCE,
            pov_screen_stream: true,
        };
        assert!(
            output_size_and_stage(&plan)
                .unwrap_err()
                .contains("diagnostic exceeds")
        );
    }

    #[cfg(windows)]
    #[test]
    fn native_rust_qc_muxes_bt709_synthetic_takes_checks_lost_frames_audio_and_proof_pngs() {
        let Some((ffmpeg, ffprobe)) = find_local_ffmpeg_pair() else {
            panic!(
                "FFmpeg/FFprobe required for native Rust QC test (set DEMOSTRIKE_FFMPEG or PATH)"
            );
        };

        let dir = tempfile::tempdir().unwrap();
        let pilot_root = dir.path().join("pilot-job");
        std::fs::create_dir_all(pilot_root.join("raw-pov/take0000")).unwrap();
        std::fs::create_dir_all(pilot_root.join("raw-third/take0000/dsEventClean")).unwrap();
        std::fs::create_dir_all(pilot_root.join("raw-projectile/take0000/dsEventClean")).unwrap();

        let demo_path = dir.path().join("synthetic.dem");
        std::fs::write(&demo_path, b"PBDEMS2\0synthetic").unwrap();
        let demo_sha256 = sha256_file(&demo_path).unwrap();
        let demo_bytes = std::fs::metadata(&demo_path).unwrap().len();

        // Short 1.0 s takes (64 ticks at 64 tick, 60 frames at 60 fps) so FFmpeg test runs fast (< 3 s)
        // while exercising exact 1920x1080 60fps BT.709 encode, volumedetect, lost-frame check, and proof PNGs!
        let request = CaptureRequest {
            version: CAPTURE_REQUEST_VERSION,
            demo_path,
            demo_sha256: demo_sha256.clone(),
            demo_bytes,
            match_id: 1001,
            event_id: 1_000_042,
            map: "de_inferno".into(),
            round: 4,
            player_steamid64: "76561198000000001".into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 77,
            observer_slot_candidate: 2,
            tick_rate: 64.0,
            throw_tick: 1050,
            detonate_tick: 1080,
            throw_position: Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            detonate_position: Vec3 {
                x: 100.0,
                y: 100.0,
                z: 0.0,
            },
            flight_samples: vec![[1050.0, 0.0, 0.0, 0.0], [1080.0, 100.0, 100.0, 0.0]],
            takes: vec![
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: 1000,
                    end_tick: 1056,
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: 1000,
                    end_tick: 1056,
                },
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: 1050,
                    end_tick: 1106,
                },
            ],
            throw_yaw: Some(45.0),
            crosshair_mode: CrosshairMode::ScreenStream,
            third_person_preset: ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: TAKE_END_SPARE_TICKS,
        };
        let request_path = dir.path().join("capture-request.json");
        let request_bytes = serde_json::to_vec_pretty(&request).unwrap();
        std::fs::write(&request_path, &request_bytes).unwrap();
        let request_sha256 = format!("{:x}", Sha256::digest(&request_bytes));

        // Use the EXACT BT.709 filter from BT709_FFMPEG_PRESET_ARGS!
        assert!(BT709_FFMPEG_PRESET_ARGS.contains("scale=out_color_matrix=bt709:out_range=tv"));
        let bt709_vf = "scale=out_color_matrix=bt709:out_range=tv,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv";

        // Generate 1920x1080 60fps BT.709 SMPTE bars (60 frames = 1.0 s) and 1.0 s 440Hz sine WAV once, then copy to the 3 takes
        let template_mp4 = dir.path().join("bars-bt709.mp4");
        let template_wav = dir.path().join("sine.wav");
        let status = Command::new(&ffmpeg)
            .args([
                "-nostdin",
                "-hide_banner",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "smptebars=size=1920x1080:rate=60:duration=1.0",
                "-vf",
                bt709_vf,
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-preset",
                "ultrafast",
                "-crf",
                "23",
                "-g",
                "30",
                "-bf",
                "0",
            ])
            .arg(&template_mp4)
            .status()
            .unwrap();
        assert!(
            status.success(),
            "failed to generate synthetic BT.709 test video"
        );

        let status = Command::new(&ffmpeg)
            .args([
                "-nostdin",
                "-hide_banner",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=48000:duration=1.0",
                "-ac",
                "2",
                "-c:a",
                "pcm_s16le",
            ])
            .arg(&template_wav)
            .status()
            .unwrap();
        assert!(status.success(), "failed to generate synthetic sine WAV");

        // Place raw-pov at `screen.mp4` (Trap T-27!) and third/projectile at `dsEventClean/video.mp4`
        std::fs::copy(
            &template_mp4,
            pilot_root.join("raw-pov/take0000/screen.mp4"),
        )
        .unwrap();
        std::fs::copy(
            &template_mp4,
            pilot_root.join("raw-third/take0000/dsEventClean/video.mp4"),
        )
        .unwrap();
        std::fs::copy(
            &template_mp4,
            pilot_root.join("raw-projectile/take0000/dsEventClean/video.mp4"),
        )
        .unwrap();
        for short in ["pov", "third", "projectile"] {
            std::fs::copy(
                &template_wav,
                pilot_root.join(format!("raw-{short}/take0000/audio.wav")),
            )
            .unwrap();
        }

        // Write runtime-console.log with observed tick spans = 64 ticks (1.0 s -> 60 frames)
        // covering planned [1000..1056] (observed 997..1061) and [1050..1106] (observed 1047..1111)
        let console_path = pilot_root.join("runtime-console.log");
        let console_lines = [
            "DEMOSTRIKE_OBSERVE role=player_pov kind=record_start_command tick=997 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001 recordStartTick=997",
            "DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_command tick=1061 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
            "DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_callback tick=1061 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
            "DEMOSTRIKE_OBSERVE role=third_person_reference kind=record_start_command tick=997 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001 recordStartTick=997",
            "DEMOSTRIKE_OBSERVE role=third_person_reference kind=record_end_command tick=1061 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
            "DEMOSTRIKE_OBSERVE role=third_person_reference kind=record_end_callback tick=1061 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
            "DEMOSTRIKE_OBSERVE role=projectile kind=record_start_command tick=1047 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001 recordStartTick=1047",
            "DEMOSTRIKE_OBSERVE role=projectile kind=record_end_command tick=1111 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
            "DEMOSTRIKE_OBSERVE role=projectile kind=record_end_callback tick=1111 entity=3 name=p steamid=76561198000000001 observer=p observerSteamid=76561198000000001 localSteamid=76561198000000001",
        ].join("\n");
        std::fs::write(&console_path, console_lines).unwrap();

        let manifest = EventPilotManifest {
            version: EVENT_PILOT_MANIFEST_VERSION,
            request_path: request_path.clone(),
            request_sha256,
            output_root: pilot_root.clone(),
            staged_demo_path: Some(pilot_root.join("demo.dem")),
            source_demo_sha256: Some(demo_sha256),
            cs2_exe: dir.path().join("cs2.exe"),
            hlae_exe: dir.path().join("HLAE.exe"),
            ffmpeg_exe: ffmpeg.clone(),
            ffprobe_exe: ffprobe.clone(),
            issued_spec_player_value: 3,
            mirv_pov_steamid64: Some("76561198000000001".into()),
            pov_screen_stream: true,
            lead_in_seconds: 5.0,
            cfg_sha256: "0".repeat(64),
            script_sha256: "0".repeat(64),
            video_cfg_sha256: Some("0".repeat(64)),
            runtime_console_path: console_path,
        };
        let manifest_path = pilot_root.join("event-pilot-manifest.json");
        std::fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let plan = plan_qc(&manifest_path, &request_path, "review", &ffmpeg, &ffprobe).unwrap();
        assert!(plan.pov_screen_stream);
        let result = run_qc_with_cancel(&plan, &AtomicBool::new(false), |_| {}).unwrap();
        assert_eq!(result.takes.len(), 3);
        assert_eq!(result.proof_pngs.len(), 3);
        for take in &result.takes {
            assert!(take.muxed_mp4.is_file());
            assert!(take.hlae_wav.is_file());
            assert!(take.proof_png.is_file());
            assert_eq!(take.measured_frames, 60);
        }
        let pov_take = result
            .takes
            .iter()
            .find(|t| t.role == "player_pov")
            .unwrap();
        let proj_take = result
            .takes
            .iter()
            .find(|t| t.role == "projectile")
            .unwrap();
        assert_eq!(pov_take.observed_record_start_tick, 997);
        assert_eq!(proj_take.observed_record_start_tick, 1047);

        let summary_json: Vec<QcSummaryEntry> = serde_json::from_slice(
            &std::fs::read(result.review_root.join("media-qc.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(summary_json.len(), 3);
        for entry in &summary_json {
            assert_eq!(entry.color_space, "bt709");
            assert_eq!(entry.color_primaries, "bt709");
            assert_eq!(entry.color_transfer, "bt709");
            assert!(entry.mean_audio_db > -60.0);
            assert!(entry.lost_frame_check_passed);
            assert_eq!(entry.frames, 60);
        }

        // Negative test: silent audio (anullsrc) MUST fail volumedetect mean_volume > -60 dB!
        let silent_wav = dir.path().join("silent.wav");
        let status = Command::new(&ffmpeg)
            .args([
                "-nostdin",
                "-hide_banner",
                "-v",
                "error",
                "-y",
                "-f",
                "lavfi",
                "-i",
                "anullsrc=r=48000:cl=stereo",
                "-t",
                "1.0",
                "-c:a",
                "pcm_s16le",
            ])
            .arg(&silent_wav)
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::copy(&silent_wav, pilot_root.join("raw-pov/take0000/audio.wav")).unwrap();
        let plan_silent = plan_qc(
            &manifest_path,
            &request_path,
            "review-silent",
            &ffmpeg,
            &ffprobe,
        )
        .unwrap();
        let silent_err =
            run_qc_with_cancel(&plan_silent, &AtomicBool::new(false), |_| {}).unwrap_err();
        assert!(
            silent_err.contains("mean_volume"),
            "expected silent WAV to fail mean_volume check, got: {silent_err}"
        );
    }

    #[cfg(windows)]
    #[test]
    fn bt709_capture_preset_preserves_pure_rgb_and_gray_within_2_levels_after_lossless_mux() {
        let Some((ffmpeg, ffprobe)) = find_local_ffmpeg_pair() else {
            panic!("FFmpeg/FFprobe required for BT.709 color fidelity gate test");
        };

        let dir = tempfile::tempdir().unwrap();
        let src_png = dir.path().join("rgb-quadrants.png");
        let mut img = image::RgbImage::new(1920, 1080);
        for y in 0..1080 {
            for x in 0..1920 {
                let px = match (x < 960, y < 540) {
                    (true, true) => image::Rgb([255, 0, 0]),       // pure red
                    (false, true) => image::Rgb([0, 255, 0]),      // pure green
                    (true, false) => image::Rgb([0, 0, 255]),      // pure blue
                    (false, false) => image::Rgb([128, 128, 128]), // neutral gray
                };
                img.put_pixel(x, y, px);
            }
        }
        img.save(&src_png).unwrap();

        // Parse the exact filter & codec args out of BT709_FFMPEG_PRESET_ARGS!
        let encoded_mp4 = dir.path().join("encoded-bt709.mp4");
        let preset_tokens: Vec<&str> = BT709_FFMPEG_PRESET_ARGS
            .split_whitespace()
            .filter(|tok| *tok != "{QUOTE}{AFX_OUTPUT_FILE}{QUOTE}")
            .collect();
        let status = Command::new(&ffmpeg)
            .args([
                "-nostdin",
                "-hide_banner",
                "-v",
                "error",
                "-y",
                "-loop",
                "1",
                "-framerate",
                "60",
                "-t",
                "0.25",
                "-i",
            ])
            .arg(&src_png)
            .args(&preset_tokens)
            .arg(&encoded_mp4)
            .status()
            .unwrap();
        assert!(status.success(), "BT.709 preset encode failed");

        // Lossless copy + AAC mux (same as native QC)
        let wav = dir.path().join("tone.wav");
        assert!(
            Command::new(&ffmpeg)
                .args([
                    "-nostdin",
                    "-hide_banner",
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    "sine=frequency=440:sample_rate=48000:duration=0.25",
                    "-ac",
                    "2",
                    "-c:a",
                    "pcm_s16le",
                ])
                .arg(&wav)
                .status()
                .unwrap()
                .success()
        );
        let muxed_mp4 = dir.path().join("muxed-bt709.mp4");
        assert!(
            Command::new(&ffmpeg)
                .args(["-nostdin", "-hide_banner", "-v", "error", "-y", "-i"])
                .arg(&encoded_mp4)
                .arg("-i")
                .arg(&wav)
                .args([
                    "-map",
                    "0:v:0",
                    "-map",
                    "1:a:0",
                    "-c:v",
                    "copy",
                    "-c:a",
                    "aac",
                    "-b:a",
                    "192k",
                    "-shortest",
                ])
                .arg(&muxed_mp4)
                .status()
                .unwrap()
                .success()
        );

        // Verify BT.709 labels survive the lossless mux
        let probe_json = dir.path().join("muxed-probe.json");
        assert!(
            Command::new(&ffprobe)
                .args([
                    "-v",
                    "error",
                    "-show_streams",
                    "-show_format",
                    "-of",
                    "json",
                    "-o",
                ])
                .arg(&probe_json)
                .arg(&muxed_mp4)
                .status()
                .unwrap()
                .success()
        );
        let probe = parse_ffprobe_json(&probe_json, "bt709").unwrap();
        let v = probe
            .streams
            .iter()
            .find(|s| s.codec_type == "video")
            .unwrap();
        validate_bt709_labels(
            v.color_space.as_deref(),
            v.color_primaries.as_deref(),
            v.color_transfer.as_deref(),
            "bt709_gate",
        )
        .unwrap();

        // Decode full 1920x1080 frame back to RGB PNG and verify each quadrant within <= 2 levels!
        let decoded_png = dir.path().join("decoded-bt709.png");
        assert!(
            Command::new(&ffmpeg)
                .args(["-nostdin", "-hide_banner", "-v", "error", "-y", "-i"])
                .arg(&muxed_mp4)
                .args(["-frames:v", "1"])
                .arg(&decoded_png)
                .status()
                .unwrap()
                .success()
        );
        let decoded = image::open(&decoded_png).unwrap().to_rgb8();
        assert_eq!(decoded.dimensions(), (1920, 1080));

        let samples = [
            ("red", (480, 270), [255_u8, 0, 0]),
            ("green", (1440, 270), [0_u8, 255, 0]),
            ("blue", (480, 810), [0_u8, 0, 255]),
            ("gray", (1440, 810), [128_u8, 128, 128]),
        ];
        for (name, (x, y), expected) in samples {
            let actual = decoded.get_pixel(x, y).0;
            for ch in 0..3 {
                let diff = actual[ch].abs_diff(expected[ch]);
                assert!(
                    diff <= 2,
                    "BT.709 color drift on {name} channel {ch}: expected {}, got {:?} (diff {diff} > 2)",
                    expected[ch],
                    actual
                );
            }
        }
    }

    #[test]
    fn parses_batch_event_id_markers_and_scales_console_log_limit_for_71_throws() {
        let limit_71 = console_log_limit_for_takes(71 * 3);
        assert!(limit_71 > 16 * 1024 * 1024);
        assert!(limit_71 >= MAX_BATCH_CONSOLE_LOG_BYTES);

        let console = "\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_start_command eventId=1001 tick=400 recordStartTick=400\n\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_command eventId=1001 tick=650\n\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_callback eventId=1001 tick=650\n\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_start_command eventId=1002 tick=1200 recordStartTick=1200\n\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_command eventId=1002 tick=1490\n\
            DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_callback eventId=1002 tick=1490\n";

        let ev1 = parse_observed_take_ticks_for_event(console, Some(1001), "player_pov").unwrap();
        assert_eq!(ev1.record_start_tick, 400);
        assert_eq!(ev1.record_end_tick, 650);

        let ev2 = parse_observed_take_ticks_for_event(console, Some(1002), "player_pov").unwrap();
        assert_eq!(ev2.record_start_tick, 1200);
        assert_eq!(ev2.record_end_tick, 1490);
    }
}
