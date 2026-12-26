//! D2 legacy CS2 demo upgrade wrapper (`cs2-demo-upgrade --json --force`)
//! and derived-match SQLite provenance tracking (ADR-5 / ADR-7 / Wave 5B).
//!
//! Strict license & safety boundary (ADR-7 rules 3 & 4):
//! - `cs2-demo-upgrade` is GPL-3.0-or-later: NEVER linked as a library and NEVER
//!   bundled into DemoStrike. It is invoked ONLY as an opt-in, user-consented
//!   external subprocess inside an owned Windows Job Object
//!   (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, `CREATE_SUSPENDED`, timeout/cancel).
//! - The original D2 `.dem` file (`1.39.4.8`..=`1.41.4.1`, protocol `13948..=14141`)
//!   is NEVER modified. The wrapper writes a derived `<stem>_upgraded.dem` file,
//!   verifies the original's SHA-256 and byte length are unchanged after exit,
//!   and records `parent_demo_sha256` and `upgrade_tool` in `demostrike.sqlite`.

use crate::analysis::AnalyzedMatch;
use crate::capture_preflight::{
    DemoCompatibilityTier, classify_demo_protocol, read_demo_header_protocol,
};
use crate::capture_request::hash_source;
use crate::db::queries;
use crate::error::{AppError, AppResult};
use crate::owned_capture::{RedirectedJobLaunch, run_redirected_in_job};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

pub const UPGRADE_TOOL_NAME: &str = "cs2-demo-upgrade";
pub const UPGRADE_TOOL_VERSION_LABEL: &str = "cs2-demo-upgrade-1.1.1";
pub const UPGRADE_MANIFEST_VERSION: u32 = 1;
pub const UPGRADE_MUTEX_NAME: &str = "Local\\DemoStrikeDemoUpgrade_v1";
pub const DEFAULT_UPGRADE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoUpgradeRequest {
    pub input_demo: PathBuf,
    pub tool_exe: PathBuf,
    /// Explicit user consent is required by ADR-5 and ADR-7 rule 4.
    pub user_consented: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_dir: Option<PathBuf>,
    #[serde(default)]
    pub overwrite_existing: bool,
    #[serde(default = "default_upgrade_tool_label")]
    pub upgrade_tool_label: String,
    #[serde(default = "default_upgrade_timeout_secs")]
    pub timeout_seconds: u64,
}

fn default_upgrade_tool_label() -> String {
    UPGRADE_TOOL_VERSION_LABEL.to_string()
}

fn default_upgrade_timeout_secs() -> u64 {
    DEFAULT_UPGRADE_TIMEOUT.as_secs()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoUpgradeToolOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_before: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol_after: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    pub raw_json: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoUpgradeManifest {
    pub version: u32,
    pub upgrade_tool: String,
    pub parent_demo_path: PathBuf,
    pub parent_demo_sha256: String,
    pub parent_demo_bytes: u64,
    pub parent_network_protocol: i32,
    pub derived_demo_path: PathBuf,
    pub derived_demo_sha256: String,
    pub derived_demo_bytes: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derived_network_protocol: Option<i32>,
    pub upgraded_at: String,
    pub tool_output: DemoUpgradeToolOutput,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivedMatchRecord {
    pub match_id: i64,
    pub file_path: String,
    pub file_name: String,
    pub source_sha256: Option<String>,
    pub parent_demo_sha256: Option<String>,
    pub upgrade_tool: Option<String>,
}

fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit())
}

fn split_cross_platform_dir_and_name(path: &Path) -> (Option<&str>, Option<&str>, char) {
    if let Some(raw) = path.to_str() {
        let trimmed = raw.trim_end_matches(['/', '\\']);
        if let Some(idx) = trimmed.rfind(['/', '\\']) {
            let sep = trimmed[idx..]
                .chars()
                .next()
                .unwrap_or(std::path::MAIN_SEPARATOR);
            let dir = &trimmed[..idx];
            let name = &trimmed[idx + sep.len_utf8()..];
            return (
                (!dir.is_empty()).then_some(dir),
                (!name.is_empty()).then_some(name),
                sep,
            );
        }
        return (
            None,
            (!trimmed.is_empty()).then_some(trimmed),
            std::path::MAIN_SEPARATOR,
        );
    }
    (None, None, std::path::MAIN_SEPARATOR)
}

fn join_preserving_separator(dir: &Path, file_name: &str, fallback_sep: char) -> PathBuf {
    if let Some(raw_dir) = dir.to_str()
        && (raw_dir.contains('\\') || (fallback_sep == '\\' && !raw_dir.contains('/')))
        && !cfg!(windows)
    {
        let clean = raw_dir.trim_end_matches(['/', '\\']);
        return PathBuf::from(format!("{clean}\\{file_name}"));
    }
    dir.join(file_name)
}

/// Computes the derived `<stem>_upgraded.dem` output path without touching the input demo.
pub fn derived_demo_path(input_demo: &Path, output_dir: Option<&Path>) -> Result<PathBuf, String> {
    let (parsed_dir, parsed_name, sep) = split_cross_platform_dir_and_name(input_demo);
    let file_name = parsed_name
        .or_else(|| input_demo.file_name().and_then(|s| s.to_str()))
        .ok_or_else(|| format!("demo file has no filename: {}", input_demo.display()))?;
    let (raw_stem, ext) = file_name
        .rsplit_once('.')
        .ok_or_else(|| format!("demo file has no extension: {}", input_demo.display()))?;
    if !ext.eq_ignore_ascii_case("dem") {
        return Err(format!("expected a .dem file: {}", input_demo.display()));
    }
    let stem = Some(raw_stem.trim())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("demo file has an empty stem: {}", input_demo.display()))?;

    let target_dir = match output_dir {
        Some(dir) => dir.to_path_buf(),
        None => parsed_dir
            .map(PathBuf::from)
            .or_else(|| {
                input_demo
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .map(Path::to_path_buf)
            })
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    let derived = join_preserving_separator(&target_dir, &format!("{stem}_upgraded.dem"), sep);
    if derived == input_demo {
        return Err("derived demo path must differ from the original input demo".into());
    }
    Ok(derived)
}

/// Computes the manifest sidecar path `<stem>_upgraded.upgrade-manifest.json`.
pub fn upgrade_manifest_path(derived_demo: &Path) -> Result<PathBuf, String> {
    let (parsed_dir, parsed_name, sep) = split_cross_platform_dir_and_name(derived_demo);
    let file_name = parsed_name
        .or_else(|| derived_demo.file_name().and_then(|s| s.to_str()))
        .ok_or_else(|| format!("invalid derived demo filename: {}", derived_demo.display()))?;
    let stem = file_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(file_name);
    if stem.is_empty() {
        return Err(format!(
            "invalid derived demo filename: {}",
            derived_demo.display()
        ));
    }
    let parent = parsed_dir
        .map(PathBuf::from)
        .or_else(|| {
            derived_demo
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(Path::to_path_buf)
        })
        .unwrap_or_else(|| PathBuf::from("."));
    Ok(join_preserving_separator(
        &parent,
        &format!("{stem}.upgrade-manifest.json"),
        sep,
    ))
}

/// Builds exact external arguments for `cs2-demo-upgrade --json --force -o <derived> <input>`.
pub fn build_upgrade_args(input_demo: &Path, derived_demo: &Path) -> Vec<OsString> {
    vec![
        OsString::from("--json"),
        OsString::from("--force"),
        OsString::from("-o"),
        derived_demo.as_os_str().to_os_string(),
        input_demo.as_os_str().to_os_string(),
    ]
}

fn value_as_i32(value: Option<&Value>) -> Option<i32> {
    let v = value?;
    if let Some(n) = v.as_i64() {
        return i32::try_from(n).ok();
    }
    v.as_str().and_then(|s| s.trim().parse::<i32>().ok())
}

/// Parses `--json` stdout emitted by external `cs2-demo-upgrade`.
///
/// Tolerates either a single JSON object or newline-delimited JSON lines (using
/// the final valid JSON object on stdout).
pub fn parse_upgrade_tool_json(stdout: &str) -> Result<DemoUpgradeToolOutput, String> {
    let trimmed = stdout.trim();
    if trimmed.is_empty() {
        return Err("cs2-demo-upgrade --json produced empty stdout".into());
    }
    let parsed: Value = match serde_json::from_str::<Value>(trimmed) {
        Ok(val) => val,
        Err(_) => trimmed
            .lines()
            .rev()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .find_map(|line| serde_json::from_str::<Value>(line).ok())
            .ok_or_else(|| {
                format!(
                    "cs2-demo-upgrade --json emitted invalid JSON: {}",
                    trimmed.chars().take(400).collect::<String>()
                )
            })?,
    };
    let Some(obj) = parsed.as_object() else {
        return Err("cs2-demo-upgrade --json output must be a JSON object".into());
    };

    let success = obj
        .get("success")
        .or_else(|| obj.get("ok"))
        .and_then(Value::as_bool)
        .or_else(|| {
            obj.get("status")
                .and_then(Value::as_str)
                .map(|s| s.eq_ignore_ascii_case("ok") || s.eq_ignore_ascii_case("success"))
        });

    let protocol_before = value_as_i32(
        obj.get("protocolBefore")
            .or_else(|| obj.get("protocol_before"))
            .or_else(|| obj.get("oldProtocol"))
            .or_else(|| obj.get("inputProtocol")),
    );
    let protocol_after = value_as_i32(
        obj.get("protocolAfter")
            .or_else(|| obj.get("protocol_after"))
            .or_else(|| obj.get("newProtocol"))
            .or_else(|| obj.get("outputProtocol")),
    );
    let message = obj
        .get("error")
        .or_else(|| obj.get("message"))
        .and_then(Value::as_str)
        .map(ToString::to_string);

    let warnings = obj
        .get("warnings")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();

    Ok(DemoUpgradeToolOutput {
        success,
        protocol_before,
        protocol_after,
        message,
        warnings,
        raw_json: parsed,
    })
}

/// Validates pre-launch preconditions for a D2 external demo upgrade without
/// modifying any demo file or executing any subprocess.
pub fn validate_upgrade_preconditions(
    request: &DemoUpgradeRequest,
) -> Result<(PathBuf, i32, String, u64), String> {
    if !request.user_consented {
        return Err(
            "cs2-demo-upgrade is an opt-in user-consented external GPL-3.0 tool (ADR-5 / ADR-7); obtain explicit user confirmation before launching"
                .into(),
        );
    }
    if request.upgrade_tool_label.trim().is_empty() {
        return Err("upgrade_tool_label cannot be empty".into());
    }
    if !request.tool_exe.is_file() {
        return Err(format!(
            "external cs2-demo-upgrade executable not found at {} (never bundled; user-consented download required per ADR-7)",
            request.tool_exe.display()
        ));
    }
    if !request.input_demo.is_file() {
        return Err(format!(
            "source demo does not exist: {}",
            request.input_demo.display()
        ));
    }
    let derived = derived_demo_path(&request.input_demo, request.output_dir.as_deref())?;
    if derived.exists() && !request.overwrite_existing {
        return Err(format!(
            "derived demo already exists at {} (pass overwrite_existing=true or pick another output folder)",
            derived.display()
        ));
    }
    let header = read_demo_header_protocol(&request.input_demo)?;
    let verdict = classify_demo_protocol(header.network_protocol, None, false);
    if verdict.tier != DemoCompatibilityTier::D2RequiresUpgrade {
        return Err(format!(
            "demo {} has protocol {} ({:?}); external cs2-demo-upgrade is only for D2 legacy demos (13948..=14141)",
            request.input_demo.display(),
            header.network_protocol,
            verdict.tier
        ));
    }
    let (parent_sha256, parent_bytes) = hash_source(&request.input_demo)?;
    Ok((
        derived,
        header.network_protocol,
        parent_sha256,
        parent_bytes,
    ))
}

/// Runs external `cs2-demo-upgrade --json --force -o <stem>_upgraded.dem <input>`
/// inside a Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`), writes the
/// verified manifest sidecar, and guarantees the original demo bytes are untouched.
pub fn run_demo_upgrade_with_cancel(
    request: &DemoUpgradeRequest,
    cancel: &AtomicBool,
    progress: impl FnMut(String),
) -> Result<(DemoUpgradeManifest, PathBuf), String> {
    run_demo_upgrade_with_runner(
        request,
        cancel,
        progress,
        |launch, cancel_flag, timeout, cb| {
            run_redirected_in_job(
                launch.clone(),
                cancel_flag,
                timeout,
                "D2 demo upgrade",
                |msg| cb(msg),
                || Ok(None),
            )
        },
    )
}

/// Testable core for `run_demo_upgrade_with_cancel` accepting the job runner closure so
/// unit tests can verify preconditions, exact CLI args, byte preservation, manifest writing,
/// and SQLite provenance without triggering Smart App Control on unsigned temporary EXEs.
pub fn run_demo_upgrade_with_runner<F>(
    request: &DemoUpgradeRequest,
    cancel: &AtomicBool,
    mut progress: impl FnMut(String),
    runner: F,
) -> Result<(DemoUpgradeManifest, PathBuf), String>
where
    F: FnOnce(
        &RedirectedJobLaunch,
        &AtomicBool,
        Duration,
        &mut dyn FnMut(String),
    ) -> Result<u32, String>,
{
    let (derived_path, parent_protocol, parent_sha256, parent_bytes) =
        validate_upgrade_preconditions(request)?;

    if let Some(parent_dir) = derived_path.parent() {
        if !parent_dir.as_os_str().is_empty() {
            fs::create_dir_all(parent_dir)
                .map_err(|e| format!("cannot create upgrade output directory: {e}"))?;
        }
    }

    let temp_logs =
        tempfile::tempdir().map_err(|e| format!("cannot create temporary upgrade log dir: {e}"))?;
    let stdout_path = temp_logs.path().join("cs2-demo-upgrade.stdout.json");
    let stderr_path = temp_logs.path().join("cs2-demo-upgrade.stderr.log");
    let current_dir = request
        .tool_exe
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();

    let timeout = Duration::from_secs(request.timeout_seconds.clamp(10, 3600));
    let launch = RedirectedJobLaunch {
        program: request.tool_exe.clone(),
        args: build_upgrade_args(&request.input_demo, &derived_path),
        current_dir,
        environment: Vec::new(),
        stdout_path: stdout_path.clone(),
        stderr_path: stderr_path.clone(),
        mutex_name: Some(UPGRADE_MUTEX_NAME.to_string()),
        keep_awake: false,
        create_no_window: true,
    };

    let exit_code = runner(&launch, cancel, timeout, &mut progress)?;

    // Always verify the original source demo remained byte-for-byte untouched!
    let (post_parent_sha256, post_parent_bytes) = hash_source(&request.input_demo)?;
    if post_parent_sha256 != parent_sha256 || post_parent_bytes != parent_bytes {
        return Err(
            "CRITICAL: original D2 demo changed during external upgrade; aborting derived import"
                .into(),
        );
    }

    let stdout_text = fs::read_to_string(&stdout_path).unwrap_or_default();
    let stderr_text = fs::read_to_string(&stderr_path).unwrap_or_default();
    if exit_code != 0 {
        let parsed_msg = parse_upgrade_tool_json(&stdout_text)
            .ok()
            .and_then(|r| r.message)
            .unwrap_or_default();
        let detail = if !parsed_msg.is_empty() {
            parsed_msg
        } else if !stderr_text.trim().is_empty() {
            stderr_text.trim().chars().take(1000).collect()
        } else {
            stdout_text.trim().chars().take(1000).collect()
        };
        return Err(format!(
            "cs2-demo-upgrade exited with code {exit_code}: {detail}"
        ));
    }

    let tool_output = parse_upgrade_tool_json(&stdout_text)?;
    if tool_output.success == Some(false) {
        return Err(format!(
            "cs2-demo-upgrade reported failure: {}",
            tool_output
                .message
                .as_deref()
                .unwrap_or("unknown upgrade failure")
        ));
    }

    if !derived_path.is_file() {
        return Err(format!(
            "cs2-demo-upgrade succeeded but did not write {}",
            derived_path.display()
        ));
    }
    let derived_header = read_demo_header_protocol(&derived_path).map_err(|e| {
        format!(
            "upgraded output {} is not a valid CS2 demo: {e}",
            derived_path.display()
        )
    })?;
    let (derived_sha256, derived_bytes) = hash_source(&derived_path)?;

    let manifest = DemoUpgradeManifest {
        version: UPGRADE_MANIFEST_VERSION,
        upgrade_tool: request.upgrade_tool_label.clone(),
        parent_demo_path: request.input_demo.clone(),
        parent_demo_sha256: parent_sha256,
        parent_demo_bytes: parent_bytes,
        parent_network_protocol: parent_protocol,
        derived_demo_path: derived_path.clone(),
        derived_demo_sha256: derived_sha256,
        derived_demo_bytes: derived_bytes,
        derived_network_protocol: Some(derived_header.network_protocol),
        upgraded_at: chrono::Utc::now().to_rfc3339(),
        tool_output,
    };

    let manifest_path = upgrade_manifest_path(&derived_path)?;
    let bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|e| format!("cannot serialize upgrade manifest: {e}"))?;
    fs::write(&manifest_path, bytes).map_err(|e| {
        format!(
            "cannot write upgrade manifest {}: {e}",
            manifest_path.display()
        )
    })?;

    Ok((manifest, manifest_path))
}

/// Loads and validates an upgrade manifest sidecar against the derived `.dem` on disk.
pub fn load_and_verify_upgrade_manifest(
    manifest_path: &Path,
) -> Result<DemoUpgradeManifest, String> {
    let raw = fs::read(manifest_path).map_err(|e| {
        format!(
            "cannot read upgrade manifest {}: {e}",
            manifest_path.display()
        )
    })?;
    if raw.len() > 4 * 1024 * 1024 {
        return Err("upgrade manifest exceeds 4 MiB".into());
    }
    let manifest: DemoUpgradeManifest = serde_json::from_slice(&raw)
        .map_err(|e| format!("invalid upgrade manifest {}: {e}", manifest_path.display()))?;
    if manifest.version != UPGRADE_MANIFEST_VERSION {
        return Err(format!(
            "unsupported upgrade manifest version {}",
            manifest.version
        ));
    }
    if manifest.upgrade_tool.trim().is_empty() {
        return Err("upgrade manifest missing upgrade_tool".into());
    }
    if !is_valid_sha256_hex(&manifest.parent_demo_sha256)
        || !is_valid_sha256_hex(&manifest.derived_demo_sha256)
    {
        return Err("upgrade manifest contains invalid SHA-256 digest".into());
    }
    if manifest.derived_demo_path == manifest.parent_demo_path {
        return Err("upgrade manifest derived path must not equal parent path".into());
    }
    if !manifest.derived_demo_path.is_file() {
        return Err(format!(
            "derived demo missing on disk: {}",
            manifest.derived_demo_path.display()
        ));
    }
    let (actual_hash, actual_bytes) = hash_source(&manifest.derived_demo_path)?;
    if actual_hash != manifest.derived_demo_sha256.to_ascii_lowercase()
        || actual_bytes != manifest.derived_demo_bytes
    {
        return Err(format!(
            "derived demo bytes changed since upgrade ({})",
            manifest.derived_demo_path.display()
        ));
    }
    Ok(manifest)
}

/// Records `parent_demo_sha256` and `upgrade_tool` onto an imported derived match row
/// in `demostrike.sqlite` (ADR-4 v12 / ADR-5).
pub fn record_derived_match_provenance(
    conn: &Connection,
    derived_match_id: i64,
    parent_demo_sha256: &str,
    upgrade_tool: &str,
) -> AppResult<()> {
    let parent_norm = parent_demo_sha256.trim().to_ascii_lowercase();
    if !is_valid_sha256_hex(&parent_norm) {
        return Err(AppError::Invalid(
            "parent_demo_sha256 must be a valid 64-hex SHA-256 digest".into(),
        ));
    }
    let tool = upgrade_tool.trim();
    if tool.is_empty() {
        return Err(AppError::Invalid("upgrade_tool cannot be empty".into()));
    }
    let existing_source_sha: Option<Option<String>> = conn
        .query_row(
            "SELECT source_sha256 FROM matches WHERE id = ?1",
            params![derived_match_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(source_sha) = existing_source_sha else {
        return Err(AppError::NotFound(format!("match {derived_match_id}")));
    };
    if source_sha
        .as_deref()
        .is_some_and(|s| s.eq_ignore_ascii_case(&parent_norm))
    {
        return Err(AppError::Invalid(
            "derived match source_sha256 cannot equal parent_demo_sha256".into(),
        ));
    }

    conn.execute(
        "UPDATE matches SET parent_demo_sha256 = ?2, upgrade_tool = ?3 WHERE id = ?1",
        params![derived_match_id, parent_norm, tool],
    )?;
    Ok(())
}

/// Imports an upgraded derived demo (`<stem>_upgraded.dem`) as a brand-new derived
/// match (`id >= 1001`, `events >= 1_000_001`) and records `parent_demo_sha256` and
/// `upgrade_tool` on that match row (ADR-5 / ADR-6).
pub fn import_derived_upgraded_demo_match(
    conn: &mut Connection,
    manifest: &DemoUpgradeManifest,
    analyzed: &AnalyzedMatch,
    parser_capability: &str,
) -> AppResult<i64> {
    if !is_valid_sha256_hex(&manifest.parent_demo_sha256)
        || !is_valid_sha256_hex(&manifest.derived_demo_sha256)
    {
        return Err(AppError::Invalid(
            "upgrade manifest contains invalid SHA-256 digest".into(),
        ));
    }
    let parent_norm = manifest.parent_demo_sha256.to_ascii_lowercase();
    let derived_norm = manifest.derived_demo_sha256.to_ascii_lowercase();
    if parent_norm == derived_norm {
        return Err(AppError::Invalid(
            "derived upgraded demo must have a distinct SHA-256 from its parent D2 demo".into(),
        ));
    }
    let derived_path_str = manifest.derived_demo_path.to_string_lossy().into_owned();
    let match_id = queries::insert_match_with_source_hash(
        conn,
        &derived_path_str,
        analyzed,
        parser_capability,
        Some(&derived_norm),
        || false,
        || Ok(()),
    )?;
    record_derived_match_provenance(conn, match_id, &parent_norm, &manifest.upgrade_tool)?;
    Ok(match_id)
}

/// Looks up all derived upgraded matches linked to `parent_demo_sha256`.
pub fn find_derived_matches_by_parent(
    conn: &Connection,
    parent_demo_sha256: &str,
) -> AppResult<Vec<DerivedMatchRecord>> {
    let norm = parent_demo_sha256.trim().to_ascii_lowercase();
    let mut stmt = conn.prepare(
        "SELECT id, file_path, file_name, source_sha256, parent_demo_sha256, upgrade_tool
         FROM matches
         WHERE LOWER(parent_demo_sha256) = ?1
         ORDER BY id ASC",
    )?;
    let rows = stmt
        .query_map(params![norm], |row| {
            Ok(DerivedMatchRecord {
                match_id: row.get(0)?,
                file_path: row.get(1)?,
                file_name: row.get(2)?,
                source_sha256: row.get(3)?,
                parent_demo_sha256: row.get(4)?,
                upgrade_tool: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_match_upgrade_provenance(
    conn: &Connection,
    match_id: i64,
) -> AppResult<Option<DerivedMatchRecord>> {
    conn.query_row(
        "SELECT id, file_path, file_name, source_sha256, parent_demo_sha256, upgrade_tool
         FROM matches WHERE id = ?1",
        params![match_id],
        |row| {
            Ok(DerivedMatchRecord {
                match_id: row.get(0)?,
                file_path: row.get(1)?,
                file_name: row.get(2)?,
                source_sha256: row.get(3)?,
                parent_demo_sha256: row.get(4)?,
                upgrade_tool: row.get(5)?,
            })
        },
    )
    .optional()
    .map_err(AppError::Db)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::build_match;
    use crate::capture_preflight::build_synthetic_cs2_demo_bytes;
    use crate::db;

    #[test]
    fn builds_exact_cli_args_and_derived_upgraded_paths() {
        let input = PathBuf::from(r"C:\Demos\legacy_inferno.dem");
        let derived = derived_demo_path(&input, None).unwrap();
        assert_eq!(
            derived,
            PathBuf::from(r"C:\Demos\legacy_inferno_upgraded.dem")
        );

        let custom_dir = PathBuf::from(r"C:\Derived");
        let custom = derived_demo_path(&input, Some(&custom_dir)).unwrap();
        assert_eq!(
            custom,
            PathBuf::from(r"C:\Derived\legacy_inferno_upgraded.dem")
        );

        let manifest = upgrade_manifest_path(&custom).unwrap();
        assert_eq!(
            manifest,
            PathBuf::from(r"C:\Derived\legacy_inferno_upgraded.upgrade-manifest.json")
        );

        let args: Vec<String> = build_upgrade_args(&input, &custom)
            .into_iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            vec![
                "--json",
                "--force",
                "-o",
                r"C:\Derived\legacy_inferno_upgraded.dem",
                r"C:\Demos\legacy_inferno.dem"
            ]
        );

        assert!(derived_demo_path(Path::new("not_a_demo.txt"), None).is_err());
    }

    #[test]
    fn parses_upgrade_tool_json_variants_and_rejects_invalid_output() {
        let standard = r#"{"success":true,"protocolBefore":14088,"protocolAfter":14202,"warnings":["patched netvar"]}"#;
        let parsed = parse_upgrade_tool_json(standard).unwrap();
        assert_eq!(parsed.success, Some(true));
        assert_eq!(parsed.protocol_before, Some(14_088));
        assert_eq!(parsed.protocol_after, Some(14_202));
        assert_eq!(parsed.warnings, vec!["patched netvar"]);

        // Log preamble followed by final JSON line.
        let ndjson = "reading demo...\n{\"ok\":false,\"error\":\"corrupt packet\"}\n";
        let failed = parse_upgrade_tool_json(ndjson).unwrap();
        assert_eq!(failed.success, Some(false));
        assert_eq!(failed.message.as_deref(), Some("corrupt packet"));

        assert!(parse_upgrade_tool_json("").is_err());
        assert!(parse_upgrade_tool_json("not json").is_err());
    }

    #[test]
    fn enforces_user_consent_and_d2_protocol_gate() {
        let dir = tempfile::tempdir().unwrap();
        let fake_tool = dir.path().join("cs2-demo-upgrade.exe");
        fs::write(&fake_tool, b"synthetic-tool").unwrap();

        let d2_demo = dir.path().join("old_d2.dem");
        fs::write(
            &d2_demo,
            build_synthetic_cs2_demo_bytes(14_088, "de_inferno"),
        )
        .unwrap();

        // Refuses without user consent (ADR-5 / ADR-7 rule 4).
        let unconsented = DemoUpgradeRequest {
            input_demo: d2_demo.clone(),
            tool_exe: fake_tool.clone(),
            user_consented: false,
            output_dir: None,
            overwrite_existing: false,
            upgrade_tool_label: UPGRADE_TOOL_VERSION_LABEL.into(),
            timeout_seconds: 60,
        };
        assert!(
            validate_upgrade_preconditions(&unconsented)
                .unwrap_err()
                .contains("opt-in user-consented")
        );

        // Refuses D1 demo (14202) and transition-gap demo (14150).
        let d1_demo = dir.path().join("modern_d1.dem");
        fs::write(
            &d1_demo,
            build_synthetic_cs2_demo_bytes(14_202, "de_inferno"),
        )
        .unwrap();
        let mut req_d1 = unconsented.clone();
        req_d1.user_consented = true;
        req_d1.input_demo = d1_demo;
        assert!(
            validate_upgrade_preconditions(&req_d1)
                .unwrap_err()
                .contains("only for D2 legacy demos")
        );

        // Accepts valid D2 demo with consent.
        let mut req_d2 = unconsented;
        req_d2.user_consented = true;
        let (derived, proto, _, _) = validate_upgrade_preconditions(&req_d2).unwrap();
        assert_eq!(proto, 14_088);
        assert!(derived.ends_with("old_d2_upgraded.dem"));
    }

    #[test]
    fn external_upgrade_leaves_original_bytes_untouched_and_records_sqlite_provenance() {
        let dir = tempfile::tempdir().unwrap();
        let input_demo = dir.path().join("legacy_match.dem");
        let original_bytes = build_synthetic_cs2_demo_bytes(14_088, "de_inferno");
        fs::write(&input_demo, &original_bytes).unwrap();
        let (orig_hash, _) = hash_source(&input_demo).unwrap();

        let tool_exe = dir.path().join("cs2-demo-upgrade.exe");
        fs::write(&tool_exe, b"external-cs2-demo-upgrade-binary").unwrap();

        let out_dir = dir.path().join("derived");
        let req = DemoUpgradeRequest {
            input_demo: input_demo.clone(),
            tool_exe: tool_exe.clone(),
            user_consented: true,
            output_dir: Some(out_dir.clone()),
            overwrite_existing: false,
            upgrade_tool_label: UPGRADE_TOOL_VERSION_LABEL.into(),
            timeout_seconds: 60,
        };
        let upgraded_bytes = build_synthetic_cs2_demo_bytes(14_202, "de_inferno");

        let (manifest, manifest_path) = run_demo_upgrade_with_runner(
            &req,
            &AtomicBool::new(false),
            |_| {},
            |launch, _cancel, _timeout, _progress| {
                assert_eq!(launch.program, tool_exe);
                assert_eq!(launch.mutex_name.as_deref(), Some(UPGRADE_MUTEX_NAME));
                assert!(!launch.keep_awake);
                assert!(launch.create_no_window);
                let args: Vec<String> = launch
                    .args
                    .iter()
                    .map(|a| a.to_string_lossy().into_owned())
                    .collect();
                assert_eq!(args[0], "--json");
                assert_eq!(args[1], "--force");
                assert_eq!(args[2], "-o");
                assert_eq!(
                    PathBuf::from(&args[3]),
                    out_dir.join("legacy_match_upgraded.dem")
                );
                assert_eq!(PathBuf::from(&args[4]), input_demo);

                fs::write(&args[3], &upgraded_bytes).unwrap();
                fs::write(
                    &launch.stdout_path,
                    br#"{"success":true,"protocolBefore":14088,"protocolAfter":14202}"#,
                )
                .unwrap();
                Ok(0)
            },
        )
        .unwrap();

        // 1. Original D2 demo bytes are untouched!
        assert_eq!(fs::read(&input_demo).unwrap(), original_bytes);
        assert_eq!(manifest.parent_demo_sha256, orig_hash);
        assert_eq!(manifest.parent_network_protocol, 14_088);
        assert_eq!(manifest.derived_network_protocol, Some(14_202));
        assert!(
            manifest
                .derived_demo_path
                .ends_with("legacy_match_upgraded.dem")
        );
        assert_ne!(manifest.derived_demo_sha256, manifest.parent_demo_sha256);

        // 2. Manifest verifies cleanly on reload.
        let verified = load_and_verify_upgrade_manifest(&manifest_path).unwrap();
        assert_eq!(verified.derived_demo_sha256, manifest.derived_demo_sha256);

        // 3. Import derived demo into SQLite and link `parent_demo_sha256` & `upgrade_tool`.
        let mut conn = db::open_in_memory().unwrap();
        let analyzed = build_match(
            &serde_json::from_value(serde_json::json!({
                "version": 1,
                "header": {"mapName": "de_inferno", "serverName": null, "demoTicks": 6400, "playbackTime": 100.0},
                "players": [{"steamid": "76561198000000001", "name": "Alice"}],
                "roundEvents": [
                    {"kind": "round_start", "tick": 100, "round": 1},
                    {"kind": "round_end", "tick": 2000, "round": 1, "winner": "CT"}
                ],
                "throws": [{
                    "tick": 500, "round": 1, "utility": "smoke",
                    "steamid": "76561198000000001", "name": "Alice", "team": "CT",
                    "observerSlot": 1, "x": 10.0, "y": 20.0, "z": 30.0
                }],
                "detonations": [{"kind": "smoke", "tick": 700, "round": 1, "entityId": 42, "steamid": "76561198000000001", "x": 100.0, "y": 200.0, "z": 30.0}],
                "trajectories": [{"entityId": 42, "type": "smoke", "steamid": "76561198000000001", "name": "Alice", "points": [[500.0, 10.0, 20.0, 30.0], [700.0, 100.0, 200.0, 30.0]]}]
            }))
            .unwrap(),
        );
        let derived_match_id = import_derived_upgraded_demo_match(
            &mut conn,
            &verified,
            &analyzed,
            "native-combat-full-v2",
        )
        .unwrap();
        assert_eq!(derived_match_id, queries::MIN_NEW_MATCH_ID);

        let linked = find_derived_matches_by_parent(&conn, &orig_hash).unwrap();
        assert_eq!(linked.len(), 1);
        assert_eq!(linked[0].match_id, derived_match_id);
        assert_eq!(
            linked[0].parent_demo_sha256.as_deref(),
            Some(orig_hash.as_str())
        );
        assert_eq!(
            linked[0].upgrade_tool.as_deref(),
            Some(UPGRADE_TOOL_VERSION_LABEL)
        );
        assert_eq!(
            linked[0].source_sha256.as_deref(),
            Some(manifest.derived_demo_sha256.as_str())
        );
    }

    #[test]
    fn rejects_upgrade_if_source_demo_bytes_mutate_or_tool_fails() {
        let dir = tempfile::tempdir().unwrap();
        let input_demo = dir.path().join("legacy_tamper.dem");
        fs::write(
            &input_demo,
            build_synthetic_cs2_demo_bytes(14_088, "de_mirage"),
        )
        .unwrap();
        let tool_exe = dir.path().join("cs2-demo-upgrade.exe");
        fs::write(&tool_exe, b"external-cs2-demo-upgrade-binary").unwrap();

        let req = DemoUpgradeRequest {
            input_demo: input_demo.clone(),
            tool_exe,
            user_consented: true,
            output_dir: Some(dir.path().join("derived")),
            overwrite_existing: false,
            upgrade_tool_label: UPGRADE_TOOL_VERSION_LABEL.into(),
            timeout_seconds: 60,
        };

        let tamper_err = run_demo_upgrade_with_runner(
            &req,
            &AtomicBool::new(false),
            |_| {},
            |_launch, _cancel, _timeout, _progress| {
                fs::write(&input_demo, b"corrupted").unwrap();
                Ok(0)
            },
        )
        .unwrap_err();
        assert!(
            tamper_err.contains("original D2 demo changed"),
            "{tamper_err}"
        );

        // Restore valid D2 demo and verify non-zero exit error surface.
        fs::write(
            &input_demo,
            build_synthetic_cs2_demo_bytes(14_088, "de_mirage"),
        )
        .unwrap();
        let fail_err = run_demo_upgrade_with_runner(
            &req,
            &AtomicBool::new(false),
            |_| {},
            |launch, _cancel, _timeout, _progress| {
                fs::write(
                    &launch.stdout_path,
                    br#"{"success":false,"error":"unsupported netvar"}"#,
                )
                .unwrap();
                Ok(2)
            },
        )
        .unwrap_err();
        assert!(fail_err.contains("unsupported netvar"), "{fail_err}");
    }
}
