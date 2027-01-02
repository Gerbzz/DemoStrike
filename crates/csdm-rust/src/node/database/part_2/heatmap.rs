use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::binary::{PositionSampleReadOptions, read_position_sample_points};
use super::sql::{ParamCollector, SqlQuery};
use super::types::{
    BombPlantPhase, DatabasePart2Error, GrenadeName, HeatmapEvent, MatchHeatmapFilter,
    PlayerHeatmapFilter, Point, RadarLevel, TeamHeatmapFilter,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeatmapEventTable {
    Kills,
    Shots,
    GrenadeProjectilesDestroy,
}

impl HeatmapEventTable {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kills => "kills",
            Self::Shots => "shots",
            Self::GrenadeProjectilesDestroy => "grenade_projectiles_destroy",
        }
    }
}

fn grenade_names_for_event(event: HeatmapEvent) -> Result<Vec<GrenadeName>, DatabasePart2Error> {
    match event {
        HeatmapEvent::Smoke => Ok(vec![GrenadeName::Smoke]),
        HeatmapEvent::Decoy => Ok(vec![GrenadeName::Decoy]),
        HeatmapEvent::Flashbang => Ok(vec![GrenadeName::Flashbang]),
        HeatmapEvent::HeGrenade => Ok(vec![GrenadeName::He]),
        HeatmapEvent::Molotov => Ok(vec![GrenadeName::Molotov, GrenadeName::Incendiary]),
        other => Err(DatabasePart2Error::UnsupportedGrenadeEvent(other)),
    }
}

fn threshold_is_active(threshold_z: Option<f64>) -> Option<f64> {
    match threshold_z {
        Some(v) if v != 0.0 && !v.is_nan() => Some(v),
        _ => None,
    }
}

fn push_common_player_or_team_filters(
    params: &mut ParamCollector,
    joins: &mut Vec<String>,
    wheres: &mut Vec<String>,
    start_date: Option<&str>,
    end_date: Option<&str>,
    sources: &[super::types::DemoSource],
    games: &[super::types::Game],
    demo_types: &[super::types::DemoType],
    game_modes: &[super::types::GameMode],
    max_rounds: &[i32],
    max_rounds_col: &str,
    sides: &[super::types::TeamNumber],
    side_col: &str,
    tag_ids: &[String],
) {
    if let (Some(start), Some(end)) = (start_date, end_date) {
        let s = params.bind(start);
        let e = params.bind(end);
        wheres.push(format!("demos.date between {s} and {e}"));
    }
    if !sources.is_empty() {
        let list = params.bind_in(sources.iter().map(|s| s.as_str()));
        wheres.push(format!("demos.source IN {list}"));
    }
    if !games.is_empty() {
        let list = params.bind_in(games.iter().map(|g| g.as_str()));
        wheres.push(format!("demos.game IN {list}"));
    }
    if !demo_types.is_empty() {
        let list = params.bind_in(demo_types.iter().map(|t| t.as_str()));
        wheres.push(format!("demos.type IN {list}"));
    }
    if !game_modes.is_empty() {
        let list = params.bind_in(game_modes.iter().map(|m| m.as_str()));
        wheres.push(format!("matches.game_mode_str IN {list}"));
    }
    if !max_rounds.is_empty() {
        let list = params.bind_in(max_rounds.iter().copied());
        wheres.push(format!("{max_rounds_col} IN {list}"));
    }
    if !sides.is_empty() {
        let list = params.bind_in(sides.iter().map(|s| s.as_i32()));
        wheres.push(format!("{side_col} IN {list}"));
    }
    if !tag_ids.is_empty() {
        joins.push("INNER JOIN \"checksum_tags\" ON \"checksum_tags\".\"checksum\" = \"matches\".\"checksum\"".to_owned());
        let list = params.bind_in(tag_ids.iter().cloned());
        wheres.push(format!("checksum_tags.tag_id IN {list}"));
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/build-match-heatmap-time-conditions.ts
pub fn build_match_heatmap_time_conditions(
    filters: &MatchHeatmapFilter,
    table: HeatmapEventTable,
    params: &mut ParamCollector,
) -> Vec<String> {
    let mut conditions = Vec::new();
    let table_name = table.as_str();
    let match_checksum = format!("{table_name}.match_checksum");
    let round_number = format!("{table_name}.round_number");
    let tick = format!("{table_name}.tick");

    let start_seconds = filters.time_range.start_seconds;
    let end_seconds = filters.time_range.end_seconds;
    if start_seconds > 0.0 || end_seconds.is_some() {
        let start_p = params.bind(start_seconds);
        let mut sub_wheres = vec![
            format!("rounds.match_checksum = {match_checksum}"),
            format!("rounds.number = {round_number}"),
            format!("{tick} >= rounds.freeze_time_end_tick + demos.tickrate * {start_p}"),
        ];
        if let Some(end_s) = end_seconds {
            let end_p = params.bind(end_s);
            sub_wheres.push(format!(
                "{tick} <= rounds.freeze_time_end_tick + demos.tickrate * {end_p}"
            ));
        }
        conditions.push(format!(
            "EXISTS (SELECT \"rounds\".\"id\" FROM \"rounds\" INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"rounds\".\"match_checksum\" WHERE {})",
            sub_wheres.join(" AND ")
        ));
    }

    if let Some(plant_phase) = filters.plant_phase {
        let planted_exists = format!(
            "EXISTS (SELECT \"bombs_planted\".\"id\" FROM \"bombs_planted\" WHERE bombs_planted.match_checksum = {match_checksum} AND bombs_planted.round_number = {round_number} AND bombs_planted.tick <= {tick})"
        );
        match plant_phase {
            BombPlantPhase::PostPlant => conditions.push(planted_exists),
            BombPlantPhase::PrePlant => conditions.push(format!("NOT ({planted_exists})")),
        }
    }

    conditions
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-grenade-points.ts
pub fn build_fetch_match_grenade_points_query(
    filters: &MatchHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let grenade_names = grenade_names_for_event(filters.event)?;
    let mut params = ParamCollector::new();
    let checksum_p = params.bind(filters.checksum.as_str());
    let grenades_in = params.bind_in(grenade_names.iter().map(|g| g.as_str()));
    let mut wheres = vec![
        format!("match_checksum = {checksum_p}"),
        format!("grenade_name IN {grenades_in}"),
    ];
    if let Some(threshold_z) = threshold_is_active(filters.threshold_z) {
        let op = if filters.radar_level == RadarLevel::Upper { ">=" } else { "<" };
        let z_p = params.bind(threshold_z);
        wheres.push(format!("z {op} {z_p}"));
    }
    if !filters.sides.is_empty() {
        let list = params.bind_in(filters.sides.iter().map(|s| s.as_i32()));
        wheres.push(format!("thrower_side IN {list}"));
    }
    if !filters.steam_ids.is_empty() {
        let list = params.bind_in(filters.steam_ids.iter().cloned());
        wheres.push(format!("thrower_steam_id IN {list}"));
    }
    if !filters.rounds.is_empty() {
        let list = params.bind_in(filters.rounds.iter().copied());
        wheres.push(format!("round_number IN {list}"));
    }
    if !filters.team_names.is_empty() {
        let list = params.bind_in(filters.team_names.iter().cloned());
        wheres.push(format!("thrower_team_name IN {list}"));
    }
    wheres.extend(build_match_heatmap_time_conditions(
        filters,
        HeatmapEventTable::GrenadeProjectilesDestroy,
        &mut params,
    ));
    Ok(params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"grenade_projectiles_destroy\" WHERE {}",
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-kills-points.ts
pub fn build_fetch_match_kills_points_query(
    filters: &MatchHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let prefix = match filters.event {
        HeatmapEvent::Kills => "killer",
        HeatmapEvent::Deaths => "victim",
        other => return Err(DatabasePart2Error::UnsupportedKillsEvent(other)),
    };
    let mut params = ParamCollector::new();
    let checksum_p = params.bind(filters.checksum.as_str());
    let mut wheres = vec![format!("match_checksum = {checksum_p}")];
    if let Some(threshold_z) = threshold_is_active(filters.threshold_z) {
        let op = if filters.radar_level == RadarLevel::Upper { ">=" } else { "<" };
        let z_p = params.bind(threshold_z);
        wheres.push(format!("{prefix}_z {op} {z_p}"));
    }
    if !filters.rounds.is_empty() {
        let list = params.bind_in(filters.rounds.iter().copied());
        wheres.push(format!("round_number IN {list}"));
    }
    if !filters.sides.is_empty() {
        let list = params.bind_in(filters.sides.iter().map(|s| s.as_i32()));
        wheres.push(format!("{prefix}_side IN {list}"));
    }
    if !filters.steam_ids.is_empty() {
        let list = params.bind_in(filters.steam_ids.iter().cloned());
        wheres.push(format!("{prefix}_steam_id IN {list}"));
    }
    if !filters.team_names.is_empty() {
        let list = params.bind_in(filters.team_names.iter().cloned());
        wheres.push(format!("{prefix}_team_name IN {list}"));
    }
    wheres.extend(build_match_heatmap_time_conditions(
        filters,
        HeatmapEventTable::Kills,
        &mut params,
    ));
    Ok(params.finish(format!(
        "SELECT \"{prefix}_x\" AS \"x\", \"{prefix}_y\" AS \"y\" FROM \"kills\" WHERE {}",
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-positions-points.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TickWindow {
    pub start_tick: i32,
    pub end_tick: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundFreezeRow {
    pub number: i32,
    pub freeze_time_end_tick: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BombPlantTickRow {
    pub round_number: i32,
    pub tick: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundPositionSampleRow {
    pub round_number: i32,
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionSampleRow {
    pub ticks: Vec<u8>,
    pub x: Vec<u8>,
    pub y: Vec<u8>,
    pub z: Vec<u8>,
}

pub fn build_fetch_demo_tickrate_for_heatmap_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!("SELECT \"tickrate\" FROM \"demos\" WHERE \"checksum\" = {c}"))
}

pub fn build_fetch_rounds_for_heatmap_query(filters: &MatchHeatmapFilter) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(filters.checksum.as_str());
    let mut wheres = vec![format!("match_checksum = {c}")];
    if !filters.rounds.is_empty() {
        let list = p.bind_in(filters.rounds.iter().copied());
        wheres.push(format!("number IN {list}"));
    }
    p.finish(format!(
        "SELECT \"number\", \"freeze_time_end_tick\" FROM \"rounds\" WHERE {}",
        wheres.join(" AND ")
    ))
}

pub fn build_fetch_bombs_planted_ticks_for_heatmap_query(checksum: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let c = p.bind(checksum);
    p.finish(format!(
        "SELECT \"round_number\", \"tick\" FROM \"bombs_planted\" WHERE \"match_checksum\" = {c}"
    ))
}

pub fn compute_rounds_tick_windows(
    filters: &MatchHeatmapFilter,
    tickrate: i32,
    rounds: &[RoundFreezeRow],
    bombs_planted: &[BombPlantTickRow],
) -> BTreeMap<i32, TickWindow> {
    let mut plant_tick_per_round: BTreeMap<i32, i32> = BTreeMap::new();
    if filters.plant_phase.is_some() {
        for bp in bombs_planted {
            plant_tick_per_round
                .entry(bp.round_number)
                .and_modify(|existing| {
                    if bp.tick < *existing {
                        *existing = bp.tick;
                    }
                })
                .or_insert(bp.tick);
        }
    }

    let start_offset = (filters.time_range.start_seconds * f64::from(tickrate)).round() as i32;
    let end_offset = filters
        .time_range
        .end_seconds
        .map(|s| (s * f64::from(tickrate)).round() as i32);

    let mut windows = BTreeMap::new();
    for round in rounds {
        let mut start_tick = round.freeze_time_end_tick + start_offset;
        let mut end_tick = end_offset.map(|offset| round.freeze_time_end_tick + offset);
        let plant_tick = plant_tick_per_round.get(&round.number).copied();
        match filters.plant_phase {
            Some(BombPlantPhase::PostPlant) => {
                let Some(pt) = plant_tick else {
                    continue;
                };
                start_tick = start_tick.max(pt);
            }
            Some(BombPlantPhase::PrePlant) => {
                if let Some(pt) = plant_tick {
                    let upper = pt - 1;
                    end_tick = Some(match end_tick {
                        None => upper,
                        Some(existing) => existing.min(upper),
                    });
                }
            }
            None => {}
        }
        windows.insert(
            round.number,
            TickWindow {
                start_tick,
                end_tick,
            },
        );
    }
    windows
}

pub fn build_fetch_match_positions_samples_query(
    filters: &MatchHeatmapFilter,
    rounds_in_window: &[i32],
) -> Option<SqlQuery> {
    if rounds_in_window.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let c = p.bind(filters.checksum.as_str());
    let rounds_list = p.bind_in(rounds_in_window.iter().copied());
    let mut joins = Vec::new();
    let mut wheres = vec![
        format!("player_position_samples.match_checksum = {c}"),
        format!("player_position_samples.round_number IN {rounds_list}"),
    ];
    if !filters.sides.is_empty() {
        let list = p.bind_in(filters.sides.iter().map(|s| s.as_i32()));
        wheres.push(format!("player_position_samples.side IN {list}"));
    }
    if !filters.steam_ids.is_empty() {
        let list = p.bind_in(filters.steam_ids.iter().cloned());
        wheres.push(format!("player_position_samples.player_steam_id IN {list}"));
    }
    if !filters.team_names.is_empty() {
        joins.push(
            "INNER JOIN \"players\" ON \"players\".\"match_checksum\" = \"player_position_samples\".\"match_checksum\" AND \"players\".\"steam_id\" = \"player_position_samples\".\"player_steam_id\"".to_owned(),
        );
        let list = p.bind_in(filters.team_names.iter().cloned());
        wheres.push(format!("players.team_name IN {list}"));
    }
    let join_sql = if joins.is_empty() {
        String::new()
    } else {
        format!(" {}", joins.join(" "))
    };
    Some(p.finish(format!(
        "SELECT \"player_position_samples\".\"round_number\", \"player_position_samples\".\"ticks\", \"player_position_samples\".\"x\", \"player_position_samples\".\"y\", \"player_position_samples\".\"z\" FROM \"player_position_samples\"{join_sql} WHERE {}",
        wheres.join(" AND ")
    )))
}

pub fn extract_match_position_points(
    rows: &[RoundPositionSampleRow],
    tick_windows: &BTreeMap<i32, TickWindow>,
    threshold_z: Option<f64>,
    radar_level: RadarLevel,
) -> Result<Vec<Point>, DatabasePart2Error> {
    let active_threshold = threshold_is_active(threshold_z);
    let mut points = Vec::new();
    for row in rows {
        let Some(window) = tick_windows.get(&row.round_number) else {
            continue;
        };
        let extracted = read_position_sample_points(
            &row.ticks,
            &row.x,
            &row.y,
            &row.z,
            PositionSampleReadOptions {
                start_tick: window.start_tick,
                end_tick: window.end_tick,
                threshold_z: active_threshold,
                radar_level,
            },
        )?;
        points.extend(extracted);
    }
    Ok(points)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-shots-points.ts
pub fn build_fetch_match_shots_points_query(filters: &MatchHeatmapFilter) -> SqlQuery {
    let mut params = ParamCollector::new();
    let checksum_p = params.bind(filters.checksum.as_str());
    let mut wheres = vec![format!("match_checksum = {checksum_p}")];
    if let Some(threshold_z) = threshold_is_active(filters.threshold_z) {
        let op = if filters.radar_level == RadarLevel::Upper { ">=" } else { "<" };
        let z_p = params.bind(threshold_z);
        wheres.push(format!("z {op} {z_p}"));
    }
    if !filters.rounds.is_empty() {
        let list = params.bind_in(filters.rounds.iter().copied());
        wheres.push(format!("round_number IN {list}"));
    }
    if !filters.sides.is_empty() {
        let list = params.bind_in(filters.sides.iter().map(|s| s.as_i32()));
        wheres.push(format!("player_side IN {list}"));
    }
    if !filters.steam_ids.is_empty() {
        let list = params.bind_in(filters.steam_ids.iter().cloned());
        wheres.push(format!("player_steam_id IN {list}"));
    }
    if !filters.team_names.is_empty() {
        let list = params.bind_in(filters.team_names.iter().cloned());
        wheres.push(format!("player_team_name IN {list}"));
    }
    wheres.extend(build_match_heatmap_time_conditions(
        filters,
        HeatmapEventTable::Shots,
        &mut params,
    ));
    params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"shots\" WHERE {}",
        wheres.join(" AND ")
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-grenade-points.ts
pub fn build_fetch_player_grenade_points_query(
    filters: &PlayerHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let grenade_names = grenade_names_for_event(filters.event)?;
    let mut params = ParamCollector::new();
    let map_p = params.bind(filters.map_name.as_str());
    let steam_p = params.bind(filters.steam_id.as_str());
    let grenades_in = params.bind_in(grenade_names.iter().map(|g| g.as_str()));
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("demos.map_name = {map_p}"),
        format!("thrower_steam_id = {steam_p}"),
        format!("grenade_name IN {grenades_in}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "thrower_side",
        &filters.tag_ids,
    );
    Ok(params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"grenade_projectiles_destroy\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-kills-points.ts
pub fn build_fetch_player_kills_points_query(
    filters: &PlayerHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let select_cols = match filters.event {
        HeatmapEvent::Kills => "\"killer_x\" AS \"x\", \"killer_y\" AS \"y\"",
        HeatmapEvent::Deaths => "\"victim_x\" AS \"x\", \"victim_y\" AS \"y\"",
        other => return Err(DatabasePart2Error::UnsupportedKillsEvent(other)),
    };
    let mut params = ParamCollector::new();
    let steam_p = params.bind(filters.steam_id.as_str());
    let map_p = params.bind(filters.map_name.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    // Preserves upstream filter column behavior (`kills.killer_steam_id`, `killer_z`, `killer_side`).
    let mut wheres = vec![
        format!("kills.killer_steam_id = {steam_p}"),
        format!("demos.map_name = {map_p}"),
    ];
    if let Some(threshold_z) = threshold_is_active(filters.threshold_z) {
        let op = if filters.radar_level == RadarLevel::Upper { ">=" } else { "<" };
        let z_p = params.bind(threshold_z);
        wheres.push(format!("killer_z {op} {z_p}"));
    }
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "killer_side",
        &filters.tag_ids,
    );
    Ok(params.finish(format!(
        "SELECT {select_cols} FROM \"kills\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-positions-points.ts
pub fn build_fetch_player_positions_points_query(filters: &PlayerHeatmapFilter) -> SqlQuery {
    let mut params = ParamCollector::new();
    let steam_p = params.bind(filters.steam_id.as_str());
    let map_p = params.bind(filters.map_name.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"matches\".\"checksum\" = \"player_position_samples\".\"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("player_position_samples.player_steam_id = {steam_p}"),
        format!("demos.map_name = {map_p}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "matches.max_rounds",
        &filters.sides,
        "player_position_samples.side",
        &filters.tag_ids,
    );
    params.finish(format!(
        "SELECT \"player_position_samples\".\"ticks\", \"player_position_samples\".\"x\", \"player_position_samples\".\"y\", \"player_position_samples\".\"z\" FROM \"player_position_samples\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    ))
}

pub fn extract_flat_position_points(
    rows: &[PositionSampleRow],
    threshold_z: Option<f64>,
    radar_level: RadarLevel,
) -> Result<Vec<Point>, DatabasePart2Error> {
    let active_threshold = threshold_is_active(threshold_z);
    let mut points = Vec::new();
    for row in rows {
        let extracted = read_position_sample_points(
            &row.ticks,
            &row.x,
            &row.y,
            &row.z,
            PositionSampleReadOptions {
                start_tick: 0,
                end_tick: None,
                threshold_z: active_threshold,
                radar_level,
            },
        )?;
        points.extend(extracted);
    }
    Ok(points)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-shots-points.ts
pub fn build_fetch_player_shots_points_query(filters: &PlayerHeatmapFilter) -> SqlQuery {
    let mut params = ParamCollector::new();
    let map_p = params.bind(filters.map_name.as_str());
    let steam_p = params.bind(filters.steam_id.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("demos.map_name = {map_p}"),
        format!("player_steam_id = {steam_p}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "player_side",
        &filters.tag_ids,
    );
    params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"shots\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-grenade-points.ts
pub fn build_fetch_team_grenade_points_query(
    filters: &TeamHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let grenade_names = grenade_names_for_event(filters.event)?;
    let mut params = ParamCollector::new();
    let map_p = params.bind(filters.map_name.as_str());
    let team_p = params.bind(filters.team_name.as_str());
    let grenades_in = params.bind_in(grenade_names.iter().map(|g| g.as_str()));
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("demos.map_name = {map_p}"),
        format!("thrower_team_name = {team_p}"),
        format!("grenade_name IN {grenades_in}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "thrower_side",
        &filters.tag_ids,
    );
    if !filters.players.is_empty() {
        let list = params.bind_in(filters.players.iter().map(|p| p.steam_id.as_str()));
        wheres.push(format!("thrower_steam_id IN {list}"));
    }
    Ok(params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"grenade_projectiles_destroy\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-kills-points.ts
pub fn build_fetch_team_kills_points_query(
    filters: &TeamHeatmapFilter,
) -> Result<SqlQuery, DatabasePart2Error> {
    let (select_cols, team_col) = match filters.event {
        HeatmapEvent::Kills => ("\"killer_x\" AS \"x\", \"killer_y\" AS \"y\"", "killer_team_name"),
        HeatmapEvent::Deaths => ("\"victim_x\" AS \"x\", \"victim_y\" AS \"y\"", "victim_team_name"),
        other => return Err(DatabasePart2Error::UnsupportedKillsEvent(other)),
    };
    let mut params = ParamCollector::new();
    let map_p = params.bind(filters.map_name.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![format!("demos.map_name = {map_p}")];
    if let Some(threshold_z) = threshold_is_active(filters.threshold_z) {
        let op = if filters.radar_level == RadarLevel::Upper { ">=" } else { "<" };
        let z_p = params.bind(threshold_z);
        wheres.push(format!("killer_z {op} {z_p}"));
    }
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "killer_side",
        &filters.tag_ids,
    );
    if !filters.players.is_empty() {
        let list = params.bind_in(filters.players.iter().map(|p| p.steam_id.as_str()));
        wheres.push(format!("kills.killer_steam_id IN {list}"));
    }
    let team_p = params.bind(filters.team_name.as_str());
    wheres.push(format!("{team_col} = {team_p}"));
    Ok(params.finish(format!(
        "SELECT {select_cols} FROM \"kills\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-positions-points.ts
pub fn build_fetch_team_positions_points_query(filters: &TeamHeatmapFilter) -> SqlQuery {
    let mut params = ParamCollector::new();
    let team_p = params.bind(filters.team_name.as_str());
    let map_p = params.bind(filters.map_name.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"matches\".\"checksum\" = \"player_position_samples\".\"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
        "INNER JOIN \"players\" ON \"players\".\"match_checksum\" = \"player_position_samples\".\"match_checksum\" AND \"players\".\"steam_id\" = \"player_position_samples\".\"player_steam_id\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("players.team_name = {team_p}"),
        format!("demos.map_name = {map_p}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "matches.max_rounds",
        &filters.sides,
        "player_position_samples.side",
        &filters.tag_ids,
    );
    if !filters.players.is_empty() {
        let list = params.bind_in(filters.players.iter().map(|p| p.steam_id.as_str()));
        wheres.push(format!("player_position_samples.player_steam_id IN {list}"));
    }
    params.finish(format!(
        "SELECT \"player_position_samples\".\"ticks\", \"player_position_samples\".\"x\", \"player_position_samples\".\"y\", \"player_position_samples\".\"z\" FROM \"player_position_samples\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-shots-points.ts
pub fn build_fetch_team_shots_points_query(filters: &TeamHeatmapFilter) -> SqlQuery {
    let mut params = ParamCollector::new();
    let map_p = params.bind(filters.map_name.as_str());
    let team_p = params.bind(filters.team_name.as_str());
    let mut joins = vec![
        "INNER JOIN \"matches\" ON \"checksum\" = \"match_checksum\"".to_owned(),
        "INNER JOIN \"demos\" ON \"demos\".\"checksum\" = \"matches\".\"checksum\"".to_owned(),
    ];
    let mut wheres = vec![
        format!("demos.map_name = {map_p}"),
        format!("player_team_name = {team_p}"),
    ];
    push_common_player_or_team_filters(
        &mut params,
        &mut joins,
        &mut wheres,
        filters.start_date.as_deref(),
        filters.end_date.as_deref(),
        &filters.sources,
        &filters.games,
        &filters.demo_types,
        &filters.game_modes,
        &filters.max_rounds,
        "max_rounds",
        &filters.sides,
        "player_side",
        &filters.tag_ids,
    );
    if !filters.players.is_empty() {
        let list = params.bind_in(filters.players.iter().map(|p| p.steam_id.as_str()));
        wheres.push(format!("player_steam_id IN {list}"));
    }
    params.finish(format!(
        "SELECT \"x\", \"y\" FROM \"shots\" {} WHERE {}",
        joins.join(" "),
        wheres.join(" AND ")
    ))
}

#[cfg(test)]
mod tests {
    use super::super::types::{DemoSource, DemoType, Game, GameMode, HeatmapTimeRange, PlayerResult, TeamNumber};
    use super::*;

    fn sample_match_filter(event: HeatmapEvent) -> MatchHeatmapFilter {
        MatchHeatmapFilter {
            checksum: "chk1".to_owned(),
            event,
            rounds: vec![1, 2],
            sides: vec![TeamNumber::Ct],
            steam_ids: vec!["7656".to_owned()],
            team_names: vec!["Alpha".to_owned()],
            radar_level: RadarLevel::Upper,
            threshold_z: Some(-100.0),
            time_range: HeatmapTimeRange {
                start_seconds: 10.0,
                end_seconds: Some(40.0),
            },
            plant_phase: Some(BombPlantPhase::PostPlant),
        }
    }

    #[test]
    fn match_heatmap_queries_include_time_and_plant_conditions() {
        let filter = sample_match_filter(HeatmapEvent::Molotov);
        let q = build_fetch_match_grenade_points_query(&filter).unwrap();
        assert!(q.sql.contains("FROM \"grenade_projectiles_destroy\""));
        assert!(q.sql.contains("EXISTS (SELECT \"rounds\".\"id\""));
        assert!(q.sql.contains("EXISTS (SELECT \"bombs_planted\".\"id\""));

        let kills_q = build_fetch_match_kills_points_query(&sample_match_filter(HeatmapEvent::Deaths)).unwrap();
        assert!(kills_q.sql.contains("\"victim_x\" AS \"x\""));
        assert!(kills_q.sql.contains("victim_z >= $"));

        let shots_q = build_fetch_match_shots_points_query(&sample_match_filter(HeatmapEvent::Shots));
        assert!(shots_q.sql.contains("FROM \"shots\""));
        assert!(build_fetch_match_grenade_points_query(&sample_match_filter(HeatmapEvent::Kills)).is_err());
    }

    #[test]
    fn compute_rounds_tick_windows_handles_pre_and_post_plant() {
        let rounds = vec![
            RoundFreezeRow { number: 1, freeze_time_end_tick: 1000 },
            RoundFreezeRow { number: 2, freeze_time_end_tick: 5000 },
        ];
        let plants = vec![
            BombPlantTickRow { round_number: 1, tick: 2500 },
            BombPlantTickRow { round_number: 1, tick: 2200 },
        ];
        let post = sample_match_filter(HeatmapEvent::Positions);
        let post_windows = compute_rounds_tick_windows(&post, 64, &rounds, &plants);
        assert_eq!(post_windows.len(), 1);
        assert_eq!(post_windows[&1].start_tick, 2200);
        assert_eq!(post_windows[&1].end_tick, Some(1000 + 40 * 64));

        let mut pre = post.clone();
        pre.plant_phase = Some(BombPlantPhase::PrePlant);
        let pre_windows = compute_rounds_tick_windows(&pre, 64, &rounds, &plants);
        assert_eq!(pre_windows[&1].end_tick, Some(2199));
        assert_eq!(pre_windows[&2].end_tick, Some(5000 + 40 * 64));
    }

    #[test]
    fn player_and_team_heatmap_queries_build_all_filters() {
        let pf = PlayerHeatmapFilter {
            steam_id: "7656".to_owned(),
            event: HeatmapEvent::HeGrenade,
            games: vec![Game::Cs2],
            map_name: "de_nuke".to_owned(),
            demo_types: vec![DemoType::Gotv],
            start_date: Some("2026-01-01".to_owned()),
            end_date: Some("2026-02-01".to_owned()),
            game_modes: vec![GameMode::Premier],
            max_rounds: vec![24],
            sides: vec![TeamNumber::T],
            sources: vec![DemoSource::Valve],
            radar_level: RadarLevel::Lower,
            threshold_z: Some(-495.0),
            tag_ids: vec!["tag1".to_owned()],
        };
        let pg = build_fetch_player_grenade_points_query(&pf).unwrap();
        assert!(pg.sql.contains("checksum_tags.tag_id IN"));
        let pp = build_fetch_player_positions_points_query(&pf);
        assert!(pp.sql.contains("matches.max_rounds IN"));
        let ps = build_fetch_player_shots_points_query(&pf);
        assert!(ps.sql.contains("FROM \"shots\""));
        let mut pk_filter = pf.clone();
        pk_filter.event = HeatmapEvent::Kills;
        assert!(build_fetch_player_kills_points_query(&pk_filter).unwrap().sql.contains("killer_z <"));

        let tf = TeamHeatmapFilter {
            demo_types: vec![DemoType::Gotv],
            end_date: None,
            event: HeatmapEvent::Smoke,
            game_modes: vec![GameMode::Competitive],
            games: vec![Game::Cs2],
            map_name: "de_inferno".to_owned(),
            max_rounds: vec![24],
            sides: vec![TeamNumber::Ct],
            sources: vec![DemoSource::FaceIt],
            start_date: None,
            tag_ids: vec![],
            team_name: "Alpha".to_owned(),
            radar_level: RadarLevel::Upper,
            threshold_z: Some(0.0),
            players: vec![PlayerResult { steam_id: "1".to_owned(), name: "A".to_owned() }],
        };
        assert!(build_fetch_team_grenade_points_query(&tf).unwrap().sql.contains("thrower_steam_id IN"));
        assert!(build_fetch_team_positions_points_query(&tf).sql.contains("players.team_name ="));
        assert!(build_fetch_team_shots_points_query(&tf).sql.contains("player_team_name ="));
        let mut tk_filter = tf.clone();
        tk_filter.event = HeatmapEvent::Deaths;
        assert!(build_fetch_team_kills_points_query(&tk_filter).unwrap().sql.contains("victim_team_name ="));
    }
}
