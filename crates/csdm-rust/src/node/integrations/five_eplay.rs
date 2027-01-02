// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/download-last-5eplay-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-api-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-invalid-request.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-resource-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-5eplay-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-5eplay-player-account-from-domain.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-last-5eplay-matches.ts

use std::collections::HashSet;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use super::download::{Download, FiveEPlayDownload};
use super::errors::ErrorCode;
use super::types::{DownloadStatus, Game, round_number, unix_timestamp_to_iso};

/// 5EPlay API endpoints (`node/5eplay/*.ts`).
pub const FIVE_EPLAY_ID_TRANSFER_URL: &str =
    "https://gate.5eplay.com/userinterface/http/v1/userinterface/idTransfer";
pub const FIVE_EPLAY_OSS_ARENA_BASE_URL: &str = "https://oss-arena.5eplay.com";
pub const FIVE_EPLAY_MAX_MATCH_COUNT: usize = 20;

/// Ported from `node/5eplay/errors/*.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FiveEPlayApiError {
    #[error("5EPlay API returned a 400")]
    InvalidRequest,

    #[error("5EPlay resource not found")]
    ResourceNotFound,

    #[error("{}", match .http_status { Some(s) => format!("5EPlay API error with HTTP status {s}"), None => "5EPlay API error".to_string() })]
    ApiError { http_status: Option<u16> },
}

impl FiveEPlayApiError {
    pub const fn code(&self) -> ErrorCode {
        match self {
            Self::InvalidRequest => ErrorCode::FiveEPlayApiInvalidRequest,
            Self::ResourceNotFound => ErrorCode::FiveEPlayApiResourceNotFound,
            Self::ApiError { .. } => ErrorCode::FiveEPlayApiError,
        }
    }
}

/// Endpoint URL builders for 5EPlay.
pub fn five_eplay_player_header_url(uuid: &str) -> String {
    format!("https://gate.5eplay.com/userinterface/http/v1/userinterface/header?v={uuid}")
}

pub fn five_eplay_match_list_url(account_id: &str, game: Game, limit: usize) -> String {
    let cs_type = if game == Game::Csgo { 1 } else { 0 };
    format!(
        "https://gate.5eplay.com/crane/http/api/data/match/list?uuid={account_id}&limit={limit}&cs_type={cs_type}"
    )
}

pub fn five_eplay_match_detail_url(match_id: &str) -> String {
    format!("https://gate.5eplay.com/crane/http/api/data/match/{match_id}")
}

pub fn five_eplay_match_web_url(match_id: &str) -> String {
    format!("https://arena.5eplay.com/data/match/{match_id}")
}

pub fn five_eplay_avatar_url(relative_path: &str) -> String {
    format!("{FIVE_EPLAY_OSS_ARENA_BASE_URL}/{relative_path}")
}

/// Request body for `idTransfer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayIdTransferInner {
    pub domain: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayIdTransferRequest {
    pub trans: FiveEPlayIdTransferInner,
}

impl FiveEPlayIdTransferRequest {
    pub fn new(domain: impl Into<String>) -> Self {
        Self {
            trans: FiveEPlayIdTransferInner {
                domain: domain.into(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayIdTransferData {
    pub uuid: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayIdTransferResponse {
    pub data: FiveEPlayIdTransferData,
}

/// Validates HTTP status + payload for `fetchPlayerIdFromDomain`.
pub fn parse_id_transfer_response(
    status: u16,
    body: &str,
) -> Result<String, FiveEPlayApiError> {
    if status == 400 {
        return Err(FiveEPlayApiError::InvalidRequest);
    }
    if status != 200 {
        return Err(FiveEPlayApiError::ApiError {
            http_status: Some(status),
        });
    }
    let payload: FiveEPlayIdTransferResponse =
        serde_json::from_str(body).map_err(|_| FiveEPlayApiError::ApiError {
            http_status: Some(status),
        })?;
    if payload.data.uuid.is_empty() {
        return Err(FiveEPlayApiError::ResourceNotFound);
    }
    Ok(payload.data.uuid)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayHeaderUserData {
    pub avatar_url: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayHeaderInner {
    pub user_data: FiveEPlayHeaderUserData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayHeaderData {
    pub header: FiveEPlayHeaderInner,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayHeaderSuccessResponse {
    pub data: FiveEPlayHeaderData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayHeaderNotFoundResponse {
    pub reason: String,
}

/// Account DTO returned by `fetch5EPlayAccount` (`fetch-5eplay-player-account-from-domain.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccountDTO {
    pub id: String,
    pub username: String,
    pub avatar_url: String,
}

/// Parses `fetchPlayerInformation` handling 5EPlay's HTTP 500 `USER_NOT_FOUND` convention.
pub fn parse_player_header_response(
    player_id: &str,
    status: u16,
    body: &str,
) -> Result<FiveEPlayAccountDTO, FiveEPlayApiError> {
    if status == 500 {
        if let Ok(not_found) = serde_json::from_str::<FiveEPlayHeaderNotFoundResponse>(body)
            && not_found.reason == "USER_NOT_FOUND"
        {
            return Err(FiveEPlayApiError::ResourceNotFound);
        }
        return Err(FiveEPlayApiError::ApiError {
            http_status: Some(status),
        });
    }
    if status != 200 {
        return Err(FiveEPlayApiError::ApiError {
            http_status: Some(status),
        });
    }

    let payload: FiveEPlayHeaderSuccessResponse =
        serde_json::from_str(body).map_err(|_| FiveEPlayApiError::ApiError {
            http_status: Some(status),
        })?;
    let user = payload.data.header.user_data;
    Ok(FiveEPlayAccountDTO {
        id: player_id.to_string(),
        username: user.username,
        avatar_url: five_eplay_avatar_url(&user.avatar_url),
    })
}

/// Match list response DTO (`node/5eplay/fetch-last-5eplay-matches.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayListMatchItemDTO {
    pub match_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayListMatchResponsePayload {
    pub code: i32,
    pub data: Option<Vec<FiveEPlayListMatchItemDTO>>,
}

impl FiveEPlayListMatchResponsePayload {
    pub fn into_match_ids(self) -> Result<Vec<String>, FiveEPlayApiError> {
        let Some(items) = self.data else {
            return Err(FiveEPlayApiError::ResourceNotFound);
        };
        Ok(items.into_iter().map(|i| i.match_id).collect())
    }
}

/// Match detail DTOs (`node/5eplay/fetch-5eplay-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayPlayerFightDTO {
    pub adr: String,
    pub assist: String,
    pub death: String,
    pub defused_bomb: String,
    pub explode_bomb: String,
    pub first_death: String,
    pub first_kill: String,
    pub headshot: String,
    pub kast: String,
    pub kill: String,
    pub kill_3: String,
    pub kill_4: String,
    pub kill_5: String,
    pub per_headshot: String,
    pub planted_bomb: String,
    pub rws: String,
    pub team_kill: String,
    pub is_win: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayUserProfileDTO {
    #[serde(rename = "avatarUrl")]
    pub avatar_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayUserDataDTO {
    pub uuid: String,
    pub uid: u64,
    pub domain: String,
    pub username: String,
    pub profile: FiveEPlayUserProfileDTO,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayUserInfoDTO {
    pub user_data: FiveEPlayUserDataDTO,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayPlayerInfoDTO {
    pub fight: FiveEPlayPlayerFightDTO,
    pub user_info: FiveEPlayUserInfoDTO,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayMatchMainDTO {
    pub cs_type: u8, // 0 = CS2, 1 = CSGO
    pub start_time: i64,
    pub end_time: i64,
    pub demo_url: String,
    pub map: String,
    pub match_winner: i32,
    pub round_total: u32,
    pub group1_uids: String,
    pub group1_all_score: i32,
    pub group1_fh_role: i32,
    pub group1_fh_score: i32,
    pub group1_sh_score: i32,
    pub group2_uids: String,
    pub group2_all_score: i32,
    pub group2_fh_role: i32,
    pub group2_fh_score: i32,
    pub group2_sh_score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayMatchDataDTO {
    pub main: FiveEPlayMatchMainDTO,
    pub group_1: Vec<FiveEPlayPlayerInfoDTO>,
    pub group_2: Vec<FiveEPlayPlayerInfoDTO>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayMatchResponsePayload {
    pub code: i32,
    pub data: Option<FiveEPlayMatchDataDTO>,
}

/// Domain 5EPlay player (`common/types/5eplay-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayPlayer {
    pub id: String,
    pub domain_id: String,
    pub uid: u64,
    pub name: String,
    pub avatar_url: String,
    pub has_won: bool,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub average_damage_per_round: f64,
}

/// Domain 5EPlay team (`common/types/5eplay-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayTeam {
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub player_ids: Vec<u64>,
}

/// Domain 5EPlay match (`common/types/5eplay-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: i64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub players: Vec<FiveEPlayPlayer>,
    pub teams: Vec<FiveEPlayTeam>,
    pub download_status: DownloadStatus,
}

fn parse_u32(value: &str) -> u32 {
    value.trim().parse::<u32>().unwrap_or(0)
}

fn parse_f64(value: &str) -> f64 {
    value.trim().parse::<f64>().unwrap_or(0.0)
}

fn parse_uid_list(csv: &str) -> Vec<u64> {
    csv.split(',')
        .filter_map(|part| part.trim().parse::<u64>().ok())
        .collect()
}

/// Converts a 5EPlay match payload into a domain `FiveEPlayMatch` (`node/5eplay/fetch-5eplay-match.ts`).
pub fn build_five_eplay_match_from_payload(
    match_id: &str,
    payload: FiveEPlayMatchResponsePayload,
    download_status: DownloadStatus,
) -> Result<FiveEPlayMatch, FiveEPlayApiError> {
    let Some(data) = payload.data else {
        return Err(FiveEPlayApiError::ResourceNotFound);
    };

    let main = data.main;
    let round_total = main.round_total as f64;
    let mut players = Vec::with_capacity(data.group_1.len() + data.group_2.len());

    for group in [data.group_1, data.group_2] {
        for entry in group {
            let fight = entry.fight;
            let user = entry.user_info.user_data;
            let kills = parse_f64(&fight.kill);
            let deaths = parse_f64(&fight.death);
            let kd = if deaths == 0.0 {
                if kills == 0.0 { 0.0 } else { kills }
            } else {
                round_number(kills / deaths, Some(1))
            };
            let kpr = if round_total == 0.0 {
                0.0
            } else {
                round_number(kills / round_total, Some(1))
            };
            let hs_pct = round_number(parse_f64(&fight.per_headshot) * 100.0, None);

            players.push(FiveEPlayPlayer {
                id: user.uuid,
                uid: user.uid,
                domain_id: user.domain,
                name: user.username,
                avatar_url: five_eplay_avatar_url(&user.profile.avatar_url),
                kill_count: parse_u32(&fight.kill),
                assist_count: parse_u32(&fight.assist),
                death_count: parse_u32(&fight.death),
                headshot_count: parse_u32(&fight.headshot),
                headshot_percentage: hs_pct,
                kill_death_ratio: kd,
                kill_per_round: kpr,
                kast: parse_f64(&fight.kast),
                three_kill_count: parse_u32(&fight.kill_3),
                four_kill_count: parse_u32(&fight.kill_4),
                five_kill_count: parse_u32(&fight.kill_5),
                has_won: fight.is_win == "1",
                first_kill_count: parse_u32(&fight.first_kill),
                first_death_count: parse_u32(&fight.first_death),
                bomb_defused_count: parse_u32(&fight.defused_bomb),
                bomb_planted_count: parse_u32(&fight.planted_bomb),
                average_damage_per_round: parse_f64(&fight.adr),
            });
        }
    }

    Ok(FiveEPlayMatch {
        id: match_id.to_string(),
        download_status,
        date: unix_timestamp_to_iso(main.start_time),
        demo_url: main.demo_url,
        duration_in_seconds: main.end_time - main.start_time,
        game: if main.cs_type == 0 {
            Game::Cs2
        } else {
            Game::Csgo
        },
        map_name: main.map,
        url: five_eplay_match_web_url(match_id),
        teams: vec![
            FiveEPlayTeam {
                name: "Team 1".to_string(),
                score: main.group1_all_score,
                first_half_score: main.group1_fh_score,
                second_half_score: main.group1_sh_score,
                player_ids: parse_uid_list(&main.group1_uids),
            },
            FiveEPlayTeam {
                name: "Team 2".to_string(),
                score: main.group2_all_score,
                first_half_score: main.group2_fh_score,
                second_half_score: main.group2_sh_score,
                player_ids: parse_uid_list(&main.group2_uids),
            },
        ],
        players,
    })
}

/// Filters fetched 5EPlay matches into download queue entries (`node/5eplay/download-last-5eplay-matches.ts`).
pub fn build_five_eplay_downloads(
    matches: &[FiveEPlayMatch],
    downloaded_match_ids: &HashSet<String>,
) -> Vec<Download> {
    matches
        .iter()
        .filter(|m| {
            m.download_status == DownloadStatus::NotDownloaded
                && !downloaded_match_ids.contains(&m.id)
        })
        .map(|m| {
            Download::FiveEPlay(FiveEPlayDownload {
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
    fn five_eplay_urls_account_responses_and_match_conversion() {
        assert_eq!(
            five_eplay_match_list_url("u1", Game::Cs2, 20),
            "https://gate.5eplay.com/crane/http/api/data/match/list?uuid=u1&limit=20&cs_type=0"
        );
        assert_eq!(
            five_eplay_match_list_url("u1", Game::Csgo, 5),
            "https://gate.5eplay.com/crane/http/api/data/match/list?uuid=u1&limit=5&cs_type=1"
        );

        assert_eq!(
            parse_id_transfer_response(200, r#"{"data":{"uuid":""}}"#),
            Err(FiveEPlayApiError::ResourceNotFound)
        );
        assert_eq!(
            parse_id_transfer_response(200, r#"{"data":{"uuid":"uuid-42"}}"#),
            Ok("uuid-42".to_string())
        );

        assert_eq!(
            parse_player_header_response("uuid-42", 500, r#"{"reason":"USER_NOT_FOUND"}"#),
            Err(FiveEPlayApiError::ResourceNotFound)
        );
        let acct = parse_player_header_response(
            "uuid-42",
            200,
            r#"{"data":{"header":{"user_data":{"avatar_url":"avatars/u42.png","username":"AceCN"}}}}"#,
        )
        .expect("account");
        assert_eq!(acct.avatar_url, "https://oss-arena.5eplay.com/avatars/u42.png");

        let match_json = r#"{
            "code": 0,
            "data": {
                "main": {
                    "cs_type": 0,
                    "start_time": 1700000000,
                    "end_time": 1700001800,
                    "demo_url": "https://cdn.5eplay.com/m100.zip",
                    "map": "de_ancient",
                    "match_winner": 1,
                    "round_total": 20,
                    "group1_uids": "101,102",
                    "group1_all_score": 13,
                    "group1_fh_role": 1,
                    "group1_fh_score": 8,
                    "group1_sh_score": 5,
                    "group2_uids": "201,202",
                    "group2_all_score": 7,
                    "group2_fh_role": 0,
                    "group2_fh_score": 4,
                    "group2_sh_score": 3
                },
                "group_1": [{
                    "fight": {
                        "adr": "95.5",
                        "assist": "4",
                        "death": "10",
                        "defused_bomb": "1",
                        "explode_bomb": "0",
                        "first_death": "1",
                        "first_kill": "3",
                        "headshot": "10",
                        "kast": "80.0",
                        "kill": "20",
                        "kill_3": "2",
                        "kill_4": "0",
                        "kill_5": "0",
                        "per_headshot": "0.5",
                        "planted_bomb": "2",
                        "rws": "15.2",
                        "team_kill": "0",
                        "is_win": "1"
                    },
                    "user_info": {
                        "user_data": {
                            "uuid": "uuid-42",
                            "uid": 101,
                            "domain": "acecn",
                            "username": "AceCN",
                            "profile": { "avatarUrl": "avatars/u42.png" }
                        }
                    }
                }],
                "group_2": []
            }
        }"#;
        let payload: FiveEPlayMatchResponsePayload =
            serde_json::from_str(match_json).expect("5eplay payload");
        let built =
            build_five_eplay_match_from_payload("m100", payload, DownloadStatus::NotDownloaded)
                .expect("built");
        assert_eq!(built.game, Game::Cs2);
        assert_eq!(built.duration_in_seconds, 1800);
        assert_eq!(built.teams[0].player_ids, vec![101, 102]);
        assert_eq!(built.players[0].headshot_percentage, 50.0);
        assert_eq!(built.players[0].kill_death_ratio, 2.0);
        assert_eq!(built.players[0].kill_per_round, 1.0);
        assert!(built.players[0].has_won);
        assert_eq!(build_five_eplay_downloads(&[built], &HashSet::new()).len(), 1);
    }
}
