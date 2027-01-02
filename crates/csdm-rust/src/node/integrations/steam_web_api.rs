// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-player-steam-id-from-steam-url.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-players-bans.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-steam-api-key.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-users-summary.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-api-forbidden-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-constants.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-too-many-requests.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steamapi-error.ts

use serde::{Deserialize, Serialize};
use thiserror::Error;
use super::errors::ErrorCode;

/// Steam Web API base URL.
pub const STEAM_WEB_API_BASE_URL: &str = "https://api.steampowered.com";

/// Maximum SteamIDs accepted per `GetPlayerBans` / `GetPlayerSummaries` request
/// (`node/steam-web-api/steam-constants.ts`).
pub const MAX_STEAM_IDS_PER_REQUEST: usize = 100;

/// Maximum concurrent Steam Web API requests per batch (`get-players-bans.ts`, `get-users-summary.ts`).
pub const STEAM_MAX_PARALLEL_REQUESTS: usize = 10;

/// Inter-batch cooldown delay in milliseconds to avoid HTTP 429 rate-limiting.
pub const STEAM_BATCH_COOLDOWN_MS: u64 = 2_000;

/// Steam account economy ban status (`node/steam-web-api/steam-constants.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EconomyBan {
    None,
    Probation,
    Banned,
}

/// Ported from `node/steam-web-api/*error*.ts` and `steam-accounts/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SteamWebApiError {
    #[error("Steam API error")]
    ApiError,

    #[error("Steam API returned a 403 status code")]
    Forbidden,

    #[error("Steam API returned a 429 status code")]
    TooManyRequests,

    #[error("Invalid Steam community URL")]
    InvalidSteamCommunityUrl,

    #[error("Steam account not found")]
    SteamAccountNotFound,
}

impl SteamWebApiError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::ApiError => ErrorCode::SteamApiError,
            Self::Forbidden => ErrorCode::SteamApiForbidden,
            Self::TooManyRequests => ErrorCode::SteamApiTooManyRequests,
            Self::InvalidSteamCommunityUrl => ErrorCode::InvalidSteamCommunityUrl,
            Self::SteamAccountNotFound => ErrorCode::SteamAccountNotFound,
        }
    }
}

/// Validates HTTP status codes returned by Steam Web API endpoints.
pub fn assert_valid_steam_status(status: u16) -> Result<(), SteamWebApiError> {
    match status {
        200 => Ok(()),
        403 => Err(SteamWebApiError::Forbidden),
        429 => Err(SteamWebApiError::TooManyRequests),
        _ => Err(SteamWebApiError::ApiError),
    }
}

/// Validates that a Steam Web API key is non-empty ASCII alphanumeric (`/^[a-zA-Z0-9]+$/`)
/// (`node/steam-web-api/get-steam-api-key.ts`).
pub fn is_valid_steam_api_key(key: &str) -> bool {
    !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Resolves a Steam Web API key preferring `settings.steamApiKey` and falling back to
/// comma-separated `STEAM_API_KEYS` indexed by `selector`.
pub fn resolve_steam_api_key(
    settings_key: &str,
    env_keys_csv: Option<&str>,
    selector: usize,
) -> Option<String> {
    if is_valid_steam_api_key(settings_key) {
        return Some(settings_key.to_string());
    }
    let keys: Vec<&str> = env_keys_csv?
        .split(',')
        .map(str::trim)
        .filter(|k| is_valid_steam_api_key(k))
        .collect();
    if keys.is_empty() {
        return None;
    }
    Some(keys[selector % keys.len()].to_string())
}

/// Splits a SteamID slice into chunks of at most `MAX_STEAM_IDS_PER_REQUEST` (100).
pub fn chunk_steam_ids(steam_ids: &[String]) -> Vec<&[String]> {
    steam_ids.chunks(MAX_STEAM_IDS_PER_REQUEST).collect()
}

/// Endpoint URL builders for Steam Web API.
pub fn steam_player_bans_url(api_key: &str, steam_ids: &[String]) -> String {
    format!(
        "{STEAM_WEB_API_BASE_URL}/ISteamUser/GetPlayerBans/v1/?key={api_key}&steamids={}",
        steam_ids.join(",")
    )
}

pub fn steam_player_summaries_url(api_key: &str, steam_ids: &[String]) -> String {
    format!(
        "{STEAM_WEB_API_BASE_URL}/ISteamUser/GetPlayerSummaries/v2/?key={api_key}&steamids={}",
        steam_ids.join(",")
    )
}

pub fn steam_resolve_vanity_url(api_key: &str, vanity_name: &str) -> String {
    format!(
        "{STEAM_WEB_API_BASE_URL}/ISteamUser/ResolveVanityURL/v0001/?key={api_key}&vanityurl={vanity_name}"
    )
}

/// Parsed target from a Steam Community profile or vanity URL
/// (`getPlayerSteamIdFromSteamUrl` in `node/steam-web-api/get-player-steam-id-from-steam-url.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteamCommunityUrlTarget {
    ProfileSteamId(String),
    VanityId(String),
}

/// Parses `steamcommunity.com/profiles/<digits>` or `steamcommunity.com/id/<alnum>` URLs.
pub fn parse_steam_community_url(url: &str) -> Result<SteamCommunityUrlTarget, SteamWebApiError> {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .unwrap_or(trimmed);

    if let Some(after_host) = without_scheme.strip_prefix("steamcommunity.com/profiles/") {
        let digits: String = after_host
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !digits.is_empty() {
            return Ok(SteamCommunityUrlTarget::ProfileSteamId(digits));
        }
    }

    if let Some(after_host) = without_scheme.strip_prefix("steamcommunity.com/id/") {
        let vanity: String = after_host
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect();
        if !vanity.is_empty() {
            return Ok(SteamCommunityUrlTarget::VanityId(vanity));
        }
    }

    Err(SteamWebApiError::InvalidSteamCommunityUrl)
}

/// Ported from `PlayerBan` (`node/steam-web-api/get-players-bans.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerBan {
    #[serde(rename = "CommunityBanned")]
    pub community_banned: bool,
    #[serde(rename = "DaysSinceLastBan")]
    pub days_since_last_ban: u32,
    #[serde(rename = "EconomyBan")]
    pub economy_ban: EconomyBan,
    #[serde(rename = "NumberOfGameBans")]
    pub number_of_game_bans: u32,
    #[serde(rename = "NumberOfVACBans")]
    pub number_of_vac_bans: u32,
    #[serde(rename = "SteamId")]
    pub steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerBansResponse {
    pub players: Vec<Option<PlayerBan>>,
}

impl PlayerBansResponse {
    /// Drops `null` entries returned by Steam when an account was deleted.
    pub fn into_valid_bans(self) -> Vec<PlayerBan> {
        self.players.into_iter().flatten().collect()
    }
}

/// Ported from `PlayerSummary` (`node/steam-web-api/get-users-summary.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSummary {
    pub steamid: String,
    pub communityvisibilitystate: i32,
    #[serde(default)]
    pub profilestate: i32,
    pub personaname: String,
    #[serde(default)]
    pub lastlogoff: i64,
    pub profileurl: String,
    pub avatar: String,
    pub avatarmedium: String,
    pub avatarfull: String,
    #[serde(default)]
    pub personastate: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub realname: Option<String>,
    #[serde(default)]
    pub primaryclanid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timecreated: Option<i64>,
    #[serde(default)]
    pub personastateflags: i32,
    #[serde(default)]
    pub loccountrycode: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commentpermission: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamPlayerSummaryData {
    pub players: Vec<Option<PlayerSummary>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamPlayerSummaryResponse {
    pub response: SteamPlayerSummaryData,
}

impl SteamPlayerSummaryResponse {
    pub fn into_valid_players(self) -> Vec<PlayerSummary> {
        self.response.players.into_iter().flatten().collect()
    }
}

/// Ported from `SteamPlayerVanityResponse` (`get-player-steam-id-from-steam-url.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamPlayerVanityData {
    #[serde(default)]
    pub steamid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamPlayerVanityResponse {
    pub response: SteamPlayerVanityData,
}

impl SteamPlayerVanityResponse {
    pub fn into_steam_id(self) -> Result<String, SteamWebApiError> {
        self.response
            .steamid
            .ok_or(SteamWebApiError::SteamAccountNotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steam_api_key_validation_urls_and_community_url_parsing() {
        assert!(is_valid_steam_api_key("ABCDEF1234567890"));
        assert!(!is_valid_steam_api_key(""));
        assert!(!is_valid_steam_api_key("bad-key!"));

        assert_eq!(
            resolve_steam_api_key("", Some("KEY1,KEY2"), 1).as_deref(),
            Some("KEY2")
        );
        assert_eq!(
            parse_steam_community_url("https://steamcommunity.com/profiles/76561198000697560/"),
            Ok(SteamCommunityUrlTarget::ProfileSteamId(
                "76561198000697560".to_string()
            ))
        );
        assert_eq!(
            parse_steam_community_url("http://steamcommunity.com/id/AkiVer/"),
            Ok(SteamCommunityUrlTarget::VanityId("AkiVer".to_string()))
        );
        assert_eq!(
            parse_steam_community_url("https://example.com/nope"),
            Err(SteamWebApiError::InvalidSteamCommunityUrl)
        );

        assert_eq!(
            steam_player_bans_url("K", &["1".into(), "2".into()]),
            "https://api.steampowered.com/ISteamUser/GetPlayerBans/v1/?key=K&steamids=1,2"
        );
        assert_eq!(
            steam_player_summaries_url("K", &["1".into()]),
            "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?key=K&steamids=1"
        );
        assert_eq!(
            steam_resolve_vanity_url("K", "AkiVer"),
            "https://api.steampowered.com/ISteamUser/ResolveVanityURL/v0001/?key=K&vanityurl=AkiVer"
        );
    }

    #[test]
    fn steam_dtos_filter_null_players_and_extract_vanity() {
        let bans_json = r#"{
            "players": [
                {
                    "CommunityBanned": false,
                    "DaysSinceLastBan": 42,
                    "EconomyBan": "probation",
                    "NumberOfGameBans": 1,
                    "NumberOfVACBans": 0,
                    "SteamId": "76561198000697560"
                },
                null
            ]
        }"#;
        let bans: PlayerBansResponse = serde_json::from_str(bans_json).expect("bans");
        let valid = bans.into_valid_bans();
        assert_eq!(valid.len(), 1);
        assert_eq!(valid[0].economy_ban, EconomyBan::Probation);

        let vanity_ok: SteamPlayerVanityResponse =
            serde_json::from_str(r#"{"response":{"steamid":"76561198000697560"}}"#).expect("vanity");
        assert_eq!(vanity_ok.into_steam_id().expect("id"), "76561198000697560");

        let vanity_miss: SteamPlayerVanityResponse =
            serde_json::from_str(r#"{"response":{}}"#).expect("vanity miss");
        assert_eq!(
            vanity_miss.into_steam_id(),
            Err(SteamWebApiError::SteamAccountNotFound)
        );
    }
}
