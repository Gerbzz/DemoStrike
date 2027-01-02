// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit/download-last-faceit-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit/fetch-faceit-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/faceit/fetch-last-faceit-matches.ts

use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use super::download::{Download, FaceitDownload};
use super::faceit_web_api::{
    FaceitFactionUnionDTO, FaceitGameId, FaceitMatchDTO, FaceitMatchHistoryDTO, FaceitMatchStatsDTO,
};
use super::types::{DownloadStatus, Game, unix_timestamp_to_iso};

/// FACEIT player match statistics (`common/types/faceit-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

/// FACEIT team scoreboard entry (`common/types/faceit-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitTeam {
    pub id: String,
    pub name: String,
    pub score: i32,
    pub first_half_score: i32,
    pub second_half_score: i32,
    pub overtime_score: i32,
}

/// Domain FACEIT match record (`common/types/faceit-match.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: i64,
    pub demo_url: String,
    pub map_name: String,
    pub game_mode: String,
    pub url: String,
    pub players: Vec<FaceitPlayer>,
    pub teams: Vec<FaceitTeam>,
    pub winner_id: String,
    pub winner_name: String,
    pub download_status: DownloadStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FaceitMatchBuildError {
    #[error("No rounds found")]
    NoRoundsFound,
}

/// Extracts a `player_id -> avatar_url` map handling both v1 (`roster_v1`) and current (`roster`)
/// factions (`getAvatarUrlPerPlayerId` in `node/faceit/fetch-faceit-match.ts`).
pub fn get_avatar_url_per_player_id(match_dto: &FaceitMatchDTO) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for faction in [&match_dto.teams.faction1, &match_dto.teams.faction2] {
        match faction {
            FaceitFactionUnionDTO::V1(v1) => {
                for player in &v1.roster_v1 {
                    map.insert(player.guid.clone(), player.avatar.clone());
                }
            }
            FaceitFactionUnionDTO::Current(curr) => {
                for player in &curr.roster {
                    map.insert(player.player_id.clone(), player.avatar.clone());
                }
            }
        }
    }
    map
}

/// Removes a Steam Workshop map prefix (`workshop/<digits>/<mapName>`) if present.
pub fn strip_workshop_map_prefix(map_name: &str) -> &str {
    if let Some(after_workshop) = map_name.strip_prefix("workshop/")
        && let Some((digits, rest)) = after_workshop.split_once('/')
        && !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
    {
        return rest;
    }
    map_name
}

fn parse_u32(value: &str) -> u32 {
    value.trim().parse::<u32>().unwrap_or(0)
}

fn parse_i32(value: &str) -> i32 {
    value.trim().parse::<i32>().unwrap_or(0)
}

fn parse_f64(value: &str) -> f64 {
    value.trim().parse::<f64>().unwrap_or(0.0)
}

/// Converts FACEIT match + stats DTOs into a domain `FaceitMatch`
/// (`buildFaceitMatchFromFaceitDTOs` in `node/faceit/fetch-faceit-match.ts`).
pub fn build_faceit_match_from_dtos(
    match_dto: &FaceitMatchDTO,
    stats_dto: &FaceitMatchStatsDTO,
    download_status: DownloadStatus,
) -> Result<FaceitMatch, FaceitMatchBuildError> {
    let first_round = stats_dto
        .rounds
        .first()
        .ok_or(FaceitMatchBuildError::NoRoundsFound)?;

    let avatar_map = get_avatar_url_per_player_id(match_dto);
    let mut players = Vec::new();
    let mut teams = Vec::new();
    let mut winner_name = String::new();
    let mut winner_id = String::new();

    for team in &first_round.teams {
        if team.team_stats.team_win == "1" {
            winner_name = team.team_stats.team.clone();
            winner_id = team.team_id.clone();
        }

        teams.push(FaceitTeam {
            id: team.team_id.clone(),
            name: team.team_stats.team.clone(),
            score: parse_i32(&team.team_stats.final_score),
            first_half_score: parse_i32(&team.team_stats.first_half_score),
            overtime_score: parse_i32(&team.team_stats.overtime_score),
            second_half_score: parse_i32(&team.team_stats.second_half_score),
        });

        for player in &team.players {
            let ps = &player.player_stats;
            players.push(FaceitPlayer {
                id: player.player_id.clone(),
                name: player.nickname.clone(),
                team_id: team.team_id.clone(),
                team_name: team.team_stats.team.clone(),
                avatar_url: avatar_map.get(&player.player_id).cloned().unwrap_or_default(),
                kill_count: parse_u32(&ps.kills),
                assist_count: parse_u32(&ps.assists),
                death_count: parse_u32(&ps.deaths),
                headshot_count: parse_u32(&ps.headshots),
                headshot_percentage: parse_f64(&ps.headshots_percentage),
                kill_death_ratio: parse_f64(&ps.kd_ratio),
                mvp_count: parse_u32(&ps.mvps),
                kill_per_round: parse_f64(&ps.kr_ratio),
                three_kill_count: parse_u32(&ps.triple_kills),
                four_kill_count: parse_u32(&ps.quadro_kills),
                five_kill_count: parse_u32(&ps.penta_kills),
            });
        }
    }

    let demo_url = match_dto
        .demo_url
        .as_ref()
        .and_then(|urls| urls.first())
        .cloned()
        .unwrap_or_default();

    let map_name = strip_workshop_map_prefix(&first_round.round_stats.map).to_string();

    Ok(FaceitMatch {
        game: if match_dto.game == FaceitGameId::Cs2 {
            Game::Cs2
        } else {
            Game::Csgo
        },
        date: unix_timestamp_to_iso(match_dto.started_at),
        id: match_dto.match_id.clone(),
        map_name,
        demo_url,
        players,
        teams,
        game_mode: first_round.game_mode.clone(),
        url: match_dto.faceit_url.replace("{lang}", "en"),
        duration_in_seconds: match_dto.finished_at - match_dto.started_at,
        winner_name,
        winner_id,
        download_status,
    })
}

/// Returns match IDs present in FACEIT player history that are not yet stored in the local database
/// (`node/faceit/fetch-last-faceit-matches.ts`).
pub fn select_missing_faceit_match_ids<'a>(
    history: &'a [FaceitMatchHistoryDTO],
    existing_match_ids: &HashSet<String>,
) -> Vec<&'a str> {
    history
        .iter()
        .filter(|item| !existing_match_ids.contains(&item.match_id))
        .map(|item| item.match_id.as_str())
        .collect()
}

/// Filters fetched FACEIT matches into download queue items excluding already-downloaded matches
/// (`node/faceit/download-last-faceit-matches.ts`).
pub fn build_faceit_downloads(
    matches: &[FaceitMatch],
    downloaded_match_ids: &HashSet<String>,
) -> Vec<Download> {
    matches
        .iter()
        .filter(|m| {
            m.download_status == DownloadStatus::NotDownloaded
                && !downloaded_match_ids.contains(&m.id)
        })
        .map(|m| {
            Download::Faceit(FaceitDownload {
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
    use super::super::faceit_web_api::{
        FaceitFactionDTO, FaceitMatchStatsDTO, FaceitMatchTeamsDTO, FaceitResultDTO,
        FaceitRosterDTO, FaceitScoreDTO,
    };

    #[test]
    fn strip_workshop_prefix_handles_workshop_and_plain_maps() {
        assert_eq!(strip_workshop_map_prefix("workshop/3070244462/de_mirage"), "de_mirage");
        assert_eq!(strip_workshop_map_prefix("de_inferno"), "de_inferno");
        assert_eq!(strip_workshop_map_prefix("workshop/notdigits/de_nuke"), "workshop/notdigits/de_nuke");
    }

    #[test]
    fn build_faceit_match_and_downloads_map_all_fields() {
        let match_dto = FaceitMatchDTO {
            demo_url: Some(vec!["https://cdn.faceit.com/1-abc.dem.zst".to_string()]),
            faceit_url: "https://www.faceit.com/{lang}/cs2/room/1-abc".to_string(),
            game: FaceitGameId::Cs2,
            match_id: "1-abc".to_string(),
            results: FaceitResultDTO {
                score: FaceitScoreDTO {
                    faction1: 13,
                    faction2: 9,
                },
                winner: "faction1".to_string(),
            },
            started_at: 1_700_000_000,
            finished_at: 1_700_002_100,
            status: "FINISHED".to_string(),
            teams: FaceitMatchTeamsDTO {
                faction1: FaceitFactionUnionDTO::Current(FaceitFactionDTO {
                    faction_id: "t1".to_string(),
                    avatar: String::new(),
                    leader: "p1".to_string(),
                    name: "Alpha".to_string(),
                    roster: vec![FaceitRosterDTO {
                        player_id: "p1".to_string(),
                        nickname: "Hero".to_string(),
                        avatar: "https://img/hero.png".to_string(),
                        game_player_id: "76561198000000001".to_string(),
                        game_player_name: "Hero".to_string(),
                        game_skill_level: 10,
                        anticheat_required: true,
                    }],
                }),
                faction2: FaceitFactionUnionDTO::Current(FaceitFactionDTO {
                    faction_id: "t2".to_string(),
                    avatar: String::new(),
                    leader: "p2".to_string(),
                    name: "Beta".to_string(),
                    roster: vec![],
                }),
            },
        };

        let stats_dto: FaceitMatchStatsDTO = serde_json::from_str(
            r#"{
                "rounds": [{
                    "game_mode": "5v5",
                    "round_stats": { "Map": "workshop/999/de_anubis", "Winner": "t1" },
                    "teams": [{
                        "team_id": "t1",
                        "team_stats": {
                            "Final Score": "13",
                            "First Half Score": "8",
                            "Overtime score": "0",
                            "Second Half Score": "5",
                            "Team": "Alpha",
                            "Team Headshots": "45",
                            "Team Win": "1"
                        },
                        "players": [{
                            "nickname": "Hero",
                            "player_id": "p1",
                            "player_stats": {
                                "Assists": "3",
                                "Deaths": "10",
                                "Headshots": "12",
                                "Headshots %": "60",
                                "K/D Ratio": "2.0",
                                "K/R Ratio": "0.91",
                                "Kills": "20",
                                "MVPs": "4",
                                "Penta Kills": "0",
                                "Quadro Kills": "1",
                                "Result": "1",
                                "Triple Kills": "2"
                            }
                        }]
                    }]
                }]
            }"#,
        )
        .expect("stats");

        let built =
            build_faceit_match_from_dtos(&match_dto, &stats_dto, DownloadStatus::NotDownloaded)
                .expect("build");
        assert_eq!(built.map_name, "de_anubis");
        assert_eq!(built.url, "https://www.faceit.com/en/cs2/room/1-abc");
        assert_eq!(built.duration_in_seconds, 2100);
        assert_eq!(built.winner_name, "Alpha");
        assert_eq!(built.players[0].avatar_url, "https://img/hero.png");
        assert_eq!(built.players[0].kill_count, 20);

        let downloads = build_faceit_downloads(&[built.clone()], &HashSet::new());
        assert_eq!(downloads.len(), 1);
        assert_eq!(downloads[0].match_id(), "1-abc");

        let mut already = HashSet::new();
        already.insert("1-abc".to_string());
        assert!(build_faceit_downloads(&[built], &already).is_empty());
    }
}
