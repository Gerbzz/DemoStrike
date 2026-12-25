//! `Cs2GdigrabFallback` capture path and read-only Windows Controlled Folder
//! Access (CFA) diagnostic helper (ADR-3 / Wave 5B).
//!
//! - When HLAE DLL injection cannot be used (e.g., on a Valve patch day before
//!   HLAE updates), `Cs2GdigrabFallback` provides an opt-in fallback capture
//!   path using FFmpeg `gdigrab` + ADR-3 BT.709 color conversion inside owned
//!   Windows Job Objects (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`).
//! - Enforces the exact same capture safety guards: fail-closed Steam account
//!   policy (T-05), FACEIT read-only preflight (T-50), `ConfigJournalGuard` /
//!   staged workspace (T-29), `<job>/demo.dem` hardlink staging (T-07), and
//!   1920x1080 borderless `cs2_video.txt` (T-54 / T-59).
//! - Explicitly labeled as **single POV only** (`player_pov`).
//! - Windows Controlled Folder Access diagnosis is **strictly read-only**: it
//!   never modifies OS security settings, Defender preferences, or registry keys.

use crate::capture_preflight::{
    FaceitPreflightStatus, evaluate_faceit_status, inspect_faceit_anticheat, require_pilot_runtime,
    stage_job_demo,
};
use crate::capture_request::{CaptureRequest, hash_source, is_supported_capture_request_version};
use crate::config_guard::ConfigJournalGuard;
use crate::event_pilot::DEFAULT_CAPTURE_VIDEO_CFG;
use crate::owned_capture::{
    OwnedLaunch, RedirectedJobLaunch, StalledLogWatchdog, run_owned_with_watchdog,
    run_redirected_in_job,
};
use crate::replay2d::encoder::BT709_VIDEO_FILTER;
use crate::steam_guard::{SteamAccount, SteamAccountPolicy, verify_capture_account};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const FALLBACK_PROVIDER_NAME: &str = "cs2_gdigrab_fallback";
pub const FALLBACK_SINGLE_POV_ROLE: &str = "player_pov";
pub const DEFAULT_CS2_WINDOW_TITLE: &str = "Counter-Strike 2";
pub const FALLBACK_MANIFEST_VERSION: u32 = 1;

// ---------------------------------------------------------------------------
// 1. Windows Controlled Folder Access Read-Only Diagnosis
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
pub struct ParsedCfaState {
    pub mode: ControlledFolderAccessMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_mode_value: Option<String>,
    #[serde(default)]
    pub protected_folders: Vec<PathBuf>,
    /// `None` when Windows restricts reading Defender exclusions to elevated admins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_applications: Option<Vec<String>>,
    #[serde(default)]
    pub access_denied_reading_exclusions: bool,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaPathCheck {
    pub path: PathBuf,
    pub in_protected_folder: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub matched_protected_folder: Option<String>,
    pub risk_level: CfaRiskLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaBlockedEvent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub process_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_path: Option<String>,
    pub raw_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaDiagnosticReport {
    pub read_only_check: bool,
    pub mode: ControlledFolderAccessMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raw_mode_value: Option<String>,
    #[serde(default)]
    pub protected_folders: Vec<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_applications: Option<Vec<String>>,
    pub access_denied_reading_exclusions: bool,
    #[serde(default)]
    pub target_checks: Vec<CfaPathCheck>,
    #[serde(default)]
    pub blocked_events: Vec<CfaBlockedEvent>,
    pub suspected_cfa_interference: bool,
    pub summary: String,
    #[serde(default)]
    pub remediation_steps: Vec<String>,
}

fn parse_cfa_mode_value(raw: &Value) -> (ControlledFolderAccessMode, Option<String>) {
    if let Some(num) = raw.as_u64() {
        return match num {
            0 => (ControlledFolderAccessMode::Disabled, Some("0".into())),
            1 => (ControlledFolderAccessMode::Enabled, Some("1".into())),
            2 => (ControlledFolderAccessMode::AuditMode, Some("2".into())),
            other => (ControlledFolderAccessMode::Unknown, Some(other.to_string())),
        };
    }
    if let Some(s) = raw.as_str() {
        let trimmed = s.trim();
        let mode = match trimmed.to_ascii_lowercase().as_str() {
            "0" | "disabled" | "off" | "false" => ControlledFolderAccessMode::Disabled,
            "1" | "enabled" | "on" | "true" => ControlledFolderAccessMode::Enabled,
            "2" | "auditmode" | "audit_mode" | "audit" => ControlledFolderAccessMode::AuditMode,
            _ => ControlledFolderAccessMode::Unknown,
        };
        return (mode, Some(trimmed.to_string()));
    }
    (ControlledFolderAccessMode::Unknown, None)
}

fn parse_json_string_list(value: Option<&Value>) -> (Vec<String>, bool) {
    let Some(val) = value else {
        return (Vec::new(), false);
    };
    let mut items = Vec::new();
    let mut denied = false;
    match val {
        Value::Null => {}
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed
                .to_ascii_lowercase()
                .contains("must be an administrator")
            {
                denied = true;
            } else if !trimmed.is_empty() {
                items.push(trimmed.to_string());
            }
        }
        Value::Array(arr) => {
            for entry in arr {
                if let Some(s) = entry.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    if s.to_ascii_lowercase().contains("must be an administrator") {
                        denied = true;
                    } else {
                        items.push(s.to_string());
                    }
                }
            }
        }
        _ => {}
    }
    (items, denied)
}

/// Pure parser for read-only PowerShell `Get-MpPreference | ConvertTo-Json` output.
pub fn parse_mp_preference_cfa_json(json_str: &str) -> Result<ParsedCfaState, String> {
    let trimmed = json_str.trim();
    if trimmed.is_empty() {
        return Err("empty Get-MpPreference JSON output".into());
    }
    let val: Value = serde_json::from_str(trimmed)
        .map_err(|e| format!("invalid Get-MpPreference CFA JSON: {e}"))?;
    let Some(obj) = val.as_object() else {
        return Err("Get-MpPreference CFA JSON must be an object".into());
    };
    let (mode, raw_mode_value) = obj
        .get("EnableControlledFolderAccess")
        .map(parse_cfa_mode_value)
        .unwrap_or((ControlledFolderAccessMode::Unknown, None));
    let (protected_strings, _) =
        parse_json_string_list(obj.get("ControlledFolderAccessProtectedFolders"));
    let (allowed_list, denied) =
        parse_json_string_list(obj.get("ControlledFolderAccessAllowedApplications"));

    Ok(ParsedCfaState {
        mode,
        raw_mode_value,
        protected_folders: protected_strings.into_iter().map(PathBuf::from).collect(),
        allowed_applications: if denied
            || (allowed_list.is_empty()
                && obj
                    .get("ControlledFolderAccessAllowedApplications")
                    .is_none())
        {
            None
        } else {
            Some(allowed_list)
        },
        access_denied_reading_exclusions: denied,
        source: "Get-MpPreference".into(),
    })
}

/// Pure parser for read-only `reg.exe query "...\Controlled Folder Access"` output.
pub fn parse_cfa_reg_query_output(output: &str) -> ParsedCfaState {
    let lower = output.to_ascii_lowercase();
    if lower.contains("access is denied") {
        return ParsedCfaState {
            mode: ControlledFolderAccessMode::Unknown,
            raw_mode_value: Some("Access is denied".into()),
            protected_folders: Vec::new(),
            allowed_applications: None,
            access_denied_reading_exclusions: true,
            source: "reg.exe".into(),
        };
    }
    if lower.contains("unable to find the specified registry key or value") {
        return ParsedCfaState {
            mode: ControlledFolderAccessMode::Disabled,
            raw_mode_value: Some("absent".into()),
            protected_folders: Vec::new(),
            allowed_applications: None,
            access_denied_reading_exclusions: false,
            source: "reg.exe".into(),
        };
    }
    for line in output.lines() {
        let mut tokens = line.split_whitespace();
        let Some(name) = tokens.next() else {
            continue;
        };
        let Some(ty) = tokens.next() else {
            continue;
        };
        let Some(raw_val) = tokens.next() else {
            continue;
        };
        if name.eq_ignore_ascii_case("EnableControlledFolderAccess")
            && ty.eq_ignore_ascii_case("REG_DWORD")
        {
            let parsed = if let Some(hex) = raw_val
                .strip_prefix("0x")
                .or_else(|| raw_val.strip_prefix("0X"))
            {
                u64::from_str_radix(hex, 16).ok()
            } else {
                raw_val.parse::<u64>().ok()
            };
            let (mode, raw_str) = match parsed {
                Some(0) => (
                    ControlledFolderAccessMode::Disabled,
                    Some(raw_val.to_string()),
                ),
                Some(1) => (
                    ControlledFolderAccessMode::Enabled,
                    Some(raw_val.to_string()),
                ),
                Some(2) => (
                    ControlledFolderAccessMode::AuditMode,
                    Some(raw_val.to_string()),
                ),
                _ => (
                    ControlledFolderAccessMode::Unknown,
                    Some(raw_val.to_string()),
                ),
            };
            return ParsedCfaState {
                mode,
                raw_mode_value: raw_str,
                protected_folders: Vec::new(),
                allowed_applications: None,
                access_denied_reading_exclusions: false,
                source: "reg.exe".into(),
            };
        }
    }
    ParsedCfaState {
        mode: ControlledFolderAccessMode::Unknown,
        raw_mode_value: None,
        protected_folders: Vec::new(),
        allowed_applications: None,
        access_denied_reading_exclusions: false,
        source: "reg.exe".into(),
    }
}

/// Parses Windows Defender CFA Event Log snippets (Event IDs 1123/1124) or
/// FFmpeg/OS write-failure messages for Controlled Folder Access clues.
pub fn parse_cfa_block_indicators(text: &str) -> Vec<CfaBlockedEvent> {
    let mut events = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let mentions_cfa = lower.contains("controlled folder access")
            || lower.contains("1123")
            || lower.contains("1124")
            || lower.contains("access is denied")
            || lower.contains("permission denied")
            || lower.contains("os error 5");
        if !mentions_cfa {
            continue;
        }
        let event_id = if lower.contains("1123") {
            Some(1123)
        } else if lower.contains("1124") {
            Some(1124)
        } else {
            None
        };
        let process_name = trimmed
            .split_whitespace()
            .find(|tok| tok.to_ascii_lowercase().ends_with(".exe"))
            .map(|tok| {
                tok.trim_matches(|c: char| {
                    !c.is_ascii_alphanumeric()
                        && c != '.'
                        && c != '\\'
                        && c != '/'
                        && c != ':'
                        && c != '-'
                        && c != '_'
                })
                .to_string()
            });
        let target_path = trimmed
            .split_whitespace()
            .find(|tok| {
                let t = tok.trim_matches(|c: char| c == '"' || c == '\'' || c == ',');
                (t.len() >= 3 && t.as_bytes()[1] == b':')
                    || t.to_ascii_lowercase().contains("\\documents\\")
            })
            .map(|tok| {
                tok.trim_matches(|c: char| c == '"' || c == '\'' || c == ',' || c == '.')
                    .to_string()
            });
        events.push(CfaBlockedEvent {
            event_id,
            process_name,
            target_path,
            raw_excerpt: trimmed.chars().take(240).collect(),
        });
    }
    events
}

fn normalize_win_path_str(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn default_windows_protected_folders() -> Vec<PathBuf> {
    let mut folders = Vec::new();
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let base = PathBuf::from(profile);
        for sub in [
            "Documents",
            "Desktop",
            "Pictures",
            "Videos",
            "Music",
            "Favorites",
        ] {
            folders.push(base.join(sub));
        }
        folders.push(base.join("OneDrive\\Documents"));
        folders.push(base.join("OneDrive\\Desktop"));
    }
    folders
}

fn path_is_within(candidate: &Path, folder: &Path) -> bool {
    let c = normalize_win_path_str(candidate);
    let f = normalize_win_path_str(folder);
    !f.is_empty() && (c == f || c.starts_with(&format!("{f}\\")))
}

fn is_standard_protected_segment(path: &Path) -> Option<&'static str> {
    let norm = normalize_win_path_str(path);
    for seg in [
        "\\documents",
        "\\desktop",
        "\\pictures",
        "\\videos",
        "\\music",
        "\\favorites",
    ] {
        if norm.contains(&format!("{seg}\\")) || norm.ends_with(seg) {
            return Some(seg.trim_start_matches('\\'));
        }
    }
    None
}

/// Evaluates a parsed CFA state against target output paths and optional error text,
/// producing actionable read-only remediation guidance.
pub fn evaluate_cfa_diagnostics(
    state: &ParsedCfaState,
    target_paths: &[&Path],
    tool_paths: &[&Path],
    recent_error_text: Option<&str>,
) -> CfaDiagnosticReport {
    let mut all_protected = state.protected_folders.clone();
    for default_folder in default_windows_protected_folders() {
        if !all_protected
            .iter()
            .any(|p| normalize_win_path_str(p) == normalize_win_path_str(&default_folder))
        {
            all_protected.push(default_folder);
        }
    }

    let mut target_checks = Vec::with_capacity(target_paths.len());
    for target in target_paths {
        let matched = state
            .protected_folders
            .iter()
            .chain(all_protected.iter())
            .find(|folder| path_is_within(target, folder))
            .map(|p| p.display().to_string())
            .or_else(|| {
                is_standard_protected_segment(target)
                    .map(|name| format!("Windows standard protected folder ({name})"))
            });
        let in_protected = matched.is_some();
        let risk = match (state.mode, in_protected) {
            (ControlledFolderAccessMode::Enabled, true) => CfaRiskLevel::LikelyBlocked,
            (ControlledFolderAccessMode::AuditMode, true)
            | (ControlledFolderAccessMode::Unknown, true) => CfaRiskLevel::Advisory,
            _ => CfaRiskLevel::Clear,
        };
        target_checks.push(CfaPathCheck {
            path: target.to_path_buf(),
            in_protected_folder: in_protected,
            matched_protected_folder: matched,
            risk_level: risk,
        });
    }

    let blocked_events = recent_error_text
        .map(parse_cfa_block_indicators)
        .unwrap_or_default();

    let any_likely_blocked = target_checks
        .iter()
        .any(|c| c.risk_level == CfaRiskLevel::LikelyBlocked);
    let any_protected_target = target_checks.iter().any(|c| c.in_protected_folder);
    let suspected_cfa_interference = any_likely_blocked
        || (!blocked_events.is_empty()
            && matches!(
                state.mode,
                ControlledFolderAccessMode::Enabled
                    | ControlledFolderAccessMode::AuditMode
                    | ControlledFolderAccessMode::Unknown
            ));

    let mut remediation_steps = Vec::new();
    if suspected_cfa_interference || any_protected_target {
        remediation_steps.push(
            "Option 1 (Recommended): Store captures and demos outside Windows protected user folders (for example C:\\Dev\\DemoStrikeCaptures\\) so Controlled Folder Access does not block writes."
                .into(),
        );
        let tools_desc = if tool_paths.is_empty() {
            "ffmpeg.exe, cs2.exe, HLAE.exe, and DemoStrike.exe".to_string()
        } else {
            tool_paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        };
        remediation_steps.push(format!(
            "Option 2 (Manual Windows Security step): Open Windows Security -> Virus & threat protection -> Ransomware protection -> Allow an app through Controlled folder access, and manually allow: {tools_desc}."
        ));
        remediation_steps.push(
            "DemoStrike never modifies Windows Defender or Controlled Folder Access settings automatically."
                .into(),
        );
    }

    let summary = match state.mode {
        ControlledFolderAccessMode::Disabled if blocked_events.is_empty() => {
            "Controlled Folder Access is disabled (read-only check).".into()
        }
        ControlledFolderAccessMode::Disabled => {
            "Controlled Folder Access appears disabled, though write permission errors were observed in recent output logs."
                .into()
        }
        ControlledFolderAccessMode::Enabled if any_likely_blocked => {
            "Controlled Folder Access is ENABLED and one or more capture/output paths reside in a protected folder; FFmpeg/CS2 writes may be blocked (os error 5 / Permission denied)."
                .into()
        }
        ControlledFolderAccessMode::Enabled => {
            "Controlled Folder Access is ENABLED, and inspected capture paths appear outside standard protected folders."
                .into()
        }
        ControlledFolderAccessMode::AuditMode => {
            "Controlled Folder Access is in Audit mode; check Windows Defender Event ID 1124 if writes fail."
                .into()
        }
        ControlledFolderAccessMode::Unknown => {
            "Controlled Folder Access status could not be definitively read without administrator rights (read-only probe)."
                .into()
        }
    };

    CfaDiagnosticReport {
        read_only_check: true,
        mode: state.mode,
        raw_mode_value: state.raw_mode_value.clone(),
        protected_folders: state.protected_folders.clone(),
        allowed_applications: state.allowed_applications.clone(),
        access_denied_reading_exclusions: state.access_denied_reading_exclusions,
        target_checks,
        blocked_events,
        suspected_cfa_interference,
        summary,
        remediation_steps,
    }
}

/// Strictly read-only live Windows Controlled Folder Access probe.
/// Never runs `Set-MpPreference`, `Add-MpPreference`, or modifies registry/security state.
pub fn diagnose_controlled_folder_access(
    target_paths: &[&Path],
    tool_paths: &[&Path],
    recent_error_text: Option<&str>,
) -> CfaDiagnosticReport {
    let state = probe_cfa_state_readonly();
    evaluate_cfa_diagnostics(&state, target_paths, tool_paths, recent_error_text)
}

fn probe_cfa_state_readonly() -> ParsedCfaState {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // 1. Prefer read-only `Get-MpPreference | Select-Object ... | ConvertTo-Json`
        if let Ok(output) = std::process::Command::new("powershell.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Get-MpPreference | Select-Object EnableControlledFolderAccess, ControlledFolderAccessProtectedFolders, ControlledFolderAccessAllowedApplications | ConvertTo-Json",
            ])
            .output()
        {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                if let Ok(parsed) = parse_mp_preference_cfa_json(&stdout) {
                    return parsed;
                }
            }
        }
        // 2. Fall back to strictly read-only `reg.exe query`
        if let Ok(output) = std::process::Command::new("reg.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "query",
                r"HKLM\SOFTWARE\Microsoft\Windows Defender\Windows Defender Exploit Guard\Controlled Folder Access",
                "/v",
                "EnableControlledFolderAccess",
            ])
            .output()
        {
            let combined = format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return parse_cfa_reg_query_output(&combined);
        }
        ParsedCfaState {
            mode: ControlledFolderAccessMode::Unknown,
            raw_mode_value: None,
            protected_folders: Vec::new(),
            allowed_applications: None,
            access_denied_reading_exclusions: false,
            source: "unavailable".into(),
        }
    }
    #[cfg(not(windows))]
    {
        ParsedCfaState {
            mode: ControlledFolderAccessMode::Unknown,
            raw_mode_value: Some("non-windows".into()),
            protected_folders: Vec::new(),
            allowed_applications: None,
            access_denied_reading_exclusions: false,
            source: "non-windows".into(),
        }
    }
}

// ---------------------------------------------------------------------------
// 2. `Cs2GdigrabFallback` Single-POV Capture Provider & Command Builder
// ---------------------------------------------------------------------------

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

impl Default for FallbackProviderCapabilities {
    fn default() -> Self {
        Self {
            provider_name: FALLBACK_PROVIDER_NAME.into(),
            uses_hlae_injection: false,
            single_pov_only: true,
            player_pov: true,
            third_person_camera: false,
            projectile_camera: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GdigrabSource {
    WindowTitle(String),
    DesktopRegion {
        offset_x: i32,
        offset_y: i32,
        width: u32,
        height: u32,
    },
}

impl Default for GdigrabSource {
    fn default() -> Self {
        Self::WindowTitle(DEFAULT_CS2_WINDOW_TITLE.to_string())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackCaptureConfig {
    pub cs2_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub source: GdigrabSource,
    #[serde(default = "default_fallback_fps")]
    pub fps: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dshow_audio_device: Option<String>,
    #[serde(default = "default_fallback_lead_in_secs")]
    pub lead_in_seconds: f64,
}

fn default_fallback_fps() -> u32 {
    60
}

fn default_fallback_lead_in_secs() -> f64 {
    3.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackStageManifest {
    pub version: u32,
    pub provider: String,
    pub single_pov_only: bool,
    pub camera_role: String,
    pub request_path: PathBuf,
    pub request_sha256: String,
    pub output_root: PathBuf,
    pub staged_demo_path: PathBuf,
    pub runtime_console_path: PathBuf,
    pub output_mp4_path: PathBuf,
    pub cs2_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub issued_spec_player_value: i64,
    pub pov_start_tick: i64,
    pub pov_end_tick: i64,
    pub capture_duration_seconds: f64,
    pub dshow_audio_device: Option<String>,
    pub gdigrab_source: GdigrabSource,
    pub fps: u32,
}

/// Builds the FFmpeg `gdigrab` + BT.709 argument vector for single-POV fallback capture
/// (ADR-3 / Trap T-57).
pub fn build_gdigrab_ffmpeg_args(
    source: &GdigrabSource,
    fps: u32,
    duration_seconds: f64,
    dshow_audio_device: Option<&str>,
    output_mp4: &Path,
) -> Result<Vec<OsString>, String> {
    if fps == 0 || fps > 240 {
        return Err(format!("invalid gdigrab fps {fps}"));
    }
    if !duration_seconds.is_finite() || duration_seconds <= 0.0 || duration_seconds > 300.0 {
        return Err(format!(
            "invalid fallback capture duration {duration_seconds:.3}s"
        ));
    }

    let mut args = vec![
        OsString::from("-nostdin"),
        OsString::from("-hide_banner"),
        OsString::from("-v"),
        OsString::from("error"),
        OsString::from("-xerror"),
        OsString::from("-y"),
        OsString::from("-f"),
        OsString::from("gdigrab"),
        OsString::from("-framerate"),
        OsString::from(fps.to_string()),
        OsString::from("-draw_mouse"),
        OsString::from("0"),
    ];

    match source {
        GdigrabSource::WindowTitle(title) => {
            let trimmed = title.trim();
            if trimmed.is_empty() {
                return Err("gdigrab window title cannot be empty".into());
            }
            args.push(OsString::from("-i"));
            args.push(OsString::from(format!("title={trimmed}")));
        }
        GdigrabSource::DesktopRegion {
            offset_x,
            offset_y,
            width,
            height,
        } => {
            if *width == 0 || *height == 0 {
                return Err("gdigrab desktop region width and height must be positive".into());
            }
            args.push(OsString::from("-offset_x"));
            args.push(OsString::from(offset_x.to_string()));
            args.push(OsString::from("-offset_y"));
            args.push(OsString::from(offset_y.to_string()));
            args.push(OsString::from("-video_size"));
            args.push(OsString::from(format!("{width}x{height}")));
            args.push(OsString::from("-i"));
            args.push(OsString::from("desktop"));
        }
    }

    let has_audio =
        if let Some(device) = dshow_audio_device.map(str::trim).filter(|s| !s.is_empty()) {
            args.push(OsString::from("-f"));
            args.push(OsString::from("dshow"));
            args.push(OsString::from("-i"));
            args.push(OsString::from(format!("audio={device}")));
            true
        } else {
            false
        };

    args.extend([
        OsString::from("-t"),
        OsString::from(format!("{duration_seconds:.3}")),
        OsString::from("-vf"),
        OsString::from(BT709_VIDEO_FILTER),
        OsString::from("-c:v"),
        OsString::from("libx264"),
        OsString::from("-pix_fmt"),
        OsString::from("yuv420p"),
        OsString::from("-preset"),
        OsString::from("veryfast"),
        OsString::from("-crf"),
        OsString::from("16"),
        OsString::from("-g"),
        OsString::from("30"),
        OsString::from("-bf"),
        OsString::from("0"),
    ]);

    if has_audio {
        args.extend([
            OsString::from("-c:a"),
            OsString::from("aac"),
            OsString::from("-b:a"),
            OsString::from("192k"),
        ]);
    } else {
        args.push(OsString::from("-an"));
    }

    args.extend([
        OsString::from("-movflags"),
        OsString::from("+faststart"),
        output_mp4.as_os_str().to_os_string(),
    ]);
    Ok(args)
}

/// Builds a pure-CS2 (zero HLAE `mirv_*` commands) fallback playback script/cfg
/// focused on the single `player_pov` throw take.
pub fn build_fallback_cs2_cfg(
    runtime_console_path: &Path,
    seek_tick: i64,
    issued_spec_player_value: i64,
) -> String {
    let console_slash = runtime_console_path.to_string_lossy().replace('\\', "/");
    format!(
        "con_logfile \"{console_slash}\"\n\
         echo [DemoStrike] cs2_gdigrab_fallback single_pov loaded\n\
         sv_cheats 1\n\
         cl_demo_predict 0\n\
         engine_no_focus_sleep 0\n\
         cl_showdemooverlay 0\n\
         spec_show_xray 0\n\
         cl_drawhud 1\n\
         hidehud 0\n\
         cl_draw_only_deathnotices 1\n\
         cl_show_observer_crosshair 2\n\
         r_show_build_info 0\n\
         cl_trueview_show_status 0\n\
         volume 1\n\
         snd_mute_losefocus 0\n\
         snd_voipvolume 0\n\
         snd_musicvolume 0\n\
         demo_gototick {seek_tick}\n\
         spec_mode 1\n\
         spec_player {issued_spec_player_value}\n"
    )
}

#[derive(Debug, Clone, Default)]
pub struct FallbackPreflightOptions {
    pub steam_policy: Option<SteamAccountPolicy>,
    pub steam_account_override: Option<Option<SteamAccount>>,
    pub faceit_override: Option<FaceitPreflightStatus>,
}

/// Stages a single-POV `Cs2GdigrabFallback` capture directory while enforcing
/// all capture safety guards (Steam account allowlist/denylist, FACEIT preflight,
/// Mode 1 `ConfigJournalGuard` / Mode 2 workspace, `<job>/demo.dem` hardlink,
/// and 1920x1080 borderless `cs2_video.txt`).
pub fn stage_gdigrab_fallback(
    request_path: &Path,
    config: &FallbackCaptureConfig,
    destination: &Path,
    journal: Option<&ConfigJournalGuard>,
    options: &FallbackPreflightOptions,
) -> Result<PathBuf, String> {
    if !destination.is_absolute() || destination.to_string_lossy().contains('"') {
        return Err("fallback capture destination must be an absolute path without quotes".into());
    }
    if !config.cs2_exe.is_file() || !config.ffmpeg_exe.is_file() {
        return Err("fallback capture requires existing CS2 and FFmpeg executables".into());
    }

    // Same Mode 1 (open ConfigJournalGuard) / Mode 2 staged workspace guard as HLAE (Trap T-29).
    require_pilot_runtime(&config.cs2_exe, destination, journal)?;

    // Same fail-closed Steam capture account guard (Trap T-05).
    if let Some(policy) = &options.steam_policy {
        match &options.steam_account_override {
            Some(override_acc) => verify_capture_account(policy, override_acc.as_ref()),
            None => crate::steam_guard::ensure_capture_account(policy),
        }
        .map_err(|e| e.to_string())?;
    }

    // Same read-only FACEIT Anti-Cheat guard (Trap T-50).
    let faceit = options
        .faceit_override
        .clone()
        .unwrap_or_else(inspect_faceit_anticheat);
    let mut faceit_issues = Vec::new();
    let mut faceit_warnings = Vec::new();
    evaluate_faceit_status(&faceit, &mut faceit_issues, &mut faceit_warnings);
    if !faceit_issues.is_empty() {
        return Err(faceit_issues.join("; "));
    }

    let request_bytes = fs::read(request_path).map_err(|e| format!("capture request: {e}"))?;
    let request: CaptureRequest =
        serde_json::from_slice(&request_bytes).map_err(|e| format!("invalid request: {e}"))?;
    if !is_supported_capture_request_version(request.version) {
        return Err(format!(
            "unsupported capture request version {}",
            request.version
        ));
    }
    let (actual_hash, actual_bytes) = hash_source(&request.demo_path)?;
    if actual_hash != request.demo_sha256 || actual_bytes != request.demo_bytes {
        return Err("source demo bytes differ from capture request".into());
    }
    let pov = request
        .takes
        .iter()
        .find(|t| t.camera_role == FALLBACK_SINGLE_POV_ROLE)
        .ok_or("capture request has no player_pov take for fallback capture")?;
    if pov.start_tick >= pov.end_tick || !(0..=128).contains(&request.observer_slot_candidate) {
        return Err("invalid player_pov tick range or observer slot candidate".into());
    }
    let issued_spec = request.observer_slot_candidate + 1;
    let lead_in_ticks = (request.tick_rate * config.lead_in_seconds.max(1.0)).round() as i64;
    let seek_tick = (pov.start_tick - lead_in_ticks).max(97);
    let duration_seconds =
        ((pov.end_tick - seek_tick).max(1) as f64 / request.tick_rate.max(1.0)) + 1.0;

    fs::create_dir(destination).map_err(|e| format!("destination must be new: {e}"))?;
    let output_root = destination.to_path_buf();
    let result = (|| -> Result<PathBuf, String> {
        fs::create_dir(output_root.join("cfg")).map_err(|e| e.to_string())?;
        let staged_demo = stage_job_demo(
            &request.demo_path,
            &request.demo_sha256,
            request.demo_bytes,
            &output_root,
        )?;
        fs::write(
            output_root.join("cfg/cs2_video.txt"),
            DEFAULT_CAPTURE_VIDEO_CFG.as_bytes(),
        )
        .map_err(|e| e.to_string())?;
        let runtime_console_path = output_root.join("runtime-console.log");
        let cfg = build_fallback_cs2_cfg(&runtime_console_path, seek_tick, issued_spec);
        fs::write(
            output_root.join("cfg/demostrike_fallback.cfg"),
            cfg.as_bytes(),
        )
        .map_err(|e| e.to_string())?;

        let manifest = FallbackStageManifest {
            version: FALLBACK_MANIFEST_VERSION,
            provider: FALLBACK_PROVIDER_NAME.into(),
            single_pov_only: true,
            camera_role: FALLBACK_SINGLE_POV_ROLE.into(),
            request_path: request_path.to_path_buf(),
            request_sha256: format!("{:x}", sha2::Sha256::digest(&request_bytes)),
            output_root: output_root.clone(),
            staged_demo_path: staged_demo.staged_path,
            runtime_console_path,
            output_mp4_path: output_root.join("pov_fallback.mp4"),
            cs2_exe: config.cs2_exe.clone(),
            ffmpeg_exe: config.ffmpeg_exe.clone(),
            issued_spec_player_value: issued_spec,
            pov_start_tick: pov.start_tick,
            pov_end_tick: pov.end_tick,
            capture_duration_seconds: duration_seconds,
            dshow_audio_device: config.dshow_audio_device.clone(),
            gdigrab_source: config.source.clone(),
            fps: config.fps,
        };
        let manifest_path = output_root.join("fallback-manifest.json");
        fs::write(
            &manifest_path,
            serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        Ok(manifest_path)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&output_root);
    }
    result
}

/// Builds the owned CS2 launch specification (with `-insecure` and `USRLOCALCSGO`)
/// and the owned FFmpeg `gdigrab` launch specification for a staged fallback job.
pub fn fallback_launch_specs(
    manifest_path: &Path,
    journal: Option<&ConfigJournalGuard>,
) -> Result<(OwnedLaunch, RedirectedJobLaunch, FallbackStageManifest), String> {
    let manifest: FallbackStageManifest = serde_json::from_slice(
        &fs::read(manifest_path).map_err(|e| format!("cannot read fallback manifest: {e}"))?,
    )
    .map_err(|e| format!("invalid fallback manifest: {e}"))?;
    if manifest.version != FALLBACK_MANIFEST_VERSION || manifest.provider != FALLBACK_PROVIDER_NAME
    {
        return Err("unsupported fallback capture manifest".into());
    }
    require_pilot_runtime(&manifest.cs2_exe, &manifest.output_root, journal)?;

    let playdemo_arg = manifest
        .staged_demo_path
        .to_string_lossy()
        .replace('\\', "/");
    let cs2_launch = OwnedLaunch {
        program: manifest.cs2_exe.clone(),
        current_dir: manifest
            .cs2_exe
            .parent()
            .unwrap_or(&manifest.output_root)
            .to_path_buf(),
        environment: vec![(
            OsString::from("USRLOCALCSGO"),
            manifest.output_root.clone().into_os_string(),
        )],
        args: [
            "-steam",
            "-insecure",
            "+sv_lan",
            "1",
            "-novid",
            "-console",
            "-condebug",
            "-conclearlog",
            "-w",
            "1920",
            "-h",
            "1080",
            "-afxDisableSteamStorage",
            "+exec",
            "demostrike_fallback.cfg",
            "+playdemo",
            &format!("\"{playdemo_arg}\""),
        ]
        .into_iter()
        .map(OsString::from)
        .collect(),
    };

    let ffmpeg_args = build_gdigrab_ffmpeg_args(
        &manifest.gdigrab_source,
        manifest.fps,
        manifest.capture_duration_seconds,
        manifest.dshow_audio_device.as_deref(),
        &manifest.output_mp4_path,
    )?;
    let ffmpeg_launch = RedirectedJobLaunch {
        program: manifest.ffmpeg_exe.clone(),
        args: ffmpeg_args,
        current_dir: manifest.output_root.clone(),
        environment: Vec::new(),
        stdout_path: manifest.output_root.join("gdigrab-ffmpeg.stdout.log"),
        stderr_path: manifest.output_root.join("gdigrab-ffmpeg.stderr.log"),
        mutex_name: None,
        keep_awake: false,
        create_no_window: true,
    };

    Ok((cs2_launch, ffmpeg_launch, manifest))
}

/// Runs the FFmpeg `gdigrab` recorder inside a Windows Job Object and, on failure,
/// attaches a read-only Controlled Folder Access diagnostic report if relevant.
pub fn run_gdigrab_ffmpeg_in_job(
    ffmpeg_launch: RedirectedJobLaunch,
    output_mp4: &Path,
    ffmpeg_exe: &Path,
    cancel: &AtomicBool,
    timeout: Duration,
    progress: impl FnMut(String),
) -> Result<(), String> {
    let stderr_path = ffmpeg_launch.stderr_path.clone();
    let exit_code = run_redirected_in_job(
        ffmpeg_launch,
        cancel,
        timeout,
        "CS2 gdigrab fallback FFmpeg",
        progress,
        || Ok(None),
    )?;
    if exit_code != 0 {
        let stderr = fs::read_to_string(&stderr_path).unwrap_or_default();
        let cfa = diagnose_controlled_folder_access(&[output_mp4], &[ffmpeg_exe], Some(&stderr));
        if cfa.suspected_cfa_interference {
            return Err(format!(
                "gdigrab FFmpeg failed (exit {exit_code}) and Controlled Folder Access interference is suspected: {} | Remediation: {}",
                cfa.summary,
                cfa.remediation_steps.join(" ")
            ));
        }
        return Err(format!(
            "gdigrab FFmpeg exited with code {exit_code}: {}",
            stderr.trim().chars().take(800).collect::<String>()
        ));
    }
    Ok(())
}

/// Launches CS2 in an owned Windows Job Object alongside a `StalledLogWatchdog`.
pub fn run_fallback_cs2_in_job(
    cs2_launch: OwnedLaunch,
    runtime_console_path: &Path,
    cancel: &AtomicBool,
    timeout: Duration,
    progress: impl FnMut(String),
) -> Result<(), String> {
    let mut watchdog = StalledLogWatchdog::production(runtime_console_path.to_path_buf());
    run_owned_with_watchdog(
        cs2_launch,
        cancel,
        timeout,
        "CS2 single-POV fallback",
        &mut watchdog,
        progress,
    )
}

use sha2::Digest;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_preflight::{WindowsServiceState, build_synthetic_cs2_demo_bytes};
    use crate::capture_request::{
        CAPTURE_REQUEST_VERSION, CrosshairMode, PlannedTake, TAKE_END_SPARE_TICKS,
        ThirdPersonPreset,
    };
    use crate::config_guard::ConfigJournal;
    use crate::domain::Vec3;
    use crate::steam_guard::{SteamAccount, SteamAccountPolicy, steam_id64};

    #[test]
    fn builds_gdigrab_bt709_ffmpeg_args_for_window_and_desktop_region() {
        let out = Path::new(r"C:\Dev\DemoStrikeCaptures\job1\pov_fallback.mp4");
        let args: Vec<String> = build_gdigrab_ffmpeg_args(
            &GdigrabSource::WindowTitle("Counter-Strike 2".into()),
            60,
            12.5,
            Some("Stereo Mix (Realtek)"),
            out,
        )
        .unwrap()
        .into_iter()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();

        assert!(args.windows(2).any(|w| w == ["-f", "gdigrab"]));
        assert!(args.windows(2).any(|w| w == ["-framerate", "60"]));
        assert!(args.windows(2).any(|w| w == ["-draw_mouse", "0"]));
        assert!(
            args.windows(2)
                .any(|w| w == ["-i", "title=Counter-Strike 2"])
        );
        assert!(args.windows(2).any(|w| w == ["-f", "dshow"]));
        assert!(
            args.windows(2)
                .any(|w| w == ["-i", "audio=Stereo Mix (Realtek)"])
        );
        assert!(args.windows(2).any(|w| w == ["-vf", BT709_VIDEO_FILTER]));
        assert!(args.windows(2).any(|w| w == ["-c:v", "libx264"]));
        assert!(args.windows(2).any(|w| w == ["-c:a", "aac"]));
        assert_eq!(args.last().map(String::as_str), Some(out.to_str().unwrap()));

        // Desktop region without audio uses `-an` and explicit `-video_size`.
        let desktop_args: Vec<String> = build_gdigrab_ffmpeg_args(
            &GdigrabSource::DesktopRegion {
                offset_x: 0,
                offset_y: 0,
                width: 1920,
                height: 1080,
            },
            60,
            8.0,
            None,
            out,
        )
        .unwrap()
        .into_iter()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
        assert!(
            desktop_args
                .windows(2)
                .any(|w| w == ["-video_size", "1920x1080"])
        );
        assert!(desktop_args.windows(2).any(|w| w == ["-i", "desktop"]));
        assert!(desktop_args.contains(&"-an".to_string()));

        // Invalid dimensions / duration rejected.
        assert!(
            build_gdigrab_ffmpeg_args(
                &GdigrabSource::DesktopRegion {
                    offset_x: 0,
                    offset_y: 0,
                    width: 0,
                    height: 1080,
                },
                60,
                8.0,
                None,
                out,
            )
            .is_err()
        );
    }

    #[test]
    fn parses_cfa_mp_preference_json_reg_output_and_event_indicators_readonly() {
        // 1. Real Windows non-admin Get-MpPreference JSON shape with CFA Enabled (1)
        let json_enabled = r#"{
            "EnableControlledFolderAccess": 1,
            "ControlledFolderAccessProtectedFolders": ["C:\\Users\\Player\\Documents"],
            "ControlledFolderAccessAllowedApplications": [
                "N/A: Must be an administrator to view exclusions"
            ]
        }"#;
        let state = parse_mp_preference_cfa_json(json_enabled).unwrap();
        assert_eq!(state.mode, ControlledFolderAccessMode::Enabled);
        assert!(state.access_denied_reading_exclusions);
        assert_eq!(state.allowed_applications, None);
        assert_eq!(
            state.protected_folders,
            vec![PathBuf::from(r"C:\Users\Player\Documents")]
        );

        let protected_out = Path::new(r"C:\Users\Player\Documents\DemoStrike\pov.mp4");
        let safe_out = Path::new(r"C:\Dev\DemoStrikeCaptures\job1\pov.mp4");
        let ffmpeg = Path::new(r"C:\Dev\DemoStrikeTools\ffmpeg\ffmpeg.exe");
        let report = evaluate_cfa_diagnostics(
            &state,
            &[protected_out, safe_out],
            &[ffmpeg],
            Some(
                "Error opening output C:\\Users\\Player\\Documents\\DemoStrike\\pov.mp4: Permission denied (Event 1123 Controlled Folder Access)",
            ),
        );
        assert!(report.read_only_check);
        assert!(report.suspected_cfa_interference);
        assert_eq!(
            report.target_checks[0].risk_level,
            CfaRiskLevel::LikelyBlocked
        );
        assert_eq!(report.target_checks[1].risk_level, CfaRiskLevel::Clear);
        assert_eq!(report.blocked_events.len(), 1);
        assert_eq!(report.blocked_events[0].event_id, Some(1123));
        assert!(
            report
                .remediation_steps
                .iter()
                .any(|s| s.contains("C:\\Dev\\DemoStrikeCaptures"))
        );
        assert!(
            report
                .remediation_steps
                .iter()
                .any(|s| s.contains("never modifies Windows Defender"))
        );

        // 2. Disabled state via reg.exe parser & string mode JSON
        let reg_disabled = "HKEY_LOCAL_MACHINE\\SOFTWARE\\...\r\n    EnableControlledFolderAccess    REG_DWORD    0x0\r\n";
        assert_eq!(
            parse_cfa_reg_query_output(reg_disabled).mode,
            ControlledFolderAccessMode::Disabled
        );
        let reg_audit = "    EnableControlledFolderAccess    REG_DWORD    0x2\r\n";
        assert_eq!(
            parse_cfa_reg_query_output(reg_audit).mode,
            ControlledFolderAccessMode::AuditMode
        );
        let reg_denied = "ERROR: Access is denied.\r\n";
        let denied_state = parse_cfa_reg_query_output(reg_denied);
        assert_eq!(denied_state.mode, ControlledFolderAccessMode::Unknown);
        assert!(denied_state.access_denied_reading_exclusions);
    }

    #[test]
    fn fallback_staging_enforces_safety_guards_and_labels_single_pov() {
        let caps = FallbackProviderCapabilities::default();
        assert!(caps.single_pov_only);
        assert!(!caps.uses_hlae_injection);
        assert!(caps.player_pov);
        assert!(!caps.third_person_camera);
        assert!(!caps.projectile_camera);

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let cs2_bin = root.join("cs2_live/game/bin/win64");
        let cs2_cfg = root.join("cs2_live/game/csgo/cfg");
        fs::create_dir_all(&cs2_bin).unwrap();
        fs::create_dir_all(&cs2_cfg).unwrap();
        let cs2_exe = cs2_bin.join("cs2.exe");
        fs::write(&cs2_exe, b"synthetic-cs2").unwrap();
        fs::write(cs2_cfg.join("ServerConfig.vdf"), b"orig").unwrap();

        let ffmpeg_exe = root.join("ffmpeg.exe");
        fs::write(&ffmpeg_exe, b"synthetic-ffmpeg").unwrap();

        let demo_path = root.join("Player's Demo.dem");
        fs::write(
            &demo_path,
            build_synthetic_cs2_demo_bytes(14_202, "de_inferno"),
        )
        .unwrap();
        let (demo_sha256, demo_bytes) = hash_source(&demo_path).unwrap();

        let req = CaptureRequest {
            version: CAPTURE_REQUEST_VERSION,
            demo_path,
            demo_sha256,
            demo_bytes,
            match_id: 1001,
            event_id: 1_000_001,
            map: "de_inferno".into(),
            round: 1,
            player_steamid64: steam_id64(123_456_789),
            utility_type: "smoke".into(),
            projectile_entity_id: 42,
            observer_slot_candidate: 2,
            tick_rate: 64.0,
            throw_tick: 1000,
            detonate_tick: 1128,
            throw_position: Vec3 {
                x: 10.0,
                y: 20.0,
                z: 30.0,
            },
            detonate_position: Vec3 {
                x: 100.0,
                y: 200.0,
                z: 30.0,
            },
            flight_samples: vec![[1000.0, 10.0, 20.0, 30.0], [1128.0, 100.0, 200.0, 30.0]],
            takes: vec![PlannedTake {
                camera_role: "player_pov".into(),
                start_tick: 776,
                end_tick: 1032,
            }],
            throw_yaw: Some(90.0),
            crosshair_mode: CrosshairMode::ScreenStream,
            third_person_preset: ThirdPersonPreset::BehindRight,
            effect_tail_secs: Some(1.75),
            spare_end_ticks: TAKE_END_SPARE_TICKS,
        };
        let req_path = root.join("request.json");
        fs::write(&req_path, serde_json::to_vec_pretty(&req).unwrap()).unwrap();

        let cfg = FallbackCaptureConfig {
            cs2_exe: cs2_exe.clone(),
            ffmpeg_exe,
            source: GdigrabSource::default(),
            fps: 60,
            dshow_audio_device: None,
            lead_in_seconds: 3.0,
        };
        let dest = root.join("captures/fallback-01");
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        let journal_dir = root.join("journal");
        let opts = FallbackPreflightOptions {
            steam_policy: Some(SteamAccountPolicy::new(
                Some(steam_id64(123_456_789)),
                Some(steam_id64(10_000_001)),
            )),
            steam_account_override: Some(Some(SteamAccount {
                account_id: 123_456_789,
                steam_id64: steam_id64(123_456_789),
                persona_name: Some("Capture".into()),
                steam_path: None,
            })),
            faceit_override: Some(FaceitPreflightStatus {
                service_state: WindowsServiceState::Stopped,
                driver_state: WindowsServiceState::NotInstalled,
            }),
        };

        // Must refuse without open ConfigJournalGuard (Trap T-29).
        assert!(stage_gdigrab_fallback(&req_path, &cfg, &dest, None, &opts).is_err());

        // With open ConfigJournalGuard, stages cleanly without HLAE `mirv_*` commands.
        let guard = ConfigJournal::open(&journal_dir, &cs2_exe, None).unwrap();
        let manifest_path =
            stage_gdigrab_fallback(&req_path, &cfg, &dest, Some(&guard), &opts).unwrap();
        assert!(dest.join("demo.dem").is_file());
        let cfg_text = fs::read_to_string(dest.join("cfg/demostrike_fallback.cfg")).unwrap();
        assert!(!cfg_text.contains("mirv_"));
        assert!(cfg_text.contains("spec_player 3"));

        let (cs2_launch, ffmpeg_launch, manifest) =
            fallback_launch_specs(&manifest_path, Some(&guard)).unwrap();
        assert!(manifest.single_pov_only);
        assert_eq!(manifest.camera_role, "player_pov");
        assert!(cs2_launch.args.iter().any(|a| a == "-insecure"));
        assert!(ffmpeg_launch.args.iter().any(|a| a == BT709_VIDEO_FILTER));
    }
}
