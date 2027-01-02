// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/check-for-hlae-update.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/download-hlae.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/fetch-last-hlae-release.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/get-hlae-version-from-executable.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/get-installed-hlae-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/hlae-location.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/install-hlae.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/is-hlae-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/is-hlae-update-available.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/hlae/kill-hlae-process.ts

//! HLAE installation paths, version extraction, GitHub release updates, and process helpers.

use super::super::filesystem::download_and_extract_zip_archive;
use super::super::os::{TargetPlatform, get_windows_exe_version, kill_processes_by_names};
use super::super::types::{DisplayMode, Game, GitHubReleaseResponse, HlaeSettings, compare_versions};
use super::errors::VideoError;
use std::path::{Path, PathBuf};
use std::process::Command;

/// GitHub latest release API URL for `advancedfx/advancedfx` (HLAE).
pub const HLAE_GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/advancedfx/advancedfx/releases/latest";

/// User-Agent header sent when querying the HLAE GitHub release API.
pub const HLAE_USER_AGENT: &str = "CS:DM";

/// Minimum interval between HLAE update checks (30 minutes in milliseconds).
pub const HLAE_UPDATE_CHECK_INTERVAL_MS: u64 = 30 * 60 * 1000;

/// Process name of the HLAE executable.
pub const HLAE_PROCESS_NAME: &str = "hlae.exe";

/// Returns `<app_folder>/hlae`.
pub fn get_default_hlae_installation_folder_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("hlae")
}

/// Returns the configured HLAE folder path (parent of custom executable when enabled).
pub fn get_hlae_folder_path(settings: &HlaeSettings, app_folder_path: &Path) -> PathBuf {
    if settings.custom_location_enabled && !settings.custom_executable_location.is_empty() {
        let custom = Path::new(&settings.custom_executable_location);
        if let Some(parent) = custom.parent()
            && !parent.as_os_str().is_empty()
        {
            return parent.to_path_buf();
        }
    }
    get_default_hlae_installation_folder_path(app_folder_path)
}

/// Returns `<app_folder>/hlae/hlae.exe`.
pub fn get_default_hlae_executable_path(app_folder_path: &Path) -> PathBuf {
    get_default_hlae_installation_folder_path(app_folder_path).join(HLAE_PROCESS_NAME)
}

/// Returns `<hlae_folder>/hlae.exe`.
pub fn get_hlae_executable_path(settings: &HlaeSettings, app_folder_path: &Path) -> PathBuf {
    get_hlae_folder_path(settings, app_folder_path).join(HLAE_PROCESS_NAME)
}

/// Returns the HLAE executable path if it exists on disk, or `VideoError::HlaeNotInstalled`.
pub fn get_hlae_executable_path_or_throw(
    settings: &HlaeSettings,
    app_folder_path: &Path,
) -> Result<PathBuf, VideoError> {
    let executable_path = get_hlae_executable_path(settings, app_folder_path);
    if !executable_path.exists() {
        return Err(VideoError::HlaeNotInstalled);
    }
    Ok(executable_path)
}

/// Returns `true` if the resolved HLAE executable exists on disk.
pub fn is_hlae_installed(settings: &HlaeSettings, app_folder_path: &Path) -> bool {
    get_hlae_executable_path(settings, app_folder_path).exists()
}

/// Validates that `executable_path` points to `hlae.exe` (case-insensitive filename match).
pub fn is_valid_hlae_executable_path(executable_path: &Path) -> bool {
    executable_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case("hlae.exe"))
}

/// Trims a 4-part Windows version (`x.x.x.x`) down to GitHub release format (`x.x.x`).
pub fn trim_hlae_version_to_release_semver(version: &str) -> String {
    version.split('.').take(3).collect::<Vec<_>>().join(".")
}

/// Reads the HLAE executable's embedded PE version resource and trims it to `x.x.x`.
pub fn get_hlae_version_from_executable(executable_path: &Path) -> Result<String, VideoError> {
    if !is_valid_hlae_executable_path(executable_path) {
        return Err(VideoError::InvalidHlaeExecutable);
    }
    let version = get_windows_exe_version(executable_path)?;
    Ok(trim_hlae_version_to_release_semver(&version))
}

/// Returns the installed HLAE version, or `None` when not installed or invalid executable.
pub fn get_installed_hlae_version(
    settings: &HlaeSettings,
    app_folder_path: &Path,
) -> Result<Option<String>, VideoError> {
    let executable_path = get_hlae_executable_path(settings, app_folder_path);
    if !executable_path.exists() {
        return Ok(None);
    }
    match get_hlae_version_from_executable(&executable_path) {
        Ok(version) => Ok(Some(version)),
        Err(VideoError::InvalidHlaeExecutable) => Ok(None),
        Err(err) => Err(err),
    }
}

/// Extracts the HLAE version string from a GitHub release `tag_name` (stripping leading `v`).
pub fn extract_hlae_release_version(release: &GitHubReleaseResponse) -> String {
    release
        .tag_name
        .strip_prefix('v')
        .or_else(|| release.tag_name.get(1..))
        .unwrap_or(&release.tag_name)
        .to_string()
}

/// Fetches the latest HLAE release metadata from GitHub.
pub fn fetch_last_hlae_release() -> Result<GitHubReleaseResponse, VideoError> {
    let output = Command::new("curl")
        .args([
            "-fsSL",
            "-H",
            &format!("User-Agent: {HLAE_USER_AGENT}"),
            HLAE_GITHUB_LATEST_RELEASE_URL,
        ])
        .output()
        .map_err(|err| VideoError::External(err.to_string()))?;

    if !output.status.success() {
        return Err(VideoError::External(format!(
            "Failed to fetch the latest HLAE release, exit code: {:?}",
            output.status.code()
        )));
    }

    serde_json::from_slice(&output.stdout).map_err(|err| VideoError::External(err.to_string()))
}

/// Extracts the first download URL and semver from an HLAE GitHub release.
pub fn resolve_hlae_download_asset(
    release: &GitHubReleaseResponse,
) -> Result<(String, String), VideoError> {
    let asset = release
        .assets
        .first()
        .ok_or_else(|| VideoError::External("Unable to retrieve HLAE release from GitHub".into()))?;
    let version = extract_hlae_release_version(release);
    Ok((asset.browser_download_url.clone(), version))
}

/// Downloads and extracts the latest HLAE zip archive into `installation_folder_path`.
pub fn download_hlae(installation_folder_path: &Path) -> Result<String, VideoError> {
    let last_release = fetch_last_hlae_release().map_err(|err| {
        VideoError::External(format!("An error occurred while contacting GitHub: {err}"))
    })?;
    let (zip_url, version) = resolve_hlae_download_asset(&last_release)?;
    download_and_extract_zip_archive(&zip_url, installation_folder_path).map_err(|err| {
        VideoError::External(format!(
            "An error occurred while downloading zip archive: {err}"
        ))
    })?;
    Ok(version)
}

/// Installs HLAE into the default app folder (Windows-only).
pub fn install_hlae(app_folder_path: &Path, platform: TargetPlatform) -> Result<String, VideoError> {
    if !platform.is_windows() {
        return Err(VideoError::UnsupportedPlatform(
            "HLAE is available only on Windows".to_string(),
        ));
    }
    let installation_folder_path = get_default_hlae_installation_folder_path(app_folder_path);
    download_hlae(&installation_folder_path)
}

/// Checks whether a newer HLAE release exists when the 30-minute timestamp has expired.
pub fn check_for_hlae_update<F, U>(
    current_version: &str,
    is_timestamp_expired: bool,
    fetch_release: F,
    mut on_timestamp_updated: U,
) -> bool
where
    F: FnOnce() -> Result<GitHubReleaseResponse, VideoError>,
    U: FnMut(),
{
    if !is_timestamp_expired {
        return false;
    }
    let Ok(last_release) = fetch_release() else {
        return false;
    };
    let last_version = extract_hlae_release_version(&last_release);
    on_timestamp_updated();
    compare_versions(&last_version, current_version) > 0
}

/// Mirrors `isHlaeUpdateAvailable`.
pub fn is_hlae_update_available<F, U>(
    installed_version: Option<&str>,
    is_timestamp_expired: bool,
    fetch_release: F,
    on_timestamp_updated: U,
) -> bool
where
    F: FnOnce() -> Result<GitHubReleaseResponse, VideoError>,
    U: FnMut(),
{
    let Some(current_version) = installed_version else {
        return false;
    };
    check_for_hlae_update(
        current_version,
        is_timestamp_expired,
        fetch_release,
        on_timestamp_updated,
    )
}

/// Terminates any running `hlae.exe` process.
pub fn kill_hlae_process() -> bool {
    kill_processes_by_names(&[HLAE_PROCESS_NAME])
}

/// Formats the `ffmpeg/ffmpeg.ini` content HLAE reads to locate FFmpeg.
pub fn build_hlae_ffmpeg_ini_content(ffmpeg_executable_path: &Path) -> String {
    format!("[Ffmpeg]\nPath={}", ffmpeg_executable_path.to_string_lossy())
}

/// Parameters for building a full HLAE launch command line for CS:GO or CS2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HlaeLaunchCommandOptions {
    pub hlae_executable_path: PathBuf,
    pub cs_executable_path: PathBuf,
    pub game: Game,
    pub demo_path: Option<String>,
    pub display_mode: DisplayMode,
    pub width: u32,
    pub height: u32,
    pub additional_launch_parameters: Vec<String>,
    pub user_launch_parameters: String,
    pub hlae_parameters: Option<String>,
}

/// Builds the exact HLAE command line string (`-noGui -autoStart -noConfig -afxDisableSteamStorage`
/// plus `-csgoLauncher` for CS:GO or `-customLoader` + `AfxHookSource2.dll` for CS2).
pub fn build_hlae_launch_command(options: &HlaeLaunchCommandOptions) -> String {
    let mut launch_params = vec!["-insecure".to_string(), "-novid".to_string()];
    if let Some(demo_path) = &options.demo_path {
        launch_params.push("+playdemo".to_string());
        launch_params.push(format!("\\\"{demo_path}\\\""));
    }
    launch_params.extend(options.additional_launch_parameters.iter().cloned());

    if options.display_mode != DisplayMode::FullscreenWindowed {
        launch_params.push("-width".to_string());
        launch_params.push(options.width.to_string());
        launch_params.push("-height".to_string());
        launch_params.push(options.height.to_string());
    }

    match options.display_mode {
        DisplayMode::Fullscreen => launch_params.push("-fullscreen".to_string()),
        DisplayMode::FullscreenWindowed => {}
        DisplayMode::Windowed => launch_params.push("-sw".to_string()),
    }

    if !options.user_launch_parameters.is_empty() {
        launch_params.push(options.user_launch_parameters.clone());
    }

    let mut hlae_params = vec![
        "-noGui".to_string(),
        "-autoStart".to_string(),
        "-noConfig".to_string(),
        "-afxDisableSteamStorage".to_string(),
    ];

    if options.game == Game::Csgo {
        hlae_params.push("-csgoLauncher".to_string());
        hlae_params.push(format!(
            "-csgoExe \"{}\"",
            options.cs_executable_path.to_string_lossy()
        ));
        hlae_params.push(format!(
            "-customLaunchOptions \"{}\"",
            launch_params.join(" ")
        ));
    } else {
        let hook_dll = options
            .hlae_executable_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("x64")
            .join("AfxHookSource2.dll");
        hlae_params.push("-customLoader".to_string());
        hlae_params.push(format!("-hookDllPath \"{}\"", hook_dll.to_string_lossy()));
        hlae_params.push(format!(
            "-programPath \"{}\"",
            options.cs_executable_path.to_string_lossy()
        ));
        hlae_params.push(format!("-cmdLine \"{}\"", launch_params.join(" ")));
    }

    if let Some(extra) = options.hlae_parameters.as_deref()
        && !extra.is_empty()
    {
        hlae_params.push(extra.to_string());
    }

    format!(
        "\"{}\" {}",
        options.hlae_executable_path.to_string_lossy(),
        hlae_params.join(" ")
    )
}
