use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::{
    DemoSource, DemoType, EconomyType, Game, GameMode, PlaybackAction, PlayerWatchInfo,
    RankingFilter, RoundEndReason, TeamNumber,
};

pub const MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS: f64 = 15.0;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/apply-match-filters.ts
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilters {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub demo_types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub ranking: Option<RankingFilter>,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<i32>,
}

/// Appends the `WHERE` predicates and optional `checksum_tags` `LEFT JOIN` for `MatchFilters`.
pub fn apply_match_filters(
    filters: &MatchFilters,
    params: &mut ParamCollector,
    joins: &mut Vec<String>,
    wheres: &mut Vec<String>,
) {
    if let (Some(start), Some(end)) = (
        filters.start_date.as_deref().filter(|s| !s.is_empty()),
        filters.end_date.as_deref().filter(|s| !s.is_empty()),
    ) {
        let s = params.bind(start);
        let e = params.bind(end);
        wheres.push(format!("demos.date between {s} and {e}"));
    }
    if let Some(ranking) = filters.ranking
        && ranking != RankingFilter::All
    {
        let r = params.bind(ranking == RankingFilter::Ranked);
        wheres.push(format!("\"matches\".\"is_ranked\" = {r}"));
    }
    if !filters.demo_sources.is_empty() {
        let list = params.bind_in(filters.demo_sources.iter().map(|s| s.as_str()));
        wheres.push(format!("\"demos\".\"source\" IN {list}"));
    }
    if !filters.games.is_empty() {
        let list = params.bind_in(filters.games.iter().map(|g| g.as_str()));
        wheres.push(format!("\"demos\".\"game\" IN {list}"));
    }
    if !filters.demo_types.is_empty() {
        let list = params.bind_in(filters.demo_types.iter().map(|t| t.as_str()));
        wheres.push(format!("\"demos\".\"type\" IN {list}"));
    }
    if !filters.game_modes.is_empty() {
        let list = params.bind_in(filters.game_modes.iter().map(|m| m.as_str()));
        wheres.push(format!("\"matches\".\"game_mode_str\" IN {list}"));
    }
    if !filters.max_rounds.is_empty() {
        let list = params.bind_in(filters.max_rounds.iter().copied());
        wheres.push(format!("\"matches\".\"max_rounds\" IN {list}"));
    }
    if !filters.tag_ids.is_empty() {
        joins.push("LEFT JOIN \"checksum_tags\" ON \"checksum_tags\".\"checksum\" = \"matches\".\"checksum\"".to_owned());
        let list = params.bind_in(filters.tag_ids.iter().cloned());
        wheres.push(format!("\"checksum_tags\".\"tag_id\" IN {list}"));
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-duels-matrix-rows.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixRow {
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_team_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_team_side: TeamNumber,
    pub kill_count: i32,
    pub death_count: i32,
}

pub fn build_fetch_match_duels_matrix_rows_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c1 = p.bind(checksum);
    let c2 = p.bind(checksum);
    let c3 = p.bind(checksum);
    p.finish(format!(
        "SELECT \"p1\".\"steam_id\" AS \"killerSteamId\", COALESCE(\"p1_overrides\".\"name\", \"p1\".\"name\") AS \"killerName\", \"t1\".\"current_side\" AS \"killerTeamSide\", \"p2\".\"steam_id\" AS \"victimSteamId\", COALESCE(\"p2_overrides\".\"name\", \"p2\".\"name\") AS \"victimName\", \"t2\".\"current_side\" AS \"victimTeamSide\", COUNT(DISTINCT k.id) AS \"killCount\", COUNT(DISTINCT k2.id) AS \"deathCount\" FROM \"players\" AS \"p1\" LEFT JOIN \"steam_account_overrides\" AS \"p1_overrides\" ON \"p1\".\"steam_id\" = \"p1_overrides\".\"steam_id\" INNER JOIN \"teams\" AS \"t1\" ON \"p1\".\"match_checksum\" = \"t1\".\"match_checksum\" AND \"p1\".\"team_name\" = \"t1\".\"name\" INNER JOIN \"players\" AS \"p2\" ON \"p1\".\"match_checksum\" = \"p2\".\"match_checksum\" LEFT JOIN \"steam_account_overrides\" AS \"p2_overrides\" ON \"p2\".\"steam_id\" = \"p2_overrides\".\"steam_id\" INNER JOIN \"teams\" AS \"t2\" ON \"p2\".\"match_checksum\" = \"t2\".\"match_checksum\" AND \"p2\".\"team_name\" = \"t2\".\"name\" LEFT JOIN \"kills\" AS \"k\" ON \"p1\".\"steam_id\" = \"k\".\"killer_steam_id\" AND \"p2\".\"steam_id\" = \"k\".\"victim_steam_id\" AND \"k\".\"match_checksum\" = {c1} LEFT JOIN \"kills\" AS \"k2\" ON \"p2\".\"steam_id\" = \"k2\".\"killer_steam_id\" AND \"p1\".\"steam_id\" = \"k2\".\"victim_steam_id\" AND \"k2\".\"match_checksum\" = {c2} WHERE \"p2\".\"match_checksum\" = {c3} AND \"p1\".\"team_name\" != \"p2\".\"team_name\" GROUP BY \"p1\".\"steam_id\", \"p1\".\"team_name\", \"killerName\", \"t1\".\"current_side\", \"p2\".\"steam_id\", \"p2\".\"team_name\", \"victimName\", \"t2\".\"current_side\" ORDER BY \"p1\".\"team_name\", \"killerName\", \"p1\".\"steam_id\", \"p2\".\"team_name\", \"victimName\", \"p2\".\"steam_id\""
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-flashbang-matrix-rows.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixRow {
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_team_side: TeamNumber,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_team_side: TeamNumber,
    pub duration: f64,
}

pub fn build_fetch_match_flashbang_matrix_rows_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c1 = p.bind(checksum);
    let c2 = p.bind(checksum);
    p.finish(format!(
        "SELECT \"p1\".\"steam_id\" AS \"flasherSteamId\", COALESCE(\"p1_overrides\".\"name\", \"p1\".\"name\") AS \"flasherName\", \"t1\".\"current_side\" AS \"flasherTeamSide\", \"p2\".\"steam_id\" AS \"flashedSteamId\", COALESCE(\"p2_overrides\".\"name\", \"p2\".\"name\") AS \"flashedName\", \"t2\".\"current_side\" AS \"flashedTeamSide\", COALESCE(ROUND(AVG(pb.duration)::numeric, 2), 0) AS \"duration\" FROM \"players\" AS \"p1\" LEFT JOIN \"steam_account_overrides\" AS \"p1_overrides\" ON \"p1\".\"steam_id\" = \"p1_overrides\".\"steam_id\" INNER JOIN \"teams\" AS \"t1\" ON \"p1\".\"match_checksum\" = \"t1\".\"match_checksum\" AND \"p1\".\"team_name\" = \"t1\".\"name\" INNER JOIN \"players\" AS \"p2\" ON \"p1\".\"match_checksum\" = \"p2\".\"match_checksum\" LEFT JOIN \"steam_account_overrides\" AS \"p2_overrides\" ON \"p2\".\"steam_id\" = \"p2_overrides\".\"steam_id\" INNER JOIN \"teams\" AS \"t2\" ON \"p2\".\"match_checksum\" = \"t2\".\"match_checksum\" AND \"p2\".\"team_name\" = \"t2\".\"name\" LEFT JOIN \"player_blinds\" AS \"pb\" ON \"p1\".\"steam_id\" = \"pb\".\"flasher_steam_id\" AND \"p2\".\"steam_id\" = \"pb\".\"flashed_steam_id\" AND \"pb\".\"match_checksum\" = {c1} WHERE \"p2\".\"match_checksum\" = {c2} GROUP BY \"p1\".\"steam_id\", \"p1\".\"team_name\", \"flasherName\", \"t1\".\"current_side\", \"p2\".\"steam_id\", \"p2\".\"team_name\", \"flashedName\", \"t2\".\"current_side\" ORDER BY \"p1\".\"team_name\", \"flasherName\", \"p1\".\"steam_id\", \"p2\".\"team_name\", \"flashedName\", \"p2\".\"steam_id\""
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-highlights.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHighlight {
    pub steam_id: String,
    pub player_name: String,
    pub side: TeamNumber,
    pub start_tick: i32,
    pub end_tick: i32,
    pub event_count: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoTickInfo {
    pub tickrate: i32,
    pub tick_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerNameRow {
    pub steam_id: String,
    pub name: String,
}

pub fn build_fetch_demo_ticks_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"tickrate\", \"tick_count\" FROM \"demos\" WHERE \"checksum\" = {c}"
    ))
}

pub fn build_fetch_match_player_names_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"steam_id\", \"name\" FROM \"players\" WHERE \"match_checksum\" = {c}"
    ))
}

pub fn group_match_highlights(
    demo: DemoTickInfo,
    actions: &[PlaybackAction],
    player_rows: &[PlayerNameRow],
    before_delay_seconds: f64,
    after_delay_seconds: f64,
) -> Vec<MatchHighlight> {
    let player_names: HashMap<&str, &str> = player_rows
        .iter()
        .map(|row| (row.steam_id.as_str(), row.name.as_str()))
        .collect();
    let ticks_before = (f64::from(demo.tickrate) * before_delay_seconds).round() as i32;
    let ticks_after = (f64::from(demo.tickrate) * after_delay_seconds).round() as i32;
    let max_ticks_between =
        ((f64::from(demo.tickrate) * MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS).round() as i32)
            .max(ticks_after);

    let mut highlights: Vec<MatchHighlight> = Vec::new();
    let mut last_highlight_idx: HashMap<&str, usize> = HashMap::new();
    let mut last_action_tick: HashMap<&str, i32> = HashMap::new();

    for action in actions {
        let Some(steam_id) = action.player_steam_id.as_deref() else {
            continue;
        };
        let end_tick = demo.tick_count.min(action.tick + ticks_after);
        if let (Some(&idx), Some(&prev_tick)) =
            (last_highlight_idx.get(steam_id), last_action_tick.get(steam_id))
            && action.tick - prev_tick <= max_ticks_between
        {
            highlights[idx].end_tick = end_tick;
            highlights[idx].event_count += 1;
        } else {
            let highlight = MatchHighlight {
                steam_id: steam_id.to_owned(),
                player_name: player_names.get(steam_id).copied().unwrap_or("").to_owned(),
                side: action.player_side,
                start_tick: 0.max(action.tick - ticks_before),
                end_tick,
                event_count: 1,
            };
            let idx = highlights.len();
            highlights.push(highlight);
            last_highlight_idx.insert(steam_id, idx);
        }
        last_action_tick.insert(steam_id, action.tick);
    }

    highlights.sort_by_key(|h| h.start_tick);
    highlights
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-players-slots.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchPlayerSlotRow {
    pub steam_id: String,
    pub slot: i32,
    pub side: TeamNumber,
}

pub fn build_fetch_match_players_slots_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"players\".\"steam_id\", \"players\".\"index\" AS \"slot\", \"teams\".\"current_side\" AS \"side\" FROM \"matches\" INNER JOIN \"players\" ON \"players\".\"match_checksum\" = \"matches\".\"checksum\" INNER JOIN \"teams\" ON \"teams\".\"match_checksum\" = \"players\".\"match_checksum\" AND \"teams\".\"name\" = \"players\".\"team_name\" WHERE \"matches\".\"checksum\" = {c}"
    ))
}

pub fn map_match_players_slots(rows: Vec<MatchPlayerSlotRow>) -> Vec<PlayerWatchInfo> {
    rows.into_iter()
        .map(|row| PlayerWatchInfo {
            steam_id: row.steam_id,
            side: row.side,
            slot: row.slot,
            user_id: row.slot - 1,
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-teams-economy-stats.ts
pub fn build_fetch_match_teams_economy_stats_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"match_checksum\", \"team_name\", COUNT(*)::int AS \"round_count\", COUNT(*) FILTER (WHERE \"economy_type\" = 'full')::int AS \"full_count\", COUNT(*) FILTER (WHERE \"economy_type\" = 'semi')::int AS \"semi_count\", COUNT(*) FILTER (WHERE \"economy_type\" = 'force-buy')::int AS \"force_buy_count\", COUNT(*) FILTER (WHERE \"economy_type\" = 'eco')::int AS \"eco_count\", COUNT(*) FILTER (WHERE \"economy_type\" = 'pistol')::int AS \"pistol_count\" FROM (SELECT \"match_checksum\", \"team_a_name\" AS \"team_name\", \"team_a_economy_type\" AS \"economy_type\" FROM \"rounds\" WHERE \"match_checksum\" = {c} UNION ALL SELECT \"match_checksum\", \"team_b_name\" AS \"team_name\", \"team_b_economy_type\" AS \"economy_type\" FROM \"rounds\" WHERE \"match_checksum\" = $1) AS \"team_rounds\" GROUP BY \"match_checksum\", \"team_name\""
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/get-round-duration-seconds.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundTiming {
    pub freeze_time_end_tick: i32,
    pub end_tick: i32,
    pub end_reason: RoundEndReason,
}

pub fn get_round_duration_seconds(rounds: &[RoundTiming], tickrate: i32, game_mode: &str) -> i32 {
    if tickrate > 0 {
        for round in rounds {
            let clock_ran_out = round.end_reason == RoundEndReason::TargetSaved
                || round.end_reason == RoundEndReason::HostagesNotRescued;
            if !clock_ran_out || round.end_tick <= round.freeze_time_end_tick {
                continue;
            }
            let seconds = (f64::from(round.end_tick - round.freeze_time_end_tick) / f64::from(tickrate))
                .round() as i32;
            if seconds > 0 {
                return seconds;
            }
        }
    }

    let default_round_duration_seconds = 115;
    let wingman_round_duration_seconds = 90;
    if game_mode == GameMode::Scrimmage2V2.as_str() {
        wingman_round_duration_seconds
    } else {
        default_round_duration_seconds
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-timeline.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineRoundTeam {
    pub name: String,
    pub side: TeamNumber,
    pub score: i32,
    pub economy_type: EconomyType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineRound {
    pub start_tick: i32,
    pub freeze_time_end_tick: i32,
    pub end_tick: i32,
    pub winner_side: TeamNumber,
    pub end_reason: RoundEndReason,
    pub team_a: MatchTimelineRoundTeam,
    pub team_b: MatchTimelineRoundTeam,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineKill {
    pub tick: i32,
    pub killer_side: TeamNumber,
    pub victim_side: TeamNumber,
    pub killer_steam_id: String,
    pub victim_steam_id: String,
    pub killer_name: String,
    pub victim_name: String,
    pub weapon_name: String,
    pub is_headshot: bool,
    pub penetrated_objects: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineBombPlant {
    pub tick: i32,
    pub site: String,
    pub planter_steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineBombDefuse {
    pub tick: i32,
    pub site: String,
    pub defuser_steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimelineBombExplosion {
    pub tick: i32,
    pub site: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTimeline {
    pub round_duration_seconds: i32,
    pub rounds: Vec<MatchTimelineRound>,
    pub kills: Vec<MatchTimelineKill>,
    pub bomb_plants: Vec<MatchTimelineBombPlant>,
    pub bomb_defuses: Vec<MatchTimelineBombDefuse>,
    pub bomb_explosions: Vec<MatchTimelineBombExplosion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineMatchMetaRow {
    pub game_mode_str: String,
    pub tickrate: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineRoundRow {
    pub start_tick: i32,
    pub freeze_time_end_tick: i32,
    pub end_tick: i32,
    pub winner_side: TeamNumber,
    pub end_reason: RoundEndReason,
    pub team_a_name: String,
    pub team_a_side: TeamNumber,
    pub team_a_score: i32,
    pub team_a_economy_type: EconomyType,
    pub team_b_name: String,
    pub team_b_side: TeamNumber,
    pub team_b_score: i32,
    pub team_b_economy_type: EconomyType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineKillRow {
    pub tick: i32,
    pub killer_side: TeamNumber,
    pub victim_side: TeamNumber,
    pub killer_steam_id: String,
    pub victim_steam_id: String,
    pub killer_name: String,
    pub victim_name: String,
    pub weapon_name: String,
    pub is_headshot: bool,
    pub penetrated_objects: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineBombPlantRow {
    pub tick: i32,
    pub site: String,
    pub planter_steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineBombDefuseRow {
    pub tick: i32,
    pub site: String,
    pub defuser_steam_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineBombExplosionRow {
    pub tick: i32,
    pub site: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FetchMatchTimelinePlan {
    pub match_query: SqlQuery,
    pub rounds_query: SqlQuery,
    pub kills_query: SqlQuery,
    pub bomb_plants_query: SqlQuery,
    pub bomb_defuses_query: SqlQuery,
    pub bomb_explosions_query: SqlQuery,
}

pub fn build_fetch_match_timeline_queries(checksum: &str) -> FetchMatchTimelinePlan {
    let q = |sql: &str| {
        let mut p = ParamCollector::new();
        let c = p.bind(checksum);
        p.finish(sql.replace("{c}", &c))
    };
    FetchMatchTimelinePlan {
        match_query: q(
            "SELECT \"matches\".\"game_mode_str\", \"demos\".\"tickrate\" FROM \"matches\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\" WHERE \"matches\".\"checksum\" = {c}",
        ),
        rounds_query: q(
            "SELECT \"start_tick\", \"freeze_time_end_tick\", \"end_tick\", \"winner_side\", \"end_reason\", \"team_a_name\", \"team_a_side\", \"team_a_score\", \"team_a_economy_type\", \"team_b_name\", \"team_b_side\", \"team_b_score\", \"team_b_economy_type\" FROM \"rounds\" WHERE \"match_checksum\" = {c} ORDER BY \"number\"",
        ),
        kills_query: q(
            "SELECT \"tick\", \"killer_side\", \"victim_side\", \"killer_steam_id\", \"victim_steam_id\", \"killer_name\", \"victim_name\", \"weapon_name\", \"is_headshot\", \"penetrated_objects\" FROM \"kills\" WHERE \"match_checksum\" = {c} ORDER BY \"tick\"",
        ),
        bomb_plants_query: q(
            "SELECT \"tick\", \"site\", \"planter_steam_id\" FROM \"bombs_planted\" WHERE \"match_checksum\" = {c} ORDER BY \"tick\"",
        ),
        bomb_defuses_query: q(
            "SELECT \"tick\", \"site\", \"defuser_steam_id\" FROM \"bombs_defused\" WHERE \"match_checksum\" = {c} ORDER BY \"tick\"",
        ),
        bomb_explosions_query: q(
            "SELECT \"tick\", \"site\" FROM \"bombs_exploded\" WHERE \"match_checksum\" = {c} ORDER BY \"tick\"",
        ),
    }
}

pub fn assemble_match_timeline(
    meta: Option<&TimelineMatchMetaRow>,
    round_rows: Vec<TimelineRoundRow>,
    kill_rows: Vec<TimelineKillRow>,
    bomb_plant_rows: Vec<TimelineBombPlantRow>,
    bomb_defuse_rows: Vec<TimelineBombDefuseRow>,
    bomb_explosion_rows: Vec<TimelineBombExplosionRow>,
) -> MatchTimeline {
    let timings: Vec<RoundTiming> = round_rows
        .iter()
        .map(|row| RoundTiming {
            freeze_time_end_tick: row.freeze_time_end_tick,
            end_tick: row.end_tick,
            end_reason: row.end_reason,
        })
        .collect();
    let round_duration_seconds = get_round_duration_seconds(
        &timings,
        meta.map_or(0, |m| m.tickrate),
        meta.map_or("", |m| m.game_mode_str.as_str()),
    );

    let rounds = round_rows
        .into_iter()
        .map(|row| {
            let team_a_won = row.winner_side == row.team_a_side;
            let team_b_won = row.winner_side == row.team_b_side;
            MatchTimelineRound {
                start_tick: row.start_tick,
                freeze_time_end_tick: row.freeze_time_end_tick,
                end_tick: row.end_tick,
                winner_side: row.winner_side,
                end_reason: row.end_reason,
                team_a: MatchTimelineRoundTeam {
                    name: row.team_a_name,
                    side: row.team_a_side,
                    score: if team_a_won {
                        (row.team_a_score - 1).max(0)
                    } else {
                        row.team_a_score
                    },
                    economy_type: row.team_a_economy_type,
                },
                team_b: MatchTimelineRoundTeam {
                    name: row.team_b_name,
                    side: row.team_b_side,
                    score: if team_b_won {
                        (row.team_b_score - 1).max(0)
                    } else {
                        row.team_b_score
                    },
                    economy_type: row.team_b_economy_type,
                },
            }
        })
        .collect();

    MatchTimeline {
        round_duration_seconds,
        rounds,
        kills: kill_rows
            .into_iter()
            .map(|r| MatchTimelineKill {
                tick: r.tick,
                killer_side: r.killer_side,
                victim_side: r.victim_side,
                killer_steam_id: r.killer_steam_id,
                victim_steam_id: r.victim_steam_id,
                killer_name: r.killer_name,
                victim_name: r.victim_name,
                weapon_name: r.weapon_name,
                is_headshot: r.is_headshot,
                penetrated_objects: r.penetrated_objects,
            })
            .collect(),
        bomb_plants: bomb_plant_rows
            .into_iter()
            .map(|r| MatchTimelineBombPlant {
                tick: r.tick,
                site: r.site,
                planter_steam_id: r.planter_steam_id,
            })
            .collect(),
        bomb_defuses: bomb_defuse_rows
            .into_iter()
            .map(|r| MatchTimelineBombDefuse {
                tick: r.tick,
                site: r.site,
                defuser_steam_id: r.defuser_steam_id,
            })
            .collect(),
        bomb_explosions: bomb_explosion_rows
            .into_iter()
            .map(|r| MatchTimelineBombExplosion {
                tick: r.tick,
                site: r.site,
            })
            .collect(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/match/get-round-duration-seconds.test.ts
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_duration_from_target_saved_round() {
        let rounds = [
            RoundTiming {
                freeze_time_end_tick: 1000,
                end_tick: 3000,
                end_reason: RoundEndReason::CtWin,
            },
            RoundTiming {
                freeze_time_end_tick: 10000,
                end_tick: 17361,
                end_reason: RoundEndReason::TargetSaved,
            },
        ];
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Competitive.as_str()),
            115
        );
    }

    #[test]
    fn reads_duration_from_hostage_timeout_round() {
        let rounds = [
            RoundTiming {
                freeze_time_end_tick: 1000,
                end_tick: 3000,
                end_reason: RoundEndReason::TerroristWin,
            },
            RoundTiming {
                freeze_time_end_tick: 2000,
                end_tick: 11600,
                end_reason: RoundEndReason::HostagesNotRescued,
            },
        ];
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Competitive.as_str()),
            150
        );
    }

    #[test]
    fn skips_round_ending_before_freeze_time_ended() {
        let rounds = [RoundTiming {
            freeze_time_end_tick: 1000,
            end_tick: 500,
            end_reason: RoundEndReason::TargetSaved,
        }];
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Competitive.as_str()),
            115
        );
    }

    #[test]
    fn falls_back_to_game_mode_default_duration() {
        let rounds = [RoundTiming {
            freeze_time_end_tick: 1000,
            end_tick: 3000,
            end_reason: RoundEndReason::CtWin,
        }];
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Competitive.as_str()),
            115
        );
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Premier.as_str()),
            115
        );
        assert_eq!(
            get_round_duration_seconds(&rounds, 64, GameMode::Scrimmage2V2.as_str()),
            90
        );
        assert_eq!(
            get_round_duration_seconds(&[], 0, GameMode::Casual.as_str()),
            115
        );
    }

    #[test]
    fn groups_highlights_and_builds_matrix_and_timeline() {
        let actions = vec![
            PlaybackAction {
                tick: 1000,
                round_number: 1,
                player_slot: Some(1),
                player_steam_id: Some("p1".to_owned()),
                opponent_slot: Some(2),
                opponent_steam_id: Some("p2".to_owned()),
                player_side: TeamNumber::Ct,
            },
            PlaybackAction {
                tick: 1500,
                round_number: 1,
                player_slot: Some(1),
                player_steam_id: Some("p1".to_owned()),
                opponent_slot: Some(3),
                opponent_steam_id: Some("p3".to_owned()),
                player_side: TeamNumber::Ct,
            },
        ];
        let grouped = group_match_highlights(
            DemoTickInfo {
                tickrate: 64,
                tick_count: 5000,
            },
            &actions,
            &[PlayerNameRow {
                steam_id: "p1".to_owned(),
                name: "Ace".to_owned(),
            }],
            2.0,
            3.0,
        );
        assert_eq!(grouped.len(), 1);
        assert_eq!(grouped[0].event_count, 2);
        assert_eq!(grouped[0].player_name, "Ace");
        assert_eq!(grouped[0].start_tick, 1000 - 128);
        assert_eq!(grouped[0].end_tick, 1500 + 192);

        let duels = build_fetch_match_duels_matrix_rows_query("chk");
        assert!(duels.sql.contains("COUNT(DISTINCT k.id)"));
        let flash = build_fetch_match_flashbang_matrix_rows_query("chk");
        assert!(flash.sql.contains("AVG(pb.duration)"));
        let slots = map_match_players_slots(vec![MatchPlayerSlotRow {
            steam_id: "p1".to_owned(),
            slot: 4,
            side: TeamNumber::T,
        }]);
        assert_eq!(slots[0].user_id, 3);

        let timeline_plan = build_fetch_match_timeline_queries("chk");
        assert!(timeline_plan.bomb_explosions_query.sql.contains("bombs_exploded"));
        let timeline = assemble_match_timeline(
            Some(&TimelineMatchMetaRow {
                game_mode_str: "competitive".to_owned(),
                tickrate: 64,
            }),
            vec![TimelineRoundRow {
                start_tick: 0,
                freeze_time_end_tick: 100,
                end_tick: 1000,
                winner_side: TeamNumber::Ct,
                end_reason: RoundEndReason::CtWin,
                team_a_name: "A".to_owned(),
                team_a_side: TeamNumber::Ct,
                team_a_score: 1,
                team_a_economy_type: EconomyType::Pistol,
                team_b_name: "B".to_owned(),
                team_b_side: TeamNumber::T,
                team_b_score: 0,
                team_b_economy_type: EconomyType::Pistol,
            }],
            vec![],
            vec![],
            vec![],
            vec![],
        );
        assert_eq!(timeline.rounds[0].team_a.score, 0);
        assert_eq!(timeline.round_duration_seconds, 115);
    }

    #[test]
    fn apply_match_filters_handles_all_fields() {
        let filters = MatchFilters {
            start_date: Some("2026-01-01".to_owned()),
            end_date: Some("2026-01-31".to_owned()),
            demo_sources: vec![DemoSource::Valve],
            demo_types: vec![DemoType::Gotv],
            games: vec![Game::Cs2],
            ranking: Some(RankingFilter::Ranked),
            game_modes: vec![GameMode::Premier],
            tag_ids: vec!["t1".to_owned()],
            max_rounds: vec![24],
        };
        let mut p = ParamCollector::new();
        let mut joins = Vec::new();
        let mut wheres = Vec::new();
        apply_match_filters(&filters, &mut p, &mut joins, &mut wheres);
        assert_eq!(joins.len(), 1);
        assert_eq!(wheres.len(), 8);
        assert_eq!(p.len(), 9);
    }
}
