// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/video-config-file.ts

use crate::node::cs_demo::counter_strike::errors::CounterStrikeError;
use crate::node::cs_demo::counter_strike::plugins::get_cfg_folder_location;
use crate::node::cs_demo::types::{Game, Platform};
use crate::node::cs_demo::vdf::{parse_vdf, stringify_vdf, VdfObject};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Options for editing Counter-Strike video configuration files to enable fullscreen-windowed mode.
#[derive(Debug, Clone)]
pub struct EnableFullscreenWindowedOptions {
    pub game: Game,
    pub width: u32,
    pub height: u32,
    pub cfg_folder_path: Option<PathBuf>,
    pub app_folder_path: PathBuf,
    pub steam_folder_path: Option<PathBuf>,
    pub platform: Platform,
}

/// Applies fullscreen-windowed fields to a CS:GO VDF config object (`config` & `VideoConfig`).
pub fn patch_csgo_video_vdf(existing_content: Option<&str>, platform: Platform) -> Result<String, CounterStrikeError> {
    let mut root = match existing_content {
        Some(text) if !text.trim().is_empty() => parse_vdf(text)?,
        _ => VdfObject::new(),
    };

    for key in ["config", "VideoConfig"] {
        let section = root.ensure_object_mut(key);
        // On Linux, both fullscreen and nowindowborder need to be enabled.
        section.set_str("setting.fullscreen", if platform.is_linux() { "1" } else { "0" });
        section.set_str("setting.nowindowborder", "1");
    }

    Ok(stringify_vdf(&root, "\t"))
}

/// Applies fullscreen-windowed fields and resolution to a CS2 `cs2_video.txt` VDF document.
pub fn patch_cs2_video_vdf(
    base_content: &str,
    width: u32,
    height: u32,
) -> Result<String, CounterStrikeError> {
    let mut root = parse_vdf(base_content)?;
    let section = root.ensure_object_mut("video.cfg");
    section.set_str("setting.fullscreen", "0");
    section.set_str("setting.nowindowborder", "1");
    section.set_str("setting.coop_fullscreen", "1");
    section.set_str("setting.defaultres", width.to_string());
    section.set_str("setting.defaultresheight", height.to_string());
    Ok(stringify_vdf(&root, "\t"))
}

/// Recursively collects all files matching `file_name` inside `root_dir`.
fn find_files_named_recursive(root_dir: &Path, target_name: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(root_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            find_files_named_recursive(&path, target_name, out);
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case(target_name))
        {
            out.push(path);
        }
    }
}

/// Enables fullscreen-windowed mode for CS:GO by writing both `video.txt` and `videodefaults.txt`.
pub fn enable_fullscreen_windowed_for_csgo(
    options: &EnableFullscreenWindowedOptions,
) -> Result<(PathBuf, PathBuf), CounterStrikeError> {
    let cfg_folder = options
        .cfg_folder_path
        .clone()
        .unwrap_or_else(|| get_cfg_folder_location(&options.app_folder_path).join("cfg"));
    fs::create_dir_all(&cfg_folder)?;

    let video_config_file = cfg_folder.join("video.txt");
    let existing = if video_config_file.exists() {
        Some(fs::read_to_string(&video_config_file)?)
    } else {
        None
    };

    let text = patch_csgo_video_vdf(existing.as_deref(), options.platform)?;
    let defaults_config_file = cfg_folder.join("videodefaults.txt");
    fs::write(&video_config_file, &text)?;
    fs::write(&defaults_config_file, &text)?;

    Ok((video_config_file, defaults_config_file))
}

/// Enables fullscreen-windowed mode for CS2 by basing `cs2_video.txt` on the most recently
/// modified `cs2_video.txt` found inside the user's Steam folder.
pub fn enable_fullscreen_windowed_for_cs2(
    options: &EnableFullscreenWindowedOptions,
) -> Result<PathBuf, CounterStrikeError> {
    let Some(ref steam_folder) = options.steam_folder_path else {
        return Err(CounterStrikeError::CounterStrikeVideoConfigNotFound);
    };

    let root_steam_path = if options.platform.is_linux() {
        steam_folder
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| steam_folder.clone())
    } else {
        steam_folder.clone()
    };

    let mut video_files = Vec::new();
    find_files_named_recursive(&root_steam_path, "cs2_video.txt", &mut video_files);
    if video_files.is_empty() {
        return Err(CounterStrikeError::CounterStrikeVideoConfigNotFound);
    }

    // Sort by modification time, most recent first.
    video_files.sort_by(|a, b| {
        let ma = fs::metadata(a)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let mb = fs::metadata(b)
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        mb.cmp(&ma)
    });

    let most_recent = &video_files[0];
    let base_content = fs::read_to_string(most_recent)?;
    let text = patch_cs2_video_vdf(&base_content, options.width, options.height)?;

    let cfg_folder = options
        .cfg_folder_path
        .clone()
        .unwrap_or_else(|| get_cfg_folder_location(&options.app_folder_path).join("cfg"));
    fs::create_dir_all(&cfg_folder)?;

    let dest = cfg_folder.join("cs2_video.txt");
    fs::write(&dest, text)?;
    Ok(dest)
}

/// Dispatcher enabling fullscreen-windowed mode for either CS:GO or CS2.
pub fn enable_fullscreen_windowed(
    options: &EnableFullscreenWindowedOptions,
) -> Result<PathBuf, CounterStrikeError> {
    if options.game == Game::Csgo {
        let (video_path, _) = enable_fullscreen_windowed_for_csgo(options)?;
        Ok(video_path)
    } else {
        enable_fullscreen_windowed_for_cs2(options)
    }
}
