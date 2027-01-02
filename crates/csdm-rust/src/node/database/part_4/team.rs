// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/error/team-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-bombs-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-clutches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-collateral-kill-count.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-economy-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-last-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-maps-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-match-count-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-match-side-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-rounds-count.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-teams-economy-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/team/team-filters.ts

use serde::{Deserialize, Serialize};
use super::errors::DatabaseDomainError;
use super::sql_builder::{BuiltQuery, MatchFilters, SelectQueryBuilder, apply_match_filters};
use super::types::{
    Clutch, EconomyType, Game, MatchTableSummary, TEAM_CT, TEAM_T, TeamLetter, WeaponType,
};

/// Filter matching `node/database/team/team-filters.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamFilters {
    pub name: String,
    #[serde(flatten)]
    pub match_filters: MatchFilters,
}

/// Bomb statistics DTO (`common/types/team-bombs-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamBombsStats {
    pub plant_count: i64,
    pub plant_count_site_a: i64,
    pub plant_count_site_b: i64,
    pub rounds_won_due_to_bomb_explosion: i64,
    pub rounds_won_by_player_deaths: i64,
    pub rounds_lost_due_to_defusal: i64,
    pub rounds_lost_due_to_bomb_explosion: i64,
    pub rounds_won_due_to_defusal: i64,
    pub rounds_lost_due_to_player_deaths: i64,
}

/// Economy statistics DTO (`common/types/team-economy-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyStats {
    pub team_name: String,
    pub pistol_count: i64,
    pub pistol_won_count: i64,
    pub pistol_lost_count: i64,
    pub pistol_won_as_ct_count: i64,
    pub pistol_lost_as_ct_count: i64,
    pub pistol_won_as_t_count: i64,
    pub pistol_lost_as_t_count: i64,
    pub eco_count: i64,
    pub eco_won_count: i64,
    pub eco_lost_count: i64,
    pub eco_won_as_ct_count: i64,
    pub eco_lost_as_ct_count: i64,
    pub eco_won_as_t_count: i64,
    pub eco_lost_as_t_count: i64,
    pub semi_count: i64,
    pub semi_won_count: i64,
    pub semi_lost_count: i64,
    pub semi_won_as_ct_count: i64,
    pub semi_lost_as_ct_count: i64,
    pub semi_won_as_t_count: i64,
    pub semi_lost_as_t_count: i64,
    pub force_buy_count: i64,
    pub force_buy_won_count: i64,
    pub force_buy_lost_count: i64,
    pub force_buy_won_as_ct_count: i64,
    pub force_buy_lost_as_ct_count: i64,
    pub force_buy_won_as_t_count: i64,
    pub force_buy_lost_as_t_count: i64,
    pub full_count: i64,
    pub full_won_count: i64,
    pub full_lost_count: i64,
    pub full_won_as_ct_count: i64,
    pub full_lost_as_ct_count: i64,
    pub full_won_as_t_count: i64,
    pub full_lost_as_t_count: i64,
}

impl TeamEconomyStats {
    pub fn empty(team_name: impl Into<String>) -> Self {
        Self {
            team_name: team_name.into(),
            ..Default::default()
        }
    }
}

/// Optional target for `fetchTeamsEconomyStats` (`fetch-teams-economy-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsEconomyTarget {
    pub match_checksum: Option<String>,
    pub team_name: Option<String>,
}

/// Recent match card DTO (`common/types/last-match.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastMatch {
    pub checksum: String,
    pub game: Game,
    pub date: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}

/// Match outcome counts (`fetch-team-match-count-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMatchCountStats {
    pub won_match_count: i64,
    pub tied_match_count: i64,
    pub lost_match_count: i64,
}

/// Starting-side match stats (`common/types/team-match-side-stats.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMatchSideStats {
    pub match_count: i64,
    pub match_count_started_as_t: i64,
    pub match_count_started_as_ct: i64,
    pub match_won_count_started_as_t: i64,
    pub match_won_count_started_as_ct: i64,
    pub match_tie_count_started_as_t: i64,
    pub match_tie_count_started_as_ct: i64,
}

/// Team round counts (`fetch-team-rounds-count.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamRoundCount {
    pub total_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
}

/// Per-map match stats in `fetchTeamMapsStats` (`fetch-team-maps-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMapMatchStats {
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
}

/// Per-map player stats in `fetchTeamMapsStats`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMapPlayerStats {
    pub map_name: String,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Per-map round stats in `fetchTeamMapsStats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMapRoundStats {
    pub map_name: String,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
}

/// Combined map stats DTO (`common/types/map-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStats {
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
    pub round_count: i64,
    pub round_count_as_t: i64,
    pub round_count_as_ct: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Core aggregate row returned by `build_fetch_team_query` (`fetch-team.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamCoreStatsRow {
    pub name: String,
    pub match_count: i64,
    pub kill_count: i64,
    pub death_count: i64,
    pub assist_count: i64,
    pub headshot_count: i64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub headshot_percentage: f64,
    pub kast: f64,
    pub kill_death_ratio: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub hostage_rescued_count: i64,
    pub wallbang_kill_count: i64,
}

/// Full team profile DTO (`common/types/team-profile.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamProfile {
    pub name: String,
    pub assist_count: i64,
    pub average_damage_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_kills_per_round: f64,
    pub bomb_defused_count: i64,
    pub bomb_planted_count: i64,
    pub death_count: i64,
    pub five_kill_count: i64,
    pub four_kill_count: i64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub hostage_rescued_count: i64,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kill_count: i64,
    pub collateral_kill_count: i64,
    pub wallbang_kill_count: i64,
    pub kill_death_ratio: f64,
    pub lost_match_count: i64,
    pub match_count: i64,
    pub one_kill_count: i64,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub three_kill_count: i64,
    pub tied_match_count: i64,
    pub two_kill_count: i64,
    pub won_match_count: i64,
    pub clutches: Vec<Clutch>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTableSummary>,
    pub economy_stats: TeamEconomyStats,
    pub side_stats: TeamMatchSideStats,
    pub bombs_stats: TeamBombsStats,
}

/// Builds SQL query matching `fetchTeamBombsStats` (`fetch-team-bombs-stats.ts`).
pub fn build_fetch_team_bombs_stats_query(filters: &TeamFilters) -> BuiltQuery {
    let name = &filters.name;
    let mf = &filters.match_filters;

    let mut team_rounds = SelectQueryBuilder::new("rounds")
        .select_many(&[
            "rounds.match_checksum",
            "rounds.number AS round_number",
            "rounds.winner_name",
        ])
        .inner_join("matches", "matches.checksum = rounds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum");
    let p1 = team_rounds.push_param(name.clone());
    let p2 = team_rounds.push_param(name.clone());
    team_rounds = team_rounds.where_raw(format!(
        "(rounds.team_a_name = {p1} OR rounds.team_b_name = {p2})"
    ));
    let team_rounds = apply_match_filters(team_rounds, mf).build();

    let bomb_exploded = apply_match_filters(
        SelectQueryBuilder::new("bombs_exploded")
            .select_many(&["bombs_exploded.match_checksum", "bombs_exploded.round_number"])
            .inner_join("matches", "matches.checksum = bombs_exploded.match_checksum")
            .inner_join("demos", "demos.checksum = matches.checksum"),
        mf,
    )
    .build();

    let bomb_defused = apply_match_filters(
        SelectQueryBuilder::new("bombs_defused")
            .select_many(&["bombs_defused.match_checksum", "bombs_defused.round_number"])
            .inner_join("matches", "matches.checksum = bombs_defused.match_checksum")
            .inner_join("demos", "demos.checksum = matches.checksum"),
        mf,
    )
    .build();

    let bomb_plants = apply_match_filters(
        SelectQueryBuilder::new("bombs_planted")
            .select_many(&[
                "bombs_planted.match_checksum",
                "bombs_planted.round_number",
                "bombs_planted.site",
            ])
            .inner_join(
                "players",
                "bombs_planted.match_checksum = players.match_checksum AND bombs_planted.planter_steam_id = players.steam_id",
            )
            .inner_join("matches", "matches.checksum = bombs_planted.match_checksum")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .where_eq("players.team_name", name.clone()),
        mf,
    )
    .build();

    let bomb_plants_enemy = apply_match_filters(
        SelectQueryBuilder::new("bombs_planted")
            .select_many(&[
                "bombs_planted.match_checksum",
                "bombs_planted.round_number",
                "bombs_planted.site",
            ])
            .inner_join(
                "players",
                "bombs_planted.match_checksum = players.match_checksum AND bombs_planted.planter_steam_id = players.steam_id",
            )
            .inner_join("matches", "matches.checksum = bombs_planted.match_checksum")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .where_ne("players.team_name", name.clone()),
        mf,
    )
    .build();

    SelectQueryBuilder::new("team_rounds")
        .with_cte("team_rounds", team_rounds)
        .with_cte("bomb_exploded_rounds", bomb_exploded)
        .with_cte("bomb_defused_rounds", bomb_defused)
        .with_cte("bomb_plants", bomb_plants)
        .with_cte("bomb_plants_enemy", bomb_plants_enemy)
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds INNER JOIN bomb_exploded_rounds ON team_rounds.match_checksum = bomb_exploded_rounds.match_checksum AND team_rounds.round_number = bomb_exploded_rounds.round_number WHERE team_rounds.winner_name = {p})",
            name.clone(),
            "roundsWonDueToBombExplosion",
        )
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds INNER JOIN bomb_defused_rounds ON team_rounds.match_checksum = bomb_defused_rounds.match_checksum AND team_rounds.round_number = bomb_defused_rounds.round_number WHERE team_rounds.winner_name = {p})",
            name.clone(),
            "roundsWonDueToDefusal",
        )
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds INNER JOIN bomb_exploded_rounds ON team_rounds.match_checksum = bomb_exploded_rounds.match_checksum AND team_rounds.round_number = bomb_exploded_rounds.round_number WHERE team_rounds.winner_name != {p})",
            name.clone(),
            "roundsLostDueToBombExplosion",
        )
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds INNER JOIN bomb_defused_rounds ON team_rounds.match_checksum = bomb_defused_rounds.match_checksum AND team_rounds.round_number = bomb_defused_rounds.round_number WHERE team_rounds.winner_name != {p})",
            name.clone(),
            "roundsLostDueToDefusal",
        )
        .select("(SELECT COUNT(*) FROM bomb_plants) AS plantCount")
        .select("(SELECT COUNT(*) FROM bomb_plants WHERE bomb_plants.site = 'A') AS plantCountSiteA")
        .select("(SELECT COUNT(*) FROM bomb_plants WHERE bomb_plants.site = 'B') AS plantCountSiteB")
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds WHERE team_rounds.winner_name = {p} AND (team_rounds.match_checksum, team_rounds.round_number) IN (SELECT match_checksum, round_number FROM bomb_plants) AND (team_rounds.match_checksum, team_rounds.round_number) NOT IN (SELECT match_checksum, round_number FROM bomb_exploded_rounds) AND (team_rounds.match_checksum, team_rounds.round_number) NOT IN (SELECT match_checksum, round_number FROM bomb_defused_rounds))",
            name.clone(),
            "roundsWonByPlayerDeaths",
        )
        .select_param_expr(
            "(SELECT COUNT(team_rounds.winner_name) FROM team_rounds WHERE team_rounds.winner_name != {p} AND (team_rounds.match_checksum, team_rounds.round_number) IN (SELECT match_checksum, round_number FROM bomb_plants_enemy) AND (team_rounds.match_checksum, team_rounds.round_number) NOT IN (SELECT match_checksum, round_number FROM bomb_exploded_rounds) AND (team_rounds.match_checksum, team_rounds.round_number) NOT IN (SELECT match_checksum, round_number FROM bomb_defused_rounds))",
            name.clone(),
            "roundsLostDueToPlayerDeaths",
        )
        .build()
}

/// Builds SQL query matching `fetchTeamClutches` (`fetch-team-clutches.ts`).
pub fn build_fetch_team_clutches_query(filters: &TeamFilters) -> BuiltQuery {
    let query = SelectQueryBuilder::new("clutches")
        .inner_join("matches", "matches.checksum = clutches.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join("teams", "teams.match_checksum = clutches.match_checksum")
        .where_eq("teams.name", filters.name.clone());
    apply_match_filters(query, &filters.match_filters).build()
}

/// Builds SQL query matching `fetchTeamCollateralKillCount` (`fetch-team-collateral-kill-count.ts`).
pub fn build_fetch_team_collateral_kill_count_query(filters: &TeamFilters) -> BuiltQuery {
    let excluded: Vec<String> = WeaponType::excluded_from_collaterals()
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut inner = SelectQueryBuilder::new("kills")
        .select_many(&["killer_steam_id", "COUNT(tick) AS tick"])
        .inner_join("matches", "matches.checksum = kills.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .where_eq("killer_team_name", filters.name.clone())
        .where_not_in_strings("weapon_type", &excluded)
        .group_by_many(&["tick", "killer_steam_id"])
        .having_cmp("COUNT(tick)", ">", 1_i64);
    inner = apply_match_filters(inner, &filters.match_filters);

    SelectQueryBuilder::new("collateral_kills")
        .with_cte("collateral_kills", inner.build())
        .select("COUNT(killer_steam_id) AS collateralKillCount")
        .group_by_many(&["killer_steam_id", "tick"])
        .build()
}

/// Builds SQL query matching `fetchTeamsEconomyStats` (`fetch-teams-economy-stats.ts`).
pub fn build_fetch_teams_economy_stats_query(
    target: &TeamsEconomyTarget,
    filters: Option<&MatchFilters>,
) -> BuiltQuery {
    let letter_a = TeamLetter::A.as_str();
    let letter_b = TeamLetter::B.as_str();
    let mut team_data = SelectQueryBuilder::new("teams")
        .inner_join("rounds", "rounds.match_checksum = teams.match_checksum")
        .inner_join("matches", "matches.checksum = teams.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .select("teams.name")
        .select("rounds.winner_name")
        .select(format!(
            "CASE WHEN teams.letter = '{letter_a}' THEN rounds.team_a_economy_type WHEN teams.letter = '{letter_b}' THEN rounds.team_b_economy_type END AS economy_type"
        ))
        .select(format!(
            "CASE WHEN teams.letter = '{letter_a}' THEN rounds.team_a_side WHEN teams.letter = '{letter_b}' THEN rounds.team_b_side END AS side"
        ));

    if let Some(ref checksum) = target.match_checksum {
        team_data = team_data.where_eq("teams.match_checksum", checksum.clone());
    } else if let Some(ref name) = target.team_name {
        team_data = team_data.where_eq("teams.name", name.clone());
    }

    if let Some(f) = filters {
        team_data = apply_match_filters(team_data, f);
    }

    let mut query = SelectQueryBuilder::new("team_data")
        .with_cte("team_data", team_data.build())
        .select("name AS teamName")
        .group_by("name");

    for (econ, prefix) in [
        (EconomyType::Pistol, "pistol"),
        (EconomyType::Eco, "eco"),
        (EconomyType::Semi, "semi"),
        (EconomyType::ForceBuy, "forceBuy"),
        (EconomyType::Full, "full"),
    ] {
        let ev = econ.as_str();
        query = query
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' THEN 1 END) AS {prefix}Count"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name = team_data.name THEN 1 END) AS {prefix}WonCount"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name != team_data.name THEN 1 END) AS {prefix}LostCount"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name = team_data.name AND side = {TEAM_CT} THEN 1 END) AS {prefix}WonAsCtCount"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name != team_data.name AND side = {TEAM_CT} THEN 1 END) AS {prefix}LostAsCtCount"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name = team_data.name AND side = {TEAM_T} THEN 1 END) AS {prefix}WonAsTCount"
            ))
            .select(format!(
                "COUNT(CASE WHEN economy_type = '{ev}' AND winner_name != team_data.name AND side = {TEAM_T} THEN 1 END) AS {prefix}LostAsTCount"
            ));
    }

    query.build()
}

/// Builds SQL query matching `fetchTeamEconomyStats` (`fetch-team-economy-stats.ts`).
pub fn build_fetch_team_economy_stats_query(filters: &TeamFilters) -> BuiltQuery {
    build_fetch_teams_economy_stats_query(
        &TeamsEconomyTarget {
            match_checksum: None,
            team_name: Some(filters.name.clone()),
        },
        Some(&filters.match_filters),
    )
}

/// Picks the first economy row or returns zeroed stats (`fetch-team-economy-stats.ts`).
pub fn resolve_team_economy_stats(team_name: &str, rows: Vec<TeamEconomyStats>) -> TeamEconomyStats {
    rows.into_iter()
        .next()
        .unwrap_or_else(|| TeamEconomyStats::empty(team_name))
}

/// Builds SQL query matching `fetchTeamLastMatches` (`fetch-team-last-matches.ts`).
pub fn build_fetch_team_last_matches_query(team_name: &str) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("matches")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join(
            "teams AS teamA",
            format!(
                "teamA.letter = '{}' AND teamA.match_checksum = matches.checksum",
                TeamLetter::A.as_str()
            ),
        )
        .inner_join(
            "teams AS teamB",
            format!(
                "teamB.letter = '{}' AND teamB.match_checksum = matches.checksum",
                TeamLetter::B.as_str()
            ),
        )
        .select_param_expr("{p}", team_name, "focusTeamName")
        .select_many(&[
            "matches.checksum",
            "demos.game",
            "demos.map_name AS mapName",
            "matches.winner_name AS winnerName",
            "to_char(demos.date, 'YYYY-MM-DD\"T\"HH24:MI:SS.MS\"Z\"') AS date",
            "teamA.score AS scoreTeamA",
            "teamB.score AS scoreTeamB",
        ])
        .order_by("demos.date DESC")
        .limit(8);

    let p1 = query.push_param(team_name);
    let p2 = query.push_param(team_name);
    query
        .where_raw(format!("(teamA.name = {p1} OR teamB.name = {p2})"))
        .build()
}

/// Builds the 3 SQL queries executed by `fetchTeamMapsStats` (`fetch-team-maps-stats.ts`).
pub fn build_team_maps_queries(filters: &TeamFilters) -> (BuiltQuery, BuiltQuery, BuiltQuery) {
    let name = &filters.name;
    let mf = &filters.match_filters;

    let match_q = apply_match_filters(
        SelectQueryBuilder::new("matches")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .inner_join("teams", "teams.match_checksum = matches.checksum")
            .select("demos.map_name AS mapName")
            .select("COUNT(DISTINCT matches.checksum) AS matchCount")
            .select_param_expr(
                "COUNT(CASE WHEN matches.winner_name = {p} THEN 1 END)",
                name.clone(),
                "winCount",
            )
            .select_param_expr(
                "COUNT(CASE WHEN matches.winner_name IS NOT NULL AND matches.winner_name != {p} THEN 1 END)",
                name.clone(),
                "lostCount",
            )
            .select("COUNT(CASE WHEN matches.winner_name IS NULL THEN 1 END) AS tiedCount")
            .where_eq("teams.name", name.clone())
            .group_by("mapName"),
        mf,
    )
    .build();

    let stats_q = apply_match_filters(
        SelectQueryBuilder::new("matches")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .inner_join("teams", "teams.match_checksum = matches.checksum")
            .inner_join(
                "players",
                "players.match_checksum = matches.checksum AND players.team_name = teams.name",
            )
            .select_many(&[
                "demos.map_name AS mapName",
                "AVG(players.kill_death_ratio) AS killDeathRatio",
                "AVG(players.average_damage_per_round) AS averageDamagesPerRound",
                "AVG(players.kast) AS kast",
                "AVG(players.headshot_percentage) AS headshotPercentage",
            ])
            .where_eq("teams.name", name.clone())
            .group_by("mapName"),
        mf,
    )
    .build();

    let rounds_q = apply_match_filters(
        SelectQueryBuilder::new("rounds")
            .inner_join("matches", "rounds.match_checksum = matches.checksum")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .inner_join("teams", "teams.match_checksum = matches.checksum")
            .select("demos.map_name AS mapName")
            .select_param_expr(
                "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = {p})",
                name.clone(),
                "roundWinCount",
            )
            .select_param_expr(
                "COUNT(rounds.id) FILTER (WHERE rounds.winner_name IS NOT NULL AND rounds.winner_name != {p})",
                name.clone(),
                "roundLostCount",
            )
            .select_param_expr(
                "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = {p} AND rounds.winner_side = 3)",
                name.clone(),
                "roundWinCountAsCt",
            )
            .select_param_expr(
                "COUNT(rounds.id) FILTER (WHERE rounds.winner_name = {p} AND rounds.winner_side = 2)",
                name.clone(),
                "roundWinCountAsT",
            )
            .select("COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 2) AS roundCountAsT")
            .select("COUNT(rounds.id) FILTER (WHERE rounds.winner_side = 3) AS roundCountAsCt")
            .select("COUNT(rounds.id) AS roundCount")
            .where_eq("teams.name", name.clone())
            .group_by("mapName"),
        mf,
    )
    .build();

    (match_q, stats_q, rounds_q)
}

/// Merges match, player, and round map stats per map name (`fetch-team-maps-stats.ts`).
pub fn merge_team_maps_stats(
    matches_stats: &[TeamMapMatchStats],
    players_stats: &[TeamMapPlayerStats],
    rounds_stats: &[TeamMapRoundStats],
) -> Vec<MapStats> {
    let mut out = Vec::new();
    for m in matches_stats {
        let Some(r) = rounds_stats.iter().find(|r| r.map_name == m.map_name) else {
            continue;
        };
        let Some(p) = players_stats.iter().find(|p| p.map_name == m.map_name) else {
            continue;
        };
        out.push(MapStats {
            map_name: m.map_name.clone(),
            match_count: m.match_count,
            win_count: m.win_count,
            lost_count: m.lost_count,
            tied_count: m.tied_count,
            round_count: r.round_count,
            round_count_as_t: r.round_count_as_t,
            round_count_as_ct: r.round_count_as_ct,
            round_win_count: r.round_win_count,
            round_lost_count: r.round_lost_count,
            round_win_count_as_ct: r.round_win_count_as_ct,
            round_win_count_as_t: r.round_win_count_as_t,
            kill_death_ratio: p.kill_death_ratio,
            average_damages_per_round: p.average_damages_per_round,
            kast: p.kast,
            headshot_percentage: p.headshot_percentage,
        });
    }
    out
}

/// Builds the 3 SQL queries (won, lost, tied) matching `fetchTeamMatchCountStats`.
pub fn build_team_match_count_stats_queries(
    filters: &TeamFilters,
) -> (BuiltQuery, BuiltQuery, BuiltQuery) {
    let base = || {
        apply_match_filters(
            SelectQueryBuilder::new("matches")
                .inner_join("demos", "demos.checksum = matches.checksum")
                .inner_join("teams", "teams.match_checksum = matches.checksum")
                .select("COUNT(matches.checksum) AS matchCount")
                .where_eq("teams.name", filters.name.clone()),
            &filters.match_filters,
        )
    };

    let won = base()
        .where_raw("matches.winner_name = teams.name")
        .build();
    let lost = base()
        .where_raw("matches.winner_name IS NOT NULL")
        .where_raw("matches.winner_name != teams.name")
        .build();
    let tied = base().where_raw("matches.winner_name IS NULL").build();

    (won, lost, tied)
}

/// Builds SQL query matching `fetchTeamMatchSideStats` (`fetch-team-match-side-stats.ts`).
pub fn build_fetch_team_match_side_stats_query(filters: &TeamFilters) -> BuiltQuery {
    let a = TeamLetter::A.as_str();
    let b = TeamLetter::B.as_str();
    let query = SelectQueryBuilder::new("teams")
        .inner_join("matches", "matches.checksum = teams.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .select_many(&[
            "COUNT(matches.checksum) AS matchCount",
        ])
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{a}' THEN 1 END) AS matchCountStartedAsCt"
        ))
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{a}' AND matches.winner_name = teams.name THEN 1 END) AS matchWonCountStartedAsCt"
        ))
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{a}' AND matches.winner_name IS NULL THEN 1 END) AS matchTieCountStartedAsCt"
        ))
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{b}' THEN 1 END) AS matchCountStartedAsT"
        ))
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{b}' AND matches.winner_name = teams.name THEN 1 END) AS matchWonCountStartedAsT"
        ))
        .select(format!(
            "COUNT(CASE WHEN teams.letter = '{b}' AND matches.winner_name IS NULL THEN 1 END) AS matchTieCountStartedAsT"
        ))
        .where_eq("teams.name", filters.name.clone());

    apply_match_filters(query, &filters.match_filters).build()
}

/// Builds SQL query matching `fetchTeamRoundCount` (`fetch-team-rounds-count.ts`).
pub fn build_fetch_team_round_count_query(filters: &TeamFilters) -> BuiltQuery {
    let ct_filter = format!(
        "COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = teams.name AND rounds.team_a_side = {TEAM_CT} OR (rounds.team_b_name = teams.name AND rounds.team_b_side = {TEAM_CT})) AS roundCountAsCt"
    );
    let t_filter = format!(
        "COUNT(rounds.id) FILTER (WHERE rounds.team_a_name = teams.name AND rounds.team_a_side = {TEAM_T} OR (rounds.team_b_name = teams.name AND rounds.team_b_side = {TEAM_T})) AS roundCountAsT"
    );

    let mut query = SelectQueryBuilder::new("rounds")
        .select("COUNT(rounds.id) AS totalCount")
        .select(ct_filter)
        .select(t_filter)
        .inner_join("matches", "matches.checksum = rounds.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join("teams", "teams.match_checksum = rounds.match_checksum");
    let p = query.push_param(filters.name.clone());
    query = query.where_raw(format!("teams.name = {p}"));

    apply_match_filters(query, &filters.match_filters).build()
}

/// Builds core team stats query matching `buildQuery` in `fetch-team.ts`.
pub fn build_fetch_team_query(filters: &TeamFilters) -> BuiltQuery {
    let wallbangs_cte = apply_match_filters(
        SelectQueryBuilder::new("kills")
            .select("COALESCE(COUNT(kills.id), 0) AS wallbangKillCount")
            .inner_join("matches", "matches.checksum = kills.match_checksum")
            .inner_join("demos", "demos.checksum = matches.checksum")
            .where_eq("killer_team_name", filters.name.clone())
            .where_gt("penetrated_objects", 0),
        &filters.match_filters,
    )
    .build();

    let query = SelectQueryBuilder::new("teams")
        .with_cte("wallbangs", wallbangs_cte)
        .select_many(&[
            "teams.name AS name",
            "COUNT(DISTINCT teams.match_checksum) AS matchCount",
            "SUM(players.kill_count) AS killCount",
            "SUM(players.death_count) AS deathCount",
            "SUM(players.assist_count) AS assistCount",
            "SUM(players.headshot_count) AS headshotCount",
            "SUM(one_kill_count) AS oneKillCount",
            "SUM(two_kill_count) AS twoKillCount",
            "SUM(three_kill_count) AS threeKillCount",
            "SUM(four_kill_count) AS fourKillCount",
            "SUM(five_kill_count) AS fiveKillCount",
            "SUM(bomb_planted_count) AS bombPlantedCount",
            "SUM(bomb_defused_count) AS bombDefusedCount",
            "AVG(headshot_percentage) AS headshotPercentage",
            "AVG(kast) AS kast",
            "SUM(players.kill_count)::NUMERIC / NULLIF(SUM(players.death_count), 0)::NUMERIC AS killDeathRatio",
            "AVG(hltv_rating) AS hltvRating",
            "AVG(hltv_rating_2) AS hltvRating2",
            "AVG(average_damage_per_round) AS averageDamagePerRound",
            "AVG(average_kill_per_round) AS averageKillsPerRound",
            "AVG(average_death_per_round) AS averageDeathsPerRound",
            "SUM(hostage_rescued_count) AS hostageRescuedCount",
            "(SELECT wallbangKillCount FROM wallbangs) AS wallbangKillCount",
        ])
        .inner_join("matches", "matches.checksum = teams.match_checksum")
        .inner_join("demos", "demos.checksum = matches.checksum")
        .inner_join(
            "players",
            "players.match_checksum = teams.match_checksum AND players.team_name = teams.name",
        )
        .where_eq("teams.name", filters.name.clone())
        .group_by("teams.name");

    apply_match_filters(query, &filters.match_filters).build()
}

/// Bundles all sub-query results required to assemble `TeamProfile`.
pub struct TeamProfileParts {
    pub match_count_stats: TeamMatchCountStats,
    pub last_matches: Vec<LastMatch>,
    pub round_count: TeamRoundCount,
    pub matches: Vec<MatchTableSummary>,
    pub collateral_kill_count: i64,
    pub clutches: Vec<Clutch>,
    pub maps_stats: Vec<MapStats>,
    pub economy_stats: TeamEconomyStats,
    pub side_stats: TeamMatchSideStats,
    pub bombs_stats: TeamBombsStats,
}

/// Assembles `TeamProfile` or returns `DatabaseDomainError::TeamNotFound` (`fetch-team.ts`).
pub fn assemble_team_profile(
    row: Option<TeamCoreStatsRow>,
    parts: TeamProfileParts,
) -> Result<TeamProfile, DatabaseDomainError> {
    let row = row.ok_or(DatabaseDomainError::TeamNotFound)?;
    Ok(TeamProfile {
        name: row.name,
        assist_count: row.assist_count,
        average_damage_per_round: row.average_damage_per_round,
        average_deaths_per_round: row.average_deaths_per_round,
        average_kills_per_round: row.average_kills_per_round,
        bomb_defused_count: row.bomb_defused_count,
        bomb_planted_count: row.bomb_planted_count,
        death_count: row.death_count,
        five_kill_count: row.five_kill_count,
        four_kill_count: row.four_kill_count,
        headshot_count: row.headshot_count,
        headshot_percentage: row.headshot_percentage,
        hostage_rescued_count: row.hostage_rescued_count,
        kast: row.kast,
        hltv_rating: row.hltv_rating,
        hltv_rating_2: row.hltv_rating_2,
        kill_count: row.kill_count,
        collateral_kill_count: parts.collateral_kill_count,
        wallbang_kill_count: row.wallbang_kill_count,
        kill_death_ratio: row.kill_death_ratio,
        lost_match_count: parts.match_count_stats.lost_match_count,
        match_count: row.match_count,
        one_kill_count: row.one_kill_count,
        round_count: parts.round_count.total_count,
        round_count_as_ct: parts.round_count.round_count_as_ct,
        round_count_as_t: parts.round_count.round_count_as_t,
        three_kill_count: row.three_kill_count,
        tied_match_count: parts.match_count_stats.tied_match_count,
        two_kill_count: row.two_kill_count,
        won_match_count: parts.match_count_stats.won_match_count,
        clutches: parts.clutches,
        maps_stats: parts.maps_stats,
        last_matches: parts.last_matches,
        matches: parts.matches,
        economy_stats: parts.economy_stats,
        side_stats: parts.side_stats,
        bombs_stats: parts.bombs_stats,
    })
}
