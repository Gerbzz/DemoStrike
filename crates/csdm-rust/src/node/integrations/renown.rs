// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/assert-valid-renown-response.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/download-last-renown-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-api-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-invalid-request.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-resource-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-too-many-requests.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/fetch-last-renown-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/renown/fetch-renown-account-from-steamid.ts

use std::collections::HashSet;
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use super::download::{Download, RenownDownload};
use super::errors::ErrorCode;
use super::types::{DownloadStatus, Game, round_number};

/// Renown REST API v1 base URL (`https://renown.gg/api-docs`).
pub const RENOWN_API_BASE_URL: &str = "https://api.renown.gg/v1";

/// Maximum recent finished matches fetched per player (`fetch-last-renown-matches.ts`).
pub const RENOWN_MAX_MATCH_COUNT: usize = 20;

/// Ported from `node/renown/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RenownApiError {
    #[error("Renown API returned a 400")]
    InvalidRequest,

    #[error("Renown resource not found")]
    ResourceNotFound,

    #[error("Renown API returned a 429 status code")]
    TooManyRequests,

    #[error("{}", match .http_status { Some(s) => format!("Renown API error with HTTP status {s}"), None => "Renown API error".to_string() })]
    ApiError { http_status: Option<u16> },
}

impl RenownApiError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidRequest => ErrorCode::RenownInvalidRequest,
            Self::ResourceNotFound => ErrorCode::RenownApiResourceNotFound,
            Self::TooManyRequests => ErrorCode::RenownTooManyRequests,
            Self::ApiError { .. } => ErrorCode::RenownApiError,
        }
    }
}

/// Ported from `assertValidRenownResponse` (`node/renown/assert-valid-renown-response.ts`).
pub fn assert_valid_renown_response(status: u16) -> Result<(), RenownApiError> {
    match status {
        200 => Ok(()),
        400 => Err(RenownApiError::InvalidRequest),
        404 => Err(RenownApiError::ResourceNotFound),
        429 => Err(RenownApiError::TooManyRequests),
        other => Err(RenownApiError::ApiError {
            http_status: Some(other),
        }),
    }
}

/// Endpoint URL builders for Renown API v1.
pub fn renown_player_account_url(steam_id: &str) -> String {
    format!("{RENOWN_API_BASE_URL}/player/{steam_id}")
}

pub fn renown_player_matches_url(steam_id: &str, page: usize, limit: usize) -> String {
    format!("{RENOWN_API_BASE_URL}/player/{steam_id}/matches?page={page}&limit={limit}&status=FINISHED")
}

pub fn renown_match_details_url(match_id: u64) -> String {
    format!("{RENOWN_API_BASE_URL}/match/{match_id}")
}

pub fn renown_match_web_url(match_id: u64) -> String {
    format!("https://renown.gg/match/{match_id}")
}

pub fn renown_leetify_match_url(leetify_match_id: &str) -> String {
    format!("https://leetify.com/app/match-details/{leetify_match_id}")
}

/// Ported from `RenownAccountDTO` (`node/renown/fetch-renown-account-from-steamid.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownAccountDTO {
    pub steam_id: String,
    pub nickname: String,
    pub steam_avatar: String,
}

/// Generic Renown API envelope (`ResponsePayload<DataType>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownResponsePayload<T> {
    pub data: T,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownListMatchDTO {
    pub match_id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenownStartingSide {
    #[serde(rename = "CT")]
    Ct,
    #[serde(rename = "T")]
    T,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownTeamDTO {
    pub name: String,
    pub score: i32,
    pub starting_side: RenownStartingSide,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownPlayerDTO {
    pub steam_id: String,
    pub nickname: Option<String>,
    pub steam_avatar: String,
    pub team: String,
    pub leetify_rating: Option<f64>,
    pub adr: f64,
    pub kills: u32,
    pub assists: u32,
    pub deaths: u32,
    pub mvps: u32,
    pub two_ks: u32,
    pub three_ks: u32,
    pub four_ks: u32,
    pub five_ks: u32,
    pub kills_with_headshot: u32,
    pub headshot_percentage: f64,
    pub damage_dealt: f64,
    pub utility_damage: f64,
    pub elo_before: Option<f64>,
    pub elo_change: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownMapDTO {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownMatchDTO {
    pub match_id: u64,
    pub started_at: String,
    pub finished_at: String,
    pub demo_url: Option<String>,
    pub winning_team: String,
    pub team1: RenownTeamDTO,
    pub team2: RenownTeamDTO,
    pub map: Option<RenownMapDTO>,
    pub players: Vec<RenownPlayerDTO>,
    pub leetify_match_id: Option<String>,
}

/// Domain Renown team (`common/types/renown-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownTeam {
    pub name: String,
    pub score: i32,
}

/// Domain Renown player (`common/types/renown-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownPlayer {
    pub steam_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_name: String,
    pub adr: f64,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub kill_death_ratio: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub damage_dealt: f64,
    pub utility_damage: f64,
    pub elo_before: Option<f64>,
    pub elo_change: Option<f64>,
    pub leetify_rating: Option<f64>,
}

/// Domain Renown match (`common/types/renown-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: f64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub download_status: DownloadStatus,
    pub players: Vec<RenownPlayer>,
    pub team1: RenownTeam,
    pub team2: RenownTeam,
    pub winner_team_name: String,
    pub leetify_match_url: Option<String>,
}

/// Converts a `RenownMatchDTO` into a domain `RenownMatch`
/// (`fetchMatchDetails` in `node/renown/fetch-last-renown-matches.ts`).
pub fn build_renown_match_from_dto(
    match_dto: &RenownMatchDTO,
    download_status: DownloadStatus,
) -> RenownMatch {
    let started = DateTime::parse_from_rfc3339(&match_dto.started_at)
        .ok()
        .map(|d| d.with_timezone(&Utc));
    let finished = DateTime::parse_from_rfc3339(&match_dto.finished_at)
        .ok()
        .map(|d| d.with_timezone(&Utc));

    let duration_in_seconds = match (started, finished) {
        (Some(s), Some(f)) => (f.timestamp_millis() - s.timestamp_millis()) as f64 / 1000.0,
        _ => 0.0,
    };

    let date = finished
        .map(|d| d.to_rfc3339_opts(SecondsFormat::Millis, true))
        .unwrap_or_else(|| match_dto.finished_at.clone());

    let demo_url = match_dto.demo_url.clone().unwrap_or_default();

    let players = match_dto
        .players
        .iter()
        .map(|p| {
            let kd = if p.deaths == 0 {
                if p.kills == 0 { 0.0 } else { p.kills as f64 }
            } else {
                round_number(p.kills as f64 / p.deaths as f64, Some(1))
            };
            RenownPlayer {
                steam_id: p.steam_id.clone(),
                name: p.nickname.clone().unwrap_or_else(|| "Unknown".to_string()),
                avatar_url: p.steam_avatar.clone(),
                team_name: p.team.clone(),
                adr: p.adr,
                kill_count: p.kills,
                assist_count: p.assists,
                death_count: p.deaths,
                kill_death_ratio: kd,
                mvp_count: p.mvps,
                three_kill_count: p.three_ks,
                four_kill_count: p.four_ks,
                five_kill_count: p.five_ks,
                headshot_count: p.kills_with_headshot,
                headshot_percentage: p.headshot_percentage,
                damage_dealt: p.damage_dealt,
                utility_damage: p.utility_damage,
                elo_before: p.elo_before,
                elo_change: p.elo_change,
                leetify_rating: p.leetify_rating,
            }
        })
        .collect();

    RenownMatch {
        game: Game::Cs2,
        id: match_dto.match_id.to_string(),
        download_status,
        date,
        demo_url,
        duration_in_seconds,
        map_name: match_dto
            .map
            .as_ref()
            .map(|m| m.name.clone())
            .unwrap_or_else(|| "unknown".to_string()),
        players,
        team1: RenownTeam {
            name: match_dto.team1.name.clone(),
            score: match_dto.team1.score,
        },
        team2: RenownTeam {
            name: match_dto.team2.name.clone(),
            score: match_dto.team2.score,
        },
        winner_team_name: match_dto.winning_team.clone(),
        url: renown_match_web_url(match_dto.match_id),
        leetify_match_url: match_dto
            .leetify_match_id
            .as_deref()
            .filter(|id| !id.is_empty())
            .map(renown_leetify_match_url),
    }
}

/// Filters fetched Renown matches into download queue entries (`node/renown/download-last-renown-matches.ts`).
pub fn build_renown_downloads(
    matches: &[RenownMatch],
    downloaded_match_ids: &HashSet<String>,
) -> Vec<Download> {
    matches
        .iter()
        .filter(|m| {
            m.download_status == DownloadStatus::NotDownloaded
                && !downloaded_match_ids.contains(&m.id)
        })
        .map(|m| {
            Download::Renown(RenownDownload {
                match_id: m.id.clone(),
                game: m.game,
                demo_url: m.demo_url.clone(),
                file_name: m.id.clone(),
                match_data: m.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renown_urls_status_checks_and_dto_mapping() {
        assert_eq!(
            renown_player_account_url("76561198000000001"),
            "https://api.renown.gg/v1/player/76561198000000001"
        );
        assert_eq!(
            renown_player_matches_url("76561198000000001", 1, RENOWN_MAX_MATCH_COUNT),
            "https://api.renown.gg/v1/player/76561198000000001/matches?page=1&limit=20&status=FINISHED"
        );
        assert_eq!(renown_match_details_url(42), "https://api.renown.gg/v1/match/42");

        assert!(assert_valid_renown_response(200).is_ok());
        assert_eq!(assert_valid_renown_response(400).unwrap_err().code(), ErrorCode::RenownInvalidRequest);
        assert_eq!(assert_valid_renown_response(404).unwrap_err().code(), ErrorCode::RenownApiResourceNotFound);
        assert_eq!(assert_valid_renown_response(429).unwrap_err().code(), ErrorCode::RenownTooManyRequests);
        assert_eq!(assert_valid_renown_response(500).unwrap_err().code(), ErrorCode::RenownApiError);

        let match_json = r#"{
            "match_id": 98765,
            "started_at": "2026-02-01T10:00:00Z",
            "finished_at": "2026-02-01T10:35:00Z",
            "demo_url": "https://demos.renown.gg/98765.dem.zst",
            "winning_team": "Team CT",
            "team1": { "name": "Team CT", "score": 13, "starting_side": "CT" },
            "team2": { "name": "Team T", "score": 8, "starting_side": "T" },
            "map": { "name": "de_mirage" },
            "players": [{
                "steam_id": "76561198000000001",
                "nickname": null,
                "steam_avatar": "https://avatar/1.jpg",
                "team": "Team CT",
                "leetify_rating": 4.25,
                "adr": 92.4,
                "kills": 22,
                "assists": 5,
                "deaths": 13,
                "mvps": 4,
                "two_ks": 4,
                "three_ks": 2,
                "four_ks": 0,
                "five_ks": 0,
                "kills_with_headshot": 11,
                "headshot_percentage": 50.0,
                "damage_dealt": 1940.0,
                "utility_damage": 120.0,
                "elo_before": 18500.0,
                "elo_change": 25.0
            }],
            "leetify_match_id": "leet-555"
        }"#;
        let dto: RenownMatchDTO = serde_json::from_str(match_json).expect("renown dto");
        let built = build_renown_match_from_dto(&dto, DownloadStatus::NotDownloaded);
        assert_eq!(built.id, "98765");
        assert_eq!(built.duration_in_seconds, 2100.0);
        assert_eq!(built.map_name, "de_mirage");
        assert_eq!(built.players[0].name, "Unknown");
        assert_eq!(built.players[0].kill_death_ratio, 1.7);
        assert_eq!(
            built.leetify_match_url.as_deref(),
            Some("https://leetify.com/app/match-details/leet-555")
        );
        assert_eq!(build_renown_downloads(&[built], &HashSet::new()).len(), 1);
    }
}
