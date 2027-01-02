//! Port of `src/ui/settings/playback/` (27 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction, SettingsCategory, SettingsOverlayState};
use super::shared::{parse_game_height, parse_game_width};
use super::types::{
    Cs2PluginVersion, DisplayMode, Platform, PlaybackSettings, SelectOption, Settings,
    SettingsError,
};

/// Minimum playback delay in seconds matching upstream `WatchBeforeKillDelay`.
pub const MIN_DELAY_SECONDS: i32 = 0;
/// Maximum playback delay in seconds matching upstream `WatchBeforeKillDelay`.
pub const MAX_DELAY_SECONDS: i32 = 30;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/use-playback-settings.ts
/// Resolved playback settings with upstream `?? false` / `?? ""` defaults.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedPlaybackSettings {
    pub playback: PlaybackSettings,
    pub custom_cs2_location_enabled: bool,
    pub cs2_executable_path: String,
    pub custom_csgo_location_enabled: bool,
    pub csgo_executable_path: String,
}

pub fn use_playback_settings(settings: &Settings) -> ResolvedPlaybackSettings {
    let p = &settings.playback;
    ResolvedPlaybackSettings {
        playback: p.clone(),
        custom_cs2_location_enabled: p.custom_cs2_location_enabled.unwrap_or(false),
        cs2_executable_path: p.cs2_executable_path.clone().unwrap_or_default(),
        custom_csgo_location_enabled: p.custom_csgo_location_enabled.unwrap_or(false),
        csgo_executable_path: p.csgo_executable_path.clone().unwrap_or_default(),
    }
}

pub fn update_playback_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "playback": partial }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-highlights-warning.tsx
pub const CS2_HIGHLIGHTS_WARNING: &str =
    "CS2 doesn't have a built-in highlights/lowlights algorithm yet. The custom algorithm is always used for CS2 demos.";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/executable-location.tsx
/// Validates a selected executable path against an optional expected basename.
pub fn validate_executable_path(path: &str, expected_executable_name: Option<&str>) -> bool {
    if path.is_empty() {
        return false;
    }
    let Some(expected) = expected_executable_name else {
        return true;
    };
    let basename = path.rsplit(['/', '\\']).next().unwrap_or(path);
    basename == expected
}

/// View model describing button states and transitions for an executable location row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExecutableLocationModel {
    pub custom_location_enabled: bool,
    pub executable_path: String,
    pub expected_executable_name: Option<String>,
    pub reveal_disabled: bool,
    pub change_disabled: bool,
    pub reset_disabled: bool,
}

impl ExecutableLocationModel {
    pub fn new(
        custom_location_enabled: bool,
        executable_path: impl Into<String>,
        expected_executable_name: Option<&str>,
    ) -> Self {
        let executable_path = executable_path.into();
        let is_empty = executable_path.is_empty();
        Self {
            custom_location_enabled,
            reveal_disabled: is_empty,
            change_disabled: is_empty,
            reset_disabled: is_empty && !custom_location_enabled,
            executable_path,
            expected_executable_name: expected_executable_name.map(str::to_string),
        }
    }

    pub fn checkbox_update(
        &self,
        should_enable: bool,
        picked_path: Option<&str>,
    ) -> Option<(Option<bool>, Option<String>)> {
        if should_enable {
            if !self.executable_path.is_empty() {
                Some((Some(true), Some(self.executable_path.clone())))
            } else if let Some(path) = picked_path
                && validate_executable_path(path, self.expected_executable_name.as_deref())
            {
                Some((Some(true), Some(path.to_string())))
            } else {
                None
            }
        } else {
            Some((Some(false), None))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-location.tsx
pub fn cs2_location_model(settings: &Settings, platform: Platform) -> ExecutableLocationModel {
    let resolved = use_playback_settings(settings);
    ExecutableLocationModel::new(
        resolved.custom_cs2_location_enabled,
        resolved.cs2_executable_path,
        Some(platform.expected_cs2_executable()),
    )
}

pub fn update_cs2_location(
    settings: &Settings,
    is_enabled: Option<bool>,
    executable_path: Option<&str>,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let mut obj = serde_json::Map::new();
    if let Some(enabled) = is_enabled {
        obj.insert("customCs2LocationEnabled".to_string(), json!(enabled));
    }
    if let Some(path) = executable_path {
        obj.insert("cs2ExecutablePath".to_string(), json!(path));
    }
    update_playback_settings(settings, &serde_json::Value::Object(obj))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/csgo-location.tsx
pub fn csgo_location_model(settings: &Settings, platform: Platform) -> ExecutableLocationModel {
    let resolved = use_playback_settings(settings);
    ExecutableLocationModel::new(
        resolved.custom_csgo_location_enabled,
        resolved.csgo_executable_path,
        Some(platform.expected_csgo_executable()),
    )
}

pub fn update_csgo_location(
    settings: &Settings,
    is_enabled: Option<bool>,
    executable_path: Option<&str>,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let mut obj = serde_json::Map::new();
    if let Some(enabled) = is_enabled {
        obj.insert("customCsgoLocationEnabled".to_string(), json!(enabled));
    }
    if let Some(path) = executable_path {
        obj.insert("csgoExecutablePath".to_string(), json!(path));
    }
    update_playback_settings(settings, &serde_json::Value::Object(obj))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/steam-runtime-script-location.tsx
pub fn steam_runtime_script_location_model(settings: &Settings) -> ExecutableLocationModel {
    ExecutableLocationModel::new(
        settings.playback.custom_cs2_steam_runtime_script_location_enabled,
        settings.playback.cs2_steam_runtime_script_path.clone(),
        None,
    )
}

pub fn update_steam_runtime_script_location(
    settings: &Settings,
    is_enabled: Option<bool>,
    executable_path: Option<&str>,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let mut obj = serde_json::Map::new();
    if let Some(enabled) = is_enabled {
        obj.insert("customCs2SteamRuntimeScriptLocationEnabled".to_string(), json!(enabled));
    }
    if let Some(path) = executable_path {
        obj.insert("cs2SteamRuntimeScriptPath".to_string(), json!(path));
    }
    update_playback_settings(settings, &serde_json::Value::Object(obj))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/cs2-plugin-select.tsx
pub fn cs2_plugin_version_options() -> Vec<SelectOption<Cs2PluginVersion>> {
    Cs2PluginVersion::ALL
        .iter()
        .map(|&version| SelectOption {
            value: version,
            label: version.label().to_string(),
        })
        .collect()
}

pub fn cs2_plugin_warning(version: Cs2PluginVersion, platform: Platform) -> (String, Option<&'static str>) {
    let primary = match version {
        Cs2PluginVersion::V14030 => {
            "You selected a version compatible with CS2 from the Limited Test up to the 'Armory' update (2024-10-03)."
        }
        Cs2PluginVersion::V14088 => {
            "You selected a version compatible with CS2 from the 'Armory' update (2024-10-03) up to the 'Animation' update released on 2025-07-28. Beta branch: 1.40.8.8."
        }
        Cs2PluginVersion::V14094 => {
            "You selected a version compatible with CS2 from the 'Animation' update (2025-07-28) up to the 2025-08-14 update."
        }
        Cs2PluginVersion::V14103 => {
            "You selected a version compatible with CS2 from the 2025-08-14 update up to the 2025-09-17 update."
        }
        Cs2PluginVersion::V14112 => {
            "You selected a version compatible with CS2 from the 2025-09-17 update up to the 2025-10-07 update. Beta branch: 1.41.1.2."
        }
        Cs2PluginVersion::V14152 => {
            "You selected a version compatible with CS2 from the 2025-10-07 update up to the 2026-04-21 update."
        }
        Cs2PluginVersion::V14168 => {
            "You selected a version compatible with CS2 from the 2026-04-21 update up to the 2026-07-09 update."
        }
        Cs2PluginVersion::V14196 => {
            "You selected a version compatible with CS2 from the 2026-07-09 update up to the 2026-11-11 update."
        }
        Cs2PluginVersion::Latest => {
            "Change this only if you want to watch old demos that are not compatible with the latest CS2 update!"
        }
    };
    let hlae_note = if platform.is_windows() && version != Cs2PluginVersion::Latest {
        Some("If you plan to use HLAE, you must install a version of HLAE that is compatible with the selected CS2 beta branch!")
    } else {
        None
    };
    (primary.to_string(), hlae_note)
}

pub fn update_cs2_plugin_version(
    settings: &Settings,
    version: Cs2PluginVersion,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "cs2PluginVersion": version }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-display-mode.tsx
/// Returns display mode options; omits `Fullscreen` on Linux where Valve removed it.
pub fn game_display_mode_options(platform: Platform) -> Vec<SelectOption<DisplayMode>> {
    let mut options = vec![
        SelectOption {
            value: DisplayMode::Windowed,
            label: DisplayMode::Windowed.label().to_string(),
        },
        SelectOption {
            value: DisplayMode::FullscreenWindowed,
            label: DisplayMode::FullscreenWindowed.label().to_string(),
        },
    ];
    if !platform.is_linux() {
        options.push(SelectOption {
            value: DisplayMode::Fullscreen,
            label: DisplayMode::Fullscreen.label().to_string(),
        });
    }
    options
}

pub fn update_game_display_mode(
    settings: &Settings,
    mode: DisplayMode,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "displayMode": mode }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-width.tsx
pub fn update_playback_game_width(
    settings: &Settings,
    raw_value: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    let Some(width) = parse_game_width(raw_value) else {
        return Ok(None);
    };
    Ok(Some(update_playback_settings(settings, &json!({ "width": width }))?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/game-height.tsx
pub fn update_playback_game_height(
    settings: &Settings,
    raw_value: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    let Some(height) = parse_game_height(raw_value) else {
        return Ok(None);
    };
    Ok(Some(update_playback_settings(settings, &json!({ "height": height }))?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/launch-parameters.tsx
pub fn update_launch_parameters(
    settings: &Settings,
    new_launch_parameters: &str,
) -> Result<Option<(Settings, SettingsAction)>, SettingsError> {
    if new_launch_parameters == settings.playback.launch_parameters {
        return Ok(None);
    }
    Ok(Some(update_playback_settings(
        settings,
        &json!({ "launchParameters": new_launch_parameters }),
    )?))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/player-voices.tsx
pub fn toggle_playback_player_voices(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "playerVoicesEnabled": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/follow-symbolic-links.tsx
pub fn toggle_follow_symbolic_links(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "followSymbolicLinks": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/custom-highlights.tsx
pub fn toggle_custom_highlights(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "useCustomHighlights": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/custom-lowlights.tsx
pub fn toggle_custom_lowlights(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "useCustomLowlights": is_checked }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-before-kill-delay.tsx
/// Validates a playback delay value in seconds (`0..=30`).
pub fn validate_delay_seconds(seconds: i32) -> Result<u32, SettingsError> {
    if (MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS).contains(&seconds) {
        Ok(seconds as u32)
    } else {
        Err(SettingsError::InvalidDelaySeconds(seconds))
    }
}

/// Filters delay changes identically to `WatchBeforeKillDelay.onBlur`.
pub fn parse_delay_change(raw_value: &str, current: u32) -> Option<u32> {
    let parsed = raw_value.trim().parse::<i32>().ok()?;
    let valid = validate_delay_seconds(parsed).ok()?;
    if valid != current { Some(valid) } else { None }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-watch-before-kill-delay.tsx
pub fn update_highlights_before_kill_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "highlights": { "beforeKillDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-watch-after-kill-delay.tsx
pub fn update_highlights_after_kill_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "highlights": { "afterKillDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/highlights-include-damages.tsx
pub fn toggle_highlights_include_damages(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "highlights": { "includeDamages": is_checked } }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-watch-before-kill-delay.tsx
pub fn update_lowlights_before_kill_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "lowlights": { "beforeKillDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-watch-after-kill-delay.tsx
pub fn update_lowlights_after_kill_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "lowlights": { "afterKillDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/lowlights-include-damages.tsx
pub fn toggle_lowlights_include_damages(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "lowlights": { "includeDamages": is_checked } }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-before-delay.tsx
pub fn update_round_before_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "round": { "beforeRoundDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-after-delay.tsx
pub fn update_round_after_delay(
    settings: &Settings,
    seconds: i32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_delay_seconds(seconds)?;
    update_playback_settings(
        settings,
        &json!({ "round": { "afterRoundDelayInSeconds": valid } }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/watch-round-wait-round-end.tsx
pub fn toggle_wait_for_round_end(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "round": { "waitForRoundEnd": is_checked } }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/use-hlae.tsx
pub fn toggle_use_hlae(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    update_playback_settings(settings, &json!({ "useHlae": is_checked }))
}

pub fn navigate_to_video_settings_from_hlae(overlay: &mut SettingsOverlayState) {
    overlay.show_category(SettingsCategory::Video);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/playback/playback-settings.tsx
/// Visibility flags describing platform-specific playback settings sections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaybackSettingsVisibility {
    pub show_use_hlae: bool,
    pub show_cs2_plugin_select: bool,
    pub show_linux_steam_runtime: bool,
    pub show_game_locations: bool,
}

impl PlaybackSettingsVisibility {
    pub const fn for_platform(platform: Platform) -> Self {
        Self {
            show_use_hlae: platform.is_windows(),
            show_cs2_plugin_select: !platform.is_mac(),
            show_linux_steam_runtime: platform.is_linux(),
            show_game_locations: !platform.is_mac(),
        }
    }
}
