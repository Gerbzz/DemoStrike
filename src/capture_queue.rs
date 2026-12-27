//! Resumable SQLite-backed batch capture queue for multi-throw capture runs (Wave 5A / ADR-3 / ADR-5).
//!
//! Design highlights:
//! - Groups queued throws by `(match_id, thrower_steamid64)` so CS2 + HLAE launches once per thrower
//!   with `+mirv_pov x<SteamID64> +playdemo <job>/demo.dem` (Trap T-14 / T-07).
//! - Executes all pending takes for a thrower in strict 3-phase tick order:
//!   `player_pov` -> `third_person_reference` -> `projectile` (ADR-3).
//! - Persists job and per-take state (`capture_jobs` and `capture_queue_items`) in `demostrike.sqlite`
//!   so killed or crashed sessions preserve raw files (`keep_raw_on_crash = true`), reconcile finished
//!   takes from disk + `DEMOSTRIKE_OBSERVE` markers, and resume only unfinished takes.
//! - Scales capture timeouts (up to `MAX_CAPTURE_TIMEOUT = 12h`) and console log limits
//!   (`>= 256 MiB`) for full 71-throw / 213-take batches (Trap T-28).
//! - Supports both CurrentLive (`D1`) and HistoricalArchival (`D3`) CS2/HLAE runtime pairs from
//!   `capture_preflight::COMPATIBILITY_MATRIX`.

use crate::capture_preflight::{
    COMPATIBILITY_MATRIX, CapturePreflight, CaptureTools, D1_MAX_PROTOCOL, D1_MIN_PROTOCOL,
    DemoCompatibilityTier, PreflightOptions, RuntimePairSpec, RuntimePairTier,
    classify_demo_protocol, find_compatible_runtime_pair, preflight_capture_with_options,
    require_pilot_runtime, require_task_owned_pilot_runtime, stage_job_demo,
};
use crate::capture_qc::{
    console_log_limit_for_takes, expected_raw_video_path, parse_observed_take_ticks_for_event,
};
use crate::capture_request::{
    CaptureRequest, CaptureRequestOptions, CrosshairMode, PlannedTake, ThirdPersonPreset,
    build_batch_requests, hash_source, is_supported_capture_request_version,
};
use crate::config_guard::ConfigJournalGuard;
use crate::event_pilot::{
    BT709_FFMPEG_PRESET_ARGS, BT709_FFMPEG_PRESET_NAME, EVENT_PILOT_LEAD_IN_SECS,
    format_camera_command, hud_setup_commands, projectile_camera_plan, resolve_throw_yaw_deg,
    resolve_video_cfg_contents, third_person_camera_pose,
};
use crate::owned_capture::{
    OwnedLaunch, StalledLogWatchdog, capture_timeout_for_planned_takes, run_owned_with_watchdog,
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub const BATCH_MANIFEST_VERSION: u32 = 1;

const PHASE_SPECS: [(QueueTakePhase, &str, &str, i64); 3] = [
    (QueueTakePhase::PlayerPov, "player_pov", "pov", 0),
    (
        QueueTakePhase::ThirdPersonReference,
        "third_person_reference",
        "third",
        1,
    ),
    (QueueTakePhase::Projectile, "projectile", "projectile", 2),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueTakePhase {
    PlayerPov,
    ThirdPersonReference,
    Projectile,
}

impl QueueTakePhase {
    pub fn role(self) -> &'static str {
        match self {
            Self::PlayerPov => "player_pov",
            Self::ThirdPersonReference => "third_person_reference",
            Self::Projectile => "projectile",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::PlayerPov => "pov",
            Self::ThirdPersonReference => "third",
            Self::Projectile => "projectile",
        }
    }

    pub fn phase_order(self) -> i64 {
        match self {
            Self::PlayerPov => 0,
            Self::ThirdPersonReference => 1,
            Self::Projectile => 2,
        }
    }

    pub fn from_role(role: &str) -> Result<Self, String> {
        PHASE_SPECS
            .iter()
            .find(|(_, r, _, _)| *r == role)
            .map(|(phase, _, _, _)| *phase)
            .ok_or_else(|| format!("unsupported capture camera role: {role}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueJobStatus {
    Queued,
    Running,
    Paused,
    PartiallyCompleted,
    Completed,
    Failed,
    Canceled,
}

impl QueueJobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::PartiallyCompleted => "partially_completed",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "paused" => Ok(Self::Paused),
            "partially_completed" => Ok(Self::PartiallyCompleted),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "canceled" => Ok(Self::Canceled),
            other => Err(format!("unknown capture_jobs status: {other}")),
        }
    }

    pub fn is_resumable(self) -> bool {
        matches!(
            self,
            Self::Queued | Self::Paused | Self::PartiallyCompleted | Self::Failed | Self::Canceled
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueItemStatus {
    Pending,
    InProgress,
    Captured,
    QcPassed,
    Failed,
    Canceled,
}

impl QueueItemStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in_progress",
            Self::Captured => "captured",
            Self::QcPassed => "qc_passed",
            Self::Failed => "failed",
            Self::Canceled => "canceled",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "pending" => Ok(Self::Pending),
            "in_progress" => Ok(Self::InProgress),
            "captured" => Ok(Self::Captured),
            "qc_passed" => Ok(Self::QcPassed),
            "failed" => Ok(Self::Failed),
            "canceled" => Ok(Self::Canceled),
            other => Err(format!("unknown capture_queue_items status: {other}")),
        }
    }

    pub fn is_finished(self) -> bool {
        matches!(self, Self::Captured | Self::QcPassed)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tier", rename_all = "snake_case")]
pub enum RuntimeTierSelection {
    CurrentLive,
    HistoricalArchival {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        cs2_patch_version: Option<String>,
    },
}

impl Default for RuntimeTierSelection {
    fn default() -> Self {
        Self::CurrentLive
    }
}

impl RuntimeTierSelection {
    pub fn tier_key(&self) -> &'static str {
        match self {
            Self::CurrentLive => "current_live",
            Self::HistoricalArchival { .. } => "historical_archival",
        }
    }
}

/// Resolves the target CS2 + HLAE compatibility pair for `selection` and optional demo protocol.
pub fn resolve_runtime_pair_for_tier(
    selection: &RuntimeTierSelection,
    demo_network_protocol: Option<i32>,
) -> Result<&'static RuntimePairSpec, String> {
    match selection {
        RuntimeTierSelection::CurrentLive => {
            let live = COMPATIBILITY_MATRIX
                .iter()
                .find(|spec| spec.tier == RuntimePairTier::CurrentLive)
                .ok_or("missing CurrentLive runtime entry in COMPATIBILITY_MATRIX")?;
            if let Some(proto) = demo_network_protocol {
                let verdict = classify_demo_protocol(proto, None, false);
                if verdict.tier == DemoCompatibilityTier::D2RequiresUpgrade {
                    return Err(format!(
                        "demo protocol {proto} is D2 legacy; run opt-in cs2-demo-upgrade before queuing or select a D3 historical runtime"
                    ));
                }
                if proto < D1_MIN_PROTOCOL || proto > D1_MAX_PROTOCOL {
                    return Err(format!(
                        "demo protocol {proto} is outside D1 CurrentLive support ({D1_MIN_PROTOCOL}..={D1_MAX_PROTOCOL}); select HistoricalArchival (D3)"
                    ));
                }
            }
            Ok(live)
        }
        RuntimeTierSelection::HistoricalArchival { cs2_patch_version } => {
            if let Some(target_ver) = cs2_patch_version
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let spec = COMPATIBILITY_MATRIX
                    .iter()
                    .find(|spec| {
                        spec.tier == RuntimePairTier::HistoricalArchival
                            && spec.cs2_patch_version == target_ver
                    })
                    .ok_or_else(|| {
                        format!("unknown D3 historical CS2 patch version: {target_ver}")
                    })?;
                if let Some(proto) = demo_network_protocol {
                    if proto < spec.min_demo_protocol || proto > spec.max_demo_protocol {
                        return Err(format!(
                            "demo protocol {proto} is outside D3 runtime {target_ver} ({}..={})",
                            spec.min_demo_protocol, spec.max_demo_protocol
                        ));
                    }
                }
                return Ok(spec);
            }
            if let Some(proto) = demo_network_protocol {
                return COMPATIBILITY_MATRIX
                    .iter()
                    .find(|spec| {
                        spec.tier == RuntimePairTier::HistoricalArchival
                            && proto >= spec.min_demo_protocol
                            && proto <= spec.max_demo_protocol
                    })
                    .ok_or_else(|| {
                        format!(
                            "no D3 historical archival CS2/HLAE pair covers demo protocol {proto}"
                        )
                    });
            }
            COMPATIBILITY_MATRIX
                .iter()
                .find(|spec| spec.tier == RuntimePairTier::HistoricalArchival)
                .ok_or_else(|| "no HistoricalArchival entries in COMPATIBILITY_MATRIX".into())
        }
    }
}

/// Validates discovered `CapturePreflight` runtime versions against a queued batch job's runtime target.
pub fn validate_batch_runtime_preflight(
    preflight: &CapturePreflight,
    selection: &RuntimeTierSelection,
) -> Result<&'static RuntimePairSpec, String> {
    if !preflight.issues.is_empty() {
        return Err(format!(
            "batch capture preflight has blocking issues: {}",
            preflight.issues.join("; ")
        ));
    }
    if preflight.event_id.is_none() || preflight.demo_sha256.is_none() {
        return Err("batch capture requires preflight of a selected throw and source demo".into());
    }
    let (Some(cs2_ver), Some(hlae_ver)) = (
        preflight.cs2_patch_version.as_deref(),
        preflight.hlae_version.as_deref(),
    ) else {
        return Err("batch capture requires verified CS2 and HLAE version markers".into());
    };
    let detected = find_compatible_runtime_pair(cs2_ver, hlae_ver).ok_or_else(|| {
        format!("detected CS2 {cs2_ver} / HLAE {hlae_ver} is not in COMPATIBILITY_MATRIX")
    })?;
    let expected = resolve_runtime_pair_for_tier(selection, preflight.demo_network_protocol)?;
    if detected.cs2_patch_version != expected.cs2_patch_version
        || detected.hlae_version != expected.hlae_version
    {
        return Err(format!(
            "detected runtime CS2 {} / HLAE {} does not match queued {:?} target CS2 {} / HLAE {}",
            detected.cs2_patch_version,
            detected.hlae_version,
            selection,
            expected.cs2_patch_version,
            expected.hlae_version
        ));
    }
    Ok(detected)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchEnqueueOptions {
    pub batch_root: PathBuf,
    #[serde(default)]
    pub runtime_tier: RuntimeTierSelection,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demo_network_protocol: Option<i32>,
    #[serde(default = "default_true")]
    pub keep_raw_on_crash: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureJobRecord {
    pub id: i64,
    pub match_id: i64,
    pub demo_path: PathBuf,
    pub demo_sha256: String,
    pub thrower_steamid64: String,
    pub thrower_name: String,
    pub observer_slot_candidate: i64,
    pub runtime_tier: String,
    pub cs2_patch_target: Option<String>,
    pub hlae_version_target: Option<String>,
    pub crosshair_mode: CrosshairMode,
    pub third_person_preset: ThirdPersonPreset,
    pub job_root: PathBuf,
    pub status: QueueJobStatus,
    pub launch_count: i64,
    pub attempt_count: i64,
    pub keep_raw_on_crash: bool,
    pub timeout_seconds: u64,
    pub console_log_limit_bytes: u64,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub total_items: i64,
    pub finished_items: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureQueueItem {
    pub id: i64,
    pub job_id: i64,
    pub event_id: i64,
    pub round_number: i64,
    pub throw_tick: i64,
    pub detonate_tick: i64,
    pub camera_role: String,
    pub phase_order: i64,
    pub start_tick: i64,
    pub end_tick: i64,
    pub raw_dir: PathBuf,
    pub raw_video_path: PathBuf,
    pub raw_wav_path: PathBuf,
    pub request_json_path: PathBuf,
    pub status: QueueItemStatus,
    pub observed_start_tick: Option<i64>,
    pub observed_end_tick: Option<i64>,
    pub raw_video_sha256: Option<String>,
    pub raw_wav_sha256: Option<String>,
    pub attempts: i64,
    pub last_error: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureJobDetail {
    pub job: CaptureJobRecord,
    pub items: Vec<CaptureQueueItem>,
    #[serde(default)]
    pub radar: Vec<RadarTask>,
}

/// Radar is produced offline once per event, independently of the three HLAE takes.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadarTask {
    pub event_id: i64,
    pub status: String,
    pub lineup_hold_ms: i64,
    pub hold_tick: Option<i64>,
    pub report: Option<crate::replay2d::RadarRenderReport>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRecoveryReport {
    pub job_id: i64,
    pub status: QueueJobStatus,
    pub recovered_items: usize,
    pub preserved_partial_items: usize,
    pub remaining_pending_items: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchPlannedTakeManifest {
    pub item_id: i64,
    pub event_id: i64,
    pub camera_role: String,
    pub phase_order: i64,
    pub start_tick: i64,
    pub end_tick: i64,
    pub raw_dir: PathBuf,
    pub raw_video_path: PathBuf,
    pub raw_wav_path: PathBuf,
    pub request_path: PathBuf,
    pub request_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchPilotManifest {
    pub version: u32,
    pub job_id: i64,
    pub match_id: i64,
    pub thrower_steamid64: String,
    pub output_root: PathBuf,
    pub staged_demo_path: PathBuf,
    pub source_demo_sha256: String,
    pub cs2_exe: PathBuf,
    pub hlae_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub ffprobe_exe: PathBuf,
    pub runtime_tier: RuntimeTierSelection,
    pub issued_spec_player_value: i64,
    pub pov_screen_stream: bool,
    pub lead_in_seconds: f64,
    pub timeout_seconds: u64,
    pub console_log_limit_bytes: u64,
    pub keep_raw_on_crash: bool,
    pub cfg_sha256: String,
    pub script_sha256: String,
    pub video_cfg_sha256: String,
    pub runtime_console_path: PathBuf,
    pub takes: Vec<BatchPlannedTakeManifest>,
}

/// Ensures `capture_jobs` and `capture_queue_items` exist idempotently inside `demostrike.sqlite`.
pub fn ensure_capture_queue_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA busy_timeout = 5000;
         PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS capture_jobs (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             match_id INTEGER NOT NULL,
             demo_path TEXT NOT NULL,
             demo_sha256 TEXT NOT NULL,
             thrower_steamid64 TEXT NOT NULL,
             thrower_name TEXT NOT NULL DEFAULT '',
             observer_slot_candidate INTEGER NOT NULL,
             runtime_tier TEXT NOT NULL,
             cs2_patch_target TEXT,
             hlae_version_target TEXT,
             crosshair_mode TEXT NOT NULL,
             third_person_preset TEXT NOT NULL,
             job_root TEXT NOT NULL,
             status TEXT NOT NULL,
             launch_count INTEGER NOT NULL DEFAULT 0,
             attempt_count INTEGER NOT NULL DEFAULT 0,
             keep_raw_on_crash INTEGER NOT NULL DEFAULT 1,
             timeout_seconds INTEGER NOT NULL,
             console_log_limit_bytes INTEGER NOT NULL,
             last_error TEXT,
             created_at TEXT NOT NULL,
             updated_at TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_capture_jobs_status
             ON capture_jobs(status, id);
         CREATE INDEX IF NOT EXISTS idx_capture_jobs_match_thrower
             ON capture_jobs(match_id, thrower_steamid64);
         CREATE TABLE IF NOT EXISTS capture_queue_items (
             id INTEGER PRIMARY KEY AUTOINCREMENT,
             job_id INTEGER NOT NULL REFERENCES capture_jobs(id) ON DELETE CASCADE,
             event_id INTEGER NOT NULL,
             round_number INTEGER NOT NULL,
             throw_tick INTEGER NOT NULL,
             detonate_tick INTEGER NOT NULL,
             camera_role TEXT NOT NULL,
             phase_order INTEGER NOT NULL,
             start_tick INTEGER NOT NULL,
             end_tick INTEGER NOT NULL,
             raw_dir TEXT NOT NULL,
             raw_video_path TEXT NOT NULL,
             raw_wav_path TEXT NOT NULL,
             request_json_path TEXT NOT NULL,
             status TEXT NOT NULL,
             observed_start_tick INTEGER,
             observed_end_tick INTEGER,
             raw_video_sha256 TEXT,
             raw_wav_sha256 TEXT,
             attempts INTEGER NOT NULL DEFAULT 0,
             last_error TEXT,
             updated_at TEXT NOT NULL,
             UNIQUE(job_id, event_id, camera_role)
         );
         CREATE INDEX IF NOT EXISTS idx_capture_items_job_phase
             ON capture_queue_items(job_id, phase_order, start_tick, event_id);
         CREATE TABLE IF NOT EXISTS capture_radar_tasks (
             job_id INTEGER NOT NULL REFERENCES capture_jobs(id) ON DELETE CASCADE,
             event_id INTEGER NOT NULL,
             request_sha256 TEXT NOT NULL,
             status TEXT NOT NULL CHECK(status IN ('queued','rendering','completed','failed')),
             lineup_hold_ms INTEGER NOT NULL,
             hold_tick INTEGER,
             report TEXT,
             error TEXT,
             PRIMARY KEY(job_id,event_id)
         );",
    )
    .map_err(|e| format!("cannot initialize capture queue schema: {e}"))
}

pub struct CaptureQueueStore {
    db_path: PathBuf,
}

impl CaptureQueueStore {
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, String> {
        let path = db_path.as_ref().to_path_buf();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create queue database directory: {e}"))?;
        }
        let store = Self { db_path: path };
        let conn = store.connect()?;
        ensure_capture_queue_schema(&conn)?;
        Ok(store)
    }

    pub fn db_path(&self) -> &Path {
        &self.db_path
    }

    pub fn connect(&self) -> Result<Connection, String> {
        let conn = Connection::open(&self.db_path).map_err(|e| {
            format!(
                "cannot open capture queue sqlite {}: {e}",
                self.db_path.display()
            )
        })?;
        ensure_capture_queue_schema(&conn)?;
        Ok(conn)
    }

    /// Queries native throws from `match_database` and enqueues grouped thrower jobs.
    pub fn enqueue_event_ids(
        &self,
        match_database: &Path,
        event_ids: &[i64],
        request_options: CaptureRequestOptions,
        options: &BatchEnqueueOptions,
    ) -> Result<Vec<CaptureJobRecord>, String> {
        if event_ids.is_empty() {
            return Err("select at least one grenade throw to enqueue".into());
        }
        let requests = build_batch_requests(match_database, event_ids, request_options)?;
        // build_batch_requests has already verified each distinct source.
        self.enqueue_verified_requests(&requests, options)
    }

    /// Validates `requests`, groups throws by `(match_id, thrower_steamid64)` so CS2 launches
    /// once per thrower, persists immutable per-event request JSONs, and inserts `capture_jobs` +
    /// `capture_queue_items` atomically inside one SQLite transaction.
    pub fn enqueue_capture_requests(
        &self,
        requests: &[CaptureRequest],
        options: &BatchEnqueueOptions,
    ) -> Result<Vec<CaptureJobRecord>, String> {
        let mut verified = HashMap::new();
        for req in requests {
            validate_batch_capture_request(req)?;
            if !req.demo_path.is_file() {
                return Err(format!(
                    "source demo is missing: {}",
                    req.demo_path.display()
                ));
            }
            let identity = match verified.entry(&req.demo_path) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(hash_source(&req.demo_path)?)
                }
            };
            if identity.0 != req.demo_sha256 || identity.1 != req.demo_bytes {
                return Err(format!("source demo changed for event {}", req.event_id));
            }
        }
        self.enqueue_verified_requests(requests, options)
    }

    fn enqueue_verified_requests(
        &self,
        requests: &[CaptureRequest],
        options: &BatchEnqueueOptions,
    ) -> Result<Vec<CaptureJobRecord>, String> {
        if requests.is_empty() {
            return Err("batch capture queue requires at least one throw request".into());
        }
        if !options.batch_root.is_absolute() || options.batch_root.to_string_lossy().contains('"') {
            return Err("batch_root must be an absolute path without quotes".into());
        }
        let runtime_pair =
            resolve_runtime_pair_for_tier(&options.runtime_tier, options.demo_network_protocol)?;

        let mut grouped: BTreeMap<(i64, String), Vec<&CaptureRequest>> = BTreeMap::new();
        let mut seen = std::collections::HashSet::new();
        for req in requests {
            validate_batch_capture_request(req)?;
            if !seen.insert(req.event_id) {
                return Err(format!(
                    "duplicate capture request for event {}",
                    req.event_id
                ));
            }
            grouped
                .entry((req.match_id, req.player_steamid64.clone()))
                .or_default()
                .push(req);
        }

        fs::create_dir_all(&options.batch_root).map_err(|e| {
            format!(
                "cannot create batch_root {}: {e}",
                options.batch_root.display()
            )
        })?;

        let mut conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        let tx = conn
            .transaction()
            .map_err(|e| format!("cannot begin enqueue transaction: {e}"))?;
        let mut created_job_ids = Vec::with_capacity(grouped.len());
        let mut job_dirs = Vec::with_capacity(grouped.len());
        let has_players: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='players')",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;

        for ((match_id, steamid), mut group_reqs) in grouped {
            group_reqs.sort_by_key(|r| (r.throw_tick, r.round, r.event_id));
            let first = group_reqs[0];
            for req in &group_reqs {
                if req.demo_sha256 != first.demo_sha256
                    || req.demo_path != first.demo_path
                    || req.observer_slot_candidate != first.observer_slot_candidate
                    || req.crosshair_mode != first.crosshair_mode
                    || req.third_person_preset != first.third_person_preset
                {
                    return Err(format!(
                        "throws for match {match_id} player {steamid} disagree on demo/observer/preset settings"
                    ));
                }
            }

            let all_planned: Vec<PlannedTake> = group_reqs
                .iter()
                .flat_map(|r| r.takes.iter().cloned())
                .collect();
            let timeout_secs = capture_timeout_for_planned_takes(
                &all_planned,
                first.tick_rate,
                EVENT_PILOT_LEAD_IN_SECS,
            )
            .as_secs();
            let log_limit = console_log_limit_for_takes(all_planned.len());
            let crosshair_json = serde_json::to_string(&first.crosshair_mode)
                .map_err(|e| e.to_string())?
                .trim_matches('"')
                .to_string();
            let preset_json = serde_json::to_string(&first.third_person_preset)
                .map_err(|e| e.to_string())?
                .trim_matches('"')
                .to_string();

            let temp_root = options
                .batch_root
                .join(format!("pending-{match_id}-{steamid}"));

            tx.execute(
                "INSERT INTO capture_jobs (
                    match_id, demo_path, demo_sha256, thrower_steamid64, thrower_name,
                    observer_slot_candidate, runtime_tier, cs2_patch_target, hlae_version_target,
                    crosshair_mode, third_person_preset, job_root, status, launch_count,
                    attempt_count, keep_raw_on_crash, timeout_seconds, console_log_limit_bytes,
                    last_error, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, '', ?5, ?6, ?7, ?8, ?9, ?10, ?11, 'queued', 0, 0, ?12, ?13, ?14, NULL, ?15, ?15)",
                params![
                    match_id,
                    first.demo_path.to_string_lossy().as_ref(),
                    first.demo_sha256,
                    steamid,
                    first.observer_slot_candidate,
                    options.runtime_tier.tier_key(),
                    runtime_pair.cs2_patch_version,
                    runtime_pair.hlae_version,
                    crosshair_json,
                    preset_json,
                    temp_root.to_string_lossy().as_ref(),
                    i64::from(options.keep_raw_on_crash),
                    i64::try_from(timeout_secs).unwrap_or(i64::MAX),
                    i64::try_from(log_limit).unwrap_or(i64::MAX),
                    now,
                ],
            )
            .map_err(|e| format!("cannot insert capture_jobs row: {e}"))?;

            let job_id = tx.last_insert_rowid();
            // Never overwrite earlier captures when a database is moved or restored.
            // TempDir removes only this transaction's new files on rollback.
            let dir = tempfile::Builder::new()
                .prefix(&format!("job-{job_id}-m{match_id}-{steamid}-"))
                .tempdir_in(&options.batch_root)
                .map_err(|e| format!("cannot create capture job directory: {e}"))?;
            let job_root = dir.path();
            fs::create_dir(job_root.join("requests"))
                .map_err(|e| format!("cannot create {}: {e}", job_root.display()))?;
            let name: Option<String> = if has_players {
                tx.query_row(
                    "SELECT name FROM players WHERE match_id=?1 AND steamid=?2",
                    params![match_id, steamid],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?
            } else {
                None
            };
            tx.execute(
                "UPDATE capture_jobs SET job_root = ?2, thrower_name = ?3 WHERE id = ?1",
                params![
                    job_id,
                    job_root.to_string_lossy().as_ref(),
                    name.unwrap_or_default()
                ],
            )
            .map_err(|e| format!("cannot update capture_jobs.job_root: {e}"))?;

            let pov_screen_stream = first.crosshair_mode == CrosshairMode::ScreenStream;
            for req in group_reqs {
                let req_path = job_root
                    .join("requests")
                    .join(format!("event-{}.json", req.event_id));
                let req_bytes = serde_json::to_vec_pretty(req)
                    .map_err(|e| format!("cannot serialize capture request: {e}"))?;
                fs::write(&req_path, &req_bytes)
                    .map_err(|e| format!("cannot write {}: {e}", req_path.display()))?;
                tx.execute(
                    "INSERT INTO capture_radar_tasks(job_id,event_id,request_sha256,status,lineup_hold_ms)
                     VALUES (?1,?2,?3,'queued',?4)",
                    params![job_id,req.event_id,sha(&req_bytes),crate::edit_handoff::DEFAULT_LINEUP_HOLD_MS],
                ).map_err(|e| format!("cannot queue radar for event {}: {e}", req.event_id))?;

                let event_take_root = job_root
                    .join("takes")
                    .join(format!("event-{}", req.event_id));
                for (phase, role, short, phase_order) in PHASE_SPECS {
                    let take = req
                        .takes
                        .iter()
                        .find(|t| t.camera_role == role)
                        .ok_or_else(|| format!("event {} missing {role} take", req.event_id))?;
                    let raw_dir = event_take_root.join(format!("raw-{short}"));
                    let raw_video =
                        expected_raw_video_path(&event_take_root, role, pov_screen_stream);
                    let raw_wav = raw_dir.join("take0000/audio.wav");

                    tx.execute(
                        "INSERT INTO capture_queue_items (
                            job_id, event_id, round_number, throw_tick, detonate_tick,
                            camera_role, phase_order, start_tick, end_tick,
                            raw_dir, raw_video_path, raw_wav_path, request_json_path,
                            status, attempts, updated_at
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, 'pending', 0, ?14)",
                        params![
                            job_id,
                            req.event_id,
                            req.round,
                            req.throw_tick,
                            req.detonate_tick,
                            phase.role(),
                            phase_order,
                            take.start_tick,
                            take.end_tick,
                            raw_dir.to_string_lossy().as_ref(),
                            raw_video.to_string_lossy().as_ref(),
                            raw_wav.to_string_lossy().as_ref(),
                            req_path.to_string_lossy().as_ref(),
                            now,
                        ],
                    )
                    .map_err(|e| format!("cannot insert capture_queue_items row: {e}"))?;
                }
            }
            created_job_ids.push(job_id);
            job_dirs.push(dir);
        }

        tx.commit()
            .map_err(|e| format!("cannot commit batch queue transaction: {e}"))?;
        for dir in job_dirs {
            let _ = dir.keep();
        }

        let mut out = Vec::with_capacity(created_job_ids.len());
        for job_id in created_job_ids {
            out.push(self.get_job_detail(job_id)?.job);
        }
        Ok(out)
    }

    pub fn list_jobs(&self) -> Result<Vec<CaptureJobRecord>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT j.id, j.match_id, j.demo_path, j.demo_sha256, j.thrower_steamid64,
                        j.thrower_name, j.observer_slot_candidate, j.runtime_tier,
                        j.cs2_patch_target, j.hlae_version_target, j.crosshair_mode,
                        j.third_person_preset, j.job_root, j.status, j.launch_count,
                        j.attempt_count, j.keep_raw_on_crash, j.timeout_seconds,
                        j.console_log_limit_bytes, j.last_error, j.created_at, j.updated_at,
                        (SELECT COUNT(*) FROM capture_queue_items i WHERE i.job_id = j.id) AS total_items,
                        (SELECT COUNT(*) FROM capture_queue_items i WHERE i.job_id = j.id AND i.status IN ('captured', 'qc_passed')) AS finished_items
                 FROM capture_jobs j
                 ORDER BY j.id ASC",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], map_job_row)
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(rows)
    }

    pub fn get_job_detail(&self, job_id: i64) -> Result<CaptureJobDetail, String> {
        let conn = self.connect()?;
        let job = conn
            .query_row(
                "SELECT j.id, j.match_id, j.demo_path, j.demo_sha256, j.thrower_steamid64,
                        j.thrower_name, j.observer_slot_candidate, j.runtime_tier,
                        j.cs2_patch_target, j.hlae_version_target, j.crosshair_mode,
                        j.third_person_preset, j.job_root, j.status, j.launch_count,
                        j.attempt_count, j.keep_raw_on_crash, j.timeout_seconds,
                        j.console_log_limit_bytes, j.last_error, j.created_at, j.updated_at,
                        (SELECT COUNT(*) FROM capture_queue_items i WHERE i.job_id = j.id),
                        (SELECT COUNT(*) FROM capture_queue_items i WHERE i.job_id = j.id AND i.status IN ('captured', 'qc_passed'))
                 FROM capture_jobs j WHERE j.id = ?1",
                params![job_id],
                map_job_row,
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("capture job {job_id} not found"))?;
        let items = load_job_items(&conn, job_id, false)?;
        let mut stmt = conn
            .prepare(
                "SELECT event_id,status,lineup_hold_ms,hold_tick,report,error
             FROM capture_radar_tasks WHERE job_id=?1 ORDER BY event_id",
            )
            .map_err(|e| e.to_string())?;
        let radar = stmt
            .query_map([job_id], |row| {
                let json: Option<String> = row.get(4)?;
                let report = json
                    .map(|s| serde_json::from_str(&s))
                    .transpose()
                    .map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            4,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?;
                Ok(RadarTask {
                    event_id: row.get(0)?,
                    status: row.get(1)?,
                    lineup_hold_ms: row.get(2)?,
                    hold_tick: row.get(3)?,
                    report,
                    error: row.get(5)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        Ok(CaptureJobDetail { job, items, radar })
    }

    /// Returns unfinished items for `job_id` in strict 3-phase tick order:
    /// `player_pov` (phase 0) -> `third_person_reference` (phase 1) -> `projectile` (phase 2),
    /// ordered by ascending `start_tick` within each phase.
    pub fn pending_takes_for_job(&self, job_id: i64) -> Result<Vec<CaptureQueueItem>, String> {
        let conn = self.connect()?;
        load_job_items(&conn, job_id, true)
    }

    /// Return the immutable plan shared by the three captures and their radar.
    /// Jobs from older releases have no digest and must be queued again for PiP.
    pub fn radar_request(&self, job_id: i64, event_id: i64) -> Result<CaptureRequest, String> {
        let conn = self.connect()?;
        let (path, digest): (String, String) = conn
            .query_row(
                "SELECT i.request_json_path,r.request_sha256 FROM capture_radar_tasks r
             JOIN capture_queue_items i USING(job_id,event_id)
             WHERE r.job_id=?1 AND r.event_id=?2 AND i.camera_role='player_pov'",
                params![job_id, event_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("no queued radar for capture job {job_id}, throw {event_id}"))?;
        let bytes =
            fs::read(&path).map_err(|e| format!("cannot read queued request {path}: {e}"))?;
        if sha(&bytes) != digest {
            return Err(format!(
                "capture request changed for job {job_id}, throw {event_id}"
            ));
        }
        let req: CaptureRequest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        validate_batch_capture_request(&req)?;
        Ok(req)
    }

    /// Atomically claims the oldest `queued` job for execution.
    pub fn claim_next_job(&self) -> Result<Option<CaptureJobDetail>, String> {
        let mut conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        let tx = conn
            .transaction()
            .map_err(|e| format!("cannot start claim transaction: {e}"))?;
        let next_id: Option<i64> = tx
            .query_row(
                "SELECT id FROM capture_jobs WHERE status = 'queued' ORDER BY id ASC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let Some(job_id) = next_id else {
            return Ok(None);
        };
        tx.execute(
            "UPDATE capture_jobs
             SET status = 'running', attempt_count = attempt_count + 1, updated_at = ?2, last_error = NULL
             WHERE id = ?1",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE capture_queue_items
             SET status = 'in_progress', attempts = attempts + 1, updated_at = ?2, last_error = NULL
             WHERE job_id = ?1 AND status NOT IN ('captured', 'qc_passed')",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        self.get_job_detail(job_id).map(Some)
    }

    pub fn record_launch_started(&self, job_id: i64) -> Result<(), String> {
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_jobs SET launch_count = launch_count + 1, updated_at = ?2 WHERE id = ?1",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn mark_take_captured(
        &self,
        item_id: i64,
        observed_start_tick: i64,
        observed_end_tick: i64,
        raw_video_sha256: &str,
        raw_wav_sha256: &str,
    ) -> Result<(), String> {
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        let changed = conn
            .execute(
                "UPDATE capture_queue_items
                 SET status = 'captured',
                     observed_start_tick = ?2,
                     observed_end_tick = ?3,
                     raw_video_sha256 = ?4,
                     raw_wav_sha256 = ?5,
                     last_error = NULL,
                     updated_at = ?6
                 WHERE id = ?1",
                params![
                    item_id,
                    observed_start_tick,
                    observed_end_tick,
                    raw_video_sha256,
                    raw_wav_sha256,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!("capture queue item {item_id} not found"));
        }
        Ok(())
    }

    pub fn mark_take_qc_passed(&self, item_id: i64) -> Result<(), String> {
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        let changed = conn
            .execute(
                "UPDATE capture_queue_items
                 SET status = 'qc_passed', last_error = NULL, updated_at = ?2
                 WHERE id = ?1 AND status IN ('captured', 'qc_passed')",
                params![item_id, now],
            )
            .map_err(|e| e.to_string())?;
        if changed == 0 {
            return Err(format!(
                "capture queue item {item_id} must be captured before marking qc_passed"
            ));
        }
        Ok(())
    }

    pub fn mark_take_failed(&self, item_id: i64, error: &str) -> Result<(), String> {
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_queue_items
             SET status = CASE WHEN status IN ('captured', 'qc_passed') THEN status ELSE 'failed' END,
                 last_error = ?2,
                 updated_at = ?3
             WHERE id = ?1",
            params![item_id, error, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pause_job(&self, job_id: i64) -> Result<CaptureJobRecord, String> {
        let detail = self.get_job_detail(job_id)?;
        if detail.job.status == QueueJobStatus::Completed {
            return Err("cannot pause an already completed capture job".into());
        }
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_jobs SET status = 'paused', updated_at = ?2 WHERE id = ?1",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE capture_queue_items
             SET status = 'pending', updated_at = ?2
             WHERE job_id = ?1 AND status = 'in_progress'",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(self.get_job_detail(job_id)?.job)
    }

    pub fn cancel_job(&self, job_id: i64) -> Result<CaptureJobRecord, String> {
        let detail = self.get_job_detail(job_id)?;
        if detail.job.status == QueueJobStatus::Completed {
            return Err("cannot cancel an already completed capture job".into());
        }
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_jobs SET status = 'canceled', updated_at = ?2 WHERE id = ?1",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE capture_queue_items
             SET status = 'canceled', updated_at = ?2
             WHERE job_id = ?1 AND status NOT IN ('captured', 'qc_passed')",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(self.get_job_detail(job_id)?.job)
    }

    /// Re-queues a paused/partially-completed/failed/canceled job while preserving all
    /// already `captured` / `qc_passed` takes and recalculating timeout/log budgets for what remains.
    pub fn resume_job(&self, job_id: i64) -> Result<CaptureJobDetail, String> {
        let detail = self.get_job_detail(job_id)?;
        if detail.job.status == QueueJobStatus::Completed {
            return Err(format!("capture job {job_id} is already completed"));
        }
        if detail.job.status == QueueJobStatus::Running {
            return Err(format!(
                "capture job {job_id} is currently running; run crash recovery first if orphaned"
            ));
        }
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_queue_items
             SET status = 'pending', updated_at = ?2
             WHERE job_id = ?1 AND status IN ('in_progress', 'failed', 'canceled')",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;

        let remaining_items = load_job_items(&conn, job_id, true)?;
        if remaining_items.is_empty() {
            conn.execute(
                "UPDATE capture_jobs SET status = 'completed', last_error = NULL, updated_at = ?2 WHERE id = ?1",
                params![job_id, now],
            )
            .map_err(|e| e.to_string())?;
        } else {
            let remaining_planned: Vec<PlannedTake> = remaining_items
                .iter()
                .map(|it| PlannedTake {
                    camera_role: it.camera_role.clone(),
                    start_tick: it.start_tick,
                    end_tick: it.end_tick,
                })
                .collect();
            let tick_rate = remaining_items
                .first()
                .and_then(|it| fs::read(&it.request_json_path).ok())
                .and_then(|raw| serde_json::from_slice::<CaptureRequest>(&raw).ok())
                .map(|req| req.tick_rate)
                .unwrap_or(64.0);
            let timeout_secs = capture_timeout_for_planned_takes(
                &remaining_planned,
                tick_rate,
                EVENT_PILOT_LEAD_IN_SECS,
            )
            .as_secs();
            let log_limit = console_log_limit_for_takes(remaining_planned.len());
            conn.execute(
                "UPDATE capture_jobs
                 SET status = 'queued',
                     timeout_seconds = ?2,
                     console_log_limit_bytes = ?3,
                     last_error = NULL,
                     updated_at = ?4
                 WHERE id = ?1",
                params![
                    job_id,
                    i64::try_from(timeout_secs).unwrap_or(i64::MAX),
                    i64::try_from(log_limit).unwrap_or(i64::MAX),
                    now
                ],
            )
            .map_err(|e| e.to_string())?;
        }
        self.get_job_detail(job_id)
    }

    /// Reconciles finished raw files and `DEMOSTRIKE_OBSERVE` console markers for `job_id`,
    /// promoting verified on-disk takes to `captured` and preserving crash artifacts.
    pub fn reconcile_job_disk_artifacts(
        &self,
        job_id: i64,
        launch_error: Option<&str>,
    ) -> Result<BatchRecoveryReport, String> {
        let detail = self.get_job_detail(job_id)?;
        let mut combined_console = String::new();
        let active_console = detail.job.job_root.join("runtime-console.log");
        if active_console.is_file() {
            if let Ok(text) = fs::read_to_string(&active_console) {
                combined_console.push_str(&text);
                combined_console.push('\n');
            }
        }
        let logs_dir = detail.job.job_root.join("logs");
        if logs_dir.is_dir() {
            if let Ok(entries) = fs::read_dir(&logs_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_file() {
                        if let Ok(text) = fs::read_to_string(&path) {
                            combined_console.push_str(&text);
                            combined_console.push('\n');
                        }
                    }
                }
            }
        }

        let mut recovered_items = 0_usize;
        let mut preserved_partial_items = 0_usize;
        let conn = self.connect()?;
        let now = chrono::Utc::now().to_rfc3339();

        for item in &detail.items {
            if item.status.is_finished() {
                continue;
            }
            let has_video = item
                .raw_video_path
                .metadata()
                .map(|m| m.is_file() && m.len() > 0)
                .unwrap_or(false);
            let has_wav = item
                .raw_wav_path
                .metadata()
                .map(|m| m.is_file() && m.len() > 0)
                .unwrap_or(false);
            let observed = if !combined_console.is_empty() {
                parse_observed_take_ticks_for_event(
                    &combined_console,
                    Some(item.event_id),
                    &item.camera_role,
                )
                .ok()
            } else {
                None
            };

            if has_video && has_wav {
                if let Some(obs) = observed {
                    let (video_sha, _) = hash_source(&item.raw_video_path)?;
                    let (wav_sha, _) = hash_source(&item.raw_wav_path)?;
                    conn.execute(
                        "UPDATE capture_queue_items
                         SET status = 'captured',
                             observed_start_tick = ?2,
                             observed_end_tick = ?3,
                             raw_video_sha256 = ?4,
                             raw_wav_sha256 = ?5,
                             last_error = NULL,
                             updated_at = ?6
                         WHERE id = ?1",
                        params![
                            item.id,
                            obs.record_start_tick,
                            obs.record_end_tick,
                            video_sha,
                            wav_sha,
                            now
                        ],
                    )
                    .map_err(|e| e.to_string())?;
                    recovered_items += 1;
                    continue;
                }
            }

            if has_video || has_wav || item.raw_dir.join("take0000").exists() {
                preserved_partial_items += 1;
            }
            let new_item_status = if launch_error.is_some() {
                "failed"
            } else {
                "pending"
            };
            conn.execute(
                "UPDATE capture_queue_items
                 SET status = CASE WHEN status = 'canceled' THEN 'canceled' ELSE ?2 END,
                     last_error = COALESCE(?3, last_error),
                     updated_at = ?4
                 WHERE id = ?1 AND status NOT IN ('captured', 'qc_passed')",
                params![item.id, new_item_status, launch_error, now],
            )
            .map_err(|e| e.to_string())?;
        }

        let refreshed = load_job_items(&conn, job_id, false)?;
        let total = refreshed.len();
        let finished = refreshed
            .iter()
            .filter(|it| it.status.is_finished())
            .count();
        let remaining = total.saturating_sub(finished);
        let new_status = if total > 0 && remaining == 0 {
            QueueJobStatus::Completed
        } else if finished > 0 {
            QueueJobStatus::PartiallyCompleted
        } else if launch_error.is_some() || detail.job.status == QueueJobStatus::Running {
            QueueJobStatus::Failed
        } else {
            detail.job.status
        };

        let recorded_err = if remaining == 0 {
            None
        } else {
            launch_error.map(str::to_string).or_else(|| {
                if detail.job.status == QueueJobStatus::Running {
                    Some("interrupted by crash or process exit; raw files preserved".into())
                } else {
                    detail.job.last_error.clone()
                }
            })
        };
        conn.execute(
            "UPDATE capture_jobs SET status = ?2, last_error = ?3, updated_at = ?4 WHERE id = ?1",
            params![job_id, new_status.as_str(), recorded_err, now],
        )
        .map_err(|e| e.to_string())?;

        Ok(BatchRecoveryReport {
            job_id,
            status: new_status,
            recovered_items,
            preserved_partial_items,
            remaining_pending_items: remaining,
        })
    }

    /// Startup recovery: reconciles any `running` jobs interrupted by a process/OS crash,
    /// preserving raw files and promoting verified takes on disk to `captured`.
    pub fn reconcile_and_recover_crashed_jobs(&self) -> Result<Vec<BatchRecoveryReport>, String> {
        let jobs = self.list_jobs()?;
        let mut reports = Vec::new();
        for job in jobs {
            if job.status == QueueJobStatus::Running {
                reports.push(self.reconcile_job_disk_artifacts(
                    job.id,
                    Some("interrupted while running; crash recovery preserved artifacts"),
                )?);
            }
        }
        Ok(reports)
    }
}

fn validate_batch_capture_request(req: &CaptureRequest) -> Result<(), String> {
    if !is_supported_capture_request_version(req.version) {
        return Err(format!(
            "unsupported capture request version {}",
            req.version
        ));
    }
    if req.match_id <= 0
        || req.event_id <= 0
        || req.demo_bytes == 0
        || req.demo_sha256.len() != 64
        || !req.demo_sha256.bytes().all(|b| b.is_ascii_hexdigit())
        || !(1.0..=1024.0).contains(&req.tick_rate)
        || req.throw_tick < 0
        || req.throw_tick >= req.detonate_tick
        || req.detonate_tick > i64::from(i32::MAX)
    {
        return Err(format!(
            "event {} has invalid demo identity or timing",
            req.event_id
        ));
    }
    if req.takes.len() != 3
        || !(0..=128).contains(&req.observer_slot_candidate)
        || req.flight_samples.len() < 2
    {
        return Err(format!(
            "event {} has invalid take count, observer candidate, or flight trajectory",
            req.event_id
        ));
    }
    if req.player_steamid64.is_empty() || !req.player_steamid64.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(format!(
            "event {} player_steamid64 must contain ASCII digits",
            req.event_id
        ));
    }
    for role in ["player_pov", "third_person_reference", "projectile"] {
        let take = req
            .takes
            .iter()
            .find(|t| t.camera_role == role)
            .ok_or_else(|| format!("event {} missing required role {role}", req.event_id))?;
        if take.start_tick < 96
            || take.start_tick >= take.end_tick
            || take.end_tick > i64::from(i32::MAX)
        {
            return Err(format!(
                "event {} has invalid {role} tick range {}..{}",
                req.event_id, take.start_tick, take.end_tick
            ));
        }
    }
    Ok(())
}

fn map_job_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<CaptureJobRecord> {
    let crosshair_str: String = row.get(10)?;
    let preset_str: String = row.get(11)?;
    let status_str: String = row.get(13)?;
    let keep_raw_int: i64 = row.get(16)?;
    let timeout_i64: i64 = row.get(17)?;
    let log_limit_i64: i64 = row.get(18)?;
    let crosshair_mode: CrosshairMode =
        serde_json::from_str(&format!("\"{crosshair_str}\"")).unwrap_or_default();
    let third_person_preset: ThirdPersonPreset =
        serde_json::from_str(&format!("\"{preset_str}\"")).unwrap_or_default();
    let status = QueueJobStatus::parse(&status_str).unwrap_or(QueueJobStatus::Failed);
    Ok(CaptureJobRecord {
        id: row.get(0)?,
        match_id: row.get(1)?,
        demo_path: PathBuf::from(row.get::<_, String>(2)?),
        demo_sha256: row.get(3)?,
        thrower_steamid64: row.get(4)?,
        thrower_name: row.get(5)?,
        observer_slot_candidate: row.get(6)?,
        runtime_tier: row.get(7)?,
        cs2_patch_target: row.get(8)?,
        hlae_version_target: row.get(9)?,
        crosshair_mode,
        third_person_preset,
        job_root: PathBuf::from(row.get::<_, String>(12)?),
        status,
        launch_count: row.get(14)?,
        attempt_count: row.get(15)?,
        keep_raw_on_crash: keep_raw_int != 0,
        timeout_seconds: u64::try_from(timeout_i64.max(0)).unwrap_or(0),
        console_log_limit_bytes: u64::try_from(log_limit_i64.max(0)).unwrap_or(0),
        last_error: row.get(19)?,
        created_at: row.get(20)?,
        updated_at: row.get(21)?,
        total_items: row.get(22)?,
        finished_items: row.get(23)?,
    })
}

fn load_job_items(
    conn: &Connection,
    job_id: i64,
    only_unfinished: bool,
) -> Result<Vec<CaptureQueueItem>, String> {
    let filter_clause = if only_unfinished {
        "AND status NOT IN ('captured', 'qc_passed')"
    } else {
        ""
    };
    let sql = format!(
        "SELECT id, job_id, event_id, round_number, throw_tick, detonate_tick,
                camera_role, phase_order, start_tick, end_tick,
                raw_dir, raw_video_path, raw_wav_path, request_json_path,
                status, observed_start_tick, observed_end_tick,
                raw_video_sha256, raw_wav_sha256, attempts, last_error, updated_at
         FROM capture_queue_items
         WHERE job_id = ?1 {filter_clause}
         ORDER BY phase_order ASC, start_tick ASC, event_id ASC"
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![job_id], |row| {
            let status_str: String = row.get(14)?;
            Ok(CaptureQueueItem {
                id: row.get(0)?,
                job_id: row.get(1)?,
                event_id: row.get(2)?,
                round_number: row.get(3)?,
                throw_tick: row.get(4)?,
                detonate_tick: row.get(5)?,
                camera_role: row.get(6)?,
                phase_order: row.get(7)?,
                start_tick: row.get(8)?,
                end_tick: row.get(9)?,
                raw_dir: PathBuf::from(row.get::<_, String>(10)?),
                raw_video_path: PathBuf::from(row.get::<_, String>(11)?),
                raw_wav_path: PathBuf::from(row.get::<_, String>(12)?),
                request_json_path: PathBuf::from(row.get::<_, String>(13)?),
                status: QueueItemStatus::parse(&status_str).unwrap_or(QueueItemStatus::Pending),
                observed_start_tick: row.get(15)?,
                observed_end_tick: row.get(16)?,
                raw_video_sha256: row.get(17)?,
                raw_wav_sha256: row.get(18)?,
                attempts: row.get(19)?,
                last_error: row.get(20)?,
                updated_at: row.get(21)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn json(value: &str) -> String {
    serde_json::to_string(value).unwrap()
}

/// Builds the single-boot, 3-phase tick-ordered batch HLAE JS controller
/// (`player_pov` -> `third_person_reference` -> `projectile`, ascending tick per phase).
pub fn build_batch_capture_script(
    requests_by_event: &HashMap<i64, CaptureRequest>,
    ordered_items: &[CaptureQueueItem],
    issued_spec_player_value: i64,
) -> Result<String, String> {
    if ordered_items.is_empty() {
        return Err("cannot build batch capture script with zero pending takes".into());
    }

    let mut clips = Vec::with_capacity(ordered_items.len());
    for item in ordered_items {
        let req = requests_by_event
            .get(&item.event_id)
            .ok_or_else(|| format!("missing CaptureRequest for queued event {}", item.event_id))?;
        let take = req
            .takes
            .iter()
            .find(|t| t.camera_role == item.camera_role)
            .ok_or_else(|| {
                format!(
                    "event {} missing planned take {}",
                    item.event_id, item.camera_role
                )
            })?;

        let lead_in_ticks = (req.tick_rate * EVENT_PILOT_LEAD_IN_SECS).round() as i64;
        let record_start = take.start_tick - 3;
        let record_end = req.record_end_tick(take);
        let jump = (take.start_tick - lead_in_ticks).max(97);
        let spectate = ((jump + take.start_tick) / 2)
            .max(jump + 1)
            .min((record_start - 1).max(jump + 1));
        if !(jump < spectate && spectate < record_start) {
            return Err(format!(
                "event {} {} take start tick {} cannot separate seek/spectate lead-in",
                item.event_id, item.camera_role, take.start_tick
            ));
        }

        let record_command = format!("mirv_streams record name \"{}\"", slash(&item.raw_dir));
        let hud_cmds: Vec<String> = hud_setup_commands(&item.camera_role, req.crosshair_mode)
            .into_iter()
            .map(json)
            .collect();
        let throw_yaw = resolve_throw_yaw_deg(req);

        let (initial_camera, actions) = match item.camera_role.as_str() {
            "projectile" => {
                let (initial, actions) = projectile_camera_plan(req);
                (Some(initial), actions)
            }
            "third_person_reference" => {
                let p = req.throw_position;
                let (pos, target, fov) =
                    third_person_camera_pose([p.x, p.y, p.z], throw_yaw, req.third_person_preset);
                (Some(format_camera_command(pos, target, fov)), Vec::new())
            }
            _ => (None, Vec::new()),
        };

        let initial_camera_js = match initial_camera {
            Some(cmd) => json(&cmd),
            None => "null".to_string(),
        };

        clips.push(format!(
            "{{eventId:{event_id},role:{role},throwTick:{throw_tick},detonateTick:{detonate_tick},recordName:{rec_name},jump:{jump},spectate:{spectate},start:{record_start},end:{record_end},pov:{pov},hudSetup:[{hud}],initialCamera:{initial},actions:[{actions}]}}",
            event_id = item.event_id,
            role = json(&item.camera_role),
            throw_tick = req.throw_tick,
            detonate_tick = req.detonate_tick,
            rec_name = json(&record_command),
            pov = json(&format!(
                "mirv_input end; spec_mode 1; spec_player {issued_spec_player_value}"
            )),
            hud = hud_cmds.join(","),
            initial = initial_camera_js,
            actions = actions.join(","),
        ));
    }

    Ok(format!(
        r#"(() => {{
  const listener = "demostrike-batch-capture-v1";
  const clips = [
{clips}
  ];
  let index = 0, phase = "boot", lastTick, sawPreStart = false, actionIndex = 0;
  const current = () => clips[index];
  // Trap T-02: HLAE >= v2.193.1 returns uint32_t handles (0xFFFFFFFF invalid).
  const resolveHandle = h => (h !== undefined && h !== null && mirv.isHandleValid(h))
    ? mirv.getEntityFromIndex(mirv.getHandleEntryIndex(h))
    : null;
  const observe = (kind, tick) => {{
    const clip = current();
    const controller = mirv.getEntityFromIndex({issued});
    const name = controller && controller.isPlayerController()
      ? controller.getSanitizedPlayerName() : "MISSING_CONTROLLER";
    const safeName = name.replace(/[^a-zA-Z0-9_]/g, "_");
    const steamId = controller && controller.isPlayerController() &&
      typeof controller.getSteamId === "function"
      ? String(controller.getSteamId()) : "MISSING_STEAM_ID";
    const localController = mirv.getEntityFromSplitScreenPlayer(0);
    const localName = localController && localController.isPlayerController()
      ? localController.getSanitizedPlayerName() : "NO_LOCAL_CONTROLLER";
    const localSteamId = localController && localController.isPlayerController() &&
      typeof localController.getSteamId === "function"
      ? String(localController.getSteamId()) : "";
    const localPawn = localController ? resolveHandle(localController.getPlayerPawnHandle()) : null;
    const targetPawn = localPawn ? resolveHandle(localPawn.getObserverTargetHandle()) : null;
    const targetController = targetPawn ? resolveHandle(targetPawn.getPlayerControllerHandle()) : null;
    const hasObserverTarget = targetController && targetController.isPlayerController();
    const targetName = hasObserverTarget
      ? targetController.getSanitizedPlayerName()
      : (localSteamId ? localName : "NO_OBSERVER_TARGET");
    const targetSteamId = hasObserverTarget && typeof targetController.getSteamId === "function"
      ? String(targetController.getSteamId())
      : (localSteamId || "MISSING_TARGET_STEAM_ID");
    const extraStart = kind === "record_start_command" ? (" recordStartTick=" + tick) : "";
    const marker = "DEMOSTRIKE_OBSERVE role=" + clip.role +
      " kind=" + kind + " eventId=" + clip.eventId + " tick=" + tick + " entity={issued} name=" + safeName +
      " steamid=" + steamId.replace(/[^0-9]/g, "") +
      " observer=" + targetName.replace(/[^a-zA-Z0-9_]/g, "_") +
      " observerSteamid=" + targetSteamId.replace(/[^0-9]/g, "") +
      " localSteamid=" + localSteamId.replace(/[^0-9]/g, "") +
      extraStart;
    mirv.message(marker + "\n"); mirv.exec("echo " + marker);
    if (kind === "setup" || kind === "release") {{
      mirv.exec("status_json"); mirv.exec("status");
    }}
  }};
  const seek = () => {{
    phase = "seeking"; lastTick = undefined; sawPreStart = false; actionIndex = 0;
    mirv.exec("mirv_input end");
    mirv.exec("demo_gototick " + current().jump);
  }};
  mirv.events.recordEnd.on(listener, () => {{
    if (phase !== "await_record_end") return;
    observe("record_end_callback", mirv.getDemoTick());
    index++;
    if (index === clips.length) {{ phase = "done"; mirv.exec("quit"); }}
    else seek();
  }});
  mirv.events.clientFrameStageNotify.on(listener, event => {{
    if (event.isBefore || phase === "done" || !mirv.isPlayingDemo()) return;
    const tick = mirv.getDemoTick();
    if (tick === undefined || tick < 0 || tick === lastTick) return;
    lastTick = tick; const clip = current();
    if (phase === "boot" && tick >= 96) {{ seek(); return; }}
    if (phase === "seeking") {{
      if (tick < clip.start) sawPreStart = true;
      if (!sawPreStart) return;
      phase = "spectating";
      return;
    }}
    if (phase === "spectating" && tick >= clip.spectate) {{
      mirv.exec(clip.pov); phase = "waiting";
      return;
    }}
    if (phase === "waiting" && tick >= clip.start) {{
      for (const cmd of clip.hudSetup) {{ mirv.exec(cmd); }}
      if (clip.initialCamera !== null) {{ mirv.exec(clip.initialCamera); }}
      mirv.exec(clip.recordName);
      mirv.exec("mirv_streams record start");
      phase = "recording";
      observe("record_start_command", tick); observe("setup", tick);
    }}
    if (phase === "recording") {{
      if (tick >= clip.throwTick && !clip.releaseObserved) {{
        clip.releaseObserved = true; observe("release", tick);
      }}
      if (tick >= clip.detonateTick && !clip.detonationObserved) {{
        clip.detonationObserved = true; observe("detonation", tick);
      }}
      while (actionIndex < clip.actions.length && clip.actions[actionIndex][0] <= tick) {{
        mirv.exec(clip.actions[actionIndex][1]); actionIndex++;
      }}
      if (tick >= clip.end) {{
        observe("record_end_command", tick);
        phase = "await_record_end"; mirv.exec("mirv_streams record end");
      }}
    }}
  }});
}})();
"#,
        clips = clips.join(",\n"),
        issued = issued_spec_player_value,
    ))
}

/// Builds `cfg/demostrike_batch_capture.cfg` using ADR-3 BT.709 FFmpeg settings.
pub fn build_batch_capture_cfg(runtime_console_path: &Path, script_path: &Path) -> String {
    format!(
        "con_logfile \"{}\"\n\
         echo [DemoStrike] offline batch capture v1 loaded\n\
         sv_cheats 1\n\
         cl_showdemooverlay 0\n\
         spec_show_xray 0\n\
         cl_demo_predict 0\n\
         engine_no_focus_sleep 0\n\
         volume 1\n\
         snd_mute_losefocus 0\n\
         snd_voipvolume 0\n\
         snd_musicvolume 0\n\
         snd_menumusic_volume 0\n\
         snd_roundstart_volume 0\n\
         snd_roundaction_volume 0\n\
         snd_roundend_volume 0\n\
         snd_mvp_volume 0\n\
         snd_mapobjective_volume 0\n\
         snd_tensecondwarning_volume 0\n\
         snd_deathcamera_volume 0\n\
         mirv_fix demoClock 1\n\
         mirv_fix voiceUi 0\n\
         mirv_endofmatch 0\n\
         mirv_endofmatch pause 1\n\
         mirv_snd_timescale 1\n\
         mirv_streams record fps 60\n\
         mirv_streams record startMovieWav 1\n\
         mirv_streams record screen enabled 0\n\
         mirv_streams settings add ffmpeg {BT709_FFMPEG_PRESET_NAME} \"{BT709_FFMPEG_PRESET_ARGS}\"\n\
         mirv_streams add normal dsEventClean\n\
         mirv_streams edit dsEventClean capture beforeUi\n\
         mirv_streams edit dsEventClean settings {BT709_FFMPEG_PRESET_NAME}\n\
         mirv_script_load \"{}\"\n",
        slash(runtime_console_path),
        slash(script_path),
    )
}

fn archive_previous_logs_and_partial_takes(
    job: &CaptureJobRecord,
    pending_items: &[CaptureQueueItem],
) -> Result<(), String> {
    let logs_dir = job.job_root.join("logs");
    fs::create_dir_all(&logs_dir).map_err(|e| e.to_string())?;
    let active_console = job.job_root.join("runtime-console.log");
    if active_console.is_file() {
        let mut idx = job.attempt_count.max(1);
        let mut dest = logs_dir.join(format!("runtime-console-attempt-{idx}.log"));
        while dest.exists() {
            idx += 1;
            dest = logs_dir.join(format!("runtime-console-attempt-{idx}.log"));
        }
        fs::rename(&active_console, &dest).map_err(|e| {
            format!(
                "cannot archive prior runtime-console.log before resume ({}): {e}",
                dest.display()
            )
        })?;
    }

    for item in pending_items {
        let partial_take = item.raw_dir.join("take0000");
        if partial_take.exists() {
            if job.keep_raw_on_crash {
                let mut idx = job.attempt_count.max(1);
                let mut preserved = item
                    .raw_dir
                    .join(format!("crash-preserved-attempt-{idx}-take0000"));
                while preserved.exists() {
                    idx += 1;
                    preserved = item
                        .raw_dir
                        .join(format!("crash-preserved-attempt-{idx}-take0000"));
                }
                fs::rename(&partial_take, &preserved).map_err(|e| {
                    format!(
                        "cannot preserve crash partial raw folder {}: {e}",
                        partial_take.display()
                    )
                })?;
            } else {
                fs::remove_dir_all(&partial_take).map_err(|e| {
                    format!(
                        "cannot clear partial raw folder {}: {e}",
                        partial_take.display()
                    )
                })?;
            }
        }
        fs::create_dir_all(&item.raw_dir).map_err(|e| {
            format!(
                "cannot create raw take folder {}: {e}",
                item.raw_dir.display()
            )
        })?;
    }
    Ok(())
}

/// Stages a single thrower batch job from SQLite (writing `cfg/*`, hardlinking `<job>/demo.dem`,
/// archiving prior logs/crash artifacts without deleting them, and emitting `batch-job-manifest.json`).
pub fn stage_batch_job_with_options(
    store: &CaptureQueueStore,
    job_id: i64,
    tools: &CaptureTools,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
    video_cfg_template: Option<&Path>,
) -> Result<PathBuf, String> {
    let detail = store.get_job_detail(job_id)?;
    let job = &detail.job;
    let pending = store.pending_takes_for_job(job_id)?;
    if pending.is_empty() {
        return Err(format!(
            "capture job {job_id} has no remaining takes to stage"
        ));
    }

    require_pilot_runtime(&tools.cs2_exe, &job.job_root, journal)?;

    let first_req_path = &pending[0].request_json_path;
    let preflight = preflight_capture_with_options(first_req_path, tools, preflight_options)?;
    let runtime_tier = if job.runtime_tier == "historical_archival" {
        RuntimeTierSelection::HistoricalArchival {
            cs2_patch_version: job.cs2_patch_target.clone(),
        }
    } else {
        RuntimeTierSelection::CurrentLive
    };
    validate_batch_runtime_preflight(&preflight, &runtime_tier)?;

    let mut requests_by_event = HashMap::new();
    let mut request_hashes = HashMap::new();
    let conn = store.connect()?;
    for item in &pending {
        if !requests_by_event.contains_key(&item.event_id) {
            let bytes = fs::read(&item.request_json_path).map_err(|e| {
                format!(
                    "cannot read staged request {}: {e}",
                    item.request_json_path.display()
                )
            })?;
            let digest = sha(&bytes);
            let expected: Option<String> = conn.query_row(
                "SELECT request_sha256 FROM capture_radar_tasks WHERE job_id=?1 AND event_id=?2",
                params![job_id, item.event_id], |row| row.get(0)
            ).optional().map_err(|e| e.to_string())?;
            if expected.is_some_and(|hash| hash != digest) {
                return Err(format!(
                    "capture request changed for job {job_id}, throw {}",
                    item.event_id
                ));
            }
            let req: CaptureRequest = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            validate_batch_capture_request(&req)?;
            if req.event_id != item.event_id
                || req.match_id != job.match_id
                || req.demo_sha256 != job.demo_sha256
                || req.demo_path != job.demo_path
                || req.player_steamid64 != job.thrower_steamid64
            {
                return Err(format!(
                    "capture request does not match job {job_id}, throw {}",
                    item.event_id
                ));
            }
            request_hashes.insert(item.event_id, digest);
            requests_by_event.insert(item.event_id, req);
        }
    }

    fs::create_dir_all(job.job_root.join("cfg")).map_err(|e| e.to_string())?;
    archive_previous_logs_and_partial_takes(job, &pending)?;

    let first_req = &requests_by_event[&pending[0].event_id];
    let staged_demo = stage_job_demo(
        &first_req.demo_path,
        &first_req.demo_sha256,
        first_req.demo_bytes,
        &job.job_root,
    )?;

    let issued_spec_player_value = job.observer_slot_candidate + 1;
    let video_cfg = resolve_video_cfg_contents(video_cfg_template)?;
    fs::write(job.job_root.join("cfg/cs2_video.txt"), video_cfg.as_bytes())
        .map_err(|e| e.to_string())?;

    let script =
        build_batch_capture_script(&requests_by_event, &pending, issued_spec_player_value)?;
    let script_path = job.job_root.join("cfg/demostrike_batch_capture.js");
    fs::write(&script_path, &script).map_err(|e| e.to_string())?;

    let runtime_console_path = job.job_root.join("runtime-console.log");
    let cfg = build_batch_capture_cfg(&runtime_console_path, &script_path);
    fs::write(job.job_root.join("cfg/demostrike_batch_capture.cfg"), &cfg)
        .map_err(|e| e.to_string())?;

    let takes_manifest: Vec<BatchPlannedTakeManifest> = pending
        .iter()
        .map(|it| BatchPlannedTakeManifest {
            item_id: it.id,
            event_id: it.event_id,
            camera_role: it.camera_role.clone(),
            phase_order: it.phase_order,
            start_tick: it.start_tick,
            end_tick: it.end_tick,
            raw_dir: it.raw_dir.clone(),
            raw_video_path: it.raw_video_path.clone(),
            raw_wav_path: it.raw_wav_path.clone(),
            request_path: it.request_json_path.clone(),
            request_sha256: request_hashes[&it.event_id].clone(),
        })
        .collect();

    let manifest = BatchPilotManifest {
        version: BATCH_MANIFEST_VERSION,
        job_id,
        match_id: job.match_id,
        thrower_steamid64: job.thrower_steamid64.clone(),
        output_root: job.job_root.clone(),
        staged_demo_path: staged_demo.staged_path,
        source_demo_sha256: job.demo_sha256.clone(),
        cs2_exe: tools.cs2_exe.clone(),
        hlae_exe: tools.hlae_exe.clone(),
        ffmpeg_exe: tools.ffmpeg_exe.clone(),
        ffprobe_exe: tools.ffprobe_exe.clone(),
        runtime_tier,
        issued_spec_player_value,
        pov_screen_stream: job.crosshair_mode == CrosshairMode::ScreenStream,
        lead_in_seconds: EVENT_PILOT_LEAD_IN_SECS,
        timeout_seconds: job.timeout_seconds,
        console_log_limit_bytes: job.console_log_limit_bytes,
        keep_raw_on_crash: job.keep_raw_on_crash,
        cfg_sha256: sha(cfg.as_bytes()),
        script_sha256: sha(script.as_bytes()),
        video_cfg_sha256: sha(video_cfg.as_bytes()),
        runtime_console_path,
        takes: takes_manifest,
    };

    let manifest_path = job.job_root.join("batch-job-manifest.json");
    fs::write(
        &manifest_path,
        serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(manifest_path)
}

pub fn batch_launch_spec_with_options(
    manifest_path: &Path,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
) -> Result<OwnedLaunch, String> {
    let manifest: BatchPilotManifest = serde_json::from_slice(
        &fs::read(manifest_path).map_err(|e| format!("cannot read batch manifest: {e}"))?,
    )
    .map_err(|e| format!("invalid batch manifest: {e}"))?;
    if manifest.version != BATCH_MANIFEST_VERSION
        || manifest_path != manifest.output_root.join("batch-job-manifest.json")
    {
        return Err("batch manifest version or path is invalid".into());
    }
    match journal {
        Some(g) => {
            require_pilot_runtime(&manifest.cs2_exe, &manifest.output_root, Some(g))?;
        }
        None => require_task_owned_pilot_runtime(&manifest.cs2_exe, &manifest.output_root)?,
    }
    if hash_source(
        &manifest
            .output_root
            .join("cfg/demostrike_batch_capture.cfg"),
    )?
    .0 != manifest.cfg_sha256
        || hash_source(&manifest.output_root.join("cfg/demostrike_batch_capture.js"))?.0
            != manifest.script_sha256
        || hash_source(&manifest.output_root.join("cfg/cs2_video.txt"))?.0
            != manifest.video_cfg_sha256
    {
        return Err("staged batch configuration files changed after staging".into());
    }
    let first_take = manifest
        .takes
        .first()
        .ok_or("batch manifest contains zero takes")?;
    let mut checked = std::collections::HashSet::new();
    for take in &manifest.takes {
        if checked.insert(&take.request_path)
            && hash_source(&take.request_path)?.0 != take.request_sha256
        {
            return Err(format!(
                "request for event {} changed after staging",
                take.event_id
            ));
        }
    }
    let tools = CaptureTools {
        cs2_exe: manifest.cs2_exe.clone(),
        hlae_exe: manifest.hlae_exe.clone(),
        ffmpeg_exe: manifest.ffmpeg_exe.clone(),
        ffprobe_exe: manifest.ffprobe_exe.clone(),
    };
    let preflight =
        preflight_capture_with_options(&first_take.request_path, &tools, preflight_options)?;
    validate_batch_runtime_preflight(&preflight, &manifest.runtime_tier)?;

    let (staged_hash, _) = hash_source(&manifest.staged_demo_path)?;
    if staged_hash != manifest.source_demo_sha256 {
        return Err("staged batch demo SHA-256 differs from queued match demo".into());
    }
    let hook = tools
        .hlae_exe
        .parent()
        .ok_or("HLAE parent missing")?
        .join("x64/AfxHookSource2.dll");
    let playdemo_arg = slash(&manifest.staged_demo_path);
    // Trap T-14: `+mirv_pov x<SteamID64>` precedes `+playdemo`.
    let game_args = format!(
        "-steam -insecure +sv_lan 1 -novid -console -condebug -conclearlog -sw -w 1920 -h 1080 -afxDisableSteamStorage +exec demostrike_batch_capture.cfg +mirv_pov x{} +playdemo \"{playdemo_arg}\"",
        manifest.thrower_steamid64
    );

    Ok(OwnedLaunch {
        program: tools.hlae_exe,
        current_dir: manifest.hlae_exe.parent().unwrap().to_path_buf(),
        environment: vec![(
            OsString::from("USRLOCALCSGO"),
            manifest.output_root.into_os_string(),
        )],
        args: [
            OsString::from("-customLoader"),
            OsString::from("-noGui"),
            OsString::from("-autoStart"),
            OsString::from("-noConfig"),
            OsString::from("-afxDisableSteamStorage"),
            OsString::from("-hookDllPath"),
            hook.into_os_string(),
            OsString::from("-programPath"),
            tools.cs2_exe.into_os_string(),
            OsString::from("-cmdLine"),
            OsString::from(game_args),
        ]
        .into(),
    })
}

/// Executes one queued thrower batch job under an owned Windows Job Object, preserving raw files
/// on crash and reconciling finished takes upon exit.
pub fn run_batch_job_with_cancel(
    store: &CaptureQueueStore,
    job_id: i64,
    tools: &CaptureTools,
    journal: Option<&ConfigJournalGuard>,
    preflight_options: &PreflightOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
) -> Result<BatchRecoveryReport, String> {
    let manifest_path =
        stage_batch_job_with_options(store, job_id, tools, journal, preflight_options, None)?;
    let manifest: BatchPilotManifest = serde_json::from_slice(
        &fs::read(&manifest_path).map_err(|e| format!("cannot read batch manifest: {e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let launch = batch_launch_spec_with_options(&manifest_path, journal, preflight_options)?;

    // Ensure SQLite marks job running + attempts incremented if called directly outside `claim_next_job`.
    let current = store.get_job_detail(job_id)?;
    if current.job.status == QueueJobStatus::Queued {
        let conn = store.connect()?;
        let now = chrono::Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE capture_jobs SET status = 'running', attempt_count = attempt_count + 1, updated_at = ?2 WHERE id = ?1",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE capture_queue_items SET status = 'in_progress', attempts = attempts + 1, updated_at = ?2 WHERE job_id = ?1 AND status = 'pending'",
            params![job_id, now],
        )
        .map_err(|e| e.to_string())?;
    }
    store.record_launch_started(job_id)?;

    let mut watchdog = StalledLogWatchdog::production(manifest.runtime_console_path);
    let timeout = Duration::from_secs(manifest.timeout_seconds.max(60));
    let label = format!(
        "Batch job {job_id} (thrower {})",
        manifest.thrower_steamid64
    );
    let run_res = run_owned_with_watchdog(launch, cancel, timeout, &label, &mut watchdog, |msg| {
        progress(msg)
    });

    let report =
        store.reconcile_job_disk_artifacts(job_id, run_res.as_ref().err().map(String::as_str))?;
    if let Err(err) = run_res {
        return Err(format!(
            "{err} (preserved {} partial items, recovered {} finished items; remaining={})",
            report.preserved_partial_items, report.recovered_items, report.remaining_pending_items
        ));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_preflight::build_synthetic_cs2_demo_bytes;
    use crate::capture_qc::MAX_BATCH_CONSOLE_LOG_BYTES;
    use crate::capture_request::{CaptureRequest, CrosshairMode, PlannedTake, ThirdPersonPreset};
    use crate::domain::Vec3;
    use crate::owned_capture::{MAX_CAPTURE_TIMEOUT, capture_timeout_for_throw_count};

    fn make_synthetic_request(
        demo_path: &Path,
        demo_sha: &str,
        demo_bytes: u64,
        match_id: i64,
        event_id: i64,
        steamid: &str,
        observer_slot: i64,
        throw_tick: i64,
    ) -> CaptureRequest {
        let detonate_tick = throw_tick + 128;
        let pov_start = throw_tick - 128;
        CaptureRequest {
            version: 2,
            demo_path: demo_path.to_path_buf(),
            demo_sha256: demo_sha.to_string(),
            demo_bytes,
            match_id,
            event_id,
            map: "de_inferno".into(),
            round: 1 + (event_id % 12),
            player_steamid64: steamid.into(),
            utility_type: "smoke".into(),
            projectile_entity_id: 100 + event_id,
            observer_slot_candidate: observer_slot,
            tick_rate: 64.0,
            throw_tick,
            detonate_tick,
            throw_position: Vec3 {
                x: 100.0,
                y: 200.0,
                z: 30.0,
            },
            detonate_position: Vec3 {
                x: 600.0,
                y: 500.0,
                z: 30.0,
            },
            flight_samples: vec![
                [throw_tick as f64, 100.0, 200.0, 60.0],
                [detonate_tick as f64, 600.0, 500.0, 30.0],
            ],
            takes: vec![
                PlannedTake {
                    camera_role: "projectile".into(),
                    start_tick: throw_tick - 64,
                    end_tick: detonate_tick + 64,
                },
                PlannedTake {
                    camera_role: "player_pov".into(),
                    start_tick: pov_start,
                    end_tick: throw_tick + 64,
                },
                PlannedTake {
                    camera_role: "third_person_reference".into(),
                    start_tick: pov_start + 16,
                    end_tick: throw_tick + 48,
                },
            ],
            throw_yaw: Some(30.0),
            crosshair_mode: CrosshairMode::ScreenStream,
            third_person_preset: ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: 8,
        }
    }

    #[test]
    fn altered_or_duplicate_requests_never_create_partial_jobs() {
        let dir = tempfile::tempdir().unwrap();
        let demo = dir.path().join("source.dem");
        fs::write(&demo, build_synthetic_cs2_demo_bytes(14_202, "de_inferno")).unwrap();
        let (sha, bytes) = hash_source(&demo).unwrap();
        let store = CaptureQueueStore::open(dir.path().join("demostrike.sqlite")).unwrap();
        let request =
            make_synthetic_request(&demo, &sha, bytes, 1, 2, "76561198000000001", 1, 2_000);
        let options = BatchEnqueueOptions {
            batch_root: dir.path().join("batch"),
            runtime_tier: RuntimeTierSelection::CurrentLive,
            demo_network_protocol: None,
            keep_raw_on_crash: true,
        };
        let duplicate =
            store.enqueue_capture_requests(&[request.clone(), request.clone()], &options);
        assert!(duplicate.unwrap_err().contains("duplicate"));
        fs::write(&demo, b"changed").unwrap();
        let altered = store.enqueue_capture_requests(&[request], &options);
        assert!(altered.unwrap_err().contains("source demo changed"));
        assert!(!options.batch_root.exists());
    }

    #[test]
    fn groups_throws_by_thrower_and_enforces_three_phase_tick_ordering() {
        let dir = tempfile::tempdir().unwrap();
        let demo = dir.path().join("match.dem");
        fs::write(&demo, build_synthetic_cs2_demo_bytes(14_202, "de_inferno")).unwrap();
        let (demo_sha, demo_bytes) = hash_source(&demo).unwrap();

        let store = CaptureQueueStore::open(dir.path().join("demostrike.sqlite")).unwrap();

        // Interleave Alice (3 throws, reverse tick order) and Bob (2 throws).
        let requests = vec![
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                10_003,
                "76561198000000001",
                1,
                8_000,
            ),
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                10_004,
                "76561198000000002",
                2,
                5_000,
            ),
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                10_001,
                "76561198000000001",
                1,
                2_000,
            ),
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                10_005,
                "76561198000000002",
                2,
                9_000,
            ),
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                10_002,
                "76561198000000001",
                1,
                4_000,
            ),
        ];

        let jobs = store
            .enqueue_capture_requests(
                &requests,
                &BatchEnqueueOptions {
                    batch_root: dir.path().join("batch"),
                    runtime_tier: RuntimeTierSelection::CurrentLive,
                    demo_network_protocol: Some(14_202),
                    keep_raw_on_crash: true,
                },
            )
            .unwrap();

        // Only 2 jobs (one per thrower -> CS2 launches once per thrower!).
        assert_eq!(jobs.len(), 2);
        let alice = jobs
            .iter()
            .find(|j| j.thrower_steamid64 == "76561198000000001")
            .unwrap();
        let bob = jobs
            .iter()
            .find(|j| j.thrower_steamid64 == "76561198000000002")
            .unwrap();
        assert_eq!(alice.total_items, 9);
        assert_eq!(bob.total_items, 6);

        // Verify strict 3-phase tick ordering for Alice's 9 takes.
        let ordered = store.pending_takes_for_job(alice.id).unwrap();
        assert_eq!(ordered.len(), 9);
        let phases: Vec<&str> = ordered.iter().map(|i| i.camera_role.as_str()).collect();
        assert_eq!(
            phases,
            vec![
                "player_pov",
                "player_pov",
                "player_pov",
                "third_person_reference",
                "third_person_reference",
                "third_person_reference",
                "projectile",
                "projectile",
                "projectile",
            ]
        );
        // Ascending start_tick inside each phase!
        assert!(ordered[0].start_tick < ordered[1].start_tick);
        assert!(ordered[1].start_tick < ordered[2].start_tick);
        assert!(ordered[3].start_tick < ordered[4].start_tick);
        assert!(ordered[4].start_tick < ordered[5].start_tick);
        assert!(ordered[6].start_tick < ordered[7].start_tick);
        assert!(ordered[7].start_tick < ordered[8].start_tick);

        // Also build the batch JS controller and verify all 9 clips appear with distinct eventIds.
        let mut req_map = HashMap::new();
        for r in &requests {
            if r.player_steamid64 == "76561198000000001" {
                req_map.insert(r.event_id, r.clone());
            }
        }
        let js = build_batch_capture_script(&req_map, &ordered, alice.observer_slot_candidate + 1)
            .unwrap();
        assert!(js.contains("eventId:10001,role:\"player_pov\""));
        assert!(js.contains("eventId:10003,role:\"projectile\""));
        assert!(js.contains("mirv.isHandleValid("));
    }

    #[test]
    fn seventy_one_throw_batch_raises_timeout_and_console_log_caps() {
        let dir = tempfile::tempdir().unwrap();
        let demo = dir.path().join("71throws.dem");
        fs::write(&demo, build_synthetic_cs2_demo_bytes(14_202, "de_mirage")).unwrap();
        let (demo_sha, demo_bytes) = hash_source(&demo).unwrap();

        let store = CaptureQueueStore::open(dir.path().join("demostrike.sqlite")).unwrap();
        let mut requests = Vec::with_capacity(71);
        for i in 0..71_i64 {
            requests.push(make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                2001,
                1_000_001 + i,
                "76561198000000099",
                3,
                1_000 + i * 500,
            ));
        }

        let jobs = store
            .enqueue_capture_requests(
                &requests,
                &BatchEnqueueOptions {
                    batch_root: dir.path().join("batch71"),
                    runtime_tier: RuntimeTierSelection::CurrentLive,
                    demo_network_protocol: Some(14_202),
                    keep_raw_on_crash: true,
                },
            )
            .unwrap();
        assert_eq!(jobs.len(), 1);
        let job = &jobs[0];
        assert_eq!(job.total_items, 71 * 3);
        assert!(
            job.timeout_seconds >= capture_timeout_for_throw_count(71).as_secs(),
            "71-throw timeout ({}) must beat 30m ceiling",
            job.timeout_seconds
        );
        assert!(job.timeout_seconds > 30 * 60);
        assert!(job.timeout_seconds <= MAX_CAPTURE_TIMEOUT.as_secs());
        assert!(
            job.console_log_limit_bytes > 16 * 1024 * 1024
                && job.console_log_limit_bytes >= MAX_BATCH_CONSOLE_LOG_BYTES,
            "71-throw console log cap ({}) must exceed 16 MiB and allow >= 256 MiB",
            job.console_log_limit_bytes
        );
    }

    #[test]
    fn crash_recovery_preserves_raw_files_and_resumes_only_unfinished_takes() {
        let dir = tempfile::tempdir().unwrap();
        let demo = dir.path().join("crash.dem");
        fs::write(&demo, build_synthetic_cs2_demo_bytes(14_202, "de_nuke")).unwrap();
        let (demo_sha, demo_bytes) = hash_source(&demo).unwrap();

        let store = CaptureQueueStore::open(dir.path().join("demostrike.sqlite")).unwrap();
        let requests = vec![
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                501,
                "76561198000000001",
                1,
                2_000,
            ),
            make_synthetic_request(
                &demo,
                &demo_sha,
                demo_bytes,
                1001,
                502,
                "76561198000000001",
                1,
                4_000,
            ),
        ];
        let jobs = store
            .enqueue_capture_requests(
                &requests,
                &BatchEnqueueOptions {
                    batch_root: dir.path().join("batch"),
                    runtime_tier: RuntimeTierSelection::CurrentLive,
                    demo_network_protocol: None,
                    keep_raw_on_crash: true,
                },
            )
            .unwrap();
        let job_id = jobs[0].id;

        // Claim job for execution (simulating launch 1).
        let claimed = store.claim_next_job().unwrap().unwrap();
        assert_eq!(claimed.job.status, QueueJobStatus::Running);
        assert_eq!(claimed.job.attempt_count, 1);

        // Simulate 2 finished takes (event 501 player_pov & event 502 player_pov) + 1 partial crash take (501 third_person_reference) before sudden process death.
        let ordered = store.pending_takes_for_job(job_id).unwrap();
        let pov1 = &ordered[0];
        let pov2 = &ordered[1];
        let partial_third = &ordered[2];

        for item in [pov1, pov2] {
            fs::create_dir_all(item.raw_video_path.parent().unwrap()).unwrap();
            fs::write(&item.raw_video_path, b"valid-raw-mp4-bytes").unwrap();
            fs::write(&item.raw_wav_path, b"valid-raw-wav-bytes").unwrap();
        }
        // Partial take wrote an incomplete file without a record_end_callback marker.
        fs::create_dir_all(partial_third.raw_video_path.parent().unwrap()).unwrap();
        fs::write(&partial_third.raw_video_path, b"partial-incomplete-mp4").unwrap();

        let console_log = format!(
            "DEMOSTRIKE_OBSERVE role=player_pov kind=record_start_command eventId=501 tick={s1} recordStartTick={s1}\n\
             DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_command eventId=501 tick={e1}\n\
             DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_callback eventId=501 tick={e1}\n\
             DEMOSTRIKE_OBSERVE role=player_pov kind=record_start_command eventId=502 tick={s2} recordStartTick={s2}\n\
             DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_command eventId=502 tick={e2}\n\
             DEMOSTRIKE_OBSERVE role=player_pov kind=record_end_callback eventId=502 tick={e2}\n",
            s1 = pov1.start_tick,
            e1 = pov1.end_tick,
            s2 = pov2.start_tick,
            e2 = pov2.end_tick,
        );
        fs::write(
            claimed.job.job_root.join("runtime-console.log"),
            console_log,
        )
        .unwrap();

        // App restarts and runs crash recovery.
        let reports = store.reconcile_and_recover_crashed_jobs().unwrap();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].status, QueueJobStatus::PartiallyCompleted);
        assert_eq!(reports[0].recovered_items, 2);
        assert_eq!(reports[0].preserved_partial_items, 1);
        assert_eq!(reports[0].remaining_pending_items, 4);

        // Partial raw file on disk was NOT deleted!
        assert!(partial_third.raw_video_path.is_file());

        // Resume job: previously captured items stay captured; only 4 pending takes remain!
        let resumed = store.resume_job(job_id).unwrap();
        assert_eq!(resumed.job.status, QueueJobStatus::Queued);
        assert_eq!(resumed.job.finished_items, 2);
        let remaining = store.pending_takes_for_job(job_id).unwrap();
        assert_eq!(remaining.len(), 4);
        assert!(
            remaining
                .iter()
                .all(|it| it.status == QueueItemStatus::Pending)
        );
        assert!(remaining.iter().all(|it| it.camera_role != "player_pov"));

        // Archiving logs & partial crash take before next launch moves raw crash folder cleanly without deleting bytes!
        archive_previous_logs_and_partial_takes(&resumed.job, &remaining).unwrap();
        assert!(
            claimed
                .job
                .job_root
                .join("logs/runtime-console-attempt-1.log")
                .is_file()
        );
        assert!(
            partial_third
                .raw_dir
                .join("crash-preserved-attempt-1-take0000")
                .exists()
        );
        assert!(!partial_third.raw_dir.join("take0000").exists());

        // Test pause & cancel transitions while keeping captured items intact.
        let paused = store.pause_job(job_id).unwrap();
        assert_eq!(paused.status, QueueJobStatus::Paused);
        let canceled = store.cancel_job(job_id).unwrap();
        assert_eq!(canceled.status, QueueJobStatus::Canceled);
        let after_cancel = store.get_job_detail(job_id).unwrap();
        assert_eq!(after_cancel.job.finished_items, 2);
    }

    #[test]
    fn resolves_d1_and_d3_historical_runtime_pairs_from_compatibility_matrix() {
        let live = resolve_runtime_pair_for_tier(&RuntimeTierSelection::CurrentLive, Some(14_202))
            .unwrap();
        assert_eq!(live.cs2_patch_version, "1.42.0.2");
        assert_eq!(live.hlae_version, "2.194.0");

        // D2 demo refuses CurrentLive with actionable opt-in upgrade error.
        let d2_err =
            resolve_runtime_pair_for_tier(&RuntimeTierSelection::CurrentLive, Some(14_088))
                .unwrap_err();
        assert!(d2_err.contains("cs2-demo-upgrade"), "{d2_err}");

        // D3 auto-selection picks pinned 1.41.4.1 + 2.189.7 for protocol 14135.
        let d3 = resolve_runtime_pair_for_tier(
            &RuntimeTierSelection::HistoricalArchival {
                cs2_patch_version: None,
            },
            Some(14_135),
        )
        .unwrap();
        assert_eq!(d3.cs2_patch_version, "1.41.4.1");
        assert_eq!(d3.hlae_version, "2.189.7");

        // Explicit D3 patch selection rejects out-of-range demo protocol.
        let mismatch = resolve_runtime_pair_for_tier(
            &RuntimeTierSelection::HistoricalArchival {
                cs2_patch_version: Some("1.40.8.8".into()),
            },
            Some(14_141),
        )
        .unwrap_err();
        assert!(mismatch.contains("outside D3 runtime"), "{mismatch}");
    }
}
