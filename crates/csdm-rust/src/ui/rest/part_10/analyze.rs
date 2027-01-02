//! Port of `src/ui/settings/analyze/` (6 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::bans::use_ban_settings;
use super::core::{use_update_settings, SettingsAction};
use super::types::{
    AnalyzeSettings, SelectOption, Settings, SettingsError, MAX_CONCURRENT_ANALYSES,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/use-analyze-settings.ts
/// Selector returning the `analyze` section of settings.
pub fn use_analyze_settings(settings: &Settings) -> &AnalyzeSettings {
    &settings.analyze
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/analyze-settings.tsx
/// Aggregated view model for the Analyze settings panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeSettingsModel {
    pub max_concurrent_analyses: u32,
    pub max_concurrent_analyses_options: Vec<SelectOption<u32>>,
    pub analyze_positions: bool,
    pub compute_time_to_damage: bool,
}

impl AnalyzeSettingsModel {
    pub fn from_settings(settings: &Settings) -> Self {
        let analyze = use_analyze_settings(settings);
        Self {
            max_concurrent_analyses: analyze.max_concurrent_analyses,
            max_concurrent_analyses_options: max_concurrent_analyses_options(),
            analyze_positions: analyze.analyze_positions,
            compute_time_to_damage: analyze.compute_time_to_damage,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/max-concurrent-analyses-select.tsx
/// Generates select options `1..=MAX_CONCURRENT_ANALYSES`.
pub fn max_concurrent_analyses_options() -> Vec<SelectOption<u32>> {
    (1..=MAX_CONCURRENT_ANALYSES)
        .map(|n| SelectOption {
            value: n,
            label: n.to_string(),
        })
        .collect()
}

/// Validates that `value` lies within `1..=MAX_CONCURRENT_ANALYSES`.
pub fn validate_max_concurrent_analyses(value: u32) -> Result<u32, SettingsError> {
    if (1..=MAX_CONCURRENT_ANALYSES).contains(&value) {
        Ok(value)
    } else {
        Err(SettingsError::InvalidMaxConcurrentAnalyses(value))
    }
}

/// Updates `analyze.maxConcurrentAnalyses` after validating the range.
pub fn update_max_concurrent_analyses(
    settings: &Settings,
    value: u32,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let valid = validate_max_concurrent_analyses(value)?;
    use_update_settings(
        settings,
        &json!({ "analyze": { "maxConcurrentAnalyses": valid } }),
        None,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/toggle-analyze-positions.tsx
/// Updates `analyze.analyzePositions`.
pub fn toggle_analyze_positions(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "analyze": { "analyzePositions": is_checked } }),
        None,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/toggle-compute-time-to-damage.tsx
/// Updates `analyze.computeTimeToDamage`.
pub fn toggle_compute_time_to_damage(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "analyze": { "computeTimeToDamage": is_checked } }),
        None,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/analyze/ignore-ban-before-first-seen.tsx
/// Reads `ban.ignoreBanBeforeFirstSeen` (located under `settings/analyze/` upstream).
pub fn current_ignore_ban_before_first_seen(settings: &Settings) -> bool {
    use_ban_settings(settings).ignore_ban_before_first_seen
}

/// Updates `ban.ignoreBanBeforeFirstSeen`.
pub fn toggle_ignore_ban_before_first_seen(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "ban": { "ignoreBanBeforeFirstSeen": is_checked } }),
        None,
    )
}
