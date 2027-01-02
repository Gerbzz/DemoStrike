// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-api-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-forbidden-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-invalid-request.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-resource-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-unauthorized.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/faceit-game-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/faceit-result.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-match-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-player-last-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/get-faceit-api-key.ts

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;
use super::errors::ErrorCode;

/// FACEIT Open Data API v4 base URL.
pub const FACEIT_API_BASE_URL: &str = "https://open.faceit.com/data/v4";

/// Maximum recent matches fetched per player (`fetch-player-last-matches.ts`).
pub const FACEIT_MAX_MATCH_COUNT: usize = 20;

/// Ported from `node/faceit-web-api/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FaceitWebApiError {
    #[error("FACEIT API returned a 401")]
    Unauthorized,

    #[error("FACEIT resource not found")]
    ResourceNotFound,

    #[error("FACEIT API returned a 403")]
    Forbidden,

    #[error("FACEIT API returned a 400")]
    InvalidRequest,

    #[error("{}", match .http_status { Some(s) => format!("FACEIT API error with HTTP status {s}"), None => "FACEIT API error".to_string() })]
    ApiError { http_status: Option<u16> },
}

impl FaceitWebApiError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::Unauthorized => ErrorCode::FaceItApiUnauthorized,
            Self::ResourceNotFound => ErrorCode::FaceItApiResourceNotFound,
            Self::Forbidden => ErrorCode::FaceItApiForbidden,
            Self::InvalidRequest => ErrorCode::FaceItApiInvalidRequest,
            Self::ApiError { .. } => ErrorCode::FaceItApiError,
        }
    }
}

/// Validates an HTTP status code from the FACEIT Data API v4.
pub fn assert_valid_faceit_status(status: u16) -> Result<(), FaceitWebApiError> {
    match status {
        200 => Ok(()),
        400 => Err(FaceitWebApiError::InvalidRequest),
        401 => Err(FaceitWebApiError::Unauthorized),
        403 => Err(FaceitWebApiError::Forbidden),
        404 => Err(FaceitWebApiError::ResourceNotFound),
        other => Err(FaceitWebApiError::ApiError {
            http_status: Some(other),
        }),
    }
}

/// Resolves the FACEIT API key preferring user settings over `FACEIT_API_KEY` env var
/// (`node/faceit-web-api/get-faceit-api-key.ts`).
pub fn resolve_faceit_api_key(settings_key: &str, env_key: Option<&str>) -> String {
    if !settings_key.is_empty() {
        return settings_key.to_string();
    }
    env_key.unwrap_or_default().to_string()
}

/// Builds standard FACEIT authorization & content-type request headers.
pub fn build_faceit_headers(api_key: &str) -> [(&'static str, String); 2] {
    [
        ("Authorization", format!("Bearer {api_key}")),
        ("Content-Type", "application/json".to_string()),
    ]
}

/// Ported from `node/faceit-web-api/faceit-game-id.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FaceitGameId {
    Csgo,
    Cs2,
}

impl FaceitGameId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "csgo",
            Self::Cs2 => "cs2",
        }
    }
}

/// Endpoint URL builders for FACEIT Data API v4.
pub fn faceit_account_url(nickname: &str) -> String {
    format!("{FACEIT_API_BASE_URL}/players?nickname={nickname}")
}

pub fn faceit_match_url(match_id: &str) -> String {
    format!("{FACEIT_API_BASE_URL}/matches/{match_id}")
}

pub fn faceit_match_stats_url(match_id: &str) -> String {
    format!("{FACEIT_API_BASE_URL}/matches/{match_id}/stats")
}

pub fn faceit_player_history_url(player_id: &str, game: FaceitGameId, limit: usize) -> String {
    format!(
        "{FACEIT_API_BASE_URL}/players/{player_id}/history?limit={limit}&game={}",
        game.as_str()
    )
}

/// Ported from `node/faceit-web-api/faceit-result.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitScoreDTO {
    pub faction1: i32,
    pub faction2: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitResultDTO {
    pub score: FaceitScoreDTO,
    pub winner: String,
}

/// Ported from `node/faceit-web-api/fetch-faceit-account.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitGameDTO {
    pub region: String,
    pub game_player_id: String,
    pub skill_level: u32,
    pub faceit_elo: u32,
    pub game_player_name: String,
    pub skill_level_label: String,
    pub game_profile_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitAccountSettingsDTO {
    pub language: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitAccountDTO {
    pub player_id: String,
    pub nickname: String,
    pub avatar: String,
    pub country: String,
    pub cover_image: String,
    #[serde(default)]
    pub platforms: HashMap<String, String>,
    #[serde(default)]
    pub games: HashMap<String, FaceitGameDTO>,
    pub settings: FaceitAccountSettingsDTO,
    #[serde(default)]
    pub friends_ids: Vec<String>,
    pub new_steam_id: String,
    pub steam_id_64: String,
    pub steam_nickname: String,
    #[serde(default)]
    pub memberships: Vec<String>,
    pub faceit_url: String,
    pub membership_type: String,
    pub cover_featured_image: String,
    #[serde(default)]
    pub infractions: HashMap<String, Value>,
}

/// Ported from `node/faceit-web-api/fetch-match.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitRosterMembershipDTO {
    #[serde(rename = "type")]
    pub membership_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitRosterV1DTO {
    pub active_team_id: String,
    pub avatar: String,
    pub csgo_id: String,
    pub csgo_name: String,
    pub csgo_skill_level: u32,
    pub csgo_skill_level_label: String,
    pub guid: String,
    pub membership: FaceitRosterMembershipDTO,
    pub nickname: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitRosterDTO {
    pub player_id: String,
    pub nickname: String,
    pub avatar: String,
    pub game_player_id: String,
    pub game_player_name: String,
    pub game_skill_level: u32,
    pub anticheat_required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitFactionDTO {
    pub faction_id: String,
    pub avatar: String,
    pub leader: String,
    pub name: String,
    pub roster: Vec<FaceitRosterDTO>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitFactionV1DTO {
    pub faction_id: String,
    pub avatar: String,
    pub leader: String,
    pub name: String,
    pub roster_v1: Vec<FaceitRosterV1DTO>,
}

/// Union of FACEIT v1 (`roster_v1`) and current (`roster`) faction schemas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FaceitFactionUnionDTO {
    V1(FaceitFactionV1DTO),
    Current(FaceitFactionDTO),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchTeamsDTO {
    pub faction1: FaceitFactionUnionDTO,
    pub faction2: FaceitFactionUnionDTO,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchDTO {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demo_url: Option<Vec<String>>,
    pub faceit_url: String,
    pub game: FaceitGameId,
    pub match_id: String,
    pub results: FaceitResultDTO,
    pub started_at: i64,
    pub finished_at: i64,
    pub status: String,
    pub teams: FaceitMatchTeamsDTO,
}

/// Ported from `node/faceit-web-api/fetch-match-stats.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitPlayerStatsDTO {
    #[serde(rename = "Assists")]
    pub assists: String,
    #[serde(rename = "Deaths")]
    pub deaths: String,
    #[serde(rename = "Headshots")]
    pub headshots: String,
    #[serde(rename = "Headshots %")]
    pub headshots_percentage: String,
    #[serde(rename = "K/D Ratio")]
    pub kd_ratio: String,
    #[serde(rename = "K/R Ratio")]
    pub kr_ratio: String,
    #[serde(rename = "Kills")]
    pub kills: String,
    #[serde(rename = "MVPs")]
    pub mvps: String,
    #[serde(rename = "Penta Kills")]
    pub penta_kills: String,
    #[serde(rename = "Quadro Kills")]
    pub quadro_kills: String,
    #[serde(rename = "Result")]
    pub result: String,
    #[serde(rename = "Triple Kills")]
    pub triple_kills: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchStatsPlayerDTO {
    pub nickname: String,
    pub player_id: String,
    pub player_stats: FaceitPlayerStatsDTO,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitTeamStatsDTO {
    #[serde(rename = "Final Score")]
    pub final_score: String,
    #[serde(rename = "First Half Score")]
    pub first_half_score: String,
    #[serde(rename = "Overtime score")]
    pub overtime_score: String,
    #[serde(rename = "Second Half Score")]
    pub second_half_score: String,
    #[serde(rename = "Team")]
    pub team: String,
    #[serde(rename = "Team Headshots")]
    pub team_headshots: String,
    #[serde(rename = "Team Win")]
    pub team_win: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchStatsTeamDTO {
    pub team_id: String,
    pub team_stats: FaceitTeamStatsDTO,
    pub players: Vec<FaceitMatchStatsPlayerDTO>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitRoundSummaryDTO {
    #[serde(rename = "Map")]
    pub map: String,
    #[serde(rename = "Winner")]
    pub winner: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitRoundStatsDTO {
    pub game_mode: String,
    pub round_stats: FaceitRoundSummaryDTO,
    pub teams: Vec<FaceitMatchStatsTeamDTO>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchStatsDTO {
    pub rounds: Vec<FaceitRoundStatsDTO>,
}

/// Ported from `node/faceit-web-api/fetch-player-last-matches.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitHistoryPlayerDTO {
    pub avatar: String,
    pub faceit_url: String,
    pub game_player_id: String,
    pub game_player_name: String,
    pub nickname: String,
    pub player_id: String,
    pub skill_level: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitHistoryTeamDTO {
    pub avatar: String,
    pub nickname: String,
    pub players: Vec<FaceitHistoryPlayerDTO>,
    pub team_id: String,
    #[serde(rename = "type")]
    pub team_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitMatchHistoryDTO {
    pub competition_id: String,
    pub competition_name: String,
    pub competition_type: String,
    pub faceit_url: String,
    pub finished_at: i64,
    pub game_id: FaceitGameId,
    pub game_mode: String,
    pub match_id: String,
    pub match_type: String,
    pub max_players: u32,
    pub organizer_id: String,
    pub playing_players: Vec<String>,
    pub region: String,
    pub results: FaceitResultDTO,
    pub started_at: i64,
    pub status: String,
    pub teams: Vec<FaceitHistoryTeamDTO>,
    pub teams_size: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitHistoryDTO {
    pub items: Vec<FaceitMatchHistoryDTO>,
}

/// Computes CS:GO fallback limit after fetching CS2 matches (`fetchPlayerLastMatches`).
pub fn compute_csgo_fallback_limit(cs2_match_count: usize) -> Option<usize> {
    if cs2_match_count < FACEIT_MAX_MATCH_COUNT {
        Some(FACEIT_MAX_MATCH_COUNT - cs2_match_count)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faceit_urls_headers_and_status_mapping() {
        assert_eq!(
            faceit_account_url("s1mple"),
            "https://open.faceit.com/data/v4/players?nickname=s1mple"
        );
        assert_eq!(
            faceit_match_url("1-abc"),
            "https://open.faceit.com/data/v4/matches/1-abc"
        );
        assert_eq!(
            faceit_match_stats_url("1-abc"),
            "https://open.faceit.com/data/v4/matches/1-abc/stats"
        );
        assert_eq!(
            faceit_player_history_url("p1", FaceitGameId::Cs2, 20),
            "https://open.faceit.com/data/v4/players/p1/history?limit=20&game=cs2"
        );

        assert_eq!(resolve_faceit_api_key("user-key", Some("env-key")), "user-key");
        assert_eq!(resolve_faceit_api_key("", Some("env-key")), "env-key");
        assert_eq!(compute_csgo_fallback_limit(12), Some(8));
        assert_eq!(compute_csgo_fallback_limit(20), None);

        assert!(assert_valid_faceit_status(200).is_ok());
        assert_eq!(assert_valid_faceit_status(400).unwrap_err().code(), ErrorCode::FaceItApiInvalidRequest);
        assert_eq!(assert_valid_faceit_status(401).unwrap_err().code(), ErrorCode::FaceItApiUnauthorized);
        assert_eq!(assert_valid_faceit_status(403).unwrap_err().code(), ErrorCode::FaceItApiForbidden);
        assert_eq!(assert_valid_faceit_status(404).unwrap_err().code(), ErrorCode::FaceItApiResourceNotFound);
        assert_eq!(assert_valid_faceit_status(503).unwrap_err().code(), ErrorCode::FaceItApiError);
    }

    #[test]
    fn faceit_match_and_stats_dtos_deserialize_cleanly() {
        let match_json = r#"{
            "demo_url": ["https://demos-europe.faceit-cdn.net/cs2/1-abc.dem.zst"],
            "faceit_url": "https://www.faceit.com/{lang}/cs2/room/1-abc",
            "game": "cs2",
            "match_id": "1-abc",
            "results": { "score": { "faction1": 13, "faction2": 10 }, "winner": "faction1" },
            "started_at": 1700000000,
            "finished_at": 1700002400,
            "status": "FINISHED",
            "teams": {
                "faction1": {
                    "faction_id": "t1",
                    "avatar": "",
                    "leader": "p1",
                    "name": "team_alpha",
                    "roster": [{
                        "player_id": "p1",
                        "nickname": "Alpha1",
                        "avatar": "https://img/p1.png",
                        "game_player_id": "76561198000000001",
                        "game_player_name": "Alpha1",
                        "game_skill_level": 10,
                        "anticheat_required": true
                    }]
                },
                "faction2": {
                    "faction_id": "t2",
                    "avatar": "",
                    "leader": "p2",
                    "name": "team_beta",
                    "roster_v1": [{
                        "active_team_id": "t2",
                        "avatar": "https://img/p2.png",
                        "csgo_id": "76561198000000002",
                        "csgo_name": "Beta1",
                        "csgo_skill_level": 9,
                        "csgo_skill_level_label": "9",
                        "guid": "p2",
                        "membership": { "type": "free" },
                        "nickname": "Beta1"
                    }]
                }
            }
        }"#;
        let dto: FaceitMatchDTO = serde_json::from_str(match_json).expect("match dto");
        assert_eq!(dto.game, FaceitGameId::Cs2);
        assert!(matches!(dto.teams.faction1, FaceitFactionUnionDTO::Current(_)));
        assert!(matches!(dto.teams.faction2, FaceitFactionUnionDTO::V1(_)));

        let stats_json = r#"{
            "rounds": [{
                "game_mode": "5v5",
                "round_stats": { "Map": "workshop/12345/de_mirage", "Winner": "t1" },
                "teams": [{
                    "team_id": "t1",
                    "team_stats": {
                        "Final Score": "13",
                        "First Half Score": "7",
                        "Overtime score": "0",
                        "Second Half Score": "6",
                        "Team": "team_alpha",
                        "Team Headshots": "54",
                        "Team Win": "1"
                    },
                    "players": [{
                        "nickname": "Alpha1",
                        "player_id": "p1",
                        "player_stats": {
                            "Assists": "4",
                            "Deaths": "12",
                            "Headshots": "14",
                            "Headshots %": "58",
                            "K/D Ratio": "2.0",
                            "K/R Ratio": "1.04",
                            "Kills": "24",
                            "MVPs": "5",
                            "Penta Kills": "0",
                            "Quadro Kills": "1",
                            "Result": "1",
                            "Triple Kills": "2"
                        }
                    }]
                }]
            }]
        }"#;
        let stats: FaceitMatchStatsDTO = serde_json::from_str(stats_json).expect("stats dto");
        assert_eq!(stats.rounds[0].teams[0].players[0].player_stats.headshots_percentage, "58");
    }
}
