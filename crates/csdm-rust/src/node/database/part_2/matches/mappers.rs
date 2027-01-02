use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::super::sql::format_iso_millis;
use super::super::types::{DemoRow, DemoSource, DemoType, Game, Team, TeamNumber};
use super::table::{MatchRow, MatchTableRow};

pub type CollateralKillPerMatch = HashMap<String, i32>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTable {
    pub checksum: String,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub game: Game,
    pub analyze_date: String,
    pub assist_count: i32,
    pub client_name: String,
    pub comment: String,
    pub date: String,
    pub players: Vec<MatchTablePlayer>,
    pub death_count: i32,
    pub kill_count: i32,
    pub collateral_kill_count: i32,
    pub duration: f64,
    pub demo_file_path: String,
    pub map_name: String,
    pub name: String,
    pub server_name: String,
    pub source: DemoSource,
    pub tickrate: i32,
    pub frame_rate: f64,
    pub tick_count: i32,
    pub game_mode: String,
    pub is_ranked: bool,
    pub banned_player_count: i32,
    #[serde(rename = "teamAName")]
    pub team_a_name: String,
    #[serde(rename = "teamAScore")]
    pub team_a_score: i32,
    #[serde(rename = "teamBName")]
    pub team_b_name: String,
    #[serde(rename = "teamBScore")]
    pub team_b_score: i32,
    pub share_code: String,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub three_kill_count: i32,
    pub hltv_rating_2: f64,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSummary {
    pub checksum: String,
    pub demo_file_path: String,
    pub game: Game,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub map_name: String,
    pub client_name: String,
    pub network_protocol: i32,
    pub server_name: String,
    pub tick_count: i32,
    pub date: String,
    pub kill_count: i32,
    pub assist_count: i32,
    pub death_count: i32,
    pub collateral_kill_count: i32,
    pub duration: f64,
    pub analyze_date: String,
    pub shot_count: i32,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub frame_rate: f64,
    pub tickrate: i32,
    pub game_mode: String,
    pub is_ranked: bool,
    pub max_rounds: i32,
    pub share_code: String,
    pub has_vac_live_ban: bool,
    pub map_geometry_checksum: Option<String>,
    pub team_a: Team,
    pub team_b: Team,
    pub comment: String,
    pub tag_ids: Vec<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-row-to-match.ts
pub fn match_row_to_match(
    demo: &DemoRow,
    match_row: &MatchRow,
    team_a: Team,
    team_b: Team,
    collateral_kill_count_per_match: &CollateralKillPerMatch,
    comment: Option<&str>,
    tag_ids: Vec<String>,
) -> MatchSummary {
    MatchSummary {
        checksum: match_row.checksum.clone(),
        demo_file_path: match_row.demo_path.clone(),
        game: demo.game,
        name: demo.name.clone(),
        source: demo.source,
        demo_type: demo.demo_type,
        map_name: demo.map_name.clone(),
        client_name: demo.client_name.clone(),
        network_protocol: demo.network_protocol,
        server_name: demo.server_name.clone(),
        tick_count: demo.tick_count,
        date: format_iso_millis(&demo.date),
        kill_count: match_row.kill_count,
        assist_count: match_row.assist_count,
        death_count: match_row.death_count,
        collateral_kill_count: collateral_kill_count_per_match
            .get(&match_row.checksum)
            .copied()
            .unwrap_or(0),
        duration: demo.duration,
        analyze_date: format_iso_millis(&match_row.analyze_date),
        shot_count: match_row.shot_count,
        winner_name: match_row.winner_name.clone(),
        winner_side: match_row.winner_side,
        frame_rate: demo.framerate,
        tickrate: if demo.tickrate > 0 { demo.tickrate } else { 64 },
        game_mode: match_row.game_mode_str.as_str().to_owned(),
        is_ranked: match_row.is_ranked,
        max_rounds: match_row.max_rounds,
        share_code: demo.share_code.clone().unwrap_or_default(),
        has_vac_live_ban: match_row.has_vac_live_ban,
        map_geometry_checksum: match_row.map_geometry_checksum.clone(),
        team_a,
        team_b,
        comment: comment.unwrap_or_default().to_owned(),
        tag_ids,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table-row-to-match-table.ts
pub fn match_table_row_to_match_table(
    row: MatchTableRow,
    tag_ids: Vec<String>,
    collateral_kill_count_per_match: &CollateralKillPerMatch,
    players_per_match: &HashMap<String, Vec<MatchTablePlayer>>,
) -> MatchTable {
    let collateral_kill_count = collateral_kill_count_per_match
        .get(&row.checksum)
        .copied()
        .unwrap_or(0);
    let players = players_per_match
        .get(&row.checksum)
        .cloned()
        .unwrap_or_default();
    MatchTable {
        checksum: row.checksum,
        demo_type: row.demo_type,
        game: row.game,
        analyze_date: format_iso_millis(&row.analyze_date),
        assist_count: row.assist_count,
        client_name: row.client_name,
        comment: row.comment.unwrap_or_default(),
        date: format_iso_millis(&row.date),
        players,
        death_count: row.death_count,
        kill_count: row.kill_count,
        collateral_kill_count,
        duration: row.duration,
        demo_file_path: row.demo_path,
        map_name: row.map_name,
        name: row.name,
        server_name: row.server_name,
        source: row.source,
        tickrate: row.tickrate,
        frame_rate: row.framerate,
        tick_count: row.tick_count,
        game_mode: row.game_mode_str.as_str().to_owned(),
        is_ranked: row.is_ranked,
        banned_player_count: row.banned_player_count.unwrap_or(0),
        team_a_name: row.team_a_name,
        team_a_score: row.team_a_score,
        team_b_name: row.team_b_name,
        team_b_score: row.team_b_score,
        share_code: row.share_code.unwrap_or_default(),
        five_kill_count: row.five_kill_count,
        four_kill_count: row.four_kill_count,
        three_kill_count: row.three_kill_count,
        hltv_rating_2: row.hltv_rating_2,
        tag_ids,
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::super::super::types::{GameMode, GameType, TeamLetter};
    use super::*;

    #[test]
    fn match_row_mapper_defaults_zero_tickrate_to_64() {
        let dt = chrono::Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
        let demo = DemoRow {
            checksum: "chk".to_owned(),
            name: "demo.dem".to_owned(),
            game: Game::Cs2,
            source: DemoSource::Valve,
            demo_type: DemoType::Gotv,
            date: dt,
            network_protocol: 1,
            build_number: 14000,
            server_name: "Valve".to_owned(),
            client_name: "GOTV".to_owned(),
            tick_count: 10000,
            tickrate: 0,
            framerate: 64.0,
            duration: 1800.0,
            map_name: "de_mirage".to_owned(),
            share_code: None,
        };
        let m = MatchRow {
            checksum: "chk".to_owned(),
            demo_path: "C:/demos/demo.dem".to_owned(),
            game_type: GameType::Classic,
            game_mode: 1,
            game_mode_str: GameMode::Competitive,
            is_ranked: true,
            kill_count: 50,
            death_count: 50,
            assist_count: 10,
            shot_count: 500,
            winner_name: "Alpha".to_owned(),
            winner_side: TeamNumber::Ct,
            analyze_date: dt,
            overtime_count: 0,
            max_rounds: 24,
            has_vac_live_ban: false,
            map_geometry_checksum: None,
        };
        let ta = Team {
            id: "1".to_owned(),
            match_checksum: "chk".to_owned(),
            current_side: TeamNumber::Ct,
            name: "Alpha".to_owned(),
            letter: TeamLetter::A,
            score: 13,
            score_first_half: 7,
            score_second_half: 6,
        };
        let tb = Team {
            id: "2".to_owned(),
            match_checksum: "chk".to_owned(),
            current_side: TeamNumber::T,
            name: "Beta".to_owned(),
            letter: TeamLetter::B,
            score: 10,
            score_first_half: 5,
            score_second_half: 5,
        };
        let summary = match_row_to_match(&demo, &m, ta, tb, &HashMap::new(), None, vec!["t1".to_owned()]);
        assert_eq!(summary.tickrate, 64);
        assert_eq!(summary.share_code, "");
        assert_eq!(summary.comment, "");
        assert_eq!(summary.collateral_kill_count, 0);
    }

    #[test]
    fn match_table_row_mapper_roundtrips_json() {
        let dt = chrono::Utc.with_ymd_and_hms(2026, 2, 1, 0, 0, 0).unwrap();
        let row = MatchTableRow {
            checksum: "chk".to_owned(),
            name: "m".to_owned(),
            game: Game::Cs2,
            source: DemoSource::FaceIt,
            demo_type: DemoType::Gotv,
            date: dt,
            network_protocol: 1,
            build_number: 1,
            server_name: "s".to_owned(),
            client_name: "c".to_owned(),
            tick_count: 100,
            tickrate: 64,
            framerate: 64.0,
            duration: 1000.0,
            map_name: "de_dust2".to_owned(),
            share_code: Some("CSGO-123".to_owned()),
            demo_path: "/m.dem".to_owned(),
            game_type: GameType::Classic,
            game_mode: 1,
            game_mode_str: GameMode::Premier,
            is_ranked: true,
            kill_count: 10,
            death_count: 10,
            assist_count: 2,
            shot_count: 100,
            winner_name: "A".to_owned(),
            winner_side: TeamNumber::Ct,
            analyze_date: dt,
            overtime_count: 0,
            max_rounds: 24,
            has_vac_live_ban: false,
            banned_player_count: None,
            comment: None,
            team_a_name: "A".to_owned(),
            team_a_score: 13,
            team_b_name: "B".to_owned(),
            team_b_score: 8,
            five_kill_count: 1,
            four_kill_count: 2,
            three_kill_count: 3,
            hltv_rating_2: 1.15,
        };
        let mut collat = HashMap::new();
        collat.insert("chk".to_owned(), 2);
        let mapped = match_table_row_to_match_table(row, vec!["tag".to_owned()], &collat, &HashMap::new());
        assert_eq!(mapped.banned_player_count, 0);
        assert_eq!(mapped.collateral_kill_count, 2);
        let back: MatchTable = serde_json::from_str(&serde_json::to_string(&mapped).unwrap()).unwrap();
        assert_eq!(back, mapped);
    }
}
