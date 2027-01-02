// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/match-duels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-map/opening-duel-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-map/opening-duels-map-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-map/opening-duels-map.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-map/use-opening-duels-map-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-stats/opening-duels-round-breakdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/opening-duels-stats/opening-duels-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/duels/players-duels-matrix.tsx

//! Duels tabs, opening duels map & stats, round breakdown table, and players duels matrix.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::core::get_time_elapsed_between_ticks;
use super::grenades_finder::{MapTransform, point_to_segment_distance};
use super::types::{
    AddToVideoSequencesPayload, ColumnDef, DuelMatrixRow, GameMap, Kill, MatchData, MatchPlayer,
    OpeningDuelResult, Rgb, RoutePath, SortDirection, Status, TeamNumber, WatchDemoPayload,
    compare_nullable_f64, current_timestamp_millis, format_time_to_damage, get_color_at_percentage,
    get_team_color, hex_to_rgb, is_counter_strike_startable, round_number_percentage,
    translate_team_number,
};

pub const DUELS_MATRIX_START_COLOR_HEX: &str = "#991b1b";
pub const DUELS_MATRIX_END_COLOR_HEX: &str = "#166534";

// ---------------------------------------------------------------------------
// match-duels.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDuelsTab {
    pub url: String,
    pub label: String,
}

pub fn build_match_duels_tabs() -> Vec<MatchDuelsTab> {
    vec![
        MatchDuelsTab {
            url: String::new(),
            label: "Duels matrix".to_string(),
        },
        MatchDuelsTab {
            url: RoutePath::MATCH_OPENING_DUELS_STATS.to_string(),
            label: "Opening duels stats".to_string(),
        },
        MatchDuelsTab {
            url: RoutePath::MATCH_OPENING_DUELS_MAP.to_string(),
            label: "Opening duels map".to_string(),
        },
    ]
}

// ---------------------------------------------------------------------------
// opening-duels-map/opening-duel-context-menu.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OpeningDuelContextMenuItem {
    Watch { label: String },
    SeeKillerDetails {
        label: String,
        checksum: String,
        steam_id: String,
    },
    SeeVictimDetails {
        label: String,
        checksum: String,
        steam_id: String,
    },
    AddToVideoSequences(AddToVideoSequencesPayload),
}

pub fn build_opening_duel_context_menu(
    match_data: &MatchData,
    kill: &Kill,
    is_mac: bool,
) -> Vec<OpeningDuelContextMenuItem> {
    let mut items = Vec::new();
    if is_counter_strike_startable(match_data.game, is_mac) {
        items.push(OpeningDuelContextMenuItem::Watch {
            label: "Watch".to_string(),
        });
    }
    if kill.killer_steam_id != "0" {
        items.push(OpeningDuelContextMenuItem::SeeKillerDetails {
            label: "See killer details".to_string(),
            checksum: match_data.checksum.clone(),
            steam_id: kill.killer_steam_id.clone(),
        });
    }
    if kill.victim_steam_id != "0" {
        items.push(OpeningDuelContextMenuItem::SeeVictimDetails {
            label: "See victim details".to_string(),
            checksum: match_data.checksum.clone(),
            steam_id: kill.victim_steam_id.clone(),
        });
    }
    items.push(OpeningDuelContextMenuItem::AddToVideoSequences(
        AddToVideoSequencesPayload {
            start_tick: kill.tick - (match_data.tickrate * 5.0).round() as i64,
            end_tick: kill.tick + (match_data.tickrate * 2.0).round() as i64,
            player_focus_steam_id: kill.killer_steam_id.clone(),
            player_focus_name: kill.killer_name.clone(),
        },
    ));
    items
}

// ---------------------------------------------------------------------------
// opening-duels-map/opening-duels-map-loader.tsx
// ---------------------------------------------------------------------------

/// Extracts the first kill of each round while preserving upstream iteration order.
pub fn extract_opening_kills(kills: &[Kill]) -> Vec<Kill> {
    let mut seen_rounds = HashSet::new();
    let mut opening = Vec::new();
    for kill in kills {
        if seen_rounds.insert(kill.round_number) {
            opening.push(kill.clone());
        }
    }
    opening
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OpeningDuelsMapLoaderView {
    UnsupportedMap,
    Empty { message: String },
    Ready { map: GameMap, opening_kills: Vec<Kill> },
}

pub fn resolve_opening_duels_map_loader(
    match_data: &MatchData,
    map: Option<&GameMap>,
    radar_file_src: Option<&str>,
) -> OpeningDuelsMapLoaderView {
    let (Some(map), Some(_)) = (map, radar_file_src) else {
        return OpeningDuelsMapLoaderView::UnsupportedMap;
    };
    let opening_kills = extract_opening_kills(&match_data.kills);
    if opening_kills.is_empty() {
        return OpeningDuelsMapLoaderView::Empty {
            message: "No kills found.".to_string(),
        };
    }
    OpeningDuelsMapLoaderView::Ready {
        map: map.clone(),
        opening_kills,
    }
}

// ---------------------------------------------------------------------------
// opening-duels-map/use-opening-duels-map-columns.ts
// ---------------------------------------------------------------------------

pub fn get_opening_duels_map_columns() -> Vec<ColumnDef> {
    vec![
        ColumnDef {
            id: "roundNumber".to_string(),
            accessor: "roundNumber".to_string(),
            header_text: "Round".to_string(),
            header_tooltip: "Round".to_string(),
            width: 40,
            max_width: 100,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "killerName".to_string(),
            accessor: "killerName".to_string(),
            header_text: "Killer".to_string(),
            header_tooltip: "Killer's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "victimName".to_string(),
            accessor: "victimName".to_string(),
            header_text: "Victim".to_string(),
            header_tooltip: "Victim's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "weaponName".to_string(),
            accessor: "weaponName".to_string(),
            header_text: "Weapon".to_string(),
            header_tooltip: "Weapon's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "attributes".to_string(),
            accessor: "id".to_string(),
            header_text: "Attributes".to_string(),
            header_tooltip: "Kill's attributes".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: Some("KillAttributesCell".to_string()),
        },
    ]
}

// ---------------------------------------------------------------------------
// opening-duels-map/opening-duels-map.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelsMapFilter {
    pub selected_steam_ids: Vec<String>,
    pub selected_sides: Vec<TeamNumber>,
}

/// Filters opening kills identically to `buildKills()` in `opening-duels-map.tsx`.
pub fn filter_opening_kills(kills: &[Kill], filter: &OpeningDuelsMapFilter) -> Vec<Kill> {
    let is_steam_id_selected = |steam_id: &str| {
        filter.selected_steam_ids.is_empty()
            || filter.selected_steam_ids.iter().any(|id| id == steam_id)
    };
    let is_side_selected = |side: TeamNumber| {
        filter.selected_sides.is_empty() || filter.selected_sides.contains(&side)
    };

    kills
        .iter()
        .filter(|kill| {
            let include_steam = is_steam_id_selected(&kill.killer_steam_id)
                || is_steam_id_selected(&kill.victim_steam_id);
            let include_side = is_side_selected(kill.killer_side);
            include_steam && include_side
        })
        .cloned()
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelDrawing {
    pub kill_id: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_radius: f64,
    pub killer_stroke_color: String,
    pub killer_line_width: f64,
    pub victim_x: f64,
    pub victim_y: f64,
    pub line_stroke_color: String,
    pub line_width: f64,
    pub victim_death_color: Option<String>,
}

pub fn build_opening_duel_drawings(
    kills: &[Kill],
    selected_kill_id: Option<&str>,
    transform: &dyn MapTransform,
) -> Vec<OpeningDuelDrawing> {
    kills
        .iter()
        .map(|kill| {
            let is_selected = selected_kill_id == Some(kill.id.as_str());
            OpeningDuelDrawing {
                kill_id: kill.id.clone(),
                killer_x: transform.zoomed_to_radar_x(kill.killer_x, kill.killer_z),
                killer_y: transform.zoomed_to_radar_y(kill.killer_y, kill.killer_z),
                killer_radius: transform.zoomed_size(8.0),
                killer_stroke_color: if is_selected {
                    "red".to_string()
                } else {
                    get_team_color(kill.killer_side).to_string()
                },
                killer_line_width: transform.zoomed_size(2.0),
                victim_x: transform.zoomed_to_radar_x(kill.victim_x, kill.victim_z),
                victim_y: transform.zoomed_to_radar_y(kill.victim_y, kill.victim_z),
                line_stroke_color: if is_selected {
                    "red".to_string()
                } else {
                    "white".to_string()
                },
                line_width: transform.zoomed_size(1.0),
                victim_death_color: is_selected.then(|| "red".to_string()),
            }
        })
        .collect()
}

/// Hit-tests mouse coordinates against opening duel killer circle, connecting line, or victim cross.
pub fn hit_test_opening_duel<'a>(
    drawings: &'a [OpeningDuelDrawing],
    mouse_x: f64,
    mouse_y: f64,
    victim_cross_radius: f64,
) -> Option<&'a str> {
    for d in drawings {
        let killer_dist = (mouse_x - d.killer_x).hypot(mouse_y - d.killer_y);
        if killer_dist <= d.killer_radius + d.killer_line_width * 0.5 {
            return Some(&d.kill_id);
        }
        let seg_dist = point_to_segment_distance(
            mouse_x,
            mouse_y,
            d.killer_x,
            d.killer_y,
            d.victim_x,
            d.victim_y,
        );
        if seg_dist <= d.line_width.max(2.0) {
            return Some(&d.kill_id);
        }
        let victim_dist = (mouse_x - d.victim_x).hypot(mouse_y - d.victim_y);
        if victim_dist <= victim_cross_radius {
            return Some(&d.kill_id);
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelTooltipView {
    pub kill: Kill,
    pub time_elapsed: String,
    pub round_freezetime_end_tick: i64,
}

pub fn build_opening_duel_tooltip(
    match_data: &MatchData,
    hovering_kill: &Kill,
) -> OpeningDuelTooltipView {
    let round_freezetime_end_tick = match_data
        .rounds
        .iter()
        .find(|r| r.number == hovering_kill.round_number)
        .map(|r| r.freezetime_end_tick)
        .unwrap_or(0);
    let time_elapsed = get_time_elapsed_between_ticks(super::core::TimeElapsedParams {
        tickrate: match_data.tickrate,
        start_tick: round_freezetime_end_tick,
        end_tick: hovering_kill.tick,
    });
    OpeningDuelTooltipView {
        kill: hovering_kill.clone(),
        time_elapsed,
        round_freezetime_end_tick,
    }
}

pub fn build_watch_opening_kill_payload(match_data: &MatchData, kill: &Kill) -> WatchDemoPayload {
    WatchDemoPayload {
        demo_path: match_data.demo_file_path.clone(),
        start_tick: kill.tick - (match_data.tickrate * 5.0).round() as i64,
        focus_steam_id: Some(kill.killer_steam_id.clone()),
    }
}

// ---------------------------------------------------------------------------
// opening-duels-stats/opening-duels-round-breakdown.tsx
// ---------------------------------------------------------------------------

pub fn get_opening_duel_row_id(kill: &Kill) -> String {
    kill.id.clone()
}

pub fn get_opening_duels_round_breakdown_columns() -> Vec<ColumnDef> {
    vec![
        ColumnDef {
            id: "roundNumber".to_string(),
            accessor: "roundNumber".to_string(),
            header_text: "Round".to_string(),
            header_tooltip: "Round".to_string(),
            width: 80,
            max_width: 120,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "killerName".to_string(),
            accessor: "killerName".to_string(),
            header_text: "Killer".to_string(),
            header_tooltip: "Killer's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "killerSide".to_string(),
            accessor: "killerSide".to_string(),
            header_text: "Killer side".to_string(),
            header_tooltip: "Killer's side".to_string(),
            width: 90,
            max_width: 140,
            text_align: None,
            formatter_id: Some("translateTeam".to_string()),
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "victimName".to_string(),
            accessor: "victimName".to_string(),
            header_text: "Victim".to_string(),
            header_tooltip: "Victim's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "victimSide".to_string(),
            accessor: "victimSide".to_string(),
            header_text: "Victim side".to_string(),
            header_tooltip: "Victim's side".to_string(),
            width: 90,
            max_width: 140,
            text_align: None,
            formatter_id: Some("translateTeam".to_string()),
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "weaponName".to_string(),
            accessor: "weaponName".to_string(),
            header_text: "Weapon".to_string(),
            header_tooltip: "Weapon's name".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "timeToKill".to_string(),
            accessor: "timeToKill".to_string(),
            header_text: "TTK".to_string(),
            header_tooltip: "Time in milliseconds between the moment the killer saw the victim and the kill".to_string(),
            width: 80,
            max_width: 120,
            text_align: Some("right".to_string()),
            formatter_id: Some("formatTimeToDamageNoUnit".to_string()),
            sort_function_id: Some("nullableNumberSortFunction".to_string()),
            cell_renderer_id: None,
        },
        ColumnDef {
            id: "attributes".to_string(),
            accessor: "id".to_string(),
            header_text: "Attributes".to_string(),
            header_tooltip: "Kill's attributes".to_string(),
            width: 150,
            max_width: 300,
            text_align: None,
            formatter_id: None,
            sort_function_id: None,
            cell_renderer_id: Some("KillAttributesCell".to_string()),
        },
    ]
}

pub fn format_opening_duel_side(side: TeamNumber) -> &'static str {
    translate_team_number(side)
}

pub fn format_opening_duel_ttk(ttk_ms: Option<f64>) -> String {
    format_time_to_damage(ttk_ms, false)
}

pub fn sort_kills_by_time_to_kill(kills: &mut [Kill], direction: SortDirection) {
    kills.sort_by(|a, b| compare_nullable_f64(a.time_to_kill, b.time_to_kill, direction));
}

// ---------------------------------------------------------------------------
// opening-duels-stats/opening-duels-stats.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelPlayerStats {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub won_count: usize,
    pub lost_count: usize,
    pub total_count: usize,
    pub won_bar_height_pct: f64,
    pub lost_bar_height_pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelTeamChartView {
    pub team_name: String,
    pub total_count: usize,
    pub won_count: usize,
    pub lost_count: usize,
    pub won_percentage: f64,
    pub lost_percentage: f64,
    pub players_stats: Vec<OpeningDuelPlayerStats>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelsStatsView {
    pub max_opening_duel_count: usize,
    pub team_a_chart: OpeningDuelTeamChartView,
    pub team_b_chart: OpeningDuelTeamChartView,
    pub opening_kills: Vec<Kill>,
    pub breakdown_columns: Vec<ColumnDef>,
}

pub fn build_team_opening_duel_chart(
    team_name: &str,
    players: &[MatchPlayer],
    opening_kills: &[Kill],
    result: Option<OpeningDuelResult>,
    sides: &[TeamNumber],
    max_opening_duel_count: usize,
) -> OpeningDuelTeamChartView {
    let mut players_stats = Vec::with_capacity(players.len());
    let mut team_won = 0usize;
    let mut team_lost = 0usize;
    let mut team_total = 0usize;

    for player in players {
        let won_count = if result.is_none() || result == Some(OpeningDuelResult::Won) {
            opening_kills
                .iter()
                .filter(|k| {
                    k.killer_steam_id == player.steam_id
                        && (sides.is_empty() || sides.contains(&k.killer_side))
                })
                .count()
        } else {
            0
        };
        let lost_count = if result.is_none() || result == Some(OpeningDuelResult::Lost) {
            opening_kills
                .iter()
                .filter(|k| {
                    k.victim_steam_id == player.steam_id
                        && (sides.is_empty() || sides.contains(&k.victim_side))
                })
                .count()
        } else {
            0
        };

        let total = won_count + lost_count;
        team_won += won_count;
        team_lost += lost_count;
        team_total += total;

        let denom = max_opening_duel_count as f64;
        let won_bar_height_pct = if denom > 0.0 {
            (won_count as f64 / denom) * 100.0
        } else {
            0.0
        };
        let lost_bar_height_pct = if denom > 0.0 {
            (lost_count as f64 / denom) * 100.0
        } else {
            0.0
        };

        players_stats.push(OpeningDuelPlayerStats {
            steam_id: player.steam_id.clone(),
            name: player.name.clone(),
            avatar: player.avatar.clone(),
            won_count,
            lost_count,
            total_count: total,
            won_bar_height_pct,
            lost_bar_height_pct,
        });
    }

    let won_percentage = if team_total > 0 {
        round_number_percentage(team_won as f64 / team_total as f64, None)
    } else {
        0.0
    };
    let lost_percentage = if team_total > 0 {
        round_number_percentage(team_lost as f64 / team_total as f64, None)
    } else {
        0.0
    };

    OpeningDuelTeamChartView {
        team_name: team_name.to_string(),
        total_count: team_total,
        won_count: team_won,
        lost_count: team_lost,
        won_percentage,
        lost_percentage,
        players_stats,
    }
}

pub fn build_opening_duels_stats_view(
    match_data: &MatchData,
    selected_result: Option<OpeningDuelResult>,
    selected_sides: &[TeamNumber],
) -> OpeningDuelsStatsView {
    let opening_kills = extract_opening_kills(&match_data.kills);
    let players_a: Vec<MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_a.name)
        .cloned()
        .collect();
    let players_b: Vec<MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_b.name)
        .cloned()
        .collect();

    let draft_a = build_team_opening_duel_chart(
        &match_data.team_a.name,
        &players_a,
        &opening_kills,
        selected_result,
        selected_sides,
        0,
    );
    let draft_b = build_team_opening_duel_chart(
        &match_data.team_b.name,
        &players_b,
        &opening_kills,
        selected_result,
        selected_sides,
        0,
    );
    let max_count = draft_a
        .players_stats
        .iter()
        .chain(draft_b.players_stats.iter())
        .map(|p| p.total_count)
        .max()
        .unwrap_or(0);

    OpeningDuelsStatsView {
        max_opening_duel_count: max_count,
        team_a_chart: build_team_opening_duel_chart(
            &match_data.team_a.name,
            &players_a,
            &opening_kills,
            selected_result,
            selected_sides,
            max_count,
        ),
        team_b_chart: build_team_opening_duel_chart(
            &match_data.team_b.name,
            &players_b,
            &opening_kills,
            selected_result,
            selected_sides,
            max_count,
        ),
        opening_kills,
        breakdown_columns: get_opening_duels_round_breakdown_columns(),
    }
}

// ---------------------------------------------------------------------------
// players-duels-matrix.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixCellView {
    pub killer_name: String,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub kill_count: i32,
    pub death_count: i32,
    pub has_data: bool,
    pub win_rate_percent: f64,
    pub killer_color: String,
    pub victim_color: String,
    pub killer_tooltip: String,
    pub victim_tooltip: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixPlayerRow {
    pub steam_id: String,
    pub name: String,
    pub team_number: TeamNumber,
    pub cells: Vec<DuelMatrixCellView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixPlayerHeader {
    pub steam_id: String,
    pub name: String,
    pub team_number: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersDuelsMatrixView {
    pub status: Status,
    pub has_kills: bool,
    pub t_headers: Vec<DuelMatrixPlayerHeader>,
    pub ct_rows: Vec<DuelMatrixPlayerRow>,
    pub empty_or_error_message: Option<String>,
}

pub fn duels_matrix_export_filename() -> String {
    format!("duels-matrix-{}", current_timestamp_millis())
}

pub fn build_players_duels_matrix_view(
    status: Status,
    rows: &[DuelMatrixRow],
) -> PlayersDuelsMatrixView {
    if status != Status::Success {
        let msg = if status == Status::Error {
            Some("An error occurred".to_string())
        } else {
            None
        };
        return PlayersDuelsMatrixView {
            status,
            has_kills: false,
            t_headers: Vec::new(),
            ct_rows: Vec::new(),
            empty_or_error_message: msg,
        };
    }

    let start_color = hex_to_rgb(DUELS_MATRIX_START_COLOR_HEX).unwrap_or(Rgb(153, 27, 27));
    let end_color = hex_to_rgb(DUELS_MATRIX_END_COLOR_HEX).unwrap_or(Rgb(22, 101, 52));

    let mut ct_seen = HashSet::new();
    let mut t_seen = HashSet::new();
    let mut ct_rows = Vec::new();
    let mut t_headers = Vec::new();

    for row in rows {
        if row.killer_team_side == TeamNumber::CT {
            if !ct_seen.insert(row.killer_steam_id.clone()) {
                continue;
            }
            let cells = rows
                .iter()
                .filter(|r| r.killer_steam_id == row.killer_steam_id)
                .map(|r| {
                    let has_data = r.kill_count > 0 || r.death_count > 0;
                    let win_rate_percent = if has_data {
                        (r.kill_count as f64 / (r.kill_count + r.death_count) as f64) * 100.0
                    } else {
                        0.0
                    };
                    let killer_color = if has_data {
                        get_color_at_percentage(start_color, end_color, win_rate_percent)
                    } else {
                        "transparent".to_string()
                    };
                    let victim_color = if has_data {
                        get_color_at_percentage(start_color, end_color, 100.0 - win_rate_percent)
                    } else {
                        "transparent".to_string()
                    };
                    DuelMatrixCellView {
                        killer_name: row.killer_name.clone(),
                        victim_steam_id: r.victim_steam_id.clone(),
                        victim_name: r.victim_name.clone(),
                        kill_count: r.kill_count,
                        death_count: r.death_count,
                        has_data,
                        win_rate_percent,
                        killer_color,
                        victim_color,
                        killer_tooltip: format!(
                            "{} killed {} {} times",
                            row.killer_name, r.victim_name, r.kill_count
                        ),
                        victim_tooltip: format!(
                            "{} killed {} {} times",
                            r.victim_name, row.killer_name, r.death_count
                        ),
                    }
                })
                .collect();
            ct_rows.push(DuelMatrixPlayerRow {
                steam_id: row.killer_steam_id.clone(),
                name: row.killer_name.clone(),
                team_number: row.killer_team_side,
                cells,
            });
        } else {
            if !t_seen.insert(row.killer_steam_id.clone()) {
                continue;
            }
            t_headers.push(DuelMatrixPlayerHeader {
                steam_id: row.killer_steam_id.clone(),
                name: row.killer_name.clone(),
                team_number: row.killer_team_side,
            });
        }
    }

    let has_kills = !ct_rows.is_empty() && !t_headers.is_empty();
    let empty_or_error_message = (!has_kills).then(|| "No kills found between both teams.".to_string());

    PlayersDuelsMatrixView {
        status,
        has_kills,
        t_headers,
        ct_rows,
        empty_or_error_message,
    }
}
