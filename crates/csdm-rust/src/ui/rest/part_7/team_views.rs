//! Ports of `ui/team` economy, heatmap, maps, matches, overview, and performance views.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/economy/teams-round-outcomes-by-economy-type-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap-filters.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/maps/team-maps.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-delete-matches-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-match-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/team-matches-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-clutches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-multi-kills-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-objectives-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-overview.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/overview/team-win-rate-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bomb-plant-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bomb-round-outcome-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/bombs/team-bombs-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-match-result-ct-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-match-result-terro-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-side-match-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/side/team-side-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/team-chart-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/performance/team-performance.tsx

use serde::{Deserialize, Serialize};

use super::team_state::{build_fetch_team_request, FetchTeamRequest, HeatmapState};
use super::types::{
    is_counter_strike_startable, last_array_item, renderer_client_message_name,
    round_number_percentage, Clutch, Game, HeatmapEvent, LastMatch, MapInfo, MapStats, MatchTable,
    PartialTeamHeatmapFilter, PlayerResult, RadarLevel, TeamBombsStats, TeamEconomyStats,
    TeamHeatmapFilter, TeamMatchSideStats, TeamNumber, TeamProfile, TeamProfileSettings,
};

// ---------------------------------------------------------------------------
// economy/teams-round-outcomes-by-economy-type-chart.tsx
// ---------------------------------------------------------------------------

/// Economy bucket order matching `const types = ['pistol', 'eco', 'semi', 'forceBuy', 'full']`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EconomyRoundType {
    Pistol,
    Eco,
    Semi,
    ForceBuy,
    Full,
}

impl EconomyRoundType {
    pub const ALL: [Self; 5] = [
        Self::Pistol,
        Self::Eco,
        Self::Semi,
        Self::ForceBuy,
        Self::Full,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pistol => "Pistol",
            Self::Eco => "Eco",
            Self::Semi => "Semi",
            Self::ForceBuy => "Force-buy",
            Self::Full => "Full",
        }
    }
}

/// Single bar representation matching `Bar` in `teams-round-outcomes-by-economy-type-chart.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EconomyBarModel {
    pub value: u32,
    pub max: u32,
    /// `None` when `value == 0` (upstream renders fixed `20px` height).
    pub height_percent: Option<f64>,
    pub fixed_height_px: Option<u32>,
    pub display_text: String,
    pub rotate_label: bool,
    pub color_class: &'static str,
    pub tooltip: String,
}

/// Builds a bar view model preserving exact upstream edge cases.
pub fn build_economy_bar(
    max: u32,
    value: u32,
    color_class: &'static str,
    tooltip_prefix: &str,
) -> EconomyBarModel {
    let (height_percent, fixed_height_px) = if value == 0 {
        (None, Some(20))
    } else if max == 0 {
        (Some(0.0), None)
    } else {
        (Some((value as f64 / max as f64) * 100.0), None)
    };
    let effective_class = if value == 0 {
        "border border-gray-400"
    } else {
        color_class
    };
    let value_str = value.to_string();
    let display_text = if max == 0 {
        "-".to_string()
    } else {
        value_str.clone()
    };

    EconomyBarModel {
        value,
        max,
        height_percent,
        fixed_height_px,
        display_text,
        rotate_label: value_str.len() > 3,
        color_class: effective_class,
        tooltip: format!("{tooltip_prefix}: {value}"),
    }
}

/// Group of Total/Won/Lost bars for one economy type.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EconomyBarsGroupModel {
    pub round_type: EconomyRoundType,
    pub label: &'static str,
    pub total: u32,
    pub won: u32,
    pub lost: u32,
    pub won_percentage: f64,
    pub won_percentage_label: String,
    pub total_bar: EconomyBarModel,
    pub won_bar: EconomyBarModel,
    pub lost_bar: EconomyBarModel,
}

/// Computes economy totals for one bucket given active side filter (`[]` => all sides).
pub fn select_economy_counts(
    stats: &TeamEconomyStats,
    round_type: EconomyRoundType,
    sides: &[TeamNumber],
) -> (u32, u32, u32) {
    let is_all_sides = sides.is_empty();
    let is_ct = sides.contains(&TeamNumber::CT);

    match round_type {
        EconomyRoundType::Pistol => {
            if is_all_sides {
                (stats.pistol_count, stats.pistol_won_count, stats.pistol_lost_count)
            } else if is_ct {
                (
                    stats.pistol_won_as_ct_count + stats.pistol_lost_as_ct_count,
                    stats.pistol_won_as_ct_count,
                    stats.pistol_lost_as_ct_count,
                )
            } else {
                (
                    stats.pistol_won_as_t_count + stats.pistol_lost_as_t_count,
                    stats.pistol_won_as_t_count,
                    stats.pistol_lost_as_t_count,
                )
            }
        }
        EconomyRoundType::Eco => {
            if is_all_sides {
                (stats.eco_count, stats.eco_won_count, stats.eco_lost_count)
            } else if is_ct {
                (
                    stats.eco_won_as_ct_count + stats.eco_lost_as_ct_count,
                    stats.eco_won_as_ct_count,
                    stats.eco_lost_as_ct_count,
                )
            } else {
                (
                    stats.eco_won_as_t_count + stats.eco_lost_as_t_count,
                    stats.eco_won_as_t_count,
                    stats.eco_lost_as_t_count,
                )
            }
        }
        EconomyRoundType::Semi => {
            if is_all_sides {
                (stats.semi_count, stats.semi_won_count, stats.semi_lost_count)
            } else if is_ct {
                (
                    stats.semi_won_as_ct_count + stats.semi_lost_as_ct_count,
                    stats.semi_won_as_ct_count,
                    stats.semi_lost_as_ct_count,
                )
            } else {
                (
                    stats.semi_won_as_t_count + stats.semi_lost_as_t_count,
                    stats.semi_won_as_t_count,
                    stats.semi_lost_as_t_count,
                )
            }
        }
        EconomyRoundType::ForceBuy => {
            if is_all_sides {
                (
                    stats.force_buy_count,
                    stats.force_buy_won_count,
                    stats.force_buy_lost_count,
                )
            } else if is_ct {
                (
                    stats.force_buy_won_as_ct_count + stats.force_buy_lost_as_ct_count,
                    stats.force_buy_won_as_ct_count,
                    stats.force_buy_lost_as_ct_count,
                )
            } else {
                (
                    stats.force_buy_won_as_t_count + stats.force_buy_lost_as_t_count,
                    stats.force_buy_won_as_t_count,
                    stats.force_buy_lost_as_t_count,
                )
            }
        }
        EconomyRoundType::Full => {
            if is_all_sides {
                (stats.full_count, stats.full_won_count, stats.full_lost_count)
            } else if is_ct {
                (
                    stats.full_won_as_ct_count + stats.full_lost_as_ct_count,
                    stats.full_won_as_ct_count,
                    stats.full_lost_as_ct_count,
                )
            } else {
                (
                    stats.full_won_as_t_count + stats.full_lost_as_t_count,
                    stats.full_won_as_t_count,
                    stats.full_lost_as_t_count,
                )
            }
        }
    }
}

/// Builds a single team's economy chart model.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeamEconomyChartModel {
    pub team_name: String,
    pub show_team_name: bool,
    pub groups: Vec<EconomyBarsGroupModel>,
}

/// Builds the full `TeamsRoundOutcomesByEconomyTypeChart` model (returns `None` when empty).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeamsRoundOutcomesChartModel {
    pub title: &'static str,
    pub selected_sides: Vec<TeamNumber>,
    pub charts: Vec<TeamEconomyChartModel>,
}

/// Matches `SideSelect` toggle behavior (`side === undefined ? [] : [side]`).
pub fn select_economy_side(side: Option<TeamNumber>) -> Vec<TeamNumber> {
    side.into_iter().collect()
}

pub fn build_team_economy_chart(
    economy_stats: &TeamEconomyStats,
    sides: &[TeamNumber],
    show_team_name: bool,
) -> TeamEconomyChartModel {
    let groups = EconomyRoundType::ALL
        .into_iter()
        .map(|round_type| {
            let (total, won, lost) = select_economy_counts(economy_stats, round_type, sides);
            let won_percentage = if total == 0 {
                0.0
            } else {
                round_number_percentage(won as f64 / total as f64, None)
            };
            let won_percentage_label = if total == 0 {
                "-".to_string()
            } else {
                format!("{won_percentage}%")
            };
            EconomyBarsGroupModel {
                round_type,
                label: round_type.label(),
                total,
                won,
                lost,
                won_percentage,
                won_percentage_label,
                total_bar: build_economy_bar(total, total, "bg-blue-700", "Total"),
                won_bar: build_economy_bar(total, won, "bg-green-700", "Won"),
                lost_bar: build_economy_bar(total, lost, "bg-red-700", "Lost"),
            }
        })
        .collect();

    TeamEconomyChartModel {
        team_name: economy_stats.team_name.clone(),
        show_team_name,
        groups,
    }
}

pub fn build_teams_round_outcomes_chart(
    economy_stats: &[TeamEconomyStats],
    selected_sides: &[TeamNumber],
    show_team_name: bool,
) -> Option<TeamsRoundOutcomesChartModel> {
    if economy_stats.is_empty() {
        return None;
    }

    let charts = economy_stats
        .iter()
        .map(|stats| build_team_economy_chart(stats, selected_sides, show_team_name))
        .collect();

    Some(TeamsRoundOutcomesChartModel {
        title: "Round outcomes by economy type",
        selected_sides: selected_sides.to_vec(),
        charts,
    })
}

// ---------------------------------------------------------------------------
// heatmap/team-heatmap-filters.tsx & heatmap/team-heatmap.tsx
// ---------------------------------------------------------------------------

/// Model matching `TeamHeatmapFilters`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamHeatmapFiltersModel {
    pub map_names: Vec<String>,
    pub selected_map_name: String,
    pub game: Game,
    pub radar_level: RadarLevel,
    pub event: HeatmapEvent,
    pub sides: Vec<TeamNumber>,
    pub players: Vec<PlayerResult>,
}

pub fn build_team_heatmap_filters_model(
    team: &TeamProfile,
    heatmap: &HeatmapState,
    game: Game,
) -> TeamHeatmapFiltersModel {
    TeamHeatmapFiltersModel {
        map_names: team.maps_stats.iter().map(|m| m.map_name.clone()).collect(),
        selected_map_name: heatmap.map_name.clone(),
        game,
        radar_level: heatmap.radar_level,
        event: heatmap.event,
        sides: heatmap.sides.clone(),
        players: heatmap.players.clone(),
    }
}

/// Player add/remove filter update helpers matching `TeamHeatmapFilters`.
pub fn heatmap_add_player(players: &[PlayerResult], player: PlayerResult) -> Vec<PlayerResult> {
    let mut next = players.to_vec();
    next.push(player);
    next
}

pub fn heatmap_remove_player(players: &[PlayerResult], steam_id: &str) -> Vec<PlayerResult> {
    players
        .iter()
        .filter(|p| p.steam_id != steam_id)
        .cloned()
        .collect()
}

/// Matches `const game = games.includes(Game.CSGO) ? Game.CSGO : Game.CS2;` in `team-heatmap.tsx`.
pub fn resolve_team_heatmap_game(games: &[Game]) -> Game {
    if games.contains(&Game::Csgo) {
        Game::Csgo
    } else {
        Game::Cs2
    }
}

/// Request envelope emitted by `TeamHeatmap.fetchPoints`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FetchTeamHeatmapRequest {
    pub message_name: &'static str,
    pub payload: TeamHeatmapFilter,
}

/// Builds `TeamHeatmapFilter` matching `team-heatmap.tsx`.
pub fn build_team_heatmap_request(
    team_name: &str,
    settings: &TeamProfileSettings,
    heatmap: &HeatmapState,
    maps: &[MapInfo],
    overrides: Option<&PartialTeamHeatmapFilter>,
) -> FetchTeamHeatmapRequest {
    let game = resolve_team_heatmap_game(&settings.games);
    let new_map_name = overrides
        .and_then(|f| f.map_name.clone())
        .unwrap_or_else(|| heatmap.map_name.clone());
    let threshold_z = maps
        .iter()
        .find(|m| m.name == new_map_name && m.game == game)
        .and_then(|m| m.threshold_z);

    let payload = TeamHeatmapFilter {
        demo_types: settings.demo_types.clone(),
        end_date: settings.end_date.clone(),
        event: overrides.and_then(|f| f.event).unwrap_or(heatmap.event),
        game_modes: settings.game_modes.clone(),
        games: settings.games.clone(),
        map_name: new_map_name,
        max_rounds: settings.max_rounds.clone(),
        players: overrides
            .and_then(|f| f.players.clone())
            .unwrap_or_else(|| heatmap.players.clone()),
        radar_level: overrides
            .and_then(|f| f.radar_level)
            .unwrap_or(heatmap.radar_level),
        sides: overrides
            .and_then(|f| f.sides.clone())
            .unwrap_or_else(|| heatmap.sides.clone()),
        sources: settings.demo_sources.clone(),
        start_date: settings.start_date.clone(),
        tag_ids: settings.tag_ids.clone(),
        team_name: team_name.to_string(),
        threshold_z,
    };

    FetchTeamHeatmapRequest {
        message_name: renderer_client_message_name::FETCH_TEAM_HEATMAP_POINTS,
        payload,
    }
}

// ---------------------------------------------------------------------------
// maps/team-maps.tsx
// ---------------------------------------------------------------------------

/// Props model matching `TeamMaps`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamMapsProps {
    pub maps_stats: Vec<MapStats>,
}

pub fn build_team_maps_props(team: &TeamProfile) -> TeamMapsProps {
    TeamMapsProps {
        maps_stats: team.maps_stats.clone(),
    }
}

// ---------------------------------------------------------------------------
// matches/team-delete-matches-dialog.tsx
// ---------------------------------------------------------------------------

/// Props model matching `TeamDeleteMatchesDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamDeleteMatchesDialogProps {
    pub checksums: Vec<String>,
}

/// Callback builder matching `onDeleteSuccess={async () => await fetchTeam()}`.
pub fn build_team_delete_success_refresh(
    team_name: &str,
    settings: &TeamProfileSettings,
) -> FetchTeamRequest {
    build_fetch_team_request(team_name, settings, None)
}

// ---------------------------------------------------------------------------
// matches/team-match-context-menu.tsx
// ---------------------------------------------------------------------------

/// View model matching `TeamMatchContextMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMatchContextMenuModel {
    pub selected_checksum: String,
    pub selected_demo_path: String,
    pub sibling_checksums: Vec<String>,
    pub checksums: Vec<String>,
    pub share_codes: Vec<String>,
    pub filepaths: Vec<String>,
    pub can_watch: bool,
    pub is_comment_disabled: bool,
}

/// Builds the context menu model (`None` when `selected_matches` is empty).
pub fn build_team_match_context_menu(
    selected_matches: &[MatchTable],
    match_checksums: &[String],
    is_mac: bool,
) -> Option<TeamMatchContextMenuModel> {
    let selected_match = last_array_item(selected_matches)?;
    let mut checksums = Vec::with_capacity(selected_matches.len());
    let mut share_codes = Vec::with_capacity(selected_matches.len());
    let mut filepaths = Vec::with_capacity(selected_matches.len());
    for m in selected_matches {
        checksums.push(m.checksum.clone());
        share_codes.push(m.share_code.clone());
        filepaths.push(m.demo_file_path.clone());
    }

    Some(TeamMatchContextMenuModel {
        selected_checksum: selected_match.checksum.clone(),
        selected_demo_path: selected_match.demo_file_path.clone(),
        sibling_checksums: match_checksums.to_vec(),
        checksums,
        share_codes,
        filepaths,
        can_watch: is_counter_strike_startable(selected_match.game, is_mac),
        is_comment_disabled: selected_matches.len() != 1,
    })
}

// ---------------------------------------------------------------------------
// matches/team-matches-table.tsx
// ---------------------------------------------------------------------------

/// Matches focus context (`{ type: 'team', teamName }`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamMatchesFocus {
    pub kind: &'static str,
    pub team_name: String,
}

/// Row ID getter matching `getRowId(match)`.
pub fn get_team_match_row_id(match_row: &MatchTable) -> &str {
    &match_row.checksum
}

/// Keyboard action triggered inside `TeamMatchesTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamMatchesTableKeyAction {
    OpenDeleteMatchesDialog { checksums: Vec<String> },
    OpenRenameMatchDialog { checksums: Vec<String> },
    OpenMatchesTagsDialog { checksums: Vec<String> },
    DelegateToCommentWidget,
}

/// Handles `onKeyDown` matching `team-matches-table.tsx`.
pub fn handle_team_matches_table_key_down(
    key: &str,
    is_mac: bool,
    selected_matches: &[MatchTable],
) -> TeamMatchesTableKeyAction {
    let checksums = selected_matches.iter().map(|m| m.checksum.clone()).collect();
    let rename_key = if is_mac { "Enter" } else { "F2" };
    if key == "Backspace" {
        TeamMatchesTableKeyAction::OpenDeleteMatchesDialog { checksums }
    } else if key == rename_key {
        TeamMatchesTableKeyAction::OpenRenameMatchDialog { checksums }
    } else if key == "t" {
        TeamMatchesTableKeyAction::OpenMatchesTagsDialog { checksums }
    } else {
        TeamMatchesTableKeyAction::DelegateToCommentWidget
    }
}

/// Model matching `TeamMatchesTable`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeamMatchesTableModel {
    pub focus: TeamMatchesFocus,
    pub row_ids: Vec<String>,
    pub selected_checksums: Vec<String>,
    pub persist_state_key: &'static str,
}

pub fn build_team_matches_table_model(
    team: &TeamProfile,
    selected_checksums: &[String],
) -> TeamMatchesTableModel {
    TeamMatchesTableModel {
        focus: TeamMatchesFocus {
            kind: "team",
            team_name: team.name.clone(),
        },
        row_ids: team.matches.iter().map(|m| m.checksum.clone()).collect(),
        selected_checksums: selected_checksums.to_vec(),
        persist_state_key: "Matches",
    }
}

// ---------------------------------------------------------------------------
// overview/*
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamClutchesProps {
    pub clutches: Vec<Clutch>,
}

pub fn build_team_clutches_props(team: &TeamProfile) -> TeamClutchesProps {
    TeamClutchesProps {
        clutches: team.clutches.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamLastMatchesProps {
    pub matches: Vec<LastMatch>,
}

pub fn build_team_last_matches_props(team: &TeamProfile) -> TeamLastMatchesProps {
    TeamLastMatchesProps {
        matches: team.last_matches.clone(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamMultiKillsPanelProps {
    pub one_kill_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

pub fn build_team_multi_kills_panel_props(team: &TeamProfile) -> TeamMultiKillsPanelProps {
    TeamMultiKillsPanelProps {
        one_kill_count: team.one_kill_count,
        two_kill_count: team.two_kill_count,
        three_kill_count: team.three_kill_count,
        four_kill_count: team.four_kill_count,
        five_kill_count: team.five_kill_count,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamObjectivesPanelProps {
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub hostage_rescued_count: u32,
}

pub fn build_team_objectives_panel_props(team: &TeamProfile) -> TeamObjectivesPanelProps {
    TeamObjectivesPanelProps {
        bomb_defused_count: team.bomb_defused_count,
        bomb_planted_count: team.bomb_planted_count,
        hostage_rescued_count: team.hostage_rescued_count,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamWinRatePanelProps {
    pub match_count: u32,
    pub won_match_count: u32,
    pub lost_match_count: u32,
    pub tied_match_count: u32,
}

pub fn build_team_win_rate_panel_props(team: &TeamProfile) -> TeamWinRatePanelProps {
    TeamWinRatePanelProps {
        match_count: team.match_count,
        won_match_count: team.won_match_count,
        lost_match_count: team.lost_match_count,
        tied_match_count: team.tied_match_count,
    }
}

/// Composite model matching `TeamOverview` (`team-overview.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamOverviewModel {
    pub win_rate: TeamWinRatePanelProps,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kast: f64,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub headshot_percentage: f64,
    pub headshot_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub multi_kills: TeamMultiKillsPanelProps,
    pub objectives: TeamObjectivesPanelProps,
    pub clutches: TeamClutchesProps,
    pub last_matches: TeamLastMatchesProps,
}

pub fn build_team_overview_model(team: &TeamProfile) -> TeamOverviewModel {
    TeamOverviewModel {
        win_rate: build_team_win_rate_panel_props(team),
        hltv_rating: team.hltv_rating,
        hltv_rating_2: team.hltv_rating_2,
        kast: team.kast,
        kill_death_ratio: team.kill_death_ratio,
        average_damage_per_round: team.average_damage_per_round,
        average_kills_per_round: team.average_kills_per_round,
        average_deaths_per_round: team.average_deaths_per_round,
        headshot_percentage: team.headshot_percentage,
        headshot_count: team.headshot_count,
        kill_count: team.kill_count,
        assist_count: team.assist_count,
        death_count: team.death_count,
        collateral_kill_count: team.collateral_kill_count,
        wallbang_kill_count: team.wallbang_kill_count,
        round_count: team.round_count,
        round_count_as_ct: team.round_count_as_ct,
        round_count_as_t: team.round_count_as_t,
        multi_kills: build_team_multi_kills_panel_props(team),
        objectives: build_team_objectives_panel_props(team),
        clutches: build_team_clutches_props(team),
        last_matches: build_team_last_matches_props(team),
    }
}

// ---------------------------------------------------------------------------
// performance/team-chart-panel.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamChartPanelHeaderModel {
    pub title: &'static str,
    pub tooltip: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamChartSize {
    pub min_height_px: u32,
    pub min_width_px: u32,
}

impl Default for TeamChartSize {
    fn default() -> Self {
        Self {
            min_height_px: 280,
            min_width_px: 400,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PieChartSlice {
    pub name: &'static str,
    pub value: u32,
    pub color_var: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamPieChartPanelModel {
    pub header: TeamChartPanelHeaderModel,
    pub size: TeamChartSize,
    pub slices: Vec<PieChartSlice>,
}

pub fn format_pie_label(name: &str, percent: u32) -> String {
    format!("{name}\n{percent}%")
}

// ---------------------------------------------------------------------------
// performance/bombs/*
// ---------------------------------------------------------------------------

/// Port of `TeamBombPlantChart`: slices A and B sorted ascending by `value`.
pub fn build_team_bomb_plant_chart(bombs_stats: &TeamBombsStats) -> TeamPieChartPanelModel {
    let mut slices = vec![
        PieChartSlice {
            name: "A",
            value: bombs_stats.plant_count_site_a,
            color_var: "--color-bombsite-a",
        },
        PieChartSlice {
            name: "B",
            value: bombs_stats.plant_count_site_b,
            color_var: "--color-bombsite-b",
        },
    ];
    slices.sort_by_key(|slice| slice.value);

    TeamPieChartPanelModel {
        header: TeamChartPanelHeaderModel {
            title: "Bomb plant repartition",
            tooltip: None,
        },
        size: TeamChartSize::default(),
        slices,
    }
}

/// Port of `TeamBombPlantRoundOutcomeChart`.
pub fn build_team_bomb_plant_round_outcome_chart(
    bombs_stats: &TeamBombsStats,
) -> TeamPieChartPanelModel {
    TeamPieChartPanelModel {
        header: TeamChartPanelHeaderModel {
            title: "Bomb plant round outcome",
            tooltip: Some("Round outcome when the bomb was planted by the team"),
        },
        size: TeamChartSize::default(),
        slices: vec![
            PieChartSlice {
                name: "Won due to bomb explosion",
                value: bombs_stats.rounds_won_due_to_bomb_explosion,
                color_var: "--color-green-500",
            },
            PieChartSlice {
                name: "Lost due to defusal",
                value: bombs_stats.rounds_lost_due_to_defusal,
                color_var: "--color-red-500",
            },
            PieChartSlice {
                name: "Won due to player deaths",
                value: bombs_stats.rounds_won_by_player_deaths,
                color_var: "--color-blue-500",
            },
        ],
    }
}

/// Port of `TeamEnemyBombPlantRoundOutcomeChart`.
pub fn build_team_enemy_bomb_plant_round_outcome_chart(
    bombs_stats: &TeamBombsStats,
) -> TeamPieChartPanelModel {
    TeamPieChartPanelModel {
        header: TeamChartPanelHeaderModel {
            title: "Enemy bomb plant round outcome",
            tooltip: Some("Round outcome when the bomb was planted by the enemy team"),
        },
        size: TeamChartSize::default(),
        slices: vec![
            PieChartSlice {
                name: "Won due to defusal",
                value: bombs_stats.rounds_won_due_to_defusal,
                color_var: "--color-green-500",
            },
            PieChartSlice {
                name: "Lost due to bomb explosion",
                value: bombs_stats.rounds_lost_due_to_bomb_explosion,
                color_var: "--color-red-500",
            },
            PieChartSlice {
                name: "Lost due to player deaths",
                value: bombs_stats.rounds_lost_due_to_player_deaths,
                color_var: "--color-orange-500",
            },
        ],
    }
}

/// Composite model matching `TeamBombsStats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamBombsStatsModel {
    pub title: &'static str,
    pub plant_chart: TeamPieChartPanelModel,
    pub team_outcome_chart: TeamPieChartPanelModel,
    pub enemy_outcome_chart: TeamPieChartPanelModel,
}

pub fn build_team_bombs_stats_model(bombs_stats: &TeamBombsStats) -> TeamBombsStatsModel {
    TeamBombsStatsModel {
        title: "Bombs",
        plant_chart: build_team_bomb_plant_chart(bombs_stats),
        team_outcome_chart: build_team_bomb_plant_round_outcome_chart(bombs_stats),
        enemy_outcome_chart: build_team_enemy_bomb_plant_round_outcome_chart(bombs_stats),
    }
}

// ---------------------------------------------------------------------------
// performance/side/* & performance/team-performance.tsx
// ---------------------------------------------------------------------------

/// Match result pie values matching `useMatchResultPie`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchResultPieModel {
    pub header: TeamChartPanelHeaderModel,
    pub won: u32,
    pub lost: u32,
    pub tie: u32,
}

/// Port of `TeamMatchResultCtChart` (returns `None` if no matches started as CT).
pub fn build_team_match_result_ct_chart(
    side_stats: &TeamMatchSideStats,
) -> Option<MatchResultPieModel> {
    if side_stats.match_count_started_as_ct == 0 {
        return None;
    }
    let lost = side_stats
        .match_count_started_as_ct
        .saturating_sub(side_stats.match_won_count_started_as_ct)
        .saturating_sub(side_stats.match_tie_count_started_as_ct);
    Some(MatchResultPieModel {
        header: TeamChartPanelHeaderModel {
            title: "Match results starting as Counter-Terrorist",
            tooltip: None,
        },
        won: side_stats.match_won_count_started_as_ct,
        lost,
        tie: side_stats.match_tie_count_started_as_ct,
    })
}

/// Port of `TeamMatchResultTerroChart` (returns `None` if no matches started as T).
pub fn build_team_match_result_terro_chart(
    side_stats: &TeamMatchSideStats,
) -> Option<MatchResultPieModel> {
    if side_stats.match_count_started_as_t == 0 {
        return None;
    }
    let lost = side_stats
        .match_count_started_as_t
        .saturating_sub(side_stats.match_won_count_started_as_t)
        .saturating_sub(side_stats.match_tie_count_started_as_t);
    Some(MatchResultPieModel {
        header: TeamChartPanelHeaderModel {
            title: "Match results starting as Terrorist",
            tooltip: None,
        },
        won: side_stats.match_won_count_started_as_t,
        lost,
        tie: side_stats.match_tie_count_started_as_t,
    })
}

/// Port of `TeamSideMatchChart` (`team-side-match-stats.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamSideMatchChartModel {
    pub header: TeamChartPanelHeaderModel,
    pub value_ct: u32,
    pub value_t: u32,
    pub tooltip_ct: &'static str,
    pub tooltip_t: &'static str,
}

pub fn build_team_side_match_chart(side_stats: &TeamMatchSideStats) -> TeamSideMatchChartModel {
    TeamSideMatchChartModel {
        header: TeamChartPanelHeaderModel {
            title: "Starting side distribution",
            tooltip: None,
        },
        value_ct: side_stats.match_count_started_as_ct,
        value_t: side_stats.match_count_started_as_t,
        tooltip_ct: "Matches started as CT",
        tooltip_t: "Matches started as T",
    }
}

/// Composite model matching `TeamSideStats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamSideStatsModel {
    pub title: &'static str,
    pub distribution: TeamSideMatchChartModel,
    pub ct_results: Option<MatchResultPieModel>,
    pub t_results: Option<MatchResultPieModel>,
}

pub fn build_team_side_stats_model(side_stats: &TeamMatchSideStats) -> TeamSideStatsModel {
    TeamSideStatsModel {
        title: "Side",
        distribution: build_team_side_match_chart(side_stats),
        ct_results: build_team_match_result_ct_chart(side_stats),
        t_results: build_team_match_result_terro_chart(side_stats),
    }
}

/// Composite model matching `TeamPerformance`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeamPerformanceModel {
    pub side_stats: TeamSideStatsModel,
    pub economy_chart: Option<TeamsRoundOutcomesChartModel>,
    pub bombs_stats: TeamBombsStatsModel,
}

pub fn build_team_performance_model(
    team: &TeamProfile,
    economy_selected_sides: &[TeamNumber],
) -> TeamPerformanceModel {
    let economy_slice = [team.economy_stats.clone()];
    TeamPerformanceModel {
        side_stats: build_team_side_stats_model(&team.side_stats),
        economy_chart: build_teams_round_outcomes_chart(
            &economy_slice,
            economy_selected_sides,
            false,
        ),
        bombs_stats: build_team_bombs_stats_model(&team.bombs_stats),
    }
}
