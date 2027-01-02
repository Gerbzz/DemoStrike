// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-app-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-app-log-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-static-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-images-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-user-images-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-premier-rank-image-src.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/get-rank-image-src.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/windows-to-unix-path-separator.ts

//! Application, static asset, image, and rank resource path resolution helpers.

use super::super::os::TargetPlatform;
use std::env;
use std::path::{Path, PathBuf};

/// Resolves the current user's home directory using standard OS environment variables.
pub fn resolve_home_dir() -> PathBuf {
    if let Some(home) = env::var_os("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home);
    }
    if let Some(profile) = env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(profile);
    }
    if let (Some(drive), Some(path)) = (env::var_os("HOMEDRIVE"), env::var_os("HOMEPATH")) {
        let mut buf = PathBuf::from(drive);
        buf.push(path);
        return buf;
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Deterministic platform-parameterized port of `resolveAppFolderPath(isDev)`.
///
/// - On Windows/macOS: `<home>/.csdm` (or `.csdm-dev` in dev mode).
/// - On Linux: `$XDG_CONFIG_HOME/csdm[-dev]` if `XDG_CONFIG_HOME` is non-empty,
///   otherwise `<home>/.config/csdm[-dev]`.
pub fn resolve_app_folder_path(
    is_dev: bool,
    platform: TargetPlatform,
    home_dir: &Path,
    xdg_config_home: Option<&str>,
) -> PathBuf {
    if !platform.is_linux() {
        return home_dir.join(if is_dev { ".csdm-dev" } else { ".csdm" });
    }

    let folder_name = if is_dev { "csdm-dev" } else { "csdm" };
    if let Some(xdg) = xdg_config_home.filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join(folder_name);
    }

    home_dir.join(".config").join(folder_name)
}

/// Returns the application data folder for the current host platform.
pub fn get_app_folder_path(is_dev: bool) -> PathBuf {
    let home = resolve_home_dir();
    let xdg = env::var("XDG_CONFIG_HOME").ok();
    resolve_app_folder_path(is_dev, TargetPlatform::current(), &home, xdg.as_deref())
}

/// Returns `<app_folder>/logs`.
pub fn get_log_folder_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("logs")
}

/// Returns the `static` asset folder relative to an executable/module directory (`<base>/../static`).
pub fn get_static_folder_path_from(base_dir: &Path) -> PathBuf {
    base_dir
        .parent()
        .map(|parent| parent.join("static"))
        .unwrap_or_else(|| base_dir.join("static"))
}

/// Resolves the `static` folder using `CSDM_STATIC_DIR` if set, otherwise relative to the
/// current executable (or working directory).
pub fn get_static_folder_path() -> PathBuf {
    if let Some(dir) = env::var_os("CSDM_STATIC_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    if let Ok(exe) = env::current_exe()
        && let Some(dir) = exe.parent()
    {
        return get_static_folder_path_from(dir);
    }
    let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    get_static_folder_path_from(&cwd)
}

/// Returns `<static_folder>/images`.
pub fn get_images_folder_path(static_folder_path: &Path) -> PathBuf {
    static_folder_path.join("images")
}

/// Returns `<app_folder>/images`.
pub fn get_user_images_folder_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("images")
}

/// Computes the Premier rank color tier (`0..=6`) from a CS2 Premier rating.
pub fn get_premier_rank_tier(rank: u32) -> u32 {
    let remapped = ((rank as f64) / 1000.0 / 5.0).floor() as i64;
    remapped.clamp(0, 6) as u32
}

/// Returns the `file://` image URI for a CS2 Premier rank rating.
pub fn get_premier_rank_image_src(rank: u32, images_folder_path: &Path) -> String {
    let tier = get_premier_rank_tier(rank);
    let image_src = images_folder_path
        .join("ranks")
        .join("premier")
        .join(format!("tier-{tier}.png"));
    format!("file://{}", image_src.to_string_lossy())
}

/// Returns the `file://` image URI for a competitive rank identifier.
pub fn get_rank_image_src(rank: u32, images_folder_path: &Path) -> String {
    let image_src = images_folder_path
        .join("ranks")
        .join("competitive")
        .join(format!("{rank}.png"));
    format!("file://{}", image_src.to_string_lossy())
}

/// Replaces all Windows backslash separators (`\`) with Unix forward slashes (`/`).
pub fn windows_to_unix_path_separator(path: &str) -> String {
    path.replace('\\', "/")
}
