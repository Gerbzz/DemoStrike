// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/download-and-extract-virtual-dub.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/get-installed-virtual-dub-version.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/get-virtual-dub-executable-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/get-virtual-dub-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/get-virtual-dub-version-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/is-virtual-dub-installed.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/kill-virtual-dub-process.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/virtual-dub/virtual-dub-version.ts

//! VirtualDub location, installation, version tracking, and process termination helpers.

use super::super::filesystem::download_and_extract_zip_archive;
use super::super::os::{IS_X64, TargetPlatform, kill_processes_by_names};
use super::errors::VideoError;
use std::fs;
use std::path::{Path, PathBuf};

/// Pinned VirtualDub release version matching `VIRTUALDUB_VERSION`.
pub const VIRTUALDUB_VERSION: &str = "1.10.4";

/// Returns `<app_folder>/virtualdub`.
pub fn get_virtual_dub_folder_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("virtualdub")
}

/// Returns the architecture-specific VirtualDub executable filename (`Veedub64.exe` or `VirtualDub.exe`).
pub const fn virtual_dub_executable_name(is_x64: bool) -> &'static str {
    if is_x64 {
        "Veedub64.exe"
    } else {
        "VirtualDub.exe"
    }
}

/// Returns `<app_folder>/virtualdub/<Veedub64|VirtualDub>.exe`.
pub fn get_virtual_dub_executable_path(app_folder_path: &Path, is_x64: bool) -> PathBuf {
    get_virtual_dub_folder_path(app_folder_path).join(virtual_dub_executable_name(is_x64))
}

/// Returns `<app_folder>/virtualdub/version`.
pub fn get_virtual_dub_version_file_path(app_folder_path: &Path) -> PathBuf {
    get_virtual_dub_folder_path(app_folder_path).join("version")
}

/// Returns the installed VirtualDub version string when both the `version` marker file
/// and executable exist on disk.
pub fn get_installed_virtual_dub_version(app_folder_path: &Path, is_x64: bool) -> Option<String> {
    let version_file_path = get_virtual_dub_version_file_path(app_folder_path);
    let executable_path = get_virtual_dub_executable_path(app_folder_path, is_x64);
    if !version_file_path.exists() || !executable_path.exists() {
        return None;
    }
    fs::read_to_string(version_file_path).ok()
}

/// Returns `true` if VirtualDub is installed in `app_folder_path`.
pub fn is_virtual_dub_installed(app_folder_path: &Path, is_x64: bool) -> bool {
    get_installed_virtual_dub_version(app_folder_path, is_x64).is_some()
}

/// Returns the SourceForge ZIP download URL for VirtualDub `1.10.4`.
pub fn get_virtual_dub_download_url(is_x64: bool) -> String {
    let zip_filename = if is_x64 {
        format!("VirtualDub-{VIRTUALDUB_VERSION}-AMD64")
    } else {
        format!("VirtualDub-{VIRTUALDUB_VERSION}")
    };
    format!(
        "https://freefr.dl.sourceforge.net/project/virtualdub/virtualdub-win/1.10.4.35491/{zip_filename}.zip"
    )
}

/// Downloads, extracts, and records VirtualDub `1.10.4` into `<app_folder>/virtualdub` (Windows-only).
pub fn download_and_extract_virtual_dub(
    app_folder_path: &Path,
    platform: TargetPlatform,
    is_x64: bool,
) -> Result<String, VideoError> {
    if !platform.is_windows() {
        return Err(VideoError::UnsupportedPlatform(
            "VirtualDub is available only on Windows".to_string(),
        ));
    }

    let zip_url = get_virtual_dub_download_url(is_x64);
    let virtual_dub_folder_path = get_virtual_dub_folder_path(app_folder_path);
    download_and_extract_zip_archive(&zip_url, &virtual_dub_folder_path)?;

    let version_file_path = get_virtual_dub_version_file_path(app_folder_path);
    fs::write(version_file_path, VIRTUALDUB_VERSION)?;

    Ok(VIRTUALDUB_VERSION.to_string())
}

/// Terminates any running VirtualDub process matching the host architecture (`Veedub64.exe` / `VirtualDub.exe`).
pub fn kill_virtual_dub_process() -> bool {
    kill_processes_by_names(&[virtual_dub_executable_name(IS_X64)])
}
