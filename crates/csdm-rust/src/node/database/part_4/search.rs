// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-clutches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-kills.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-map-names.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-multi-kills.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-ninja-defuse.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-players.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-rounds.ts

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use super::rounds::{Round, RoundRow, round_row_to_round};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{
    BombDefused, BombDefusedTableRow, Clutch, ClutchTableRow, DemoSource, Game, Kill,
    KillTableRow, TeamNumber, TriStateFilter, WeaponType, bomb_defused_row_to_bomb_defused,
    clutch_row_to_clutch, format_iso_millis, kill_row_to_kill,
};

/// Shared search filter (`common/types/search/search-filter.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchFilter {
    pub steam_ids: Vec<String>,
    pub victim_steam_ids: Vec<String>,
    pub map_names: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub weapon_names: Vec<String>,
    pub round_tag_ids: Vec<String>,
    pub match_tag_ids: Vec<String>,
}

/// Filter for `searchClutches` (`search-clutches.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchClutchesFilter {
    #[serde(flatten)]
    pub base: SearchFilter,
    pub opponent_count: u8,
}

/// Clutch query row joined with match/demo metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClutchSearchRow {
    #[serde(flatten)]
    pub clutch: ClutchTableRow,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub demo_path: String,
    pub game: Game,
    pub comment: Option<String>,
}

/// Clutch search result DTO (`common/types/search/clutch-result.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClutchResult {
    #[serde(flatten)]
    pub clutch: Clutch,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub round_comment: String,
}

/// Filter for `searchKills` (`search-kills.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchKillsFilter {
    #[serde(flatten)]
    pub base: SearchFilter,
    pub headshot: TriStateFilter,
    pub no_scope: TriStateFilter,
    pub wallbang: TriStateFilter,
    pub jump: TriStateFilter,
    pub through_smoke: TriStateFilter,
    pub team_kill: TriStateFilter,
    pub collateral_kill: TriStateFilter,
}

/// Kill query row joined with match/demo metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillSearchRow {
    #[serde(flatten)]
    pub kill: KillTableRow,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub demo_path: String,
    pub game: Game,
    pub comment: Option<String>,
}

/// Kill search result DTO (`common/types/search/kill-result.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KillResult {
    pub id: String,
    pub side: TeamNumber,
    pub tick: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub round_number: i32,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
    pub match_checksum: String,
    pub kills: Vec<Kill>,
    pub round_comment: String,
}

/// Filter for `searchMultiKills` (`search-multi-kills.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchMultiKillsFilter {
    #[serde(flatten)]
    pub base: SearchFilter,
    pub kill_count: i64,
}

/// Multi-kill query row joined with match/demo metadata and tickrate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiKillSearchRow {
    #[serde(flatten)]
    pub kill: KillTableRow,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub demo_path: String,
    pub game: Game,
    pub tickrate: f64,
    pub comment: Option<String>,
}

/// Multi-kill search result DTO (`common/types/search/multi-kill-result.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiKillResult {
    pub id: String,
    pub match_checksum: String,
    pub match_tickrate: f64,
    pub demo_path: String,
    pub game: Game,
    pub tick: i32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub round_number: i32,
    pub map_name: String,
    pub date: String,
    pub side: TeamNumber,
    pub kills: Vec<Kill>,
    pub round_comment: String,
}

/// Bomb defused query row joined with match/demo metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NinjaDefuseSearchRow {
    #[serde(flatten)]
    pub bomb_defused: BombDefusedTableRow,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub demo_path: String,
    pub game: Game,
    pub comment: Option<String>,
}

/// Ninja defuse search result DTO (`common/types/search/ninja-defuse-result.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NinjaDefuseResult {
    #[serde(flatten)]
    pub bomb_defused: BombDefused,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
    pub round_comment: String,
}

/// Round query row joined with match/demo metadata and aggregated tag IDs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundSearchRow {
    #[serde(flatten)]
    pub round: RoundRow,
    pub map_name: String,
    pub date: DateTime<Utc>,
    pub demo_path: String,
    pub game: Game,
    pub comment: Option<String>,
    pub tag_ids: Option<Vec<String>>,
}

/// Round search result DTO (`common/types/search/round-result.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundResult {
    #[serde(flatten)]
    pub round: Round,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
}

/// Filter for `searchMapNames` (`common/types/search/map-names-filter.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNamesFilter {
    pub name: String,
    pub ignored_names: Vec<String>,
}

/// Filter for `searchPlayers` (`common/types/search/players-filter.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersSearchFilter {
    pub steam_id_or_name: String,
    pub ignored_steam_ids: Vec<String>,
}

/// Result DTO for `searchPlayers` (`common/types/search/player-result.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSearchResult {
    pub steam_id: String,
    pub name: String,
}

fn demo_source_strings(sources: &[DemoSource]) -> Vec<String> {
    sources.iter().map(|s| s.as_str().to_owned()).collect()
}

/// Builds SQL query matching `searchClutches` (`search-clutches.ts`).
pub fn build_search_clutches_query(filter: &SearchClutchesFilter) -> BuiltQuery {
    let base = &filter.base;
    let mut query = SelectQueryBuilder::new("clutches")
        .distinct()
        .select_many(&[
            "clutches.*",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .inner_join("matches", "clutches.match_checksum = matches.checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .left_join(
            "round_comments AS rc",
            "clutches.match_checksum = rc.match_checksum AND clutches.round_number = rc.number",
        )
        .where_eq("opponent_count", i32::from(filter.opponent_count))
        .where_eq("won", true)
        .group_by_many(&[
            "clutches.id",
            "matches.checksum",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .order_by("demos.date DESC")
        .order_by("clutches.match_checksum")
        .order_by("clutches.round_number")
        .order_by("clutches.tick");

    if !base.match_tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &base.match_tag_ids)
            .group_by("checksum_tags.tag_id");
    }

    if !base.round_tag_ids.is_empty() {
        query = query
            .left_join(
                "round_tags",
                "matches.checksum = round_tags.checksum AND clutches.round_number = round_tags.round_number",
            )
            .where_in_strings("round_tags.tag_id", &base.round_tag_ids)
            .group_by_many(&[
                "round_tags.checksum",
                "round_tags.round_number",
                "round_tags.tag_id",
            ]);
    }

    if !base.steam_ids.is_empty() {
        query = query.where_in_strings("clutcher_steam_id", &base.steam_ids);
    }
    if !base.map_names.is_empty() {
        query = query.where_in_strings("demos.map_name", &base.map_names);
    }
    if let (Some(start), Some(end)) = (&base.start_date, &base.end_date) {
        query = query.where_between_dates("demos.date", start, end);
    }
    if !base.demo_sources.is_empty() {
        let srcs = demo_source_strings(&base.demo_sources);
        query = query.where_in_strings("demos.source", &srcs);
    }

    query.build()
}

/// Maps `ClutchSearchRow` entries into `ClutchResult` DTOs.
pub fn map_clutch_search_rows(rows: Vec<ClutchSearchRow>) -> Vec<ClutchResult> {
    rows.into_iter()
        .map(|row| ClutchResult {
            clutch: clutch_row_to_clutch(row.clutch),
            map_name: row.map_name,
            date: format_iso_millis(&row.date),
            demo_path: row.demo_path,
            game: row.game,
            round_comment: row.comment.unwrap_or_default(),
        })
        .collect()
}

/// Builds SQL query matching `searchKills` (`search-kills.ts`).
pub fn build_search_kills_query(filter: &SearchKillsFilter) -> BuiltQuery {
    let base = &filter.base;
    let mut query = SelectQueryBuilder::new("kills")
        .distinct()
        .select_many(&[
            "kills.*",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .inner_join("matches", "matches.checksum = kills.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .left_join(
            "round_comments AS rc",
            "kills.match_checksum = rc.match_checksum AND kills.round_number = rc.number",
        )
        .group_by_many(&[
            "kills.id",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .order_by("demos.date DESC")
        .order_by("kills.match_checksum")
        .order_by("kills.round_number")
        .order_by("kills.tick")
        .order_by("kills.killer_name");

    if !base.match_tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &base.match_tag_ids)
            .group_by("checksum_tags.tag_id");
    }

    if !base.round_tag_ids.is_empty() {
        query = query
            .left_join(
                "round_tags",
                "kills.match_checksum = round_tags.checksum AND kills.round_number = round_tags.round_number",
            )
            .where_in_strings("round_tags.tag_id", &base.round_tag_ids)
            .group_by("round_tags.tag_id");
    }

    if !base.weapon_names.is_empty() {
        query = query.where_in_strings("kills.weapon_name", &base.weapon_names);
    }
    if filter.headshot != TriStateFilter::All {
        query = query.where_eq("kills.is_headshot", filter.headshot == TriStateFilter::Yes);
    }
    if filter.no_scope != TriStateFilter::All {
        query = query.where_eq("kills.is_no_scope", filter.no_scope == TriStateFilter::Yes);
    }
    if filter.wallbang != TriStateFilter::All {
        if filter.wallbang == TriStateFilter::Yes {
            query = query.where_gt("kills.penetrated_objects", 0);
        } else {
            query = query.where_eq("kills.penetrated_objects", 0);
        }
    }
    if filter.jump != TriStateFilter::All {
        query = query.where_eq("kills.is_killer_airborne", filter.jump == TriStateFilter::Yes);
    }
    if filter.through_smoke != TriStateFilter::All {
        query = query.where_eq(
            "kills.is_through_smoke",
            filter.through_smoke == TriStateFilter::Yes,
        );
    }
    if filter.team_kill != TriStateFilter::All {
        if filter.team_kill == TriStateFilter::Yes {
            query = query.where_raw(
                "(kills.killer_side = kills.victim_side AND kills.killer_steam_id <> kills.victim_steam_id)",
            );
        } else {
            query = query.where_raw("kills.killer_side <> kills.victim_side");
        }
    }
    if filter.collateral_kill != TriStateFilter::All {
        let excluded: Vec<String> = WeaponType::excluded_from_collaterals()
            .into_iter()
            .map(str::to_owned)
            .collect();
        let phs: Vec<String> = excluded.iter().map(|e| query.push_param(e.clone())).collect();
        let on_clause = format!(
            "kills.tick = k2.tick AND kills.match_checksum = k2.match_checksum AND kills.killer_steam_id = k2.killer_steam_id AND kills.killer_steam_id != k2.victim_steam_id AND kills.weapon_type NOT IN ({})",
            phs.join(", ")
        );
        let op = if filter.collateral_kill == TriStateFilter::Yes {
            ">"
        } else {
            "="
        };
        query = query
            .inner_join("kills AS k2", on_clause)
            .having_cmp("COUNT(*)", op, 1_i64);
    }

    if !base.steam_ids.is_empty() {
        query = query.where_in_strings("killer_steam_id", &base.steam_ids);
    }
    if !base.victim_steam_ids.is_empty() {
        query = query.where_in_strings("victim_steam_id", &base.victim_steam_ids);
    }
    if !base.map_names.is_empty() {
        query = query.where_in_strings("demos.map_name", &base.map_names);
    }
    if let (Some(start), Some(end)) = (&base.start_date, &base.end_date) {
        query = query.where_between_dates("demos.date", start, end);
    }
    if !base.demo_sources.is_empty() {
        let srcs = demo_source_strings(&base.demo_sources);
        query = query.where_in_strings("demos.source", &srcs);
    }

    query.build()
}

/// Groups ordered `KillSearchRow` rows by `(match_checksum, tick)` (`search-kills.ts`).
pub fn group_kill_search_rows(rows: Vec<KillSearchRow>) -> Vec<KillResult> {
    let mut result: Vec<KillResult> = Vec::new();
    let mut current_tick = 0_i32;
    let mut current_checksum = String::new();

    for row in rows {
        if row.kill.tick != current_tick || row.kill.match_checksum != current_checksum {
            current_tick = row.kill.tick;
            current_checksum = row.kill.match_checksum.clone();

            let kill = kill_row_to_kill(row.kill);
            result.push(KillResult {
                match_checksum: kill.match_checksum.clone(),
                demo_path: row.demo_path,
                game: row.game,
                id: kill.id.as_string(),
                killer_name: kill.killer_name.clone(),
                killer_steam_id: kill.killer_steam_id.clone(),
                round_number: kill.round_number,
                tick: kill.tick,
                date: format_iso_millis(&row.date),
                map_name: row.map_name,
                side: kill.killer_side,
                kills: vec![kill],
                round_comment: row.comment.unwrap_or_default(),
            });
        } else if let Some(last) = result.last_mut() {
            last.kills.push(kill_row_to_kill(row.kill));
        }
    }

    result
}

/// Builds SQL query matching `searchMapNames` (`search-map-names.ts`).
pub fn build_search_map_names_query(filter: &MapNamesFilter) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("demos")
        .distinct_on("demos.map_name")
        .select("demos.map_name")
        .inner_join("matches", "matches.checksum = demos.checksum")
        .where_ilike("demos.map_name", &format!("%{}%", filter.name))
        .limit(20);

    if !filter.ignored_names.is_empty() {
        query = query.where_not_in_strings("demos.map_name", &filter.ignored_names);
    }

    query.build()
}

/// Builds SQL query matching `searchMultiKills` (`search-multi-kills.ts`).
pub fn build_search_multi_kills_query(filter: &SearchMultiKillsFilter) -> BuiltQuery {
    let base = &filter.base;
    let mut query = SelectQueryBuilder::new("kills AS k1")
        .distinct()
        .select_many(&[
            "k1.*",
            "COUNT(DISTINCT k1.id) AS killCount",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "demos.tickrate",
            "rc.comment",
        ])
        .inner_join(
            "kills AS k2",
            "k1.match_checksum = k2.match_checksum AND k1.round_number = k2.round_number AND k1.killer_steam_id = k2.killer_steam_id",
        )
        .inner_join("matches", "k1.match_checksum = matches.checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .left_join(
            "round_comments AS rc",
            "k2.match_checksum = rc.match_checksum AND k2.round_number = rc.number",
        )
        .group_by_many(&[
            "k1.id",
            "k1.killer_steam_id",
            "k1.killer_name",
            "k1.round_number",
            "k1.match_checksum",
            "demos.map_name",
            "matches.demo_path",
            "demos.date",
            "demos.game",
            "demos.tickrate",
            "rc.comment",
        ])
        .having_cmp("COUNT(*)", "=", filter.kill_count)
        .order_by("demos.date DESC")
        .order_by("k1.match_checksum")
        .order_by("k1.killer_name")
        .order_by("k1.round_number")
        .order_by("k1.tick");

    if !base.match_tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &base.match_tag_ids)
            .group_by("checksum_tags.tag_id");
    }

    if !base.round_tag_ids.is_empty() {
        query = query
            .left_join(
                "round_tags",
                "k1.match_checksum = round_tags.checksum AND k1.round_number = round_tags.round_number",
            )
            .where_in_strings("round_tags.tag_id", &base.round_tag_ids)
            .group_by("round_tags.tag_id");
    }

    if !base.steam_ids.is_empty() {
        query = query.where_in_strings("k1.killer_steam_id", &base.steam_ids);
    }

    if !base.victim_steam_ids.is_empty() {
        let sub = SelectQueryBuilder::new("kills AS kv")
            .select("kv.id")
            .where_raw("kv.match_checksum = k1.match_checksum")
            .where_raw("kv.round_number = k1.round_number")
            .where_raw("kv.killer_steam_id = k1.killer_steam_id")
            .where_in_strings("kv.victim_steam_id", &base.victim_steam_ids)
            .build();
        query = query.where_subquery("EXISTS ", sub, "");
    }

    if !base.weapon_names.is_empty() {
        let sub = SelectQueryBuilder::new("kills AS kw")
            .select("kw.id")
            .where_raw("kw.match_checksum = k1.match_checksum")
            .where_raw("kw.round_number = k1.round_number")
            .where_raw("kw.killer_steam_id = k1.killer_steam_id")
            .where_in_strings("kw.weapon_name", &base.weapon_names)
            .build();
        query = query.where_subquery("EXISTS ", sub, "");
    }

    if !base.map_names.is_empty() {
        query = query.where_in_strings("demos.map_name", &base.map_names);
    }
    if let (Some(start), Some(end)) = (&base.start_date, &base.end_date) {
        query = query.where_between_dates("demos.date", start, end);
    }
    if !base.demo_sources.is_empty() {
        let srcs = demo_source_strings(&base.demo_sources);
        query = query.where_in_strings("demos.source", &srcs);
    }

    query.build()
}

/// Groups ordered `MultiKillSearchRow` entries by `(match_checksum, round_number)` (`search-multi-kills.ts`).
pub fn group_multi_kill_search_rows(rows: Vec<MultiKillSearchRow>) -> Vec<MultiKillResult> {
    let mut multi_kills: Vec<MultiKillResult> = Vec::new();
    let mut current_round = 0_i32;
    let mut current_checksum = String::new();

    for row in rows {
        if row.kill.round_number != current_round || row.kill.match_checksum != current_checksum {
            current_round = row.kill.round_number;
            current_checksum = row.kill.match_checksum.clone();

            let kill = kill_row_to_kill(row.kill);
            multi_kills.push(MultiKillResult {
                match_checksum: kill.match_checksum.clone(),
                match_tickrate: row.tickrate,
                demo_path: row.demo_path,
                game: row.game,
                id: kill.id.as_string(),
                killer_name: kill.killer_name.clone(),
                killer_steam_id: kill.killer_steam_id.clone(),
                round_number: kill.round_number,
                tick: kill.tick,
                date: format_iso_millis(&row.date),
                map_name: row.map_name,
                side: kill.killer_side,
                kills: vec![kill],
                round_comment: row.comment.unwrap_or_default(),
            });
        } else if let Some(last) = multi_kills.last_mut() {
            last.kills.push(kill_row_to_kill(row.kill));
        }
    }

    multi_kills
}

/// Builds SQL query matching `searchNinjaDefuse` (`search-ninja-defuse.ts`).
pub fn build_search_ninja_defuse_query(filter: &SearchFilter) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("bombs_defused")
        .distinct()
        .select_many(&[
            "bombs_defused.*",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .inner_join("matches", "matches.checksum = bombs_defused.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .left_join(
            "round_comments AS rc",
            "bombs_defused.match_checksum = rc.match_checksum AND bombs_defused.round_number = rc.number",
        )
        .where_gt("bombs_defused.t_alive_count", 0)
        .group_by_many(&[
            "bombs_defused.id",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .order_by("demos.date DESC")
        .order_by("bombs_defused.match_checksum")
        .order_by("bombs_defused.round_number")
        .order_by("bombs_defused.tick");

    if !filter.match_tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &filter.match_tag_ids)
            .group_by("checksum_tags.tag_id");
    }

    if !filter.round_tag_ids.is_empty() {
        query = query
            .left_join(
                "round_tags",
                "bombs_defused.match_checksum = round_tags.checksum AND bombs_defused.round_number = round_tags.round_number",
            )
            .where_in_strings("round_tags.tag_id", &filter.round_tag_ids)
            .group_by("round_tags.tag_id");
    }

    if !filter.steam_ids.is_empty() {
        query = query.where_in_strings("bombs_defused.defuser_steam_id", &filter.steam_ids);
    }
    if !filter.map_names.is_empty() {
        query = query.where_in_strings("demos.map_name", &filter.map_names);
    }
    if let (Some(start), Some(end)) = (&filter.start_date, &filter.end_date) {
        query = query.where_between_dates("demos.date", start, end);
    }
    if !filter.demo_sources.is_empty() {
        let srcs = demo_source_strings(&filter.demo_sources);
        query = query.where_in_strings("demos.source", &srcs);
    }

    query.build()
}

/// Maps `NinjaDefuseSearchRow` entries into `NinjaDefuseResult` DTOs.
pub fn map_ninja_defuse_search_rows(rows: Vec<NinjaDefuseSearchRow>) -> Vec<NinjaDefuseResult> {
    rows.into_iter()
        .map(|row| NinjaDefuseResult {
            bomb_defused: bomb_defused_row_to_bomb_defused(row.bomb_defused),
            map_name: row.map_name,
            date: format_iso_millis(&row.date),
            demo_path: row.demo_path,
            game: row.game,
            round_comment: row.comment.unwrap_or_default(),
        })
        .collect()
}

/// Builds SQL query matching `searchPlayers` (`search-players.ts`).
pub fn build_search_players_query(filter: &PlayersSearchFilter) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("players")
        .distinct_on("players.steam_id")
        .select_many(&["players.steam_id", "players.name"])
        .limit(20);

    let eq_ph = query.push_param(filter.steam_id_or_name.clone());
    let ilike_ph = query.push_param(format!("%{}%", filter.steam_id_or_name));
    query = query.where_raw(format!(
        "(players.steam_id = {eq_ph} OR players.name ILIKE {ilike_ph})"
    ));

    if !filter.ignored_steam_ids.is_empty() {
        query = query.where_not_in_strings("players.steam_id", &filter.ignored_steam_ids);
    }

    query.build()
}

/// Builds SQL query matching `searchRounds` (`search-rounds.ts`).
pub fn build_search_rounds_query(filter: &SearchFilter) -> BuiltQuery {
    let mut round_tags_sub = SelectQueryBuilder::new("rounds")
        .distinct()
        .select("rounds.id")
        .left_join(
            "round_tags",
            "round_tags.checksum = rounds.match_checksum AND round_tags.round_number = rounds.number",
        );
    if !filter.round_tag_ids.is_empty() {
        round_tags_sub =
            round_tags_sub.where_in_strings("round_tags.tag_id", &filter.round_tag_ids);
    }

    let mut query = SelectQueryBuilder::new("rounds")
        .distinct()
        .select_many(&[
            "rounds.*",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
            "ARRAY_AGG(DISTINCT round_tags.tag_id) FILTER (WHERE round_tags.tag_id IS NOT NULL) AS tagIds",
        ])
        .inner_join("matches", "matches.checksum = rounds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .left_join(
            "round_comments AS rc",
            "rounds.match_checksum = rc.match_checksum AND rounds.number = rc.number",
        )
        .left_join(
            "round_tags",
            "round_tags.checksum = rounds.match_checksum AND round_tags.round_number = rounds.number",
        )
        .where_subquery("rounds.id IN ", round_tags_sub.build(), "")
        .group_by_many(&[
            "rounds.id",
            "demos.map_name",
            "demos.date",
            "matches.demo_path",
            "demos.game",
            "rc.comment",
        ])
        .order_by("demos.date DESC")
        .order_by("rounds.match_checksum")
        .order_by("rounds.number")
        .order_by("rounds.start_tick");

    if !filter.match_tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &filter.match_tag_ids)
            .group_by("checksum_tags.tag_id");
    }

    if !filter.steam_ids.is_empty() {
        query = query
            .left_join("players", "players.match_checksum = matches.checksum")
            .where_in_strings("players.steam_id", &filter.steam_ids);
    }

    if !filter.map_names.is_empty() {
        query = query.where_in_strings("demos.map_name", &filter.map_names);
    }
    if let (Some(start), Some(end)) = (&filter.start_date, &filter.end_date)
        && !start.is_empty()
        && !end.is_empty()
    {
        query = query.where_between_dates("demos.date", start, end);
    }
    if !filter.demo_sources.is_empty() {
        let srcs = demo_source_strings(&filter.demo_sources);
        query = query.where_in_strings("demos.source", &srcs);
    }

    query.build()
}

/// Maps `RoundSearchRow` entries into `RoundResult` DTOs.
pub fn map_round_search_rows(rows: Vec<RoundSearchRow>) -> Vec<RoundResult> {
    rows.into_iter()
        .map(|row| RoundResult {
            round: round_row_to_round(
                row.round,
                row.tag_ids.unwrap_or_default(),
                row.comment.as_deref(),
            ),
            map_name: row.map_name,
            date: format_iso_millis(&row.date),
            demo_path: row.demo_path,
            game: row.game,
        })
        .collect()
}
