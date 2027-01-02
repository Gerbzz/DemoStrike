// Ported from: rust-candidate/ported/dcn-studio.tsx
// Ported from: rust-candidate/ported/capture-videos.tsx

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::types::{
    CsThrowBackUtilityDetail, FinderThrow, MatchDetail, MatchSummary, RenderJobRecord,
    UtilityEventSummaryRecord,
};

pub const DCN_CATALOG_SCHEMA: &str = "pwds.dcn.catalog.v1";
pub const DCN_CATALOG_GENERATOR: &str = "DemoStrike 0.3.0";

// ---------------------------------------------------------------------------
// Preflight, CFA, Batch Capture & FilmStrike types (`dcn-studio.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlledFolderAccessMode {
    Disabled,
    Enabled,
    AuditMode,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CfaRiskLevel {
    Clear,
    Advisory,
    LikelyBlocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaPathCheck {
    pub path: String,
    pub in_protected_folder: bool,
    pub matched_protected_folder: Option<String>,
    pub risk_level: CfaRiskLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaDiagnosticReport {
    pub read_only_check: bool,
    pub mode: ControlledFolderAccessMode,
    pub raw_mode_value: Option<String>,
    pub protected_folders: Vec<String>,
    pub allowed_applications: Option<Vec<String>>,
    pub access_denied_reading_exclusions: bool,
    pub target_checks: Vec<CfaPathCheck>,
    pub suspected_cfa_interference: bool,
    pub summary: String,
    pub remediation_steps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackProviderCapabilities {
    pub provider_name: String,
    pub uses_hlae_injection: bool,
    pub single_pov_only: bool,
    pub player_pov: bool,
    pub third_person_camera: bool,
    pub projectile_camera: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchCaptureJobStatus {
    Queued,
    Running,
    Paused,
    PartiallyCompleted,
    Completed,
    Failed,
    Canceled,
}

impl BatchCaptureJobStatus {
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

    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    pub fn can_pause(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    pub fn can_resume(self) -> bool {
        matches!(self, Self::Paused | Self::PartiallyCompleted | Self::Failed)
    }

    pub fn can_render_radar_pip(self) -> bool {
        self != Self::Canceled
    }

    pub fn can_assemble(self) -> bool {
        self == Self::Completed
    }

    pub fn can_cancel(self) -> bool {
        !matches!(self, Self::Completed | Self::Canceled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCaptureJobRecord {
    pub id: i64,
    pub match_id: i64,
    pub demo_path: String,
    pub demo_sha256: String,
    pub thrower_steamid64: String,
    pub thrower_name: String,
    pub observer_slot_candidate: i32,
    pub runtime_tier: String,
    pub cs2_patch_target: Option<String>,
    pub hlae_version_target: Option<String>,
    pub crosshair_mode: String,
    pub third_person_preset: String,
    pub job_root: String,
    pub status: BatchCaptureJobStatus,
    pub launch_count: u32,
    pub attempt_count: u32,
    pub keep_raw_on_crash: bool,
    pub timeout_seconds: u64,
    pub console_log_limit_bytes: u64,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub total_items: usize,
    pub finished_items: usize,
}

impl BatchCaptureJobRecord {
    pub fn progress_percent(&self) -> u8 {
        if self.total_items == 0 {
            0
        } else {
            (((self.finished_items as f64) / (self.total_items as f64)) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCaptureQueueItem {
    pub id: i64,
    pub job_id: i64,
    pub event_id: i64,
    pub camera_role: String,
    pub status: String,
    pub raw_video_path: String,
    pub raw_wav_path: String,
    pub observed_start_tick: Option<i64>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCaptureRadarTask {
    pub job_id: i64,
    pub event_id: i64,
    pub status: String,
    pub lineup_hold_ms: u32,
    pub hold_tick: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchCaptureJobDetail {
    pub job: BatchCaptureJobRecord,
    pub items: Vec<BatchCaptureQueueItem>,
    pub radar: Vec<BatchCaptureRadarTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRecoveryReport {
    pub job_id: i64,
    pub status: String,
    pub recovered_items: usize,
    pub preserved_partial_items: usize,
    pub remaining_pending_items: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFilmStrikeResult {
    pub project_path: String,
    pub editor_path: String,
    pub editor_sha256: String,
    pub launched_pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedEditHandoff {
    pub event_id: i64,
    pub directory: String,
    pub plan_path: String,
    pub project_path: String,
    pub request_path: String,
    pub filmcraft_project_path: Option<String>,
    pub throw_timeline_ms: u64,
    pub lineup_hold_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowsServiceState {
    NotInstalled,
    Stopped,
    Running,
    OtherActive(u32),
    Unknown(String),
}

pub fn describe_windows_service_state(state: &WindowsServiceState) -> String {
    match state {
        WindowsServiceState::NotInstalled => "not installed".to_string(),
        WindowsServiceState::Stopped => "stopped".to_string(),
        WindowsServiceState::Running => "running".to_string(),
        WindowsServiceState::OtherActive(n) => format!("active ({n})"),
        WindowsServiceState::Unknown(s) => {
            if s.is_empty() {
                "unknown".to_string()
            } else {
                s.clone()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPreflightStatus {
    pub service_state: WindowsServiceState,
    pub driver_state: WindowsServiceState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTools {
    pub cs2_exe: String,
    pub hlae_exe: String,
    pub ffmpeg_exe: String,
    pub ffprobe_exe: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CapturePreflightState {
    Ready,
    Advisory,
    Blocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturePreflightStatus {
    pub state: CapturePreflightState,
    pub tools: CaptureTools,
    pub target_cs2_patch: String,
    pub target_hlae_version: String,
    pub cs2_patch_version: Option<String>,
    pub hlae_version: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub tool_paths_present: bool,
    pub no_conflicting_game_or_hlae_process: bool,
    pub faceit_status: FaceitPreflightStatus,
    pub warnings: Vec<String>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifiedBinary {
    pub path: String,
    pub sha256: String,
    pub manifest_path: String,
    pub manifest_commit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatedFilmStrike {
    pub editor: VerifiedBinary,
    pub cli: VerifiedBinary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenRequestPayload {
    pub database_path: Option<String>,
    pub capture_job_id: Option<i64>,
    pub match_id: i64,
    pub event_id: i64,
    pub lineup_hold_ms: u32,
    pub open_editor: Option<bool>,
    pub build_short: Option<bool>,
    pub run_export: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledProject {
    pub assembly_dir: String,
    pub project_path: String,
    pub audit_scripts: Vec<String>,
    pub throw_sequence_name: String,
    pub throw_sequence_item_id: i64,
    pub short_sequence_name: Option<String>,
    pub guide_mp4: Option<String>,
    pub short_mp4: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenResult {
    pub assembled: AssembledProject,
    pub editor_path: String,
    pub editor_sha256: String,
    pub cli_path: String,
    pub cli_sha256: String,
    pub launched_pid: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnHandoffReceipt {
    pub schema: String,
    pub version: u32,
    pub snapshot_db_path: String,
    pub publishing_catalog_path: String,
    pub public_catalog_path: String,
    pub appended_matches: usize,
    pub appended_events: usize,
    pub appended_videos: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDcnCatalogFile {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum PreflightOverallState {
    #[default]
    Checking,
    Ready,
    Advisory,
    Blocked,
    Offline,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightSnapshot {
    pub state: PreflightOverallState,
    pub capture: Option<CapturePreflightStatus>,
    pub cfa: Option<CfaDiagnosticReport>,
    pub fallback: Option<FallbackProviderCapabilities>,
    pub error: String,
}

pub fn compute_preflight_snapshot(
    capture: Option<CapturePreflightStatus>,
    cfa: Option<CfaDiagnosticReport>,
    fallback: Option<FallbackProviderCapabilities>,
) -> PreflightSnapshot {
    if capture.is_none() && cfa.is_none() {
        return PreflightSnapshot {
            state: PreflightOverallState::Offline,
            capture: None,
            cfa: None,
            fallback,
            error: "Capture preflight commands did not return a report.".to_string(),
        };
    }
    let cfa_blocked = cfa
        .as_ref()
        .is_some_and(|report| report.suspected_cfa_interference);
    let cfa_advisory = cfa.as_ref().is_some_and(|report| {
        matches!(
            report.mode,
            ControlledFolderAccessMode::Enabled
                | ControlledFolderAccessMode::AuditMode
                | ControlledFolderAccessMode::Unknown
        )
    });
    let state = if capture
        .as_ref()
        .is_some_and(|c| c.state == CapturePreflightState::Blocked)
        || cfa_blocked
    {
        PreflightOverallState::Blocked
    } else if capture
        .as_ref()
        .is_some_and(|c| c.state == CapturePreflightState::Advisory)
        || cfa_advisory
    {
        PreflightOverallState::Advisory
    } else {
        PreflightOverallState::Ready
    };

    PreflightSnapshot {
        state,
        capture,
        cfa,
        fallback,
        error: String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreflightPillModel {
    pub pill_class: &'static str,
    pub dot_color: &'static str,
    pub label: String,
    pub title: String,
}

impl PreflightSnapshot {
    pub fn pill_model(&self, compact: bool) -> PreflightPillModel {
        let (pill_class, dot_color) = match self.state {
            PreflightOverallState::Ready => ("ds-pill ds-pill-ok", "#10b981"),
            PreflightOverallState::Advisory => ("ds-pill ds-pill-warn", "#f59e0b"),
            PreflightOverallState::Blocked => ("ds-pill ds-pill-err", "#ef4444"),
            PreflightOverallState::Checking | PreflightOverallState::Offline => {
                ("ds-pill", "#727272")
            }
        };
        let hlae_tag = self
            .capture
            .as_ref()
            .and_then(|c| c.hlae_version.as_deref())
            .map(|v| format!("HLAE {v}"))
            .unwrap_or_else(|| "HLAE Preflight".to_string());
        let warn_count = self
            .capture
            .as_ref()
            .map(|c| c.warnings.len().max(1))
            .unwrap_or(1);
        let issue_count = self
            .capture
            .as_ref()
            .map(|c| c.issues.len().max(1))
            .unwrap_or(1);
        let label = match self.state {
            PreflightOverallState::Checking => "Preflight: Checking...".to_string(),
            PreflightOverallState::Ready => {
                if compact {
                    format!("{hlae_tag} Ready")
                } else {
                    format!("{hlae_tag}: Ready")
                }
            }
            PreflightOverallState::Advisory => {
                if compact {
                    "Preflight: Advisory".to_string()
                } else {
                    format!("{hlae_tag}: Advisory ({warn_count})")
                }
            }
            PreflightOverallState::Blocked => {
                if compact {
                    "Preflight: Blocked".to_string()
                } else {
                    format!("{hlae_tag}: Blocked ({issue_count})")
                }
            }
            PreflightOverallState::Offline => "Preflight: Offline".to_string(),
        };
        let mut parts: Vec<String> = Vec::new();
        if let Some(ref c) = self.capture {
            parts.extend(c.issues.iter().cloned());
            parts.extend(c.warnings.iter().cloned());
        }
        if let Some(ref cfa) = self.cfa
            && !cfa.summary.is_empty()
        {
            parts.push(cfa.summary.clone());
        }
        if !self.error.is_empty() {
            parts.push(self.error.clone());
        }
        let title = if parts.is_empty() {
            "Checking capture environment preflight".to_string()
        } else {
            parts.join(" · ")
        };
        PreflightPillModel {
            pill_class,
            dot_color,
            label,
            title,
        }
    }
}

/// Ported from `shortMapSlug()` in `dcn-studio.tsx`.
pub fn short_map_slug(map_name: &str) -> String {
    let lower = map_name.trim().to_ascii_lowercase();
    let stripped = lower
        .strip_prefix("de_")
        .or_else(|| lower.strip_prefix("cs_"))
        .or_else(|| lower.strip_prefix("ar_"))
        .unwrap_or(&lower);
    let mut slug = String::with_capacity(stripped.len());
    let mut last_dash = true;
    for ch in stripped.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "unknown".to_string()
    } else {
        trimmed.to_string()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogExportReceipt {
    pub filename: String,
    pub saved_path: String,
    pub directory: String,
    pub entry_count: usize,
    pub map_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogThrower {
    pub name: String,
    pub steamid: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogCallouts {
    pub throw: Option<String>,
    pub landing: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogAttribution {
    pub status: String,
    pub blind_enemy_duration: Option<f64>,
    pub damage_enemy: Option<i32>,
    pub kills: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnCatalogEntry {
    pub event_id: i64,
    pub match_id: i64,
    pub map: String,
    pub map_slug: String,
    pub round: i32,
    pub utility_type: String,
    pub side: Option<String>,
    pub thrower: DcnCatalogThrower,
    pub throw_tick: i64,
    pub detonate_tick: Option<i64>,
    pub throw_position: [f64; 3],
    pub detonate_position: Option<[f64; 3]>,
    pub trajectory_points: usize,
    pub favorite: bool,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callouts: Option<DcnCatalogCallouts>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribution: Option<DcnCatalogAttribution>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnMatchSourceMeta {
    pub match_id: i64,
    pub file_name: String,
    pub map_name: String,
    pub map_slug: String,
    pub source_sha256: Option<String>,
    pub tick_rate: Option<f64>,
    pub score_ct: i32,
    pub score_t: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDcnCatalog {
    pub schema: String,
    pub exported_at: String,
    pub generator: String,
    pub source: DcnMatchSourceMeta,
    pub count: usize,
    pub entries: Vec<DcnCatalogEntry>,
}

pub fn build_match_dcn_catalog(
    summary: &MatchSummary,
    match_id: i64,
    event_ids: Option<&[i64]>,
    throws: &[FinderThrow],
    event_meta: &HashMap<i64, UtilityEventSummaryRecord>,
    active_detail: Option<&CsThrowBackUtilityDetail>,
    exported_at: impl Into<String>,
) -> (String, MatchDcnCatalog) {
    let allowed: Option<HashSet<i64>> = event_ids
        .filter(|ids| !ids.is_empty())
        .map(|ids| ids.iter().copied().collect());
    let slug = short_map_slug(&summary.map_name);

    let entries: Vec<DcnCatalogEntry> = throws
        .iter()
        .filter(|ev| allowed.as_ref().is_none_or(|set| set.contains(&ev.id)))
        .map(|ev| {
            let meta = event_meta.get(&ev.id);
            let detail = active_detail.filter(|d| d.summary.id == ev.id);
            let side = if !ev.thrower_side.is_empty() {
                Some(ev.thrower_side.clone())
            } else {
                meta.map(|m| m.thrower_team.clone())
                    .filter(|s| !s.is_empty())
            };
            DcnCatalogEntry {
                event_id: ev.id,
                match_id,
                map: summary.map_name.clone(),
                map_slug: slug.clone(),
                round: ev.round_number,
                utility_type: ev.utility_type.clone(),
                side,
                thrower: DcnCatalogThrower {
                    name: ev.thrower_name.clone(),
                    steamid: ev.thrower_steamid.clone(),
                },
                throw_tick: ev.throw_tick,
                detonate_tick: ev.detonate_tick,
                throw_position: ev.throw_position,
                detonate_position: ev.detonate_position,
                trajectory_points: ev.trajectory.len(),
                favorite: meta
                    .map(|m| m.favorite)
                    .or_else(|| detail.map(|d| d.summary.favorite))
                    .unwrap_or(false),
                tags: meta
                    .map(|m| m.tags.clone())
                    .or_else(|| detail.map(|d| d.summary.tags.clone()))
                    .unwrap_or_default(),
                callouts: detail.map(|d| DcnCatalogCallouts {
                    throw: d.throw_callout_name.clone(),
                    landing: d.landing_callout_name.clone(),
                }),
                attribution: meta.map(|m| DcnCatalogAttribution {
                    status: m.effect_attribution_status.clone(),
                    blind_enemy_duration: m.blind_enemy_duration,
                    damage_enemy: m.damage_enemy,
                    kills: m.kills,
                }),
            }
        })
        .collect();

    let filename = format!("dcn-catalog-{slug}-m{match_id}-{}throws.json", entries.len());
    let catalog = MatchDcnCatalog {
        schema: DCN_CATALOG_SCHEMA.to_string(),
        exported_at: exported_at.into(),
        generator: DCN_CATALOG_GENERATOR.to_string(),
        source: DcnMatchSourceMeta {
            match_id,
            file_name: summary.file_name.clone(),
            map_name: summary.map_name.clone(),
            map_slug: slug,
            source_sha256: summary.source_sha256.clone(),
            tick_rate: summary.tick_rate,
            score_ct: summary.score_ct,
            score_t: summary.score_t,
        },
        count: entries.len(),
        entries,
    };
    (filename, catalog)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDcnPlayer {
    pub steamid: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDcnThrowEntry {
    pub event_id: i64,
    pub round: i32,
    pub utility_type: String,
    pub side: Option<String>,
    pub thrower_name: String,
    pub thrower_steamid: String,
    pub throw_tick: i64,
    pub detonate_tick: Option<i64>,
    pub throw_position: [f64; 3],
    pub detonate_position: Option<[f64; 3]>,
    pub trajectory_points: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDcnMatchRecord {
    pub match_id: i64,
    pub file_name: String,
    pub map_name: String,
    pub map_slug: String,
    pub source_sha256: Option<String>,
    pub tick_rate: Option<f64>,
    pub score_ct: i32,
    pub score_t: i32,
    pub players: Vec<LibraryDcnPlayer>,
    pub utility_count: usize,
    pub entries: Vec<LibraryDcnThrowEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryDcnCatalog {
    pub schema: String,
    pub exported_at: String,
    pub generator: String,
    pub library_path: String,
    pub match_count: usize,
    pub total_utility_entries: usize,
    pub matches: Vec<LibraryDcnMatchRecord>,
}

pub fn build_library_dcn_catalog(
    library_path: impl Into<String>,
    match_inputs: &[(&MatchSummary, Option<&MatchDetail>, &[FinderThrow])],
    exported_at: &str,
) -> (String, LibraryDcnCatalog, usize) {
    let mut maps = HashSet::new();
    let mut exported_matches = Vec::with_capacity(match_inputs.len());
    let mut total_entries = 0usize;

    for &(summary, detail, throws) in match_inputs {
        maps.insert(summary.map_name.clone());
        let entries: Vec<LibraryDcnThrowEntry> = throws
            .iter()
            .map(|ev| LibraryDcnThrowEntry {
                event_id: ev.id,
                round: ev.round_number,
                utility_type: ev.utility_type.clone(),
                side: if ev.thrower_side.is_empty() {
                    None
                } else {
                    Some(ev.thrower_side.clone())
                },
                thrower_name: ev.thrower_name.clone(),
                thrower_steamid: ev.thrower_steamid.clone(),
                throw_tick: ev.throw_tick,
                detonate_tick: ev.detonate_tick,
                throw_position: ev.throw_position,
                detonate_position: ev.detonate_position,
                trajectory_points: ev.trajectory.len(),
            })
            .collect();
        total_entries += entries.len();
        let players = detail
            .map(|d| {
                d.players
                    .iter()
                    .map(|p| LibraryDcnPlayer {
                        steamid: p.steamid.clone(),
                        name: p.name.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        exported_matches.push(LibraryDcnMatchRecord {
            match_id: summary.id,
            file_name: summary.file_name.clone(),
            map_name: summary.map_name.clone(),
            map_slug: short_map_slug(&summary.map_name),
            source_sha256: summary.source_sha256.clone(),
            tick_rate: summary.tick_rate,
            score_ct: summary.score_ct,
            score_t: summary.score_t,
            players,
            utility_count: entries.len(),
            entries,
        });
    }

    let stamp = exported_at.get(0..10).unwrap_or("1970-01-01");
    let filename = format!("dcn-catalog-library-{stamp}-{total_entries}throws.json");
    let catalog = LibraryDcnCatalog {
        schema: DCN_CATALOG_SCHEMA.to_string(),
        exported_at: exported_at.to_string(),
        generator: DCN_CATALOG_GENERATOR.to_string(),
        library_path: library_path.into(),
        match_count: exported_matches.len(),
        total_utility_entries: total_entries,
        matches: exported_matches,
    };
    (filename, catalog, maps.len())
}

// ---------------------------------------------------------------------------
// Capture Queue / Videos View (`capture-videos.tsx`)
// ---------------------------------------------------------------------------

pub fn capture_status_pill_class(status: &str) -> &'static str {
    match status.to_ascii_lowercase().as_str() {
        "completed" | "qc_passed" => "ds-pill ds-pill-ok",
        "running" | "in_progress" | "queued" => "ds-pill ds-pill-accent",
        "paused" | "partially_completed" => "ds-pill ds-pill-warn",
        "failed" | "canceled" | "cancelled" => "ds-pill ds-pill-err",
        _ => "ds-pill",
    }
}

pub fn utility_short_label(utility_type: &str) -> &str {
    match utility_type {
        "smoke" => "Smoke",
        "flash" => "Flash",
        "he" => "HE",
        "molotov" => "Molotov",
        "incendiary" => "Incendiary",
        "decoy" => "Decoy",
        other => other,
    }
}

fn title_case_snake(raw: &str) -> String {
    raw.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn format_runtime_tier(tier: &str) -> String {
    match tier.to_ascii_lowercase().as_str() {
        "current_live" => "Live CS2".to_string(),
        "legacy_upgrade" => "Legacy Upgrade".to_string(),
        "depot_archive" => "Archived Depot".to_string(),
        _ => title_case_snake(tier),
    }
}

pub fn format_fallback_provider(provider_name: &str) -> String {
    match provider_name.to_ascii_lowercase().as_str() {
        "cs2_gdigrab_fallback" => "Single-POV GDI Capture".to_string(),
        _ => title_case_snake(provider_name),
    }
}

pub fn format_throw_summary(
    event_ids: &[i64],
    event_summary_by_id: &HashMap<i64, UtilityEventSummaryRecord>,
) -> String {
    if event_ids.is_empty() {
        return "—".to_string();
    }
    let labels: Vec<String> = event_ids
        .iter()
        .take(3)
        .map(|id| match event_summary_by_id.get(id) {
            Some(meta) => format!(
                "{} · R{} {} ({})",
                meta.map_name,
                meta.round_number,
                utility_short_label(&meta.utility_type),
                meta.thrower_name
            ),
            None => format!("Throw #{id}"),
        })
        .collect();
    if event_ids.len() > 3 {
        format!("{} +{} more", labels.join("; "), event_ids.len() - 3)
    } else {
        labels.join("; ")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergedCaptureJobRow {
    pub id: i64,
    pub is_legacy_staged: bool,
    pub throw_summary: String,
    pub runtime_label: String,
    pub status: String,
    pub status_pill_class: &'static str,
    pub progress_percent: Option<u8>,
    pub output_dir: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CaptureQueueViewState {
    pub staged_jobs: Vec<RenderJobRecord>,
    pub batch_jobs: Vec<BatchCaptureJobRecord>,
    pub event_summary_by_id: HashMap<i64, UtilityEventSummaryRecord>,
    pub loading: bool,
    pub error: String,
    pub radar_notice: String,
    pub recovery_reports: Option<Vec<BatchRecoveryReport>>,
    pub project_path_input: String,
    pub film_strike_info: Option<LocatedFilmStrike>,
    pub film_strike_result: Option<OpenFilmStrikeResult>,
    pub assembled_result: Option<AssembleAndOpenResult>,
}

impl CaptureQueueViewState {
    pub fn has_active_jobs(&self) -> bool {
        self.batch_jobs.iter().any(|j| j.status.is_active())
            || self
                .staged_jobs
                .iter()
                .any(|j| j.status == "queued" || j.status == "running")
    }

    /// Merges HLAE 3-take batch jobs with staged throw metadata by `job.id`, matching `capture-videos.tsx`.
    pub fn merged_rows(&self) -> Vec<MergedCaptureJobRow> {
        let staged_by_id: HashMap<i64, &RenderJobRecord> =
            self.staged_jobs.iter().map(|s| (s.id, s)).collect();
        let batch_ids: HashSet<i64> = self.batch_jobs.iter().map(|b| b.id).collect();
        let mut rows = Vec::with_capacity(self.batch_jobs.len() + self.staged_jobs.len());

        for job in &self.batch_jobs {
            let staged = staged_by_id.get(&job.id).copied();
            let throw_summary = match staged {
                Some(s) if !s.event_ids.is_empty() => {
                    format_throw_summary(&s.event_ids, &self.event_summary_by_id)
                }
                _ => format!(
                    "{} ({} {})",
                    job.thrower_name,
                    job.total_items,
                    if job.total_items == 1 { "take" } else { "takes" }
                ),
            };
            let status_str = job.status.as_str();
            rows.push(MergedCaptureJobRow {
                id: job.id,
                is_legacy_staged: false,
                throw_summary,
                runtime_label: format_runtime_tier(&job.runtime_tier),
                status: status_str.to_string(),
                status_pill_class: capture_status_pill_class(status_str),
                progress_percent: Some(job.progress_percent()),
                output_dir: job.job_root.clone(),
            });
        }

        for staged in self.staged_jobs.iter().filter(|s| !batch_ids.contains(&s.id)) {
            rows.push(MergedCaptureJobRow {
                id: staged.id.abs(),
                is_legacy_staged: true,
                throw_summary: format_throw_summary(&staged.event_ids, &self.event_summary_by_id),
                runtime_label: "Staged".to_string(),
                status: staged.status.clone(),
                status_pill_class: capture_status_pill_class(&staged.status),
                progress_percent: None,
                output_dir: staged.output_dir.clone(),
            });
        }
        rows
    }
}
