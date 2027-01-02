// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/fetch-last-valve-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-map-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-match-demo-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-valve-match-from-match-info-protobuf-message.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-valve-match-from-match-info-protobuf-message.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/valve-match/update-valve-players-from-steam.ts

use crate::node::cs_demo::demo::{get_demo_checksum_from_demo_path, DemoError};
use crate::node::cs_demo::protobuf::{
    MatchInfoProtobuf, MatchListProtobuf, MatchmakingServerRoundStats, ProtobufError,
    TournamentTeam,
};
use crate::node::cs_demo::sharecode::encode_match_share_code;
use crate::node::cs_demo::types::{
    unix_timestamp_to_iso8601, DownloadStatus, ErrorCode, Game, TeamNumber, ValveMatch,
    ValveMatchResult, ValvePlayer, ValvePlayerRound,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Base SteamID64 offset added to 32-bit SteamID3 account IDs (`0x0110000100000000`).
pub const STEAM_ID64_BASE: u64 = 0x0110_0001_0000_0000;

/// Public CS2 release timestamp: `2023-09-27T00:00:00Z` (1695772800 seconds since Unix epoch).
pub const PUBLIC_CS2_RELEASE_UNIX_SECONDS: i64 = 1_695_772_800;

#[derive(Debug, Error)]
pub enum ValveMatchError {
    #[error("Match info protobuf is missing round stats")]
    MissingRoundStats,
    #[error("Round stats protobuf is missing reservation message")]
    MissingReservation,
    #[error("Match info protobuf is missing watchablematchinfo")]
    MissingWatchableMatchInfo,
    #[error("Steam API error: {0}")]
    SteamApi(String),
    #[error("Protobuf decode error: {0}")]
    Protobuf(#[from] ProtobufError),
    #[error("Demo error: {0}")]
    Demo(#[from] DemoError),
}

impl ValveMatchError {
    pub const fn error_code(&self) -> ErrorCode {
        match self {
            Self::SteamApi(_) => ErrorCode::SteamApiError,
            Self::Demo(e) => e.error_code(),
            _ => ErrorCode::UnknownError,
        }
    }
}

/// Converts a 32-bit SteamID3 account ID to a decimal SteamID64 string.
pub fn steam_id3_to_steam_id64(steam_id3: u32) -> String {
    (STEAM_ID64_BASE + steam_id3 as u64).to_string()
}

/// Maps Valve GC `game_type` bitfield (`(game_type >> 8) & 0xffffff` + mode `game_type & 0xff`)
/// to its Counter-Strike map name (`get-map-name.ts`).
pub fn get_map_name(game_type: u32) -> &'static str {
    let map = (game_type >> 8) & 0x00ff_ffff;
    let game_mode = (game_type & 0xff) as u8;
    const COMPETITIVE_MODE: u8 = 8;
    const WINGMAN_MODE: u8 = 10;

    match map {
        x if x == (1 << 0) => "de_warden",
        x if x == (1 << 1) => "de_dust2",
        x if x == (1 << 2) => "de_train",
        x if x == (1 << 3) => "de_ancient",
        x if x == (1 << 4) => "de_inferno",
        x if x == (1 << 5) => "de_nuke",
        x if x == (1 << 6) => "de_vertigo",
        x if x == (1 << 7) => match game_mode {
            COMPETITIVE_MODE => "de_mirage",
            WINGMAN_MODE => "de_debris",
            _ => "Unknown",
        },
        x if x == (1 << 8) => "cs_office",
        x if x == (1 << 9) => "de_poseidon",
        x if x == (1 << 10) => "de_eldorado",
        x if x == (1 << 11) => "de_sanctum",
        x if x == (1 << 12) => "de_cache",
        x if x == (1 << 13) => "de_stronghold",
        x if x == (1 << 14) => "de_boulder",
        x if x == (1 << 15) => "de_anubis",
        x if x == (1 << 16) => "de_tuscan",
        x if x == (1 << 18) => "de_fachwerk",
        x if x == (1 << 19) => "cs_shelter",
        x if x == (1 << 20) => "de_overpass",
        x if x == (1 << 21) => "de_cbble",
        x if x == (1 << 22) => "de_canals",
        _ => "Unknown",
    }
}

/// Returns `<download_folder>/<match.name>.dem` (`get-match-demo-path.ts`).
pub fn get_match_demo_path(download_folder_path: &Path, match_name: &str) -> PathBuf {
    download_folder_path.join(format!("{match_name}.dem"))
}

/// Formats a Valve demo filename (`match730_<21-digit reservationId>_<10-digit tvPort>_<serverIp>`).
pub fn build_match_name(last_round_reservation_id: u64, tv_port: u32, server_ip: u32) -> String {
    format!("match730_{last_round_reservation_id:021}_{tv_port:010}_{server_ip}")
}

/// Returns `roundstats_legacy` if present, otherwise the last element of `roundstatsall`.
pub fn get_last_round_stats_message(
    match_info: &MatchInfoProtobuf,
) -> Option<&MatchmakingServerRoundStats> {
    match_info
        .roundstats_legacy
        .as_ref()
        .or_else(|| match_info.roundstatsall.last())
}

fn get_match_result(last_round_msg: &MatchmakingServerRoundStats) -> ValveMatchResult {
    match last_round_msg.match_result {
        None | Some(0) => ValveMatchResult::Tied,
        Some(1) => {
            if last_round_msg.b_switched_teams {
                ValveMatchResult::CtWon
            } else {
                ValveMatchResult::TWon
            }
        }
        Some(_) => {
            if last_round_msg.b_switched_teams {
                ValveMatchResult::TWon
            } else {
                ValveMatchResult::CtWon
            }
        }
    }
}

fn get_team_names(tournament_teams: &[TournamentTeam]) -> (String, String) {
    if tournament_teams.len() >= 2 {
        (
            tournament_teams[0].team_name.clone(),
            tournament_teams[1].team_name.clone(),
        )
    } else {
        ("Team CT".to_string(), "Team T".to_string())
    }
}

fn get_player_started_team_number(
    account_ids: &[u32],
    steam_id3: u32,
    switched_teams: bool,
) -> TeamNumber {
    let idx = account_ids.iter().position(|&id| id == steam_id3);
    // Index 0..4 => players that started as CT; Index 5..9 => T
    if matches!(idx, Some(i) if i < 5) {
        if switched_teams {
            TeamNumber::T
        } else {
            TeamNumber::Ct
        }
    } else if switched_teams {
        TeamNumber::Ct
    } else {
        TeamNumber::T
    }
}

fn get_player_team_number_for_round(
    player: &ValvePlayer,
    round_number: u32,
    max_rounds: u32,
) -> TeamNumber {
    if round_number <= max_rounds / 2 {
        return player.start_match_team_number;
    }
    if round_number <= max_rounds {
        return if player.start_match_team_number == TeamNumber::Ct {
            TeamNumber::T
        } else {
            TeamNumber::Ct
        };
    }

    // Handle MR3 overtimes available with official tournament events.
    let prev_idx = (round_number as usize).saturating_sub(2);
    let previous_team = player
        .rounds
        .get(prev_idx)
        .map(|r| r.team_number)
        .unwrap_or(player.start_match_team_number);
    let overtime_round_number = round_number - max_rounds;
    let is_beginning_of_overtime = overtime_round_number % 3 == 1;
    if is_beginning_of_overtime {
        if previous_team == TeamNumber::Ct {
            TeamNumber::T
        } else {
            TeamNumber::Ct
        }
    } else {
        previous_team
    }
}

/// Converts a decoded `CDataGCCStrike15_v2_MatchInfo` protobuf into a full [`ValveMatch`]
/// (`get-valve-match-from-match-info-protobuf-message.ts`).
pub fn get_valve_match_from_match_info_protobuf_message(
    match_info: &MatchInfoProtobuf,
    raw_protobuf_bytes: &[u8],
) -> Result<ValveMatch, ValveMatchError> {
    let last_round_message =
        get_last_round_stats_message(match_info).ok_or(ValveMatchError::MissingRoundStats)?;
    let last_round_reservation = last_round_message
        .reservation
        .as_ref()
        .ok_or(ValveMatchError::MissingReservation)?;
    let watchable = match_info
        .watchablematchinfo
        .as_ref()
        .ok_or(ValveMatchError::MissingWatchableMatchInfo)?;

    let mut players: Vec<ValvePlayer> = Vec::new();
    let mut current_score_started_ct: i32 = 0;
    let mut current_score_started_t: i32 = 0;

    // max_rounds is always present in CS2 messages, fallback to CS:GO 30 max rounds rule.
    let max_rounds = if last_round_message.max_rounds > 0 {
        last_round_message.max_rounds
    } else {
        30
    };

    if !match_info.roundstatsall.is_empty() {
        for (round_index, round_message) in match_info.roundstatsall.iter().enumerate() {
            let round_number = (round_index + 1) as u32;
            let mut score_started_ct = round_message.team_scores.first().copied().unwrap_or(0);
            let mut score_started_t = round_message.team_scores.get(1).copied().unwrap_or(0);
            if round_message.b_switched_teams {
                std::mem::swap(&mut score_started_ct, &mut score_started_t);
            }

            let reservation = round_message
                .reservation
                .as_ref()
                .ok_or(ValveMatchError::MissingReservation)?;

            for (player_index, &steam_id3) in reservation.account_ids.iter().enumerate() {
                if steam_id3 == 0 {
                    continue;
                }
                let steam_id64 = steam_id3_to_steam_id64(steam_id3);
                let player_pos = players.iter().position(|p| p.steam_id == steam_id64);
                let player_idx = match player_pos {
                    Some(i) => i,
                    None => {
                        let start_team = get_player_started_team_number(
                            &last_round_reservation.account_ids,
                            steam_id3,
                            last_round_message.b_switched_teams,
                        );
                        players.push(ValvePlayer {
                            steam_id: steam_id64,
                            name: format!("Player {}", player_index + 1),
                            avatar: String::new(),
                            kill_count: 0,
                            assist_count: 0,
                            death_count: 0,
                            headshot_count: 0,
                            mvp: 0,
                            score: 0,
                            start_match_team_number: start_team,
                            rounds: Vec::new(),
                        });
                        players.len() - 1
                    }
                };

                let player = &mut players[player_idx];
                let has_won = if player.start_match_team_number == TeamNumber::Ct {
                    current_score_started_ct != score_started_ct
                } else {
                    current_score_started_t != score_started_t
                };

                let kills_val = round_message.kills.get(player_index).copied().unwrap_or(0);
                let deaths_val = round_message.deaths.get(player_index).copied().unwrap_or(0);
                let assists_val = round_message.assists.get(player_index).copied().unwrap_or(0);
                let hs_val = round_message
                    .enemy_headshots
                    .get(player_index)
                    .copied()
                    .unwrap_or(player.headshot_count);
                let mvps_val = round_message.mvps.get(player_index).copied().unwrap_or(0);
                let scores_val = round_message.scores.get(player_index).copied().unwrap_or(0);

                let team_number = get_player_team_number_for_round(player, round_number, max_rounds);
                let round = ValvePlayerRound {
                    number: round_number,
                    kill_count: (kills_val - player.kill_count).max(0),
                    death_count: deaths_val - player.death_count,
                    assist_count: assists_val - player.assist_count,
                    headshot_count: hs_val - player.headshot_count,
                    mvp_count: mvps_val - player.mvp,
                    has_won,
                    team_number,
                };
                player.rounds.push(round);

                player.kill_count = kills_val;
                player.death_count = deaths_val;
                player.assist_count = assists_val;
                player.score = scores_val;
                player.mvp = mvps_val;
                if round_message.enemy_headshots.len() > player_index {
                    player.headshot_count = round_message.enemy_headshots[player_index];
                }
            }

            current_score_started_ct = score_started_ct;
            current_score_started_t = score_started_t;
        }
    } else {
        // Legacy protobuf definitions without per-round stats
        current_score_started_ct = last_round_message.team_scores.first().copied().unwrap_or(0);
        current_score_started_t = last_round_message.team_scores.get(1).copied().unwrap_or(0);

        for (player_index, &steam_id3) in last_round_reservation.account_ids.iter().enumerate() {
            if steam_id3 == 0 {
                continue;
            }
            let start_team =
                get_player_started_team_number(&last_round_reservation.account_ids, steam_id3, false);
            players.push(ValvePlayer {
                steam_id: steam_id3_to_steam_id64(steam_id3),
                name: format!("Player {}", player_index + 1),
                avatar: String::new(),
                kill_count: last_round_message.kills.get(player_index).copied().unwrap_or(0),
                assist_count: last_round_message
                    .assists
                    .get(player_index)
                    .copied()
                    .unwrap_or(0),
                death_count: last_round_message
                    .deaths
                    .get(player_index)
                    .copied()
                    .unwrap_or(0),
                headshot_count: last_round_message
                    .enemy_headshots
                    .get(player_index)
                    .copied()
                    .unwrap_or(0),
                mvp: last_round_message.mvps.get(player_index).copied().unwrap_or(0),
                score: last_round_message.scores.get(player_index).copied().unwrap_or(0),
                start_match_team_number: start_team,
                rounds: Vec::new(),
            });
        }
    }

    let match_id = match_info.matchid;
    let date_ts = match_info.matchtime as i64;
    let duration_in_seconds = last_round_message.match_duration;
    let game_type = last_round_reservation.game_type;
    let tv_port = watchable.tv_port;
    let server_ip = watchable.server_ip;
    let last_round_reservation_id = last_round_message.reservationid;
    let demo_url = last_round_message.map.clone();
    let demo_name = build_match_name(last_round_reservation_id, tv_port, server_ip);
    let sharecode = encode_match_share_code(match_id, last_round_reservation_id, tv_port);
    let result = get_match_result(last_round_message);
    let (team_name_started_ct, team_name_started_t) =
        get_team_names(&last_round_reservation.tournament_teams);

    let game = if date_ts >= PUBLIC_CS2_RELEASE_UNIX_SECONDS {
        Game::Cs2
    } else {
        Game::Csgo
    };

    Ok(ValveMatch {
        id: match_id.to_string(),
        demo_checksum: None,
        game,
        date: unix_timestamp_to_iso8601(date_ts),
        duration_in_seconds,
        result,
        score_team_started_ct: current_score_started_ct,
        score_team_started_t: current_score_started_t,
        kill_count: last_round_message.kills.iter().sum(),
        assist_count: last_round_message.assists.iter().sum(),
        death_count: last_round_message.deaths.iter().sum(),
        demo_url,
        map_name: get_map_name(game_type).to_string(),
        sharecode,
        name: demo_name,
        players,
        team_name_started_t,
        team_name_started_ct,
        download_status: DownloadStatus::NotDownloaded,
        protobuf_bytes: raw_protobuf_bytes.to_vec(),
    })
}

/// Decodes raw `.dem.info` protobuf bytes directly into a [`ValveMatch`].
pub fn parse_valve_match_from_info_bytes(bytes: &[u8]) -> Result<ValveMatch, ValveMatchError> {
    let msg = MatchInfoProtobuf::decode(bytes)?;
    get_valve_match_from_match_info_protobuf_message(&msg, bytes)
}

/// Steam account summary used when enriching Valve match players (`update-valve-players-from-steam.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccountRecord {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
}

/// Trait abstracting cached DB + Steam Web API lookup for player display names/avatars.
pub trait SteamAccountResolver {
    fn fetch_cached_accounts(&self, steam_ids: &[String]) -> Vec<SteamAccountRecord>;
    fn fetch_remote_accounts(
        &self,
        steam_ids: &[String],
    ) -> Result<Vec<SteamAccountRecord>, ValveMatchError>;
    fn save_accounts(&self, accounts: &[SteamAccountRecord]);
}

/// Enriches `players` with Steam display names and avatars, marking missing remote profiles
/// as `"Deleted account"` (`update-valve-players-from-steam.ts`).
pub fn update_valve_players_from_steam<R: SteamAccountResolver>(
    players: &mut [ValvePlayer],
    resolver: &R,
) -> Result<(), ValveMatchError> {
    let steam_ids: Vec<String> = players.iter().map(|p| p.steam_id.clone()).collect();
    let mut accounts = resolver.fetch_cached_accounts(&steam_ids);

    let needs_fetch = steam_ids
        .iter()
        .any(|id| !accounts.iter().any(|acc| acc.steam_id == *id));

    if needs_fetch {
        match resolver.fetch_remote_accounts(&steam_ids) {
            Ok(fetched) => {
                if fetched.is_empty() {
                    return Ok(());
                }
                resolver.save_accounts(&fetched);
                accounts = fetched;
            }
            Err(ValveMatchError::SteamApi(_)) => {
                // Upstream intentionally swallows SteamApiError while rethrowing other errors.
                return Ok(());
            }
            Err(other) => return Err(other),
        }
    }

    for player in players.iter_mut() {
        if let Some(account) = accounts.iter().find(|a| a.steam_id == player.steam_id) {
            player.name = account.name.clone();
            player.avatar = account.avatar.clone();
        } else {
            player.name = "Deleted account".to_string();
        }
    }
    Ok(())
}

/// Determines the download status of a Valve match given the local download folder and URL expiry check
/// (`fetch-last-valve-matches.ts`).
pub fn resolve_valve_match_download_status<F>(
    download_folder_path: Option<&Path>,
    valve_match: &ValveMatch,
    is_link_expired: F,
) -> DownloadStatus
where
    F: FnOnce(&str) -> bool,
{
    if let Some(folder) = download_folder_path {
        let demo_path = get_match_demo_path(folder, &valve_match.name);
        let info_path = PathBuf::from(format!("{}.info", demo_path.to_string_lossy()));
        if demo_path.exists() && info_path.exists() {
            return DownloadStatus::Downloaded;
        }
    }

    if is_link_expired(&valve_match.demo_url) {
        DownloadStatus::Expired
    } else {
        DownloadStatus::NotDownloaded
    }
}

/// Builds enriched [`ValveMatch`] records from a `CMsgGCCStrike15_v2_MatchList` protobuf
/// (`fetch-last-valve-matches.ts`).
pub fn build_valve_matches_from_match_list<R, F>(
    match_list: &MatchListProtobuf,
    download_folder_path: Option<&Path>,
    resolver: &R,
    mut is_link_expired: F,
) -> Result<Vec<ValveMatch>, ValveMatchError>
where
    R: SteamAccountResolver,
    F: FnMut(&str) -> bool,
{
    let mut matches = Vec::with_capacity(match_list.matches.len());
    for match_msg in &match_list.matches {
        let raw_bytes = match_msg.encode();
        let mut valve_match =
            get_valve_match_from_match_info_protobuf_message(match_msg, &raw_bytes)?;
        update_valve_players_from_steam(&mut valve_match.players, resolver)?;

        valve_match.download_status = resolve_valve_match_download_status(
            download_folder_path,
            &valve_match,
            |url| is_link_expired(url),
        );

        if let Some(folder) = download_folder_path {
            let demo_path = get_match_demo_path(folder, &valve_match.name);
            if demo_path.exists() {
                match get_demo_checksum_from_demo_path(&demo_path) {
                    Ok(checksum) => valve_match.demo_checksum = Some(checksum),
                    Err(DemoError::InvalidDemoHeader { .. }) => {}
                    Err(other) => return Err(ValveMatchError::Demo(other)),
                }
            }
        }
        matches.push(valve_match);
    }
    Ok(matches)
}
