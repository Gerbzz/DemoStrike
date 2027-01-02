// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/check-for-ffmpeg-update.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/execute-ffmpeg.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/fetch-last-ffmpeg-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/ffmpeg-location.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/get-ffmpeg-version-from-executable.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/get-installed-ffmpeg-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/install-ffmpeg.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/is-ffmpeg-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/is-ffmpeg-update-available.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/ffmpeg/kill-ffmpeg-process.ts

//! FFmpeg location, version parsing, installation plan, update check, and command execution.

use super::super::filesystem::{
    download_and_extract_xz_archive, download_and_extract_zip_archive, move_path,
};
use super::super::os::{TargetPlatform, kill_processes_by_names};
use super::super::types::{AbortSignal, FfmpegSettings, GitHubReleaseResponse, compare_versions};
use super::errors::VideoError;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Evermeet macOS FFmpeg release info endpoint.
pub const FFMPEG_EVERMEET_RELEASE_URL: &str = "https://evermeet.cx/ffmpeg/info/ffmpeg/release";

/// GitHub latest FFmpeg-Builds release endpoint (Windows & Linux).
pub const FFMPEG_GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/FFmpeg-Builds/FFmpeg-Builds/releases/tags/latest";

/// Evermeet API JSON payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvermeetResponse {
    pub version: String,
}

/// Parsed FFmpeg version or `"?"` sentinel matching `FfmpegVersion`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FfmpegVersion {
    Known(String),
    Unknown,
}

impl FfmpegVersion {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Known(v) => v.as_str(),
            Self::Unknown => "?",
        }
    }

    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }
}

impl fmt::Display for FfmpegVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Returns `<app_folder>/ffmpeg`.
pub fn get_default_ffmpeg_installation_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("ffmpeg")
}

/// Returns the default FFmpeg binary path for `platform`.
///
/// - macOS: `<app>/ffmpeg/ffmpeg`
/// - Windows: `<app>/ffmpeg/bin/ffmpeg.exe`
/// - Linux: `<app>/ffmpeg/bin/ffmpeg`
pub fn get_default_ffmpeg_executable_path(
    app_folder_path: &Path,
    platform: TargetPlatform,
) -> PathBuf {
    let ffmpeg_folder_path = get_default_ffmpeg_installation_path(app_folder_path);
    if platform.is_mac() {
        return ffmpeg_folder_path.join("ffmpeg");
    }
    ffmpeg_folder_path
        .join("bin")
        .join(if platform.is_windows() {
            "ffmpeg.exe"
        } else {
            "ffmpeg"
        })
}

/// Returns the configured custom FFmpeg executable path if enabled and non-empty,
/// otherwise the default installation executable path.
pub fn get_ffmpeg_executable_path(
    settings: &FfmpegSettings,
    app_folder_path: &Path,
    platform: TargetPlatform,
) -> PathBuf {
    if settings.custom_location_enabled && !settings.custom_executable_location.is_empty() {
        return PathBuf::from(&settings.custom_executable_location);
    }
    get_default_ffmpeg_executable_path(app_folder_path, platform)
}

/// Returns `true` if the configured FFmpeg executable exists on disk.
pub fn is_ffmpeg_installed(
    settings: &FfmpegSettings,
    app_folder_path: &Path,
    platform: TargetPlatform,
) -> bool {
    get_ffmpeg_executable_path(settings, app_folder_path, platform).exists()
}

/// Parses FFmpeg version strings from `ffmpeg -version` stdout.
///
/// Mirrors the exact regex in `get-ffmpeg-version-from-executable.ts`:
/// `ffmpeg version (?:n)?([0-9]+\.[0-9]+(?:\.[0-9]+)?|[0-9]{4}-[0-9]{2}-[0-9]{2}-git-[a-z0-9]+)(?:-[^-\s]+)?`
///
/// Supported examples:
/// - `"ffmpeg version n4.3.1-11-g2c887141b8-20211231 Copyright"` => `"4.3.1"`
/// - `"ffmpeg version n8.0-3-g08a81b090b-20250904 Copyright"` => `"8.0"`
/// - `"ffmpeg version 4.3.1 Copyright"` => `"4.3.1"`
/// - `"ffmpeg version 2025-05-05-git-f4e72eb5a3-full_build-www.gyan.dev"` => `"2025-05-05-git-f4e72eb5a3"`
pub fn parse_ffmpeg_version_from_stdout(stdout: &str) -> FfmpegVersion {
    const PREFIX: &str = "ffmpeg version ";
    let Some(start) = stdout.find(PREFIX) else {
        return FfmpegVersion::Unknown;
    };
    let rest = &stdout[start + PREFIX.len()..];
    let rest = rest.strip_prefix('n').unwrap_or(rest);

    // Pattern 1: YYYY-MM-DD-git-[a-z0-9]+
    if let Some(git_ver) = parse_git_date_version(rest) {
        return FfmpegVersion::Known(git_ver.to_string());
    }

    // Pattern 2: [0-9]+\.[0-9]+(?:\.[0-9]+)?
    if let Some(semver) = parse_numeric_ffmpeg_version(rest) {
        return FfmpegVersion::Known(semver.to_string());
    }

    FfmpegVersion::Unknown
}

fn parse_git_date_version(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    if bytes.len() < 16 {
        return None;
    }
    let is_digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    if !is_digits(0..4)
        || bytes[4] != b'-'
        || !is_digits(5..7)
        || bytes[7] != b'-'
        || !is_digits(8..10)
        || &bytes[10..15] != b"-git-"
    {
        return None;
    }
    let mut end = 15;
    while end < bytes.len()
        && (bytes[end].is_ascii_lowercase() || bytes[end].is_ascii_digit())
    {
        end += 1;
    }
    if end > 15 { Some(&s[..end]) } else { None }
}

fn parse_numeric_ffmpeg_version(s: &str) -> Option<&str> {
    let bytes = s.as_bytes();
    let mut pos = 0usize;
    let start_major = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == start_major || pos >= bytes.len() || bytes[pos] != b'.' {
        return None;
    }
    pos += 1; // consume '.'
    let start_minor = pos;
    while pos < bytes.len() && bytes[pos].is_ascii_digit() {
        pos += 1;
    }
    if pos == start_minor {
        return None;
    }
    if pos < bytes.len() && bytes[pos] == b'.' {
        let dot_pos = pos;
        pos += 1;
        let start_patch = pos;
        while pos < bytes.len() && bytes[pos].is_ascii_digit() {
            pos += 1;
        }
        if pos == start_patch {
            pos = dot_pos;
        }
    }
    Some(&s[..pos])
}

/// Runs `<executablePath> -version` and extracts the FFmpeg version string.
pub fn get_ffmpeg_version_from_executable(
    executable_path: &Path,
) -> Result<FfmpegVersion, VideoError> {
    let mut cmd = Command::new(executable_path);
    cmd.arg("-version");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .map_err(|_| VideoError::InvalidFfmpegExecutable)?;
    if !output.status.success() {
        return Err(VideoError::InvalidFfmpegExecutable);
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(parse_ffmpeg_version_from_stdout(&stdout))
}

/// Returns the installed FFmpeg version, or `None` if missing or invalid.
pub fn get_installed_ffmpeg_version(
    settings: &FfmpegSettings,
    app_folder_path: &Path,
    platform: TargetPlatform,
) -> Result<Option<FfmpegVersion>, VideoError> {
    let executable_path = get_ffmpeg_executable_path(settings, app_folder_path, platform);
    if !executable_path.exists() {
        return Ok(None);
    }
    match get_ffmpeg_version_from_executable(&executable_path) {
        Ok(version) => Ok(Some(version)),
        Err(VideoError::InvalidFfmpegExecutable) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Extracts the highest FFmpeg version from a GitHub FFmpeg-Builds release asset list.
///
/// Mirrors `findVersionFromGitHubRelease`:
/// - Windows: `ffmpeg-n*-latest-win64-gpl-<major.minor[.patch]>.zip`
/// - Linux: `ffmpeg-n*-latest-linux64-gpl-<major.minor[.patch]>.tar.xz`
pub fn find_ffmpeg_version_from_github_release(
    release: &GitHubReleaseResponse,
    platform: TargetPlatform,
) -> Result<String, VideoError> {
    let (marker, ext) = if platform.is_windows() {
        ("-latest-win64-gpl-", ".zip")
    } else {
        ("-latest-linux64-gpl-", ".tar.xz")
    };

    let mut versions_found: Vec<String> = Vec::new();
    for asset in &release.assets {
        if !asset.name.starts_with("ffmpeg-n") || !asset.name.ends_with(ext) {
            continue;
        }
        if let Some(marker_pos) = asset.name.find(marker) {
            let ver_start = marker_pos + marker.len();
            let ver_end = asset.name.len() - ext.len();
            if ver_start < ver_end {
                let candidate = &asset.name[ver_start..ver_end];
                if is_simple_semver(candidate) {
                    versions_found.push(candidate.to_string());
                }
            }
        }
    }

    if versions_found.is_empty() {
        return Err(VideoError::External("FFMpeg version not found".to_string()));
    }

    versions_found.sort_by(|a, b| compare_versions(b, a).cmp(&0));
    Ok(versions_found.remove(0))
}

fn is_simple_semver(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    (parts.len() == 2 || parts.len() == 3)
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Fetches the latest FFmpeg version string via `curl` for `platform`.
pub fn fetch_last_ffmpeg_version(platform: TargetPlatform) -> Result<String, VideoError> {
    let url = if platform.is_mac() {
        FFMPEG_EVERMEET_RELEASE_URL
    } else {
        FFMPEG_GITHUB_LATEST_RELEASE_URL
    };

    let output = Command::new("curl")
        .args(["-fsSL", url])
        .output()
        .map_err(|err| VideoError::External(err.to_string()))?;
    if !output.status.success() {
        return Err(VideoError::External(format!(
            "Failed to fetch latest FFmpeg version from {url}"
        )));
    }

    if platform.is_mac() {
        let resp: EvermeetResponse = serde_json::from_slice(&output.stdout)
            .map_err(|err| VideoError::External(err.to_string()))?;
        Ok(resp.version)
    } else {
        let release: GitHubReleaseResponse = serde_json::from_slice(&output.stdout)
            .map_err(|err| VideoError::External(err.to_string()))?;
        find_ffmpeg_version_from_github_release(&release, platform)
    }
}

/// Evaluates whether a newer FFmpeg version is available.
///
/// Mirrors `checkForFfmpegUpdate`: skips update checks when `custom_location_enabled` is `true`
/// or the update timestamp has not expired yet.
pub fn check_for_ffmpeg_update<F, U>(
    current_version: &str,
    settings: &FfmpegSettings,
    is_timestamp_expired: bool,
    fetch_latest: F,
    mut on_timestamp_updated: U,
) -> bool
where
    F: FnOnce() -> Result<String, VideoError>,
    U: FnMut(),
{
    if settings.custom_location_enabled || !is_timestamp_expired {
        return false;
    }
    let Ok(last_version) = fetch_latest() else {
        return false;
    };
    on_timestamp_updated();
    compare_versions(&last_version, current_version) > 0
}

/// Mirrors `isFfmpegUpdateAvailable`: returns `false` when FFmpeg is uninstalled or version is `"?"`.
pub fn is_ffmpeg_update_available<F, U>(
    installed_version: Option<&FfmpegVersion>,
    settings: &FfmpegSettings,
    is_timestamp_expired: bool,
    fetch_latest: F,
    on_timestamp_updated: U,
) -> bool
where
    F: FnOnce() -> Result<String, VideoError>,
    U: FnMut(),
{
    let Some(FfmpegVersion::Known(ver)) = installed_version else {
        return false;
    };
    check_for_ffmpeg_update(
        ver,
        settings,
        is_timestamp_expired,
        fetch_latest,
        on_timestamp_updated,
    )
}

/// Returns the platform archive base name for FFmpeg version `version`.
pub fn get_ffmpeg_archive_name(version: &str, platform: TargetPlatform) -> String {
    match platform {
        TargetPlatform::Windows => format!("ffmpeg-n{version}-latest-win64-gpl-{version}"),
        TargetPlatform::MacOs => format!("ffmpeg-{version}"),
        TargetPlatform::Linux => format!("ffmpeg-n{version}-latest-linux64-gpl-{version}"),
    }
}

/// Returns the download URL for an FFmpeg archive name on `platform`.
pub fn get_ffmpeg_archive_url(archive_name: &str, platform: TargetPlatform) -> String {
    match platform {
        TargetPlatform::MacOs => format!("https://evermeet.cx/ffmpeg/{archive_name}.zip"),
        TargetPlatform::Windows => format!(
            "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest/{archive_name}.zip"
        ),
        TargetPlatform::Linux => format!(
            "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/latest/{archive_name}.tar.xz"
        ),
    }
}

/// Resolved download and extraction plan for `install_ffmpeg`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FfmpegInstallPlan {
    pub archive_name: String,
    pub archive_url: String,
    pub ffmpeg_folder_path: PathBuf,
    pub extract_archive_path: PathBuf,
    pub is_xz_archive: bool,
    pub version_without_date: String,
}

/// Builds the deterministic installation plan matching `installFfmpeg`.
pub fn build_install_ffmpeg_plan(
    last_version: &str,
    app_folder_path: &Path,
    platform: TargetPlatform,
) -> FfmpegInstallPlan {
    let archive_name = get_ffmpeg_archive_name(last_version, platform);
    let archive_url = get_ffmpeg_archive_url(&archive_name, platform);
    let ffmpeg_folder_path = get_default_ffmpeg_installation_path(app_folder_path);
    let extract_archive_path = if platform.is_windows() {
        app_folder_path.to_path_buf()
    } else {
        ffmpeg_folder_path.clone()
    };
    let version_without_date = last_version
        .split('-')
        .next()
        .unwrap_or(last_version)
        .to_string();

    FfmpegInstallPlan {
        archive_name,
        archive_url,
        ffmpeg_folder_path,
        extract_archive_path,
        is_xz_archive: platform.is_linux(),
        version_without_date,
    }
}

/// Downloads, extracts, and finalizes FFmpeg installation for the current platform.
pub fn install_ffmpeg(app_folder_path: &Path) -> Result<String, VideoError> {
    let platform = TargetPlatform::current();
    let last_version = fetch_last_ffmpeg_version(platform)?;
    let plan = build_install_ffmpeg_plan(&last_version, app_folder_path, platform);

    if plan.is_xz_archive {
        download_and_extract_xz_archive(
            &plan.archive_url,
            &plan.extract_archive_path,
            app_folder_path,
        )?;
    } else {
        download_and_extract_zip_archive(&plan.archive_url, &plan.extract_archive_path)?;
    }

    if platform.is_windows() {
        move_path(
            &plan.extract_archive_path.join(&plan.archive_name),
            &plan.ffmpeg_folder_path,
            true,
        )?;
    } else {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let exe = get_default_ffmpeg_executable_path(app_folder_path, platform);
            let mut perms = std::fs::metadata(&exe)?.permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&exe, perms)?;
        }
    }

    Ok(plan.version_without_date)
}

/// Formats the exact shell command string matching `executeFfmpeg`:
/// `"<ffmpegExecutablePath>" <arg1> <arg2> ...`
pub fn build_ffmpeg_command_line(ffmpeg_executable_path: &Path, args: &[String]) -> String {
    format!(
        "\"{}\" {}",
        ffmpeg_executable_path.to_string_lossy(),
        args.join(" ")
    )
}

/// Tokenizes a shell-style argument list (splitting unquoted whitespace while preserving
/// quoted segments) so `execute_ffmpeg` can pass clean argv elements to `std::process::Command`.
pub fn split_ffmpeg_args_to_argv(args: &[String]) -> Vec<String> {
    let mut argv = Vec::new();
    for raw in args {
        let mut current = String::new();
        let mut in_quotes = false;
        let mut quote_char = '\0';
        for ch in raw.chars() {
            if in_quotes {
                if ch == quote_char {
                    in_quotes = false;
                } else {
                    current.push(ch);
                }
            } else if ch == '"' || ch == '\'' {
                in_quotes = true;
                quote_char = ch;
            } else if ch.is_whitespace() {
                if !current.is_empty() {
                    argv.push(std::mem::take(&mut current));
                }
            } else {
                current.push(ch);
            }
        }
        if !current.is_empty() {
            argv.push(current);
        }
    }
    argv
}

/// Executes FFmpeg with `args`, honoring `signal` cancellation and capturing combined stdout/stderr.
pub fn execute_ffmpeg(
    ffmpeg_executable_path: &Path,
    args: &[String],
    signal: &AbortSignal,
) -> Result<String, VideoError> {
    if signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    let argv = split_ffmpeg_args_to_argv(args);
    let mut cmd = Command::new(ffmpeg_executable_path);
    cmd.args(&argv);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd
        .output()
        .map_err(|err| VideoError::ffmpeg_error(err.to_string()))?;

    if signal.is_aborted() {
        return Err(VideoError::Aborted);
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (false, false) => format!("{stdout}\n{stderr}"),
        (false, true) => stdout.into_owned(),
        (true, false) => stderr.into_owned(),
        (true, true) => String::new(),
    };

    if output.status.success() {
        Ok(combined)
    } else {
        Err(VideoError::ffmpeg_error(combined))
    }
}

/// Returns the FFmpeg process name for `platform` (`ffmpeg.exe` on Windows, `ffmpeg` on Unix).
pub const fn ffmpeg_process_name(platform: TargetPlatform) -> &'static str {
    if platform.is_windows() {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    }
}

/// Terminates any running FFmpeg process on the current platform.
pub fn kill_ffmpeg_process() -> bool {
    let name = ffmpeg_process_name(TargetPlatform::current());
    kill_processes_by_names(&[name])
}
