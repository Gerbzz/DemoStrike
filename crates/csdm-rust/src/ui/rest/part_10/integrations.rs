//! Port of `src/ui/settings/integrations/` (3 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction};
use super::types::{Settings, SettingsError, SettingsToast};

/// Outcome of validating and applying an external API key HTTP status probe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyProbeOutcome {
    HttpStatus(u16),
    NetworkError,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/steam-api-key.tsx
pub fn build_steam_api_key_probe_url(api_key: &str) -> String {
    format!("https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?key={api_key}&steamids=[]")
}

pub fn should_submit_steam_api_key(current: &str, candidate: &str) -> bool {
    !candidate.is_empty() && candidate != current
}

pub fn apply_steam_api_key_probe(
    settings: &Settings,
    api_key: &str,
    outcome: ApiKeyProbeOutcome,
) -> Result<(Option<(Settings, SettingsAction)>, Option<SettingsToast>), SettingsError> {
    if !should_submit_steam_api_key(&settings.steam_api_key, api_key) {
        return Ok((None, None));
    }
    match outcome {
        ApiKeyProbeOutcome::HttpStatus(200) => {
            let pair = use_update_settings(settings, &json!({ "steamApiKey": api_key }), None)?;
            Ok((
                Some(pair),
                Some(SettingsToast::success(Some("update-steam-api-key"), "API key applied")),
            ))
        }
        ApiKeyProbeOutcome::HttpStatus(_) => Ok((
            None,
            Some(SettingsToast::error(Some("steam-api-key-error"), "Invalid API key")),
        )),
        ApiKeyProbeOutcome::NetworkError => Ok((
            None,
            Some(SettingsToast::error(Some("steam-api-key-error"), "Network error")),
        )),
    }
}

pub fn reset_steam_api_key(settings: &Settings) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "steamApiKey": "" }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/faceit-api-key.tsx
pub const FACEIT_API_KEY_PROBE_URL: &str = "https://open.faceit.com/data/v4/players?nickname=AkiVer";

pub fn build_faceit_auth_header(api_key: &str) -> String {
    format!("Bearer {api_key}")
}

pub fn should_submit_faceit_api_key(current: &str, candidate: &str) -> bool {
    !candidate.is_empty() && candidate != current
}

pub fn apply_faceit_api_key_probe(
    settings: &Settings,
    api_key: &str,
    outcome: ApiKeyProbeOutcome,
) -> Result<(Option<(Settings, SettingsAction)>, Option<SettingsToast>), SettingsError> {
    if !should_submit_faceit_api_key(&settings.faceit_api_key, api_key) {
        return Ok((None, None));
    }
    match outcome {
        ApiKeyProbeOutcome::HttpStatus(200) => {
            let pair = use_update_settings(settings, &json!({ "faceitApiKey": api_key }), None)?;
            Ok((
                Some(pair),
                Some(SettingsToast::success(Some("update-faceit-api-key"), "API key applied")),
            ))
        }
        ApiKeyProbeOutcome::HttpStatus(_) => Ok((
            None,
            Some(SettingsToast::error(Some("faceit-api-key-error"), "Invalid API key")),
        )),
        ApiKeyProbeOutcome::NetworkError => Ok((
            None,
            Some(SettingsToast::error(Some("faceit-api-key-error"), "Network error")),
        )),
    }
}

pub fn reset_faceit_api_key(settings: &Settings) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "faceitApiKey": "" }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/integrations/integrations-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegrationsSettingsModel {
    pub steam_api_key: String,
    pub faceit_api_key: String,
}

impl IntegrationsSettingsModel {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            steam_api_key: settings.steam_api_key.clone(),
            faceit_api_key: settings.faceit_api_key.clone(),
        }
    }
}
