//! Read-only offline-capture preflight and runtime compatibility guards.
//!
//! This module intentionally never launches CS2/HLAE and never modifies game or
//! anti-cheat state. It enforces:
//! - ONE shared CS2 + HLAE + FFmpeg compatibility matrix supporting CS2 `1.42.0.2`
//!   + HLAE `2.194.0` + FFmpeg `9.0` as well as pinned D3 archival pairs.
//! - HLAE `ffmpeg\ffmpeg.ini` validation (`[Ffmpeg]` `Path=...` pointing to an
//!   existing `ffmpeg.exe`, Trap T-17) and `hlae-version.txt` detection.
//! - Mode 1 (live Steam CS2 install ONLY while an open `ConfigJournalGuard` is held)
//!   vs Mode 2 (staged hardlinked workspace under `DEMOSTRIKE_CAPTURE_WORKSPACE`, Trap T-29).
//! - Read-only FACEIT Anti-Cheat inspection (`FACEITService` running blocks launch;
//!   `FACEIT` kernel driver loaded emits a warning; never stops or alters FACEIT, Trap T-50).
//! - D1 / D2 / D3 CS2 `.dem` header `network_protocol` classification (ADR-5 / Trap T-56),
//!   including flagging protocol `14195` (`1.41.9.5`) for one supervised test launch.
//! - NTFS hardlink demo staging (`<job>/demo.dem`, fallback copy across volumes)
//!   with SHA-256 verification so CS2 never receives paths with apostrophes, spaces,
//!   or non-English Unicode characters (Trap T-07).

use crate::capture_request::{CaptureRequest, hash_source, is_supported_capture_request_version};
use crate::config_guard::{
    ConfigJournalGuard, has_open_journal_for_cs2, open_journal_install_root_for_cs2,
};
use crate::steam_guard::{SteamAccount, SteamAccountPolicy, verify_capture_account};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const CS2_DEMO_MAGIC: &[u8; 8] = b"PBDEMS2\0";
pub const REQUIRED_FFMPEG_MAJOR_MINOR: &str = "9.0";

/// D1 direct-playback protocol bounds on CS2 `1.42.0.2` (`1.41.5.5`..=`1.42.0.2`).
pub const D1_MIN_PROTOCOL: i32 = 14_155;
pub const D1_MAX_PROTOCOL: i32 = 14_202;
/// Known crash-prone CS2 `1.41.9.5` demo protocol requiring one supervised test launch (Trap T-56).
pub const D1_SUPERVISED_TEST_PROTOCOL: i32 = 14_195;

/// D2 `cs2-demo-upgrade` legacy conversion protocol bounds (`1.39.4.8`..=`1.41.4.1`).
pub const D2_MIN_PROTOCOL: i32 = 13_948;
pub const D2_MAX_PROTOCOL: i32 = 14_141;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTools {
    pub cs2_exe: PathBuf,
    pub hlae_exe: PathBuf,
    pub ffmpeg_exe: PathBuf,
    pub ffprobe_exe: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimePairTier {
    /// Current live Steam CS2 + HLAE release pair (`1.42.0.2` + `2.194.0`).
    CurrentLive,
    /// Pinned historical CS2 + HLAE pair in an isolated workspace (ADR-5 Tier D3).
    HistoricalArchival,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimePairSpec {
    pub cs2_patch_version: &'static str,
    pub hlae_version: &'static str,
    pub tier: RuntimePairTier,
    pub min_demo_protocol: i32,
    pub max_demo_protocol: i32,
    pub reference_url: &'static str,
}

/// Single shared CS2 + HLAE compatibility matrix across preflight and pilots (ADR-3 / ADR-5).
pub const COMPATIBILITY_MATRIX: &[RuntimePairSpec] = &[
    RuntimePairSpec {
        cs2_patch_version: "1.42.0.2",
        hlae_version: "2.194.0",
        tier: RuntimePairTier::CurrentLive,
        min_demo_protocol: D1_MIN_PROTOCOL,
        max_demo_protocol: D1_MAX_PROTOCOL,
        reference_url: "https://github.com/advancedfx/advancedfx/releases/tag/v2.194.0",
    },
    RuntimePairSpec {
        cs2_patch_version: "1.41.6.7",
        hlae_version: "2.190.2",
        tier: RuntimePairTier::HistoricalArchival,
        min_demo_protocol: D1_MIN_PROTOCOL,
        max_demo_protocol: 14_167,
        reference_url: "https://github.com/advancedfx/advancedfx/wiki/Old-HLAE-versions-for-specific-CS2-versions",
    },
    RuntimePairSpec {
        cs2_patch_version: "1.41.4.1",
        hlae_version: "2.189.7",
        tier: RuntimePairTier::HistoricalArchival,
        min_demo_protocol: 14_130,
        max_demo_protocol: 14_141,
        reference_url: "https://github.com/advancedfx/advancedfx/wiki/Old-HLAE-versions-for-specific-CS2-versions",
    },
    RuntimePairSpec {
        cs2_patch_version: "1.41.2.9",
        hlae_version: "2.188.0",
        tier: RuntimePairTier::HistoricalArchival,
        min_demo_protocol: 14_089,
        max_demo_protocol: 14_129,
        reference_url: "https://github.com/advancedfx/advancedfx/wiki/Old-HLAE-versions-for-specific-CS2-versions",
    },
    RuntimePairSpec {
        cs2_patch_version: "1.40.8.8",
        hlae_version: "2.185.4",
        tier: RuntimePairTier::HistoricalArchival,
        min_demo_protocol: D2_MIN_PROTOCOL,
        max_demo_protocol: 14_088,
        reference_url: "https://github.com/advancedfx/advancedfx/wiki/Old-HLAE-versions-for-specific-CS2-versions",
    },
];

pub fn find_compatible_runtime_pair(
    cs2_patch_version: &str,
    hlae_version: &str,
) -> Option<&'static RuntimePairSpec> {
    let cs2 = cs2_patch_version.trim();
    let hlae = hlae_version.trim().trim_start_matches('v');
    COMPATIBILITY_MATRIX
        .iter()
        .find(|spec| spec.cs2_patch_version == cs2 && spec.hlae_version == hlae)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureRuntimeMode {
    /// Mode 1: Live Steam CS2 installation protected by an actively open `ConfigJournalGuard`.
    LiveWithConfigJournal,
    /// Mode 2: VPK-hardlinked isolated workspace under `DEMOSTRIKE_CAPTURE_WORKSPACE`.
    StagedWorkspace,
}

fn normalize_path_prefix(path: &Path) -> Result<PathBuf, String> {
    let canon = path
        .canonicalize()
        .map_err(|e| format!("cannot resolve path {}: {e}", path.display()))?;
    #[cfg(windows)]
    {
        let raw = canon.to_string_lossy();
        let stripped = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
        Ok(PathBuf::from(stripped.to_ascii_lowercase()))
    }
    #[cfg(not(windows))]
    {
        Ok(canon)
    }
}

/// Enforces ADR-3 / Trap T-29 runtime ownership rules:
/// - **Mode 1:** Live Steam CS2 install is accepted **ONLY** when an open `ConfigJournalGuard`
///   covering `cs2_exe` is currently held (and `output_root` sits outside the CS2 install tree).
/// - **Mode 2:** Staged hardlinked workspace where both `cs2_exe` and `output_root`'s parent
///   reside inside `DEMOSTRIKE_CAPTURE_WORKSPACE` (or `workspace_override`).
pub fn require_pilot_runtime_with_workspace(
    cs2_exe: &Path,
    output_root: &Path,
    journal: Option<&ConfigJournalGuard>,
    workspace_override: Option<&Path>,
) -> Result<CaptureRuntimeMode, String> {
    let game = normalize_path_prefix(cs2_exe)?;
    let destination_parent_raw = output_root
        .parent()
        .ok_or_else(|| "pilot output has no parent directory".to_string())?;
    let destination_parent = normalize_path_prefix(destination_parent_raw)?;

    // Check Mode 1: explicit open ConfigJournalGuard or active in-process ConfigJournalGuard for cs2_exe.
    let mode1_install_root = match journal {
        Some(guard) => {
            if !guard.covers_cs2_exe(cs2_exe) {
                return Err(
                    "provided ConfigJournalGuard is closed or does not match the target CS2 executable"
                        .into(),
                );
            }
            Some(guard.cs2_install_root_key().to_path_buf())
        }
        None if has_open_journal_for_cs2(cs2_exe) => open_journal_install_root_for_cs2(cs2_exe),
        None => None,
    };

    if let Some(install_root) = mode1_install_root {
        if destination_parent.starts_with(&install_root) {
            return Err(
                "Mode 1 live-CS2 capture job output must reside outside the live Steam CS2 directory"
                    .into(),
            );
        }
        return Ok(CaptureRuntimeMode::LiveWithConfigJournal);
    }

    // Check Mode 2: staged hardlinked workspace.
    let workspace_path = match workspace_override {
        Some(path) => Some(path.to_path_buf()),
        None => std::env::var_os("DEMOSTRIKE_CAPTURE_WORKSPACE").map(PathBuf::from),
    };

    if let Some(workspace) = workspace_path {
        let owned = normalize_path_prefix(&workspace)
            .map_err(|e| format!("cannot resolve DemoStrike capture workspace: {e}"))?;
        if game.starts_with(&owned) && destination_parent.starts_with(&owned) {
            return Ok(CaptureRuntimeMode::StagedWorkspace);
        }
    }

    Err("refusing capture on live CS2 install without an open ConfigJournal guard (T-29): hold an open ConfigJournalGuard for Mode 1 live capture, or set DEMOSTRIKE_CAPTURE_WORKSPACE to a Mode 2 staged workspace".into())
}

pub fn require_pilot_runtime(
    cs2_exe: &Path,
    output_root: &Path,
    journal: Option<&ConfigJournalGuard>,
) -> Result<CaptureRuntimeMode, String> {
    require_pilot_runtime_with_workspace(cs2_exe, output_root, journal, None)
}

/// Backward-compatible runtime gate used by `capture_pilot` and `event_pilot` (Trap T-29).
/// Accepts Mode 1 (live CS2 install while an open `ConfigJournalGuard` is held in-process)
/// OR Mode 2 (staged workspace under `DEMOSTRIKE_CAPTURE_WORKSPACE`).
pub fn require_task_owned_pilot_runtime(cs2_exe: &Path, output_root: &Path) -> Result<(), String> {
    require_pilot_runtime(cs2_exe, output_root, None).map(|_| ())
}

// ---------------------------------------------------------------------------
// FFmpeg 9.0 & `ffmpeg\ffmpeg.ini` verification (Trap T-17)
// ---------------------------------------------------------------------------

/// Parses HLAE's `ffmpeg\ffmpeg.ini` (`[Ffmpeg]` section, `Path=...`) and resolves
/// the registered `ffmpeg.exe` path without modifying any file.
pub fn parse_ffmpeg_ini_target(ini_contents: &str, ini_dir: &Path) -> Result<PathBuf, String> {
    let mut in_ffmpeg_section = false;
    for raw_line in ini_contents.lines() {
        let line = raw_line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(section) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            in_ffmpeg_section = section.trim().eq_ignore_ascii_case("Ffmpeg");
            continue;
        }
        if !in_ffmpeg_section {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            if key.trim().eq_ignore_ascii_case("Path") {
                let raw_val = value.trim();
                let unquoted = raw_val
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .unwrap_or(raw_val)
                    .trim();
                if unquoted.is_empty() {
                    return Err("HLAE ffmpeg.ini [Ffmpeg] Path entry is empty".into());
                }
                if unquoted.contains('"') {
                    return Err(
                        "HLAE ffmpeg.ini [Ffmpeg] Path entry contains invalid embedded quotes"
                            .into(),
                    );
                }
                let candidate = PathBuf::from(unquoted);
                let resolved = if candidate.is_absolute() {
                    candidate
                } else {
                    ini_dir.join(candidate)
                };
                return Ok(resolved);
            }
        }
    }
    Err("HLAE ffmpeg.ini has no [Ffmpeg] Path=... entry".into())
}

/// Extracts the major.minor (or full release token) from `ffmpeg -version` stdout,
/// e.g. `"ffmpeg version 9.0-full_build-www.gyan.dev Copyright ..."` -> `"9.0"`.
pub fn parse_ffmpeg_version_output(output: &str) -> Option<String> {
    let first_line = output.lines().find(|l| !l.trim().is_empty())?.trim();
    let rest = if let Some(after) = first_line.strip_prefix("ffmpeg version ") {
        after.trim()
    } else {
        first_line
    };
    let token = rest
        .split_whitespace()
        .next()?
        .trim_start_matches(['v', 'n', 'N']);
    let core: String = token
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    if core.is_empty() {
        return None;
    }
    let mut parts = core.split('.');
    let major = parts.next()?;
    let minor = parts.next().unwrap_or("0");
    if major.is_empty() || !major.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("{major}.{minor}"))
}

pub fn is_supported_ffmpeg_version(version: &str) -> bool {
    parse_ffmpeg_version_output(version).as_deref() == Some(REQUIRED_FFMPEG_MAJOR_MINOR)
}

pub fn detect_ffmpeg_version(ffmpeg_exe: &Path) -> Result<String, String> {
    if let Some(parent) = ffmpeg_exe.parent() {
        let marker = parent.join("ffmpeg-version.txt");
        if marker.is_file() {
            if let Ok(raw) = fs::read_to_string(&marker) {
                if let Some(parsed) = parse_ffmpeg_version_output(raw.trim()) {
                    return Ok(parsed);
                }
            }
        }
    }
    let mut cmd = Command::new(ffmpeg_exe);
    cmd.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd.output().map_err(|e| {
        format!(
            "cannot execute FFmpeg version check on {}: {e}",
            ffmpeg_exe.display()
        )
    })?;
    if !output.status.success() {
        return Err(format!(
            "FFmpeg -version exited with {} on {}",
            output.status,
            ffmpeg_exe.display()
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_ffmpeg_version_output(&stdout)
        .ok_or_else(|| format!("could not parse FFmpeg version from: {}", stdout.trim()))
}

// ---------------------------------------------------------------------------
// FACEIT Anti-Cheat read-only preflight inspection (Trap T-50)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowsServiceState {
    NotInstalled,
    Stopped,
    Running,
    OtherActive(u32),
    Unknown(String),
}

impl WindowsServiceState {
    pub fn is_active(&self) -> bool {
        matches!(
            self,
            WindowsServiceState::Running | WindowsServiceState::OtherActive(_)
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPreflightStatus {
    pub service_state: WindowsServiceState,
    pub driver_state: WindowsServiceState,
}

/// Parses `sc.exe query <name>` text output into `WindowsServiceState`.
pub fn parse_sc_query_state(output: &str, exit_code: Option<i32>) -> WindowsServiceState {
    if exit_code == Some(1060) || output.contains("1060") {
        return WindowsServiceState::NotInstalled;
    }
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some((_, rhs)) = trimmed.split_once(':') {
            let lhs = trimmed.split(':').next().unwrap_or("").trim();
            if lhs.eq_ignore_ascii_case("STATE") {
                let mut tokens = rhs.split_whitespace();
                if let Some(code_str) = tokens.next() {
                    if let Ok(code) = code_str.parse::<u32>() {
                        return match code {
                            1 => WindowsServiceState::Stopped,
                            4 => WindowsServiceState::Running,
                            other => WindowsServiceState::OtherActive(other),
                        };
                    }
                }
            }
        }
    }
    WindowsServiceState::Unknown(
        output
            .lines()
            .next()
            .unwrap_or("unrecognized")
            .trim()
            .into(),
    )
}

#[cfg(windows)]
mod win_scm_readonly {
    use super::WindowsServiceState;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    type ScHandle = *mut core::ffi::c_void;

    const SC_MANAGER_CONNECT: u32 = 0x0001;
    const SERVICE_QUERY_STATUS: u32 = 0x0004;
    const ERROR_SERVICE_DOES_NOT_EXIST: i32 = 1060;

    #[repr(C)]
    #[derive(Default)]
    struct ServiceStatus {
        dw_service_type: u32,
        dw_current_state: u32,
        dw_controls_accepted: u32,
        dw_win32_exit_code: u32,
        dw_service_specific_exit_code: u32,
        dw_check_point: u32,
        dw_wait_hint: u32,
    }

    #[link(name = "advapi32")]
    unsafe extern "system" {
        fn OpenSCManagerW(
            lp_machine_name: *const u16,
            lp_database_name: *const u16,
            dw_desired_access: u32,
        ) -> ScHandle;
        fn OpenServiceW(
            h_sc_manager: ScHandle,
            lp_service_name: *const u16,
            dw_desired_access: u32,
        ) -> ScHandle;
        fn QueryServiceStatus(h_service: ScHandle, lp_service_status: *mut ServiceStatus) -> i32;
        fn CloseServiceHandle(h_sc_object: ScHandle) -> i32;
    }

    struct OwnedScHandle(ScHandle);
    impl Drop for OwnedScHandle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: handle returned by OpenSCManagerW / OpenServiceW and owned exclusively here.
                unsafe {
                    CloseServiceHandle(self.0);
                }
            }
        }
    }

    /// Strictly read-only query (`SC_MANAGER_CONNECT` + `SERVICE_QUERY_STATUS`).
    /// Never stops, starts, or alters any service or driver.
    pub(super) fn query_service_readonly(service_name: &str) -> WindowsServiceState {
        // SAFETY: null machine & database opens local SCM with read-only connect right.
        let scm = OwnedScHandle(unsafe {
            OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT)
        });
        if scm.0.is_null() {
            return WindowsServiceState::Unknown(format!(
                "OpenSCManagerW failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let wide_name: Vec<u16> = OsStr::new(service_name).encode_wide().chain([0]).collect();
        // SAFETY: wide_name is NUL-terminated; requesting SERVICE_QUERY_STATUS (0x0004) only.
        let svc =
            OwnedScHandle(unsafe { OpenServiceW(scm.0, wide_name.as_ptr(), SERVICE_QUERY_STATUS) });
        if svc.0.is_null() {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() == Some(ERROR_SERVICE_DOES_NOT_EXIST) {
                return WindowsServiceState::NotInstalled;
            }
            return WindowsServiceState::Unknown(format!(
                "OpenServiceW({service_name}) failed: {err}"
            ));
        }
        let mut status = ServiceStatus::default();
        // SAFETY: status is a valid writable ServiceStatus struct.
        let ok = unsafe { QueryServiceStatus(svc.0, &mut status) };
        if ok == 0 {
            return WindowsServiceState::Unknown(format!(
                "QueryServiceStatus({service_name}) failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        match status.dw_current_state {
            1 => WindowsServiceState::Stopped,
            4 => WindowsServiceState::Running,
            other => WindowsServiceState::OtherActive(other),
        }
    }
}

/// Inspects `FACEITService` and the `FACEIT` kernel driver strictly read-only (Trap T-50).
pub fn inspect_faceit_anticheat() -> FaceitPreflightStatus {
    #[cfg(windows)]
    {
        FaceitPreflightStatus {
            service_state: win_scm_readonly::query_service_readonly("FACEITService"),
            driver_state: win_scm_readonly::query_service_readonly("FACEIT"),
        }
    }
    #[cfg(not(windows))]
    {
        FaceitPreflightStatus {
            service_state: WindowsServiceState::NotInstalled,
            driver_state: WindowsServiceState::NotInstalled,
        }
    }
}

pub fn evaluate_faceit_status(
    status: &FaceitPreflightStatus,
    issues: &mut Vec<String>,
    warnings: &mut Vec<String>,
) {
    if status.service_state.is_active() {
        issues.push(
            "FACEITService is currently running (T-50); close FACEIT Anti-Cheat manually before launching HLAE capture (DemoStrike never stops or alters anti-cheat services)"
                .into(),
        );
    }
    if status.driver_state.is_active() {
        warnings.push(
            "FACEIT kernel driver (FACEIT) is loaded in Windows (T-50); if CS2 crashes during startup under HLAE, unload the FACEIT driver from its tray icon and restart before playing on FACEIT"
                .into(),
        );
    }
}

// ---------------------------------------------------------------------------
// D1 / D2 / D3 CS2 `.dem` header `network_protocol` inspection (ADR-5 / Trap T-56)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoHeaderProtocolInfo {
    pub network_protocol: i32,
    pub patch_hint: Option<String>,
    pub map_name: Option<String>,
    pub server_name: Option<String>,
    pub build_num: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoCompatibilityTier {
    /// `14155..=14202` (`1.41.5.5`..=`1.42.0.2`), ready for direct capture on CS2 `1.42.0.2`.
    D1Direct,
    /// `14195` (`1.41.9.5`): inside D1 range, but requires one supervised test launch first (Trap T-56).
    D1RequiresSupervisedTest,
    /// `13948..=14141` (`1.39.4.8`..=`1.41.4.1`): requires opt-in external `cs2-demo-upgrade` v1.1.1.
    D2RequiresUpgrade,
    /// Matched a configured D3 pinned historical CS2 + HLAE archival runtime pair.
    D3PinnedHistoricalRuntime,
    /// Unknown, non-5-digit, or outside supported protocol ranges (`14142..=14154`, `< 13948`, `> 14202`).
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoProtocolVerdict {
    pub tier: DemoCompatibilityTier,
    pub requires_supervised_test_launch: bool,
    pub blocking_issue: Option<String>,
    pub warning: Option<String>,
}

/// Converts a 5-digit CS2 network protocol (e.g. `14165`, `14202`) into its dotted patch string (`1.41.6.5`, `1.42.0.2`).
pub fn format_protocol_patch_hint(protocol: i32) -> Option<String> {
    if !(10_000..=99_999).contains(&protocol) {
        return None;
    }
    let major = protocol / 10_000;
    let minor = (protocol / 100) % 100;
    let patch = (protocol / 10) % 10;
    let hotfix = protocol % 10;
    Some(format!("{major}.{minor}.{patch}.{hotfix}"))
}

fn read_varint_u64(buf: &[u8], cursor: &mut usize) -> Result<u64, String> {
    let mut result = 0_u64;
    let mut shift = 0_u32;
    for _ in 0..10 {
        let Some(&byte) = buf.get(*cursor) else {
            return Err("truncated varint in CS2 demo header".into());
        };
        *cursor += 1;
        result |= u64::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err("malformed varint in CS2 demo header".into())
}

fn write_varint_u64(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Minimal safe Snappy raw block decompressor in case a tool writes `DEM_FileHeader | DEM_IsCompressed`.
fn decompress_snappy_bounded(src: &[u8], max_len: usize) -> Result<Vec<u8>, String> {
    let mut pos = 0usize;
    let uncompressed_len = usize::try_from(read_varint_u64(src, &mut pos)?)
        .map_err(|_| "snappy header length overflow".to_string())?;
    if uncompressed_len > max_len {
        return Err(format!(
            "compressed demo header exceeds {max_len}-byte safety cap ({uncompressed_len} bytes)"
        ));
    }
    let mut out = Vec::with_capacity(uncompressed_len);
    while pos < src.len() {
        let tag = src[pos];
        pos += 1;
        match tag & 0b11 {
            0b00 => {
                let len_code = (tag >> 2) as usize;
                let lit_len = if len_code < 60 {
                    len_code + 1
                } else {
                    let extra_bytes = len_code - 59;
                    if pos + extra_bytes > src.len() {
                        return Err("truncated snappy literal length".into());
                    }
                    let mut len = 0usize;
                    for i in 0..extra_bytes {
                        len |= (src[pos + i] as usize) << (8 * i);
                    }
                    pos += extra_bytes;
                    len + 1
                };
                if pos + lit_len > src.len() || out.len() + lit_len > uncompressed_len {
                    return Err("snappy literal exceeds buffer bounds".into());
                }
                out.extend_from_slice(&src[pos..pos + lit_len]);
                pos += lit_len;
            }
            copy_type => {
                let (length, offset) = match copy_type {
                    0b01 => {
                        let b = *src.get(pos).ok_or("truncated snappy copy-1")? as usize;
                        pos += 1;
                        let length = (((tag >> 2) & 0x07) as usize) + 4;
                        let offset = (((tag >> 5) as usize) << 8) | b;
                        (length, offset)
                    }
                    0b10 => {
                        if pos + 2 > src.len() {
                            return Err("truncated snappy copy-2".into());
                        }
                        let offset = u16::from_le_bytes([src[pos], src[pos + 1]]) as usize;
                        pos += 2;
                        (((tag >> 2) as usize) + 1, offset)
                    }
                    _ => {
                        if pos + 4 > src.len() {
                            return Err("truncated snappy copy-4".into());
                        }
                        let offset = u32::from_le_bytes([
                            src[pos],
                            src[pos + 1],
                            src[pos + 2],
                            src[pos + 3],
                        ]) as usize;
                        pos += 4;
                        (((tag >> 2) as usize) + 1, offset)
                    }
                };
                if offset == 0 || offset > out.len() || out.len() + length > uncompressed_len {
                    return Err("invalid snappy back-reference offset in demo header".into());
                }
                for _ in 0..length {
                    let byte = out[out.len() - offset];
                    out.push(byte);
                }
            }
        }
    }
    if out.len() != uncompressed_len {
        return Err("snappy decompressed length mismatch in demo header".into());
    }
    Ok(out)
}

/// Reads `CDemoFileHeader` from a CS2 `.dem` file (`PBDEMS2\0`) without decoding the match stream.
pub fn read_demo_header_protocol(demo_path: &Path) -> Result<DemoHeaderProtocolInfo, String> {
    let mut file = File::open(demo_path)
        .map_err(|e| format!("cannot open demo header {}: {e}", demo_path.display()))?;
    let mut prefix = vec![0_u8; 64 * 1024];
    let mut total_read = 0usize;
    while total_read < prefix.len() {
        let n = file
            .read(&mut prefix[total_read..])
            .map_err(|e| format!("cannot read demo header {}: {e}", demo_path.display()))?;
        if n == 0 {
            break;
        }
        total_read += n;
    }
    prefix.truncate(total_read);
    parse_demo_header_protocol_bytes(&prefix)
}

pub fn parse_demo_header_protocol_bytes(bytes: &[u8]) -> Result<DemoHeaderProtocolInfo, String> {
    if bytes.len() < 18 {
        return Err("truncated CS2 demo file (fewer than 18 bytes)".into());
    }
    if &bytes[..8] != CS2_DEMO_MAGIC {
        return Err("not a CS2 PBDEMS2 demo".into());
    }
    let mut cursor = 16usize;
    let cmd_raw = u32::try_from(read_varint_u64(bytes, &mut cursor)?)
        .map_err(|_| "invalid outer demo command varint".to_string())?;
    let _tick = read_varint_u64(bytes, &mut cursor)?;
    let payload_size = usize::try_from(read_varint_u64(bytes, &mut cursor)?)
        .map_err(|_| "invalid demo header payload size".to_string())?;

    const DEM_FILE_HEADER: u32 = 1;
    const DEM_IS_COMPRESSED: u32 = 64;

    let cmd = cmd_raw & !DEM_IS_COMPRESSED;
    let is_compressed = (cmd_raw & DEM_IS_COMPRESSED) != 0;
    if cmd != DEM_FILE_HEADER {
        return Err(format!(
            "expected first CS2 demo frame to be DEM_FileHeader (1), found command {cmd}"
        ));
    }
    if payload_size > 60 * 1024 || cursor + payload_size > bytes.len() {
        return Err("truncated or oversized CDemoFileHeader frame".into());
    }
    let raw_payload = &bytes[cursor..cursor + payload_size];
    let decompressed;
    let payload: &[u8] = if is_compressed {
        decompressed = decompress_snappy_bounded(raw_payload, 64 * 1024)?;
        &decompressed
    } else {
        raw_payload
    };

    let mut p = 0usize;
    let mut protocol: Option<i32> = None;
    let mut server_name: Option<String> = None;
    let mut map_name: Option<String> = None;
    let mut build_num: Option<i32> = None;

    while p < payload.len() {
        let key = read_varint_u64(payload, &mut p)?;
        let field_num = key >> 3;
        let wire_type = (key & 0x07) as u8;
        match wire_type {
            0 => {
                let val = read_varint_u64(payload, &mut p)?;
                match field_num {
                    2 => protocol = Some(val as i32),
                    13 => build_num = Some(val as i32),
                    _ => {}
                }
            }
            1 => {
                if p + 8 > payload.len() {
                    return Err("truncated 64-bit field in CDemoFileHeader".into());
                }
                p += 8;
            }
            2 => {
                let len = usize::try_from(read_varint_u64(payload, &mut p)?)
                    .map_err(|_| "invalid string length in CDemoFileHeader".to_string())?;
                if p + len > payload.len() {
                    return Err("truncated length-delimited field in CDemoFileHeader".into());
                }
                let slice = &payload[p..p + len];
                p += len;
                match field_num {
                    3 => server_name = Some(String::from_utf8_lossy(slice).into_owned()),
                    5 => map_name = Some(String::from_utf8_lossy(slice).into_owned()),
                    _ => {}
                }
            }
            5 => {
                if p + 4 > payload.len() {
                    return Err("truncated 32-bit field in CDemoFileHeader".into());
                }
                p += 4;
            }
            other => {
                return Err(format!(
                    "unsupported protobuf wire type {other} in CDemoFileHeader"
                ));
            }
        }
    }

    let network_protocol = protocol
        .ok_or_else(|| "CDemoFileHeader is missing network_protocol (field 2)".to_string())?;
    Ok(DemoHeaderProtocolInfo {
        network_protocol,
        patch_hint: format_protocol_patch_hint(network_protocol),
        map_name,
        server_name,
        build_num,
    })
}

/// Builds a synthetic `PBDEMS2\0` + `DEM_FileHeader` demo byte vector for unit testing.
pub fn build_synthetic_cs2_demo_bytes(network_protocol: i32, map_name: &str) -> Vec<u8> {
    let mut proto = Vec::new();
    // Field 1: demo_file_stamp = "PBDEMS2\0" (tag = (1 << 3) | 2 = 0x0A)
    proto.push(0x0A);
    write_varint_u64(8, &mut proto);
    proto.extend_from_slice(b"PBDEMS2\0");
    // Field 2: network_protocol (tag = (2 << 3) | 0 = 0x10)
    proto.push(0x10);
    write_varint_u64(network_protocol as u32 as u64, &mut proto);
    // Field 5: map_name (tag = (5 << 3) | 2 = 0x2A)
    proto.push(0x2A);
    write_varint_u64(map_name.len() as u64, &mut proto);
    proto.extend_from_slice(map_name.as_bytes());

    let mut out = Vec::with_capacity(32 + proto.len());
    out.extend_from_slice(CS2_DEMO_MAGIC);
    let info_offset = (16 + 1 + 5 + 2 + proto.len()) as u32;
    out.extend_from_slice(&info_offset.to_le_bytes());
    out.extend_from_slice(&info_offset.to_le_bytes());
    // Outer frame: cmd = 1 (DEM_FileHeader), tick = u32::MAX (-1), size = proto.len()
    write_varint_u64(1, &mut out);
    write_varint_u64(u64::from(u32::MAX), &mut out);
    write_varint_u64(proto.len() as u64, &mut out);
    out.extend_from_slice(&proto);
    // Trailing padding bytes so file length > info_offset + 8 if inspected
    out.extend_from_slice(&[0_u8; 16]);
    out
}

/// Classifies a CS2 `.dem` header `network_protocol` into ADR-5 tiers D1 / D2 / D3 (and Trap T-56 `14195`).
pub fn classify_demo_protocol(
    protocol: i32,
    runtime_pair: Option<&RuntimePairSpec>,
    supervised_14195_approved: bool,
) -> DemoProtocolVerdict {
    let Some(patch) = format_protocol_patch_hint(protocol) else {
        return DemoProtocolVerdict {
            tier: DemoCompatibilityTier::Unsupported,
            requires_supervised_test_launch: false,
            blocking_issue: Some(format!(
                "demo header network_protocol {protocol} is not a 5-digit CS2 protocol number (ADR-5); refusing blind launch"
            )),
            warning: None,
        };
    };

    // Check D3 historical runtime match first when an archival runtime pair is selected.
    if let Some(pair) = runtime_pair {
        if pair.tier == RuntimePairTier::HistoricalArchival {
            if (pair.min_demo_protocol..=pair.max_demo_protocol).contains(&protocol) {
                return DemoProtocolVerdict {
                    tier: DemoCompatibilityTier::D3PinnedHistoricalRuntime,
                    requires_supervised_test_launch: false,
                    blocking_issue: None,
                    warning: None,
                };
            } else {
                return DemoProtocolVerdict {
                    tier: DemoCompatibilityTier::Unsupported,
                    requires_supervised_test_launch: false,
                    blocking_issue: Some(format!(
                        "demo protocol {protocol} (CS2 {patch}) is outside archival runtime CS2 {} / HLAE {} protocol range ({}..={})",
                        pair.cs2_patch_version,
                        pair.hlae_version,
                        pair.min_demo_protocol,
                        pair.max_demo_protocol
                    )),
                    warning: None,
                };
            }
        }
    }

    // D1 direct playback range on current CS2 1.42.0.2: 14155..=14202.
    if (D1_MIN_PROTOCOL..=D1_MAX_PROTOCOL).contains(&protocol) {
        if protocol == D1_SUPERVISED_TEST_PROTOCOL {
            if supervised_14195_approved {
                return DemoProtocolVerdict {
                    tier: DemoCompatibilityTier::D1Direct,
                    requires_supervised_test_launch: true,
                    blocking_issue: None,
                    warning: Some(
                        "demo protocol 14195 (CS2 1.41.9.5) was approved for supervised test launch (T-56)"
                            .into(),
                    ),
                };
            }
            return DemoProtocolVerdict {
                tier: DemoCompatibilityTier::D1RequiresSupervisedTest,
                requires_supervised_test_launch: true,
                blocking_issue: Some(
                    "demo protocol 14195 (CS2 1.41.9.5) is flagged for crash risk (T-56); complete one supervised test launch before queueing capture"
                        .into(),
                ),
                warning: None,
            };
        }
        return DemoProtocolVerdict {
            tier: DemoCompatibilityTier::D1Direct,
            requires_supervised_test_launch: false,
            blocking_issue: None,
            warning: None,
        };
    }

    // D2 legacy conversion range: 13948..=14141 (1.39.4.8..=1.41.4.1).
    if (D2_MIN_PROTOCOL..=D2_MAX_PROTOCOL).contains(&protocol) {
        return DemoProtocolVerdict {
            tier: DemoCompatibilityTier::D2RequiresUpgrade,
            requires_supervised_test_launch: false,
            blocking_issue: Some(format!(
                "demo protocol {protocol} (CS2 {patch}) is a legacy pre-1.41.5.5 demo (tier D2); convert it into a derived match with external cs2-demo-upgrade v1.1.1 or select a pinned D3 historical runtime before capture"
            )),
            warning: None,
        };
    }

    // Unsupported ranges: transition gap 14142..=14154, pre-13948, or > 14202.
    let detail = if (14_142..=14_154).contains(&protocol) {
        format!(
            "demo protocol {protocol} (CS2 {patch}) falls in the unsupported 1.41.4.2..1.41.5.4 transition gap (ADR-5); refusing blind launch"
        )
    } else if protocol > D1_MAX_PROTOCOL {
        format!(
            "demo protocol {protocol} (CS2 {patch}) is newer than verified CS2 1.42.0.2 ({D1_MAX_PROTOCOL}); update the compatibility matrix after verifying HLAE"
        )
    } else {
        format!(
            "demo protocol {protocol} (CS2 {patch}) predates the supported D2 cs2-demo-upgrade floor (1.39.4.8 / {D2_MIN_PROTOCOL})"
        )
    };
    DemoProtocolVerdict {
        tier: DemoCompatibilityTier::Unsupported,
        requires_supervised_test_launch: false,
        blocking_issue: Some(detail),
        warning: None,
    }
}

// ---------------------------------------------------------------------------
// NTFS Hardlink Demo Staging (`<job>/demo.dem`, Trap T-07)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoStageMethod {
    HardLink,
    CopiedFallback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StagedJobDemo {
    pub staged_path: PathBuf,
    pub sha256: String,
    pub bytes: u64,
    pub method: DemoStageMethod,
}

/// Stages `source_demo` into `<job_root>/demo.dem` via NTFS hardlink (falling back to byte copy
/// across drives/volumes) and verifies SHA-256 + byte size so CS2 never receives source paths
/// containing apostrophes, spaces, or non-English Unicode letters (Trap T-07).
pub fn stage_job_demo(
    source_demo: &Path,
    expected_sha256: &str,
    expected_bytes: u64,
    job_root: &Path,
) -> Result<StagedJobDemo, String> {
    stage_job_demo_with_linker(
        source_demo,
        expected_sha256,
        expected_bytes,
        job_root,
        |src, dst| fs::hard_link(src, dst),
    )
}

pub fn stage_job_demo_with_linker<F>(
    source_demo: &Path,
    expected_sha256: &str,
    expected_bytes: u64,
    job_root: &Path,
    hard_linker: F,
) -> Result<StagedJobDemo, String>
where
    F: FnOnce(&Path, &Path) -> std::io::Result<()>,
{
    if !source_demo.is_file() {
        return Err(format!(
            "source demo does not exist: {}",
            source_demo.display()
        ));
    }
    if !job_root.is_dir() {
        return Err(format!(
            "capture job directory does not exist: {}",
            job_root.display()
        ));
    }
    if job_root.to_string_lossy().contains('"') {
        return Err("capture job directory must not contain double quotes".into());
    }
    let staged_path = job_root.join("demo.dem");
    if staged_path.exists() {
        return Err(format!(
            "staged demo already exists in job folder: {}",
            staged_path.display()
        ));
    }

    let method = match hard_linker(source_demo, &staged_path) {
        Ok(()) => DemoStageMethod::HardLink,
        Err(_) => {
            fs::copy(source_demo, &staged_path).map_err(|e| {
                format!(
                    "could not hardlink or copy demo into {}: {e}",
                    staged_path.display()
                )
            })?;
            DemoStageMethod::CopiedFallback
        }
    };

    let (actual_hash, actual_bytes) = match hash_source(&staged_path) {
        Ok(pair) => pair,
        Err(err) => {
            let _ = fs::remove_file(&staged_path);
            return Err(err);
        }
    };
    if actual_hash != expected_sha256.to_ascii_lowercase() || actual_bytes != expected_bytes {
        let _ = fs::remove_file(&staged_path);
        return Err(format!(
            "staged demo SHA-256 verification failed for {} (expected {} / {} bytes, got {} / {} bytes)",
            staged_path.display(),
            expected_sha256,
            expected_bytes,
            actual_hash,
            actual_bytes
        ));
    }

    Ok(StagedJobDemo {
        staged_path,
        sha256: actual_hash,
        bytes: actual_bytes,
        method,
    })
}

// ---------------------------------------------------------------------------
// Preflight Report & Runner
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct PreflightOptions {
    pub steam_policy: Option<SteamAccountPolicy>,
    pub steam_account_override: Option<Option<SteamAccount>>,
    pub faceit_override: Option<FaceitPreflightStatus>,
    pub process_clear_override: Option<bool>,
    pub ffmpeg_version_override: Option<String>,
    pub supervised_14195_approved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturePreflight {
    /// Both are absent for a tools-only diagnostic before a throw is selected.
    pub event_id: Option<i64>,
    pub demo_sha256: Option<String>,
    pub cs2_patch_version: Option<String>,
    pub hlae_version: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_ini_target: Option<PathBuf>,
    pub demo_network_protocol: Option<i32>,
    pub demo_patch_hint: Option<String>,
    pub demo_compatibility_tier: Option<DemoCompatibilityTier>,
    pub demo_requires_supervised_test: bool,
    pub faceit_status: FaceitPreflightStatus,
    pub local_runtime_provenance: Option<String>,
    pub documented_pair_reference: Option<String>,
    pub offline_hlae_requires_insecure_launch_flag: bool,
    pub tool_paths_present: bool,
    pub no_conflicting_game_or_hlae_process: bool,
    pub warnings: Vec<String>,
    pub issues: Vec<String>,
}

fn version_value(path: &Path, prefix: &str) -> Option<String> {
    fs::read_to_string(path)
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix(prefix)
                .map(|value| value.trim().to_string())
        })
        .filter(|value| !value.is_empty())
}

fn matching_historical_hlae_manifest(
    hlae_exe: &Path,
    hook: &Path,
) -> Result<Option<String>, String> {
    let Some(portable_root) = hlae_exe.parent() else {
        return Ok(None);
    };
    let manifest_path = portable_root
        .parent()
        .unwrap_or(portable_root)
        .join("daily-cs-nades-runtime-manifest.json");
    if !manifest_path.is_file() {
        return Ok(None);
    }
    let manifest: serde_json::Value = serde_json::from_slice(
        &fs::read(&manifest_path).map_err(|e| format!("cannot read local HLAE provenance: {e}"))?,
    )
    .map_err(|e| format!("invalid local HLAE provenance: {e}"))?;
    let recorded_exe = manifest
        .pointer("/runtime/hlae/sha256")
        .and_then(|v| v.as_str())
        .ok_or("local HLAE provenance has no executable hash")?;
    let recorded_hook = manifest
        .pointer("/runtime/afxHookSource2/sha256")
        .and_then(|v| v.as_str())
        .ok_or("local HLAE provenance has no Source 2 hook hash")?;
    let version = manifest
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or("local HLAE provenance has no version")?;
    if hash_source(hlae_exe)?.0 != recorded_exe.to_ascii_lowercase()
        || hash_source(hook)?.0 != recorded_hook.to_ascii_lowercase()
    {
        return Err(
            "installed historical HLAE binaries differ from their local provenance manifest".into(),
        );
    }
    Ok(Some(version.into()))
}

fn verify_historical_cs2_manifest(cs2_exe: &Path) -> Result<bool, String> {
    let Some(runtime_root) = cs2_exe
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .and_then(Path::parent)
    else {
        return Ok(false);
    };
    let manifest_path = runtime_root.join("daily-cs-nades-runtime-manifest.json");
    if !manifest_path.is_file() {
        return Ok(false);
    }
    let manifest: serde_json::Value = serde_json::from_slice(
        &fs::read(&manifest_path).map_err(|e| format!("cannot read local CS2 provenance: {e}"))?,
    )
    .map_err(|e| format!("invalid local CS2 provenance: {e}"))?;
    let recorded = manifest
        .pointer("/runtime/cs2Sha256")
        .and_then(|v| v.as_str())
        .ok_or("local CS2 provenance has no executable hash")?;
    if hash_source(cs2_exe)?.0 != recorded.to_ascii_lowercase() {
        return Err("historical CS2 executable differs from its local provenance manifest".into());
    }
    Ok(true)
}

fn conflicts() -> Result<bool, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let output = Command::new("tasklist")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/FO", "CSV", "/NH"])
            .output()
            .map_err(|e| format!("cannot inspect running game processes: {e}"))?;
        if !output.status.success() {
            return Err("Windows process inventory failed".into());
        }
        let table = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
        Ok(!table
            .lines()
            .any(|line| line.starts_with("\"cs2.exe\",") || line.starts_with("\"hlae.exe\",")))
    }
    #[cfg(not(windows))]
    {
        Err("CS2/HLAE process preflight requires Windows".into())
    }
}

pub fn preflight_capture(
    request_path: &Path,
    tools: &CaptureTools,
) -> Result<CapturePreflight, String> {
    preflight_capture_with_options(request_path, tools, &PreflightOptions::default())
}

pub fn preflight_capture_with_options(
    request_path: &Path,
    tools: &CaptureTools,
    options: &PreflightOptions,
) -> Result<CapturePreflight, String> {
    let request: CaptureRequest = serde_json::from_slice(
        &fs::read(request_path).map_err(|e| format!("cannot read capture request: {e}"))?,
    )
    .map_err(|e| format!("invalid capture request: {e}"))?;
    inspect_capture_runtime(Some(&request), tools, options)
}

/// Run the same read-only checks from the desktop and the file-based runner.
/// A runtime inspection without a request never certifies a particular demo.
pub fn inspect_capture_runtime(
    request: Option<&CaptureRequest>,
    tools: &CaptureTools,
    options: &PreflightOptions,
) -> Result<CapturePreflight, String> {
    if let Some(request) = request.filter(|r| !is_supported_capture_request_version(r.version)) {
        return Err(format!(
            "unsupported capture request version {}",
            request.version
        ));
    }

    let mut issues = Vec::new();
    let mut warnings = Vec::new();

    // 1. Optional fail-closed Steam capture account guard (Trap T-05).
    if let Some(policy) = &options.steam_policy {
        let verified = match &options.steam_account_override {
            Some(override_acc) => verify_capture_account(policy, override_acc.as_ref()),
            None => crate::steam_guard::ensure_capture_account(policy),
        };
        if let Err(err) = verified {
            issues.push(err.to_string());
        }
    }

    // 2. Demo source hash verification.
    if let Some(request) = request {
        match hash_source(&request.demo_path) {
            Ok((hash, bytes)) if hash == request.demo_sha256 && bytes == request.demo_bytes => {}
            Ok(_) => issues.push("source demo differs from the saved request".into()),
            Err(error) => issues.push(error),
        }
    }

    // 3. Tool executable presence.
    let hlae_dir = tools.hlae_exe.parent().unwrap_or_else(|| Path::new("."));
    let hook = hlae_dir.join("x64/AfxHookSource2.dll");
    for (name, path) in [
        ("CS2", &tools.cs2_exe),
        ("HLAE", &tools.hlae_exe),
        ("AfxHookSource2", &hook),
        ("FFmpeg", &tools.ffmpeg_exe),
        ("FFprobe", &tools.ffprobe_exe),
    ] {
        if !path.is_file() {
            issues.push(format!("{name} executable is missing: {}", path.display()));
        }
    }
    let tool_paths_present = !issues
        .iter()
        .any(|issue| issue.contains("executable is missing"));

    // 4. CS2 PatchVersion (`game/csgo/steam.inf`) & historical provenance.
    let game_root = tools
        .cs2_exe
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent);
    let cs2_patch_version =
        game_root.and_then(|root| version_value(&root.join("csgo/steam.inf"), "PatchVersion="));
    if cs2_patch_version.is_none() {
        issues.push("CS2 PatchVersion is unavailable from steam.inf".into());
    }
    if tools.cs2_exe.is_file() {
        if let Err(error) = verify_historical_cs2_manifest(&tools.cs2_exe) {
            issues.push(error);
        }
    }

    // 5. HLAE version (`hlae-version.txt` or historical manifest).
    let mut hlae_version = fs::read_to_string(hlae_dir.join("hlae-version.txt"))
        .ok()
        .map(|text| text.trim().trim_start_matches('v').to_string())
        .filter(|text| !text.is_empty());
    let mut local_runtime_provenance = None;
    if hlae_version.is_none() && tools.hlae_exe.is_file() && hook.is_file() {
        match matching_historical_hlae_manifest(&tools.hlae_exe, &hook) {
            Ok(Some(version)) => {
                hlae_version = Some(version);
                local_runtime_provenance = Some(
                    "HLAE executable and Source 2 hook SHA-256 match the existing local runtime manifest; its detached archive signature has not been independently verified"
                        .into(),
                );
            }
            Ok(None) => {}
            Err(error) => issues.push(error),
        }
    }
    if hlae_version.is_none() {
        issues.push("HLAE version marker is unavailable (missing hlae-version.txt)".into());
    }

    // 6. Shared CS2 + HLAE compatibility matrix check.
    let matched_pair = match (&cs2_patch_version, &hlae_version) {
        (Some(cs2), Some(hlae)) => {
            let pair = find_compatible_runtime_pair(cs2, hlae);
            if pair.is_none() {
                issues.push(format!(
                    "unsupported CS2 {cs2} / HLAE {hlae} runtime pair; supported pairs include CS2 1.42.0.2 + HLAE 2.194.0"
                ));
            }
            pair
        }
        _ => None,
    };
    let documented_pair_reference = matched_pair.map(|pair| pair.reference_url.to_string());

    // 7. HLAE `ffmpeg\ffmpeg.ini` target verification & FFmpeg 9.0 check (Trap T-17).
    let ffmpeg_registration = hlae_dir.join("ffmpeg/ffmpeg.ini");
    let mut ffmpeg_ini_target: Option<PathBuf> = None;
    if !ffmpeg_registration.is_file() {
        issues.push(format!(
            "HLAE FFmpeg registration is missing: {}; stage ffmpeg/ffmpeg.ini beside HLAE.exe (T-17)",
            ffmpeg_registration.display()
        ));
    } else {
        match fs::read_to_string(&ffmpeg_registration) {
            Ok(contents) => {
                let ini_parent = ffmpeg_registration.parent().unwrap_or(hlae_dir);
                match parse_ffmpeg_ini_target(&contents, ini_parent) {
                    Ok(target) => {
                        if !target.is_file() {
                            issues.push(format!(
                                "HLAE ffmpeg.ini points to a missing FFmpeg executable: {} (T-17)",
                                target.display()
                            ));
                        } else {
                            let valid_name = target
                                .file_name()
                                .and_then(|n| n.to_str())
                                .is_some_and(|n| {
                                    n.eq_ignore_ascii_case("ffmpeg.exe")
                                        || n.eq_ignore_ascii_case("ffmpeg")
                                });
                            if !valid_name {
                                issues.push(format!(
                                    "HLAE ffmpeg.ini Path must reference ffmpeg.exe, found: {} (T-17)",
                                    target.display()
                                ));
                            }
                            if target.to_string_lossy().contains('\'') {
                                warnings.push(format!(
                                    "HLAE ffmpeg.ini Path contains an apostrophe ({}); prefer staging FFmpeg under an ASCII path without apostrophes (T-17)",
                                    target.display()
                                ));
                            }
                        }
                        ffmpeg_ini_target = Some(target);
                    }
                    Err(err) => issues.push(err),
                }
            }
            Err(err) => issues.push(format!(
                "cannot read HLAE ffmpeg.ini {}: {err}",
                ffmpeg_registration.display()
            )),
        }
    }

    // Never execute an unrelated binary named by a broken HLAE registration.
    let ffmpeg_probe_target = ffmpeg_ini_target
        .as_deref()
        .into_iter()
        .chain([tools.ffmpeg_exe.as_path()])
        .find(|path| {
            path.is_file()
                && path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|name| {
                        name.eq_ignore_ascii_case("ffmpeg.exe")
                            || name.eq_ignore_ascii_case("ffmpeg")
                    })
        });

    let ffmpeg_version = if let Some(override_ver) = &options.ffmpeg_version_override {
        parse_ffmpeg_version_output(override_ver).or_else(|| Some(override_ver.clone()))
    } else if let Some(bin) = ffmpeg_probe_target {
        match detect_ffmpeg_version(bin) {
            Ok(ver) => Some(ver),
            Err(err) => {
                issues.push(err);
                None
            }
        }
    } else {
        None
    };

    if let Some(ver) = &ffmpeg_version {
        if !is_supported_ffmpeg_version(ver) {
            issues.push(format!(
                "unsupported FFmpeg version {ver}; DemoStrike compatibility matrix requires FFmpeg {REQUIRED_FFMPEG_MAJOR_MINOR}"
            ));
        }
    }

    // 8. D1 / D2 / D3 `.dem` header `network_protocol` check (ADR-5 / Trap T-56).
    let mut demo_network_protocol = None;
    let mut demo_patch_hint = None;
    let mut demo_compatibility_tier = None;
    let mut demo_requires_supervised_test = false;

    if let Some(request) = request.filter(|r| r.demo_path.is_file()) {
        match read_demo_header_protocol(&request.demo_path) {
            Ok(header) => {
                demo_network_protocol = Some(header.network_protocol);
                demo_patch_hint = header.patch_hint;
                let verdict = classify_demo_protocol(
                    header.network_protocol,
                    matched_pair,
                    options.supervised_14195_approved,
                );
                demo_compatibility_tier = Some(verdict.tier);
                demo_requires_supervised_test = verdict.requires_supervised_test_launch;
                if let Some(issue) = verdict.blocking_issue {
                    issues.push(issue);
                }
                if let Some(warn) = verdict.warning {
                    warnings.push(warn);
                }
            }
            Err(err) => {
                issues.push(format!("cannot classify CS2 demo protocol header: {err}"));
            }
        }
    }

    // 9. Running CS2 / HLAE conflict check.
    let no_conflicting_game_or_hlae_process = match options
        .process_clear_override
        .map(Ok)
        .unwrap_or_else(conflicts)
    {
        Ok(true) => true,
        Ok(false) => {
            issues.push(
                "CS2 or HLAE is already running; reconcile its owner before another capture".into(),
            );
            false
        }
        Err(error) => {
            issues.push(error);
            false
        }
    };

    // 10. Read-only FACEIT Anti-Cheat service/driver check (Trap T-50).
    let faceit_status = options
        .faceit_override
        .clone()
        .unwrap_or_else(inspect_faceit_anticheat);
    evaluate_faceit_status(&faceit_status, &mut issues, &mut warnings);

    Ok(CapturePreflight {
        event_id: request.map(|r| r.event_id),
        demo_sha256: request.map(|r| r.demo_sha256.clone()),
        cs2_patch_version,
        hlae_version,
        ffmpeg_version,
        ffmpeg_ini_target,
        demo_network_protocol,
        demo_patch_hint,
        demo_compatibility_tier,
        demo_requires_supervised_test,
        faceit_status,
        local_runtime_provenance,
        documented_pair_reference,
        offline_hlae_requires_insecure_launch_flag: true,
        tool_paths_present,
        no_conflicting_game_or_hlae_process,
        warnings,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_request::{
        CAPTURE_REQUEST_VERSION, CrosshairMode, PlannedTake, TAKE_END_SPARE_TICKS,
        ThirdPersonPreset,
    };
    use crate::config_guard::ConfigJournal;
    use crate::domain::Vec3;

    struct SyntheticRuntimeFixture {
        temp: tempfile::TempDir,
        tools: CaptureTools,
        ffmpeg_ini_path: PathBuf,
        request_path: PathBuf,
        demo_path: PathBuf,
        userdata_cfg_dir: PathBuf,
        journal_dir: PathBuf,
    }

    impl SyntheticRuntimeFixture {
        fn new(cs2_patch: &str, hlae_ver: &str, ffmpeg_ver: &str, demo_protocol: i32) -> Self {
            Self::new_with_demo_subpath(
                cs2_patch,
                hlae_ver,
                ffmpeg_ver,
                demo_protocol,
                "demos/fixture.dem",
            )
        }

        fn new_with_demo_subpath(
            cs2_patch: &str,
            hlae_ver: &str,
            ffmpeg_ver: &str,
            demo_protocol: i32,
            demo_rel_path: &str,
        ) -> Self {
            let temp = tempfile::TempDir::new().unwrap();
            let root = temp.path();

            // CS2 layout
            let cs2_bin = root.join("cs2_live/game/bin/win64");
            let cs2_csgo = root.join("cs2_live/game/csgo");
            let cs2_cfg = cs2_csgo.join("cfg");
            fs::create_dir_all(&cs2_bin).unwrap();
            fs::create_dir_all(&cs2_cfg).unwrap();
            let cs2_exe = cs2_bin.join("cs2.exe");
            fs::write(&cs2_exe, b"synthetic-cs2").unwrap();
            fs::write(
                cs2_csgo.join("steam.inf"),
                format!("PatchVersion={cs2_patch}\nClientVersion=2000955\nAppID=730\n"),
            )
            .unwrap();
            fs::write(cs2_cfg.join("ServerConfig.vdf"), b"\"ServerConfig\" {}").unwrap();

            // FFmpeg layout
            let ffmpeg_dir = root.join("tools/ffmpeg");
            fs::create_dir_all(&ffmpeg_dir).unwrap();
            let ffmpeg_exe = ffmpeg_dir.join("ffmpeg.exe");
            let ffprobe_exe = ffmpeg_dir.join("ffprobe.exe");
            fs::write(&ffmpeg_exe, b"synthetic-ffmpeg").unwrap();
            fs::write(&ffprobe_exe, b"synthetic-ffprobe").unwrap();
            fs::write(
                ffmpeg_dir.join("ffmpeg-version.txt"),
                format!("ffmpeg version {ffmpeg_ver}-full_build\n"),
            )
            .unwrap();

            // HLAE layout
            let hlae_dir = root.join("tools/hlae");
            fs::create_dir_all(hlae_dir.join("x64")).unwrap();
            fs::create_dir_all(hlae_dir.join("ffmpeg")).unwrap();
            let hlae_exe = hlae_dir.join("HLAE.exe");
            fs::write(&hlae_exe, b"synthetic-hlae").unwrap();
            fs::write(hlae_dir.join("x64/AfxHookSource2.dll"), b"synthetic-hook").unwrap();
            fs::write(hlae_dir.join("hlae-version.txt"), format!("{hlae_ver}\n")).unwrap();
            let ffmpeg_ini_path = hlae_dir.join("ffmpeg/ffmpeg.ini");
            fs::write(
                &ffmpeg_ini_path,
                format!("[Ffmpeg]\r\nPath={}\r\n", ffmpeg_exe.display()),
            )
            .unwrap();

            // Synthetic CS2 demo with valid PBDEMS2 + CDemoFileHeader protocol
            let demo_path = root.join(demo_rel_path);
            fs::create_dir_all(demo_path.parent().unwrap()).unwrap();
            let demo_bytes_vec = build_synthetic_cs2_demo_bytes(demo_protocol, "de_inferno");
            fs::write(&demo_path, &demo_bytes_vec).unwrap();
            let (demo_sha256, demo_bytes) = hash_source(&demo_path).unwrap();

            let request = CaptureRequest {
                version: CAPTURE_REQUEST_VERSION,
                demo_path: demo_path.clone(),
                demo_sha256,
                demo_bytes,
                match_id: 1001,
                event_id: 1_000_001,
                map: "de_inferno".into(),
                round: 1,
                player_steamid64: "76561198083722517".into(),
                utility_type: "smoke".into(),
                projectile_entity_id: 42,
                observer_slot_candidate: 3,
                tick_rate: 64.0,
                throw_tick: 1000,
                detonate_tick: 1128,
                throw_position: Vec3 {
                    x: 100.0,
                    y: 200.0,
                    z: 32.0,
                },
                detonate_position: Vec3 {
                    x: 450.0,
                    y: 620.0,
                    z: 64.0,
                },
                flight_samples: vec![
                    [1000.0, 100.0, 200.0, 64.0],
                    [1064.0, 275.0, 410.0, 140.0],
                    [1128.0, 450.0, 620.0, 64.0],
                ],
                takes: vec![
                    PlannedTake {
                        camera_role: "player_pov".into(),
                        start_tick: 776,
                        end_tick: 1032,
                    },
                    PlannedTake {
                        camera_role: "projectile".into(),
                        start_tick: 1000,
                        end_tick: 1192,
                    },
                    PlannedTake {
                        camera_role: "third_person_reference".into(),
                        start_tick: 872,
                        end_tick: 1032,
                    },
                ],
                throw_yaw: None,
                crosshair_mode: CrosshairMode::ScreenStream,
                third_person_preset: ThirdPersonPreset::BehindRight,
                effect_tail_secs: Some(1.75),
                spare_end_ticks: TAKE_END_SPARE_TICKS,
            };
            let request_path = root.join("capture-request.json");
            fs::write(&request_path, serde_json::to_vec_pretty(&request).unwrap()).unwrap();

            let userdata_cfg_dir = root.join("steam/userdata/123456789/730/local/cfg");
            fs::create_dir_all(&userdata_cfg_dir).unwrap();
            let journal_dir = root.join("config-journal");

            Self {
                temp,
                tools: CaptureTools {
                    cs2_exe,
                    hlae_exe,
                    ffmpeg_exe,
                    ffprobe_exe,
                },
                ffmpeg_ini_path,
                request_path,
                demo_path,
                userdata_cfg_dir,
                journal_dir,
            }
        }

        fn clean_probe_options() -> PreflightOptions {
            PreflightOptions {
                faceit_override: Some(FaceitPreflightStatus {
                    service_state: WindowsServiceState::Stopped,
                    driver_state: WindowsServiceState::Stopped,
                }),
                process_clear_override: Some(true),
                ..PreflightOptions::default()
            }
        }
    }

    #[test]
    fn preflight_accepts_cs2_1_42_0_2_hlae_2_194_0_ffmpeg_9_0_and_rejects_bad_ffmpeg_ini() {
        let fx = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "9.0", 14_202);
        let opts = SyntheticRuntimeFixture::clean_probe_options();

        let report = preflight_capture_with_options(&fx.request_path, &fx.tools, &opts).unwrap();
        assert!(
            report.issues.is_empty(),
            "expected clean preflight pass, got issues: {:?}",
            report.issues
        );
        assert_eq!(report.cs2_patch_version.as_deref(), Some("1.42.0.2"));
        assert_eq!(report.hlae_version.as_deref(), Some("2.194.0"));
        assert_eq!(report.ffmpeg_version.as_deref(), Some("9.0"));
        assert_eq!(
            report.demo_compatibility_tier,
            Some(DemoCompatibilityTier::D1Direct)
        );
        assert!(report.documented_pair_reference.is_some());

        // 1. ffmpeg.ini points to a non-existent ffmpeg.exe -> must fail preflight.
        let missing_target = fx.temp.path().join("tools/ffmpeg/missing_ffmpeg.exe");
        fs::write(
            &fx.ffmpeg_ini_path,
            format!("[Ffmpeg]\nPath={}\n", missing_target.display()),
        )
        .unwrap();
        let bad_target =
            preflight_capture_with_options(&fx.request_path, &fx.tools, &opts).unwrap();
        assert!(
            bad_target
                .issues
                .iter()
                .any(|i| i.contains("missing FFmpeg executable")),
            "expected missing FFmpeg executable issue, got: {:?}",
            bad_target.issues
        );

        // 2. Missing ffmpeg.ini -> must fail preflight.
        fs::remove_file(&fx.ffmpeg_ini_path).unwrap();
        let missing_ini =
            preflight_capture_with_options(&fx.request_path, &fx.tools, &opts).unwrap();
        assert!(
            missing_ini
                .issues
                .iter()
                .any(|i| i.contains("FFmpeg registration is missing")),
            "expected missing ffmpeg.ini issue, got: {:?}",
            missing_ini.issues
        );

        // 3. Incompatible HLAE or FFmpeg version -> must fail preflight.
        let wrong_hlae = SyntheticRuntimeFixture::new("1.42.0.2", "2.191.1", "9.0", 14_202);
        let wrong_hlae_rep =
            preflight_capture_with_options(&wrong_hlae.request_path, &wrong_hlae.tools, &opts)
                .unwrap();
        assert!(
            wrong_hlae_rep
                .issues
                .iter()
                .any(|i| i.contains("unsupported CS2 1.42.0.2 / HLAE 2.191.1")),
            "got: {:?}",
            wrong_hlae_rep.issues
        );

        let wrong_ff = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "6.1", 14_202);
        let wrong_ff_rep =
            preflight_capture_with_options(&wrong_ff.request_path, &wrong_ff.tools, &opts).unwrap();
        assert!(
            wrong_ff_rep
                .issues
                .iter()
                .any(|i| i.contains("unsupported FFmpeg version 6.1")),
            "got: {:?}",
            wrong_ff_rep.issues
        );
    }

    #[test]
    fn mode1_live_cs2_is_refused_without_open_journal_and_accepted_with_open_journal_or_mode2() {
        let fx = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "9.0", 14_202);
        let job_output = fx.temp.path().join("captures/job-001");
        fs::create_dir_all(job_output.parent().unwrap()).unwrap();

        // Mode 1 without open ConfigJournalGuard (and not inside staged workspace) -> REFUSED.
        let refused =
            require_pilot_runtime_with_workspace(&fx.tools.cs2_exe, &job_output, None, None);
        assert!(
            refused
                .unwrap_err()
                .contains("without an open ConfigJournal guard"),
            "expected Mode 1 refusal without open journal"
        );

        // Open ConfigJournalGuard -> Mode 1 ACCEPTED via both explicit and 2-arg gate!
        let guard = ConfigJournal::open(
            &fx.journal_dir,
            &fx.tools.cs2_exe,
            Some(&fx.userdata_cfg_dir),
        )
        .unwrap();
        assert_eq!(
            require_pilot_runtime(&fx.tools.cs2_exe, &job_output, Some(&guard)).unwrap(),
            CaptureRuntimeMode::LiveWithConfigJournal
        );
        require_task_owned_pilot_runtime(&fx.tools.cs2_exe, &job_output).unwrap();

        // Job output inside live Steam CS2 install tree must still be rejected even with open journal!
        let inside_cs2 = fx.temp.path().join("cs2_live/game/csgo/bad-job");
        assert!(require_pilot_runtime(&fx.tools.cs2_exe, &inside_cs2, Some(&guard)).is_err());

        // Once ConfigJournalGuard is closed/dropped -> Mode 1 REFUSED again immediately!
        guard.restore_and_close().unwrap();
        assert!(
            require_pilot_runtime_with_workspace(&fx.tools.cs2_exe, &job_output, None, None)
                .is_err()
        );

        // Mode 2 staged workspace (both CS2 and output parent inside workspace root) -> ACCEPTED without journal!
        assert_eq!(
            require_pilot_runtime_with_workspace(
                &fx.tools.cs2_exe,
                &job_output,
                None,
                Some(fx.temp.path()),
            )
            .unwrap(),
            CaptureRuntimeMode::StagedWorkspace
        );
    }

    #[test]
    fn faceit_service_running_blocks_launch_while_loaded_driver_only_warns() {
        let fx = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "9.0", 14_202);

        // 1. FACEITService RUNNING -> blocks launch (`issues` non-empty).
        let mut opts_running = SyntheticRuntimeFixture::clean_probe_options();
        opts_running.faceit_override = Some(FaceitPreflightStatus {
            service_state: WindowsServiceState::Running,
            driver_state: WindowsServiceState::Running,
        });
        let blocked =
            preflight_capture_with_options(&fx.request_path, &fx.tools, &opts_running).unwrap();
        assert!(
            blocked
                .issues
                .iter()
                .any(|i| i.contains("FACEITService is currently running")),
            "expected FACEITService block, got: {:?}",
            blocked.issues
        );
        assert!(
            blocked
                .warnings
                .iter()
                .any(|w| w.contains("FACEIT kernel driver")),
            "expected driver warning alongside service status"
        );

        // 2. FACEITService STOPPED + FACEIT driver RUNNING -> does NOT block (`issues` empty), emits warning.
        let mut opts_driver_only = SyntheticRuntimeFixture::clean_probe_options();
        opts_driver_only.faceit_override = Some(FaceitPreflightStatus {
            service_state: WindowsServiceState::Stopped,
            driver_state: WindowsServiceState::Running,
        });
        let warned =
            preflight_capture_with_options(&fx.request_path, &fx.tools, &opts_driver_only).unwrap();
        assert!(
            warned.issues.is_empty(),
            "driver-only must warn rather than block: {:?}",
            warned.issues
        );
        assert!(
            warned
                .warnings
                .iter()
                .any(|w| w.contains("FACEIT kernel driver")),
            "expected driver warning, got: {:?}",
            warned.warnings
        );

        // 3. sc.exe output parser handles STOPPED, RUNNING, and 1060 not-installed.
        let stopped_sc =
            "SERVICE_NAME: FACEITService\r\n        STATE              : 1  STOPPED\r\n";
        let running_sc = "SERVICE_NAME: FACEIT\r\n        STATE              : 4  RUNNING\r\n";
        assert_eq!(
            parse_sc_query_state(stopped_sc, Some(0)),
            WindowsServiceState::Stopped
        );
        assert_eq!(
            parse_sc_query_state(running_sc, Some(0)),
            WindowsServiceState::Running
        );
        assert_eq!(
            parse_sc_query_state(
                "[SC] EnumQueryServicesStatus:OpenService FAILED 1060:",
                Some(1060)
            ),
            WindowsServiceState::NotInstalled
        );
    }

    #[test]
    fn classifies_d1_d2_d3_14195_and_out_of_range_demo_protocols() {
        let live_pair = find_compatible_runtime_pair("1.42.0.2", "2.194.0");
        assert!(live_pair.is_some());

        // D1 boundaries and Desktop June 2026 protocol (14165 = 1.41.6.5).
        for proto in [14_155, 14_165, 14_197, 14_202] {
            let v = classify_demo_protocol(proto, live_pair, false);
            assert_eq!(v.tier, DemoCompatibilityTier::D1Direct, "proto={proto}");
            assert!(v.blocking_issue.is_none());
            assert!(!v.requires_supervised_test_launch);
        }

        // Trap T-56: 14195 (1.41.9.5) inside D1 is flagged for one supervised test launch first.
        let v_14195 = classify_demo_protocol(14_195, live_pair, false);
        assert_eq!(
            v_14195.tier,
            DemoCompatibilityTier::D1RequiresSupervisedTest
        );
        assert!(v_14195.requires_supervised_test_launch);
        assert!(
            v_14195
                .blocking_issue
                .as_deref()
                .unwrap()
                .contains("supervised test launch")
        );

        // Once supervised test launch is approved for 14195, it passes with a warning.
        let v_14195_ok = classify_demo_protocol(14_195, live_pair, true);
        assert_eq!(v_14195_ok.tier, DemoCompatibilityTier::D1Direct);
        assert!(v_14195_ok.blocking_issue.is_none());
        assert!(v_14195_ok.warning.is_some());

        // D2 legacy range (13948..=14141) recommends cs2-demo-upgrade on live 1.42.0.2.
        for proto in [13_948, 14_088, 14_141] {
            let v = classify_demo_protocol(proto, live_pair, false);
            assert_eq!(
                v.tier,
                DemoCompatibilityTier::D2RequiresUpgrade,
                "proto={proto}"
            );
            assert!(
                v.blocking_issue
                    .as_deref()
                    .unwrap()
                    .contains("cs2-demo-upgrade")
            );
        }

        // D3 pinned archival runtime pair accepts matching historical protocol.
        let d3_pair = find_compatible_runtime_pair("1.41.4.1", "2.189.7");
        let v_d3 = classify_demo_protocol(14_141, d3_pair, false);
        assert_eq!(v_d3.tier, DemoCompatibilityTier::D3PinnedHistoricalRuntime);
        assert!(v_d3.blocking_issue.is_none());

        // Gap (14142..=14154), pre-13948, post-14202, and non-5-digit protocols are clearly rejected.
        for bad_proto in [14_142, 14_150, 14_154, 13_947, 14_203, 999, 100_000, -1] {
            let v = classify_demo_protocol(bad_proto, live_pair, false);
            assert_eq!(
                v.tier,
                DemoCompatibilityTier::Unsupported,
                "bad_proto={bad_proto}"
            );
            assert!(v.blocking_issue.is_some(), "bad_proto={bad_proto}");
        }

        // Verify end-to-end preflight on synthetic .dem files for D2 (14141) and 14195.
        let fx_14195 = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "9.0", 14_195);
        let opts = SyntheticRuntimeFixture::clean_probe_options();
        let rep_14195 =
            preflight_capture_with_options(&fx_14195.request_path, &fx_14195.tools, &opts).unwrap();
        assert_eq!(
            rep_14195.demo_compatibility_tier,
            Some(DemoCompatibilityTier::D1RequiresSupervisedTest)
        );
        assert!(rep_14195.demo_requires_supervised_test);
        assert!(!rep_14195.issues.is_empty());

        let fx_d2 = SyntheticRuntimeFixture::new("1.42.0.2", "2.194.0", "9.0", 14_080);
        let rep_d2 =
            preflight_capture_with_options(&fx_d2.request_path, &fx_d2.tools, &opts).unwrap();
        assert_eq!(
            rep_d2.demo_compatibility_tier,
            Some(DemoCompatibilityTier::D2RequiresUpgrade)
        );
        assert!(rep_d2.issues.iter().any(|i| i.contains("cs2-demo-upgrade")));
    }

    #[test]
    fn stages_apostrophe_space_and_unicode_demo_via_ntfs_hardlink_and_fallback_copy() {
        let fx = SyntheticRuntimeFixture::new_with_demo_subpath(
            "1.42.0.2",
            "2.194.0",
            "9.0",
            14_165,
            "Creator's Archive — Café Матч 練習/pro match 'm3' inferno.dem",
        );
        let (expected_sha, expected_len) = hash_source(&fx.demo_path).unwrap();

        // 1. Primary path: NTFS hardlink into clean `<job>/demo.dem`.
        let job_dir_1 = fx.temp.path().join("job_hardlink");
        fs::create_dir_all(&job_dir_1).unwrap();
        let staged_1 =
            stage_job_demo(&fx.demo_path, &expected_sha, expected_len, &job_dir_1).unwrap();
        assert_eq!(staged_1.method, DemoStageMethod::HardLink);
        assert_eq!(staged_1.staged_path, job_dir_1.join("demo.dem"));
        assert_eq!(staged_1.sha256, expected_sha);
        assert_eq!(staged_1.bytes, expected_len);

        // 2. Cross-drive simulation: hard_linker returns CrossesDevices error -> falls back to copy + SHA-256 verify!
        let job_dir_2 = fx.temp.path().join("job_copy_fallback");
        fs::create_dir_all(&job_dir_2).unwrap();
        let staged_2 = stage_job_demo_with_linker(
            &fx.demo_path,
            &expected_sha,
            expected_len,
            &job_dir_2,
            |_src, _dst| {
                Err(std::io::Error::from_raw_os_error(17)) // ERROR_NOT_SAME_DEVICE
            },
        )
        .unwrap();
        assert_eq!(staged_2.method, DemoStageMethod::CopiedFallback);
        assert_eq!(staged_2.sha256, expected_sha);
        assert_eq!(
            fs::read(&staged_2.staged_path).unwrap(),
            fs::read(&fx.demo_path).unwrap()
        );

        // 3. Wrong expected SHA-256 is rejected and leaves no unverified demo.dem behind.
        let job_dir_3 = fx.temp.path().join("job_bad_hash");
        fs::create_dir_all(&job_dir_3).unwrap();
        assert!(stage_job_demo(&fx.demo_path, &"0".repeat(64), expected_len, &job_dir_3).is_err());
        assert!(!job_dir_3.join("demo.dem").exists());
    }
}
