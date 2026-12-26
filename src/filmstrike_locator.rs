//! FilmStrike desktop and `filmcraft-cli` binary locator and integrity verifier.
//!
//! Enforces Wave 3 rules from `PROJECT.md`:
//! - Search order: (a) explicitly configured path, (b) sibling executable directory /
//!   apps directory (`DEMOSTRIKE_APPS_DIR`, `PWDS_STRIKE_APPS_DIR`, or `C:\Dev\apps` on Windows),
//!   including staged `<apps_dir>\FilmStrike\` (and `<apps_dir>\ClipStrike\`) folders.
//! - Trap T-39: never trust `--version` alone; every located executable must match its
//!   SHA-256 digest in `build-manifest.json`.
//! - §6.2 launch rule: pass the `.fcproj` path as a plain positional argument — NEVER
//!   pass `--open`, which does not exist in FilmStrike/FilmCraft and aborts startup.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

pub const BUILD_MANIFEST_FILENAME: &str = "build-manifest.json";
pub const DEFAULT_APPS_DIR_ENV: &str = "DEMOSTRIKE_APPS_DIR";
pub const LAUNCHER_APPS_DIR_ENV: &str = "PWDS_STRIKE_APPS_DIR";
pub const STAGED_APP_SUBDIRS: &[&str] = &["FilmStrike", "ClipStrike"];

#[cfg(windows)]
pub const EDITOR_BINARY_CANDIDATES: &[&str] = &["filmstrike.exe", "clipstrike.exe"];
#[cfg(not(windows))]
pub const EDITOR_BINARY_CANDIDATES: &[&str] = &["filmstrike", "clipstrike"];

#[cfg(windows)]
pub const CLI_BINARY_CANDIDATES: &[&str] = &["filmcraft-cli.exe", "filmstrike-cli.exe"];
#[cfg(not(windows))]
pub const CLI_BINARY_CANDIDATES: &[&str] = &["filmcraft-cli", "filmstrike-cli"];

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FilmStrikeLocatorConfig {
    /// Explicitly configured path to `filmstrike.exe` (or `clipstrike.exe`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor_path: Option<PathBuf>,
    /// Explicitly configured path to `filmcraft-cli.exe` (or `filmstrike-cli.exe`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cli_path: Option<PathBuf>,
    /// Optional apps directory to search before sibling / default locations.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apps_dir: Option<PathBuf>,
    /// Optional explicit path to `build-manifest.json`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BuildManifestBinary {
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BuildManifest {
    #[serde(default)]
    pub version: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default)]
    pub binaries: BTreeMap<String, BuildManifestBinary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VerifiedBinary {
    pub path: PathBuf,
    pub sha256: String,
    pub manifest_path: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest_commit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LocatedFilmStrike {
    pub editor: VerifiedBinary,
    pub cli: VerifiedBinary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}

fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Computes the lowercase hex SHA-256 digest of a file on disk.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("cannot open binary {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("cannot hash {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Loads and validates `build-manifest.json`.
///
/// Accepts structured binary entries (`{"binaries": {"filmstrike.exe": {"sha256": "..."}}}`)
/// as well as flat string digests (`{"binaries": {"filmstrike.exe": "<64-hex>"}}`).
pub fn load_build_manifest(path: &Path) -> Result<BuildManifest, String> {
    let bytes = fs::read(path)
        .map_err(|error| format!("cannot read build manifest {}: {error}", path.display()))?;
    let value: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid JSON in build manifest {}: {error}", path.display()))?;
    let obj = value
        .as_object()
        .ok_or_else(|| format!("build manifest {} must be a JSON object", path.display()))?;

    let version = obj
        .get("version")
        .and_then(serde_json::Value::as_u64)
        .unwrap_or(1) as u32;
    let commit = obj
        .get("commit")
        .and_then(serde_json::Value::as_str)
        .map(ToString::to_string);

    let binaries_obj = obj
        .get("binaries")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| {
            format!(
                "build manifest {} missing 'binaries' object",
                path.display()
            )
        })?;

    let mut binaries = BTreeMap::new();
    for (name, entry) in binaries_obj {
        let parsed = match entry {
            serde_json::Value::String(hex) => BuildManifestBinary {
                sha256: hex.to_ascii_lowercase(),
                commit: commit.clone(),
                version: None,
            },
            serde_json::Value::Object(map) => {
                let sha = map
                    .get("sha256")
                    .and_then(serde_json::Value::as_str)
                    .ok_or_else(|| {
                        format!(
                            "build manifest {} entry '{name}' missing 'sha256'",
                            path.display()
                        )
                    })?;
                BuildManifestBinary {
                    sha256: sha.to_ascii_lowercase(),
                    commit: map
                        .get("commit")
                        .and_then(serde_json::Value::as_str)
                        .map(ToString::to_string)
                        .or_else(|| commit.clone()),
                    version: map
                        .get("version")
                        .and_then(serde_json::Value::as_str)
                        .map(ToString::to_string),
                }
            }
            _ => {
                return Err(format!(
                    "build manifest {} entry '{name}' must be a SHA-256 string or object",
                    path.display()
                ));
            }
        };
        if !is_valid_sha256_hex(&parsed.sha256) {
            return Err(format!(
                "build manifest {} entry '{name}' has invalid SHA-256 digest",
                path.display()
            ));
        }
        binaries.insert(name.clone(), parsed);
    }

    if binaries.is_empty() {
        return Err(format!(
            "build manifest {} lists no verified binaries",
            path.display()
        ));
    }

    Ok(BuildManifest {
        version,
        commit,
        binaries,
    })
}

fn find_manifest_entry<'a>(
    manifest: &'a BuildManifest,
    file_name: &str,
) -> Option<&'a BuildManifestBinary> {
    if let Some(exact) = manifest.binaries.get(file_name) {
        return Some(exact);
    }
    manifest
        .binaries
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(file_name))
        .map(|(_, value)| value)
}

/// Verifies a binary's actual SHA-256 against `build-manifest.json` (Trap T-39).
/// Never relies on `--version` output to authenticate a build.
pub fn verify_binary_against_manifest(
    binary_path: &Path,
    manifest_path: &Path,
) -> Result<VerifiedBinary, String> {
    if !binary_path.is_file() {
        return Err(format!(
            "expected binary does not exist: {}",
            binary_path.display()
        ));
    }
    let file_name = binary_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            format!(
                "binary path has invalid filename: {}",
                binary_path.display()
            )
        })?;
    let manifest = load_build_manifest(manifest_path)?;
    let expected = find_manifest_entry(&manifest, file_name).ok_or_else(|| {
        format!(
            "refusing unverified binary '{file_name}': not listed in {}",
            manifest_path.display()
        )
    })?;
    let actual_sha256 = sha256_file(binary_path)?;
    if actual_sha256 != expected.sha256 {
        return Err(format!(
            "SHA-256 mismatch for {} (expected {}, got {}); refusing unverified build (Trap T-39)",
            binary_path.display(),
            expected.sha256,
            actual_sha256
        ));
    }
    let expected_commit = expected.commit.clone();
    Ok(VerifiedBinary {
        path: binary_path.to_path_buf(),
        sha256: actual_sha256,
        manifest_path: manifest_path.to_path_buf(),
        manifest_commit: expected_commit.or(manifest.commit),
    })
}

fn is_staged_app_leaf(dir: &Path) -> bool {
    dir.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|leaf| {
            STAGED_APP_SUBDIRS
                .iter()
                .any(|sub| leaf.eq_ignore_ascii_case(sub))
        })
}

fn candidate_search_dirs_with_inputs(
    config: &FilmStrikeLocatorConfig,
    current_exe_dir: Option<&Path>,
    demostrike_apps_env: Option<&str>,
    launcher_apps_env: Option<&str>,
) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let mut push_unique = |candidate: PathBuf| {
        if !candidate.as_os_str().is_empty() && !dirs.iter().any(|existing| existing == &candidate)
        {
            dirs.push(candidate);
        }
    };
    let push_apps_root = |root: PathBuf, push: &mut dyn FnMut(PathBuf)| {
        if root.as_os_str().is_empty() {
            return;
        }
        let already_leaf = is_staged_app_leaf(&root);
        push(root.clone());
        if !already_leaf {
            for subdir in STAGED_APP_SUBDIRS {
                push(root.join(subdir));
            }
        }
    };

    if let Some(dir) = &config.apps_dir {
        push_apps_root(dir.clone(), &mut push_unique);
    }
    if let Some(parent) = current_exe_dir {
        push_apps_root(parent.to_path_buf(), &mut push_unique);
        if let Some(grandparent) = parent.parent()
            && !grandparent.as_os_str().is_empty()
        {
            for subdir in STAGED_APP_SUBDIRS {
                push_unique(grandparent.join(subdir));
            }
        }
    }
    for env_val in [demostrike_apps_env, launcher_apps_env]
        .into_iter()
        .flatten()
    {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            push_apps_root(PathBuf::from(trimmed), &mut push_unique);
        }
    }
    #[cfg(windows)]
    {
        push_apps_root(PathBuf::from(r"C:\Dev\apps"), &mut push_unique);
    }
    dirs
}

/// Builds the ordered list of search directories for FilmStrike binaries:
/// 1. Explicitly configured `apps_dir` (and `<apps_dir>\FilmStrike`, `<apps_dir>\ClipStrike`)
/// 2. Sibling directory of the current executable (plus sibling `..\FilmStrike` app folder)
/// 3. `DEMOSTRIKE_APPS_DIR` environment variable (and its `FilmStrike`/`ClipStrike` subdirs)
/// 4. `PWDS_STRIKE_APPS_DIR` environment variable (and its `FilmStrike`/`ClipStrike` subdirs)
/// 5. `C:\Dev\apps` (and `C:\Dev\apps\FilmStrike`, `C:\Dev\apps\ClipStrike`) on Windows
pub fn candidate_search_dirs(config: &FilmStrikeLocatorConfig) -> Vec<PathBuf> {
    let exe = std::env::current_exe().ok();
    let exe_dir = exe.as_deref().and_then(Path::parent);
    let demo_env = std::env::var(DEFAULT_APPS_DIR_ENV).ok();
    let launcher_env = std::env::var(LAUNCHER_APPS_DIR_ENV).ok();
    candidate_search_dirs_with_inputs(
        config,
        exe_dir,
        demo_env.as_deref(),
        launcher_env.as_deref(),
    )
}

fn manifest_for_binary(
    binary_path: &Path,
    explicit_manifest: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(manifest) = explicit_manifest {
        return Ok(manifest.to_path_buf());
    }
    let parent = binary_path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .ok_or_else(|| {
            format!(
                "cannot resolve sibling {BUILD_MANIFEST_FILENAME} for {}",
                binary_path.display()
            )
        })?;
    Ok(parent.join(BUILD_MANIFEST_FILENAME))
}

fn locate_verified_binary(
    label: &str,
    configured_path: Option<&Path>,
    candidates: &[&str],
    config: &FilmStrikeLocatorConfig,
) -> Result<VerifiedBinary, String> {
    if let Some(path) = configured_path {
        let manifest = manifest_for_binary(path, config.manifest_path.as_deref())?;
        return verify_binary_against_manifest(path, &manifest);
    }

    let search_dirs = candidate_search_dirs(config);
    for dir in &search_dirs {
        for name in candidates {
            let candidate = dir.join(name);
            if candidate.is_file() {
                let manifest = manifest_for_binary(&candidate, config.manifest_path.as_deref())?;
                return verify_binary_against_manifest(&candidate, &manifest);
            }
        }
    }

    let searched: Vec<String> = search_dirs
        .iter()
        .map(|dir| dir.display().to_string())
        .collect();
    Err(format!(
        "could not locate {label} ({}) in [{}]",
        candidates.join(" or "),
        searched.join(", ")
    ))
}

/// Locates and SHA-256-verifies the FilmStrike desktop editor (`filmstrike.exe` or `clipstrike.exe`).
pub fn locate_editor(config: &FilmStrikeLocatorConfig) -> Result<VerifiedBinary, String> {
    locate_verified_binary(
        "FilmStrike desktop editor",
        config.editor_path.as_deref(),
        EDITOR_BINARY_CANDIDATES,
        config,
    )
}

/// Locates and SHA-256-verifies the headless FilmCraft CLI (`filmcraft-cli.exe`).
pub fn locate_cli(config: &FilmStrikeLocatorConfig) -> Result<VerifiedBinary, String> {
    locate_verified_binary(
        "FilmCraft CLI",
        config.cli_path.as_deref(),
        CLI_BINARY_CANDIDATES,
        config,
    )
}

/// Locates and SHA-256-verifies both FilmStrike desktop and `filmcraft-cli`.
pub fn locate_filmstrike(config: &FilmStrikeLocatorConfig) -> Result<LocatedFilmStrike, String> {
    let editor = locate_editor(config)?;
    let cli = locate_cli(config)?;
    Ok(LocatedFilmStrike { editor, cli })
}

/// Builds the FilmStrike desktop launch command with the project path as a
/// **plain positional argument** (NO `--open` flag — PROJECT.md §6.2).
pub fn build_launch_spec(editor_exe: &Path, project_path: &Path) -> Result<LaunchSpec, String> {
    if editor_exe.as_os_str().is_empty() {
        return Err("FilmStrike editor executable path is empty".into());
    }
    if project_path.as_os_str().is_empty() {
        return Err("FilmStrike project path is empty".into());
    }
    let project_text = project_path.to_string_lossy();
    if project_text.starts_with('-') {
        return Err(format!(
            "refusing flag-like project argument '{project_text}'"
        ));
    }
    let ext = project_path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase());
    if !matches!(ext.as_deref(), Some("fcproj" | "cstrike")) {
        return Err(format!(
            "FilmStrike project must have a .fcproj or .cstrike extension: {}",
            project_path.display()
        ));
    }
    Ok(LaunchSpec {
        program: editor_exe.to_path_buf(),
        args: vec![project_path.as_os_str().to_os_string()],
    })
}

/// Re-verifies the FilmStrike binary SHA-256 against `build-manifest.json` and
/// spawns FilmStrike desktop with the `.fcproj` path as a plain positional argument.
pub fn launch_filmstrike(editor: &VerifiedBinary, project_path: &Path) -> Result<Child, String> {
    if !project_path.is_file() {
        return Err(format!(
            "FilmStrike project file does not exist: {}",
            project_path.display()
        ));
    }
    let reverified = verify_binary_against_manifest(&editor.path, &editor.manifest_path)?;
    if reverified.sha256 != editor.sha256 {
        return Err("FilmStrike binary changed between locate and launch".into());
    }
    let spec = build_launch_spec(&reverified.path, project_path)?;
    Command::new(&spec.program)
        .args(&spec.args)
        .spawn()
        .map_err(|error| {
            format!(
                "failed to launch FilmStrike ({}): {error}",
                spec.program.display()
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn write_manifest(dir: &Path, entries: &[(&str, &str)]) -> PathBuf {
        let mut binaries = serde_json::Map::new();
        for (name, sha) in entries {
            binaries.insert((*name).to_string(), json!({ "sha256": sha }));
        }
        let manifest_path = dir.join(BUILD_MANIFEST_FILENAME);
        let payload = json!({
            "version": 1,
            "commit": "f34bf1353227a3108e7b9b11c1f3b1b417a82166",
            "binaries": binaries
        });
        fs::write(&manifest_path, serde_json::to_vec_pretty(&payload).unwrap()).unwrap();
        manifest_path
    }

    #[test]
    fn locates_configured_and_apps_dir_binaries_with_sha256_manifest_verification() {
        let dir = tempfile::tempdir().unwrap();
        let editor_name = EDITOR_BINARY_CANDIDATES[0];
        let cli_name = CLI_BINARY_CANDIDATES[0];
        let editor_path = dir.path().join(editor_name);
        let cli_path = dir.path().join(cli_name);
        fs::write(&editor_path, b"filmstrike-release-bytes").unwrap();
        fs::write(&cli_path, b"filmcraft-cli-release-bytes").unwrap();

        let editor_sha = sha256_file(&editor_path).unwrap();
        let cli_sha = sha256_file(&cli_path).unwrap();
        let manifest_path = write_manifest(
            dir.path(),
            &[(editor_name, &editor_sha), (cli_name, &cli_sha)],
        );

        let via_apps_dir = locate_filmstrike(&FilmStrikeLocatorConfig {
            apps_dir: Some(dir.path().to_path_buf()),
            ..FilmStrikeLocatorConfig::default()
        })
        .unwrap();
        assert_eq!(via_apps_dir.editor.path, editor_path);
        assert_eq!(via_apps_dir.editor.sha256, editor_sha);
        assert_eq!(via_apps_dir.cli.path, cli_path);
        assert_eq!(via_apps_dir.cli.sha256, cli_sha);
        assert_eq!(via_apps_dir.editor.manifest_path, manifest_path);
        assert_eq!(
            via_apps_dir.editor.manifest_commit.as_deref(),
            Some("f34bf1353227a3108e7b9b11c1f3b1b417a82166")
        );

        let via_configured = locate_filmstrike(&FilmStrikeLocatorConfig {
            editor_path: Some(editor_path.clone()),
            cli_path: Some(cli_path.clone()),
            ..FilmStrikeLocatorConfig::default()
        })
        .unwrap();
        assert_eq!(via_configured.editor.sha256, editor_sha);
        assert_eq!(via_configured.cli.sha256, cli_sha);
    }

    #[test]
    fn locates_clipstrike_fallback_name_when_manifest_lists_it() {
        let dir = tempfile::tempdir().unwrap();
        let fallback_name = EDITOR_BINARY_CANDIDATES[1];
        let fallback_path = dir.path().join(fallback_name);
        fs::write(&fallback_path, b"clipstrike-fallback-bytes").unwrap();
        let sha = sha256_file(&fallback_path).unwrap();
        write_manifest(dir.path(), &[(fallback_name, &sha)]);

        let located = locate_editor(&FilmStrikeLocatorConfig {
            apps_dir: Some(dir.path().to_path_buf()),
            ..FilmStrikeLocatorConfig::default()
        })
        .unwrap();
        assert_eq!(located.path, fallback_path);
        assert_eq!(located.sha256, sha);
    }

    #[test]
    fn rejects_mismatched_sha256_or_missing_manifest_entry_trap_t39() {
        let dir = tempfile::tempdir().unwrap();
        let editor_name = EDITOR_BINARY_CANDIDATES[0];
        let editor_path = dir.path().join(editor_name);
        fs::write(&editor_path, b"untrusted-official-filmcraft-0.21.1").unwrap();

        // Missing manifest fails closed.
        let missing = locate_editor(&FilmStrikeLocatorConfig {
            editor_path: Some(editor_path.clone()),
            ..FilmStrikeLocatorConfig::default()
        });
        assert!(missing.is_err());

        // Wrong SHA-256 fails closed even if version strings would match.
        let manifest_path = write_manifest(dir.path(), &[(editor_name, &"0".repeat(64))]);
        let mismatch = verify_binary_against_manifest(&editor_path, &manifest_path).unwrap_err();
        assert!(mismatch.contains("SHA-256 mismatch"));
        assert!(mismatch.contains("Trap T-39"));

        // Binary omitted from manifest fails closed.
        let cli_name = CLI_BINARY_CANDIDATES[0];
        let cli_path = dir.path().join(cli_name);
        fs::write(&cli_path, b"some-cli").unwrap();
        let unlisted = verify_binary_against_manifest(&cli_path, &manifest_path).unwrap_err();
        assert!(unlisted.contains("not listed"));
    }

    #[test]
    fn launch_spec_passes_plain_positional_fcproj_without_open_flag() {
        let editor = PathBuf::from("apps/filmstrike.exe");
        let project = PathBuf::from("assemblies/throw-1000042/project.fcproj");
        let spec = build_launch_spec(&editor, &project).unwrap();

        assert_eq!(spec.program, editor);
        assert_eq!(spec.args.len(), 1);
        assert_eq!(spec.args[0], project.as_os_str());
        assert!(
            !spec
                .args
                .iter()
                .any(|arg| arg.to_string_lossy().contains("--open")),
            "FilmStrike does not support --open (PROJECT.md §6.2)"
        );

        let flag_project = PathBuf::from("--open.fcproj");
        assert!(build_launch_spec(&editor, &flag_project).is_err());

        let wrong_ext = PathBuf::from("assemblies/throw-1000042/notes.txt");
        assert!(build_launch_spec(&editor, &wrong_ext).is_err());
    }

    #[test]
    fn locates_staged_filmstrike_subdirectory_under_apps_root() {
        let apps_root = tempfile::tempdir().unwrap();
        let staged_dir = apps_root.path().join("FilmStrike");
        fs::create_dir_all(&staged_dir).unwrap();

        let editor_name = EDITOR_BINARY_CANDIDATES[0];
        let cli_name = CLI_BINARY_CANDIDATES[0];
        let editor_path = staged_dir.join(editor_name);
        let cli_path = staged_dir.join(cli_name);
        fs::write(&editor_path, b"staged-filmstrike-desktop").unwrap();
        fs::write(&cli_path, b"staged-filmcraft-cli").unwrap();

        let editor_sha = sha256_file(&editor_path).unwrap();
        let cli_sha = sha256_file(&cli_path).unwrap();
        let manifest_path = write_manifest(
            &staged_dir,
            &[(editor_name, &editor_sha), (cli_name, &cli_sha)],
        );

        let located = locate_filmstrike(&FilmStrikeLocatorConfig {
            apps_dir: Some(apps_root.path().to_path_buf()),
            ..FilmStrikeLocatorConfig::default()
        })
        .unwrap();
        assert_eq!(located.editor.path, editor_path);
        assert_eq!(located.editor.sha256, editor_sha);
        assert_eq!(located.editor.manifest_path, manifest_path);
        assert_eq!(located.cli.path, cli_path);
        assert_eq!(located.cli.sha256, cli_sha);
    }

    #[test]
    fn candidate_search_dirs_probes_pwds_strike_apps_dir_and_filmstrike_subdirs() {
        let root = tempfile::tempdir().unwrap();
        let demo_apps = root.path().join("demo-apps");
        let pwds_apps = root.path().join("pwds-apps");
        let exe_dir = pwds_apps.join("DemoStrike");
        let direct_leaf = root.path().join("FilmStrike");

        let dirs = candidate_search_dirs_with_inputs(
            &FilmStrikeLocatorConfig {
                apps_dir: Some(direct_leaf.clone()),
                ..FilmStrikeLocatorConfig::default()
            },
            Some(&exe_dir),
            Some(&demo_apps.to_string_lossy()),
            Some(&pwds_apps.to_string_lossy()),
        );

        // Leaf folder named FilmStrike does not redundantly nest FilmStrike/FilmStrike.
        assert_eq!(dirs[0], direct_leaf);
        assert!(!dirs.contains(&direct_leaf.join("FilmStrike")));

        // Sibling executable folder probes <apps>/DemoStrike and <apps>/FilmStrike.
        assert!(dirs.contains(&exe_dir));
        assert!(dirs.contains(&pwds_apps.join("FilmStrike")));
        assert!(dirs.contains(&pwds_apps.join("ClipStrike")));

        // Both DEMOSTRIKE_APPS_DIR and PWDS_STRIKE_APPS_DIR expand root + FilmStrike subdir.
        assert!(dirs.contains(&demo_apps));
        assert!(dirs.contains(&demo_apps.join("FilmStrike")));
        assert!(dirs.contains(&pwds_apps));

        // Ordering: DEMOSTRIKE_APPS_DIR precedes PWDS_STRIKE_APPS_DIR root.
        let demo_pos = dirs.iter().position(|d| d == &demo_apps).unwrap();
        let pwds_pos = dirs.iter().position(|d| d == &pwds_apps).unwrap();
        assert!(demo_pos < pwds_pos);
    }
}
