// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/get-max-round-duration-seconds.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/heatmap-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/match-heatmap-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/match-heatmap-filters.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/match-heatmap.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/heatmap/use-heatmap-state.ts

//! Match heatmap state, actions, selector, round duration helper, and filter/provider view models.

use serde::{Deserialize, Serialize};

use super::core::MatchState;
use super::types::{
    BombPlantPhase, Game, GameMap, HeatmapEvent, HeatmapTimeRange, MatchData, MatchHeatmapFilter,
    PartialMatchHeatmapFilter, Point, RadarLevel, TeamNumber, clamp_heatmap_time_range,
};

// ---------------------------------------------------------------------------
// match-heatmap-actions.ts
// ---------------------------------------------------------------------------

pub const ACTION_HEATMAP_FETCH_POINTS_SUCCESS: &str = "match/heatmap/fetchPointsSuccess";
pub const ACTION_HEATMAP_RADIUS_CHANGED: &str = "match/heatmap/radiusChanged";
pub const ACTION_HEATMAP_BLUR_CHANGED: &str = "match/heatmap/blurChanged";
pub const ACTION_HEATMAP_OPACITY_CHANGED: &str = "match/heatmap/opacityChanged";
pub const ACTION_HEATMAP_TIME_RANGE_CHANGED: &str = "match/heatmap/timeRangeChanged";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum MatchHeatmapAction {
    #[serde(rename = "match/heatmap/fetchPointsSuccess")]
    FetchPointsSuccess(MatchHeatmapFilter),
    #[serde(rename = "match/heatmap/radiusChanged")]
    RadiusChanged(f64),
    #[serde(rename = "match/heatmap/blurChanged")]
    BlurChanged(f64),
    #[serde(rename = "match/heatmap/opacityChanged")]
    OpacityChanged(f64),
    #[serde(rename = "match/heatmap/timeRangeChanged")]
    TimeRangeChanged(HeatmapTimeRange),
    #[serde(rename = "match/fetchSuccess")]
    ResetForNewMatch,
}

// ---------------------------------------------------------------------------
// heatmap-reducer.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapState {
    pub radius: f64,
    pub blur: f64,
    pub alpha: f64,
    pub event: HeatmapEvent,
    pub rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub steam_ids: Vec<String>,
    pub team_names: Vec<String>,
    pub radar_level: RadarLevel,
    pub time_range: HeatmapTimeRange,
    pub plant_phase: Option<BombPlantPhase>,
}

impl Default for MatchHeatmapState {
    fn default() -> Self {
        Self {
            radius: 10.0,
            blur: 20.0,
            alpha: 1.0,
            event: HeatmapEvent::Kills,
            rounds: Vec::new(),
            sides: Vec::new(),
            steam_ids: Vec::new(),
            team_names: Vec::new(),
            radar_level: RadarLevel::Upper,
            time_range: HeatmapTimeRange::default(),
            plant_phase: None,
        }
    }
}

pub fn heatmap_reducer(
    mut state: MatchHeatmapState,
    action: &MatchHeatmapAction,
) -> MatchHeatmapState {
    match action {
        MatchHeatmapAction::OpacityChanged(alpha) => {
            state.alpha = *alpha;
        }
        MatchHeatmapAction::BlurChanged(blur) => {
            state.blur = *blur;
        }
        MatchHeatmapAction::RadiusChanged(radius) => {
            state.radius = *radius;
        }
        MatchHeatmapAction::TimeRangeChanged(time_range) => {
            state.time_range = *time_range;
        }
        MatchHeatmapAction::FetchPointsSuccess(filter) => {
            state.event = filter.event;
            state.rounds = filter.rounds.clone();
            state.sides = filter.sides.clone();
            state.team_names = filter.team_names.clone();
            state.steam_ids = filter.steam_ids.clone();
            state.radar_level = filter.radar_level;
            state.time_range = filter.time_range;
            state.plant_phase = filter.plant_phase;
        }
        MatchHeatmapAction::ResetForNewMatch => {
            return MatchHeatmapState::default();
        }
    }
    state
}

// ---------------------------------------------------------------------------
// use-heatmap-state.ts
// ---------------------------------------------------------------------------

pub fn select_heatmap_state(match_state: &MatchState) -> &MatchHeatmapState {
    &match_state.heatmap
}

// ---------------------------------------------------------------------------
// get-max-round-duration-seconds.ts
// ---------------------------------------------------------------------------

/// Duration of the longest selected round in whole seconds (`>= 1`).
/// An empty `round_numbers` slice selects all rounds.
pub fn get_max_round_duration_seconds(match_data: &MatchData, round_numbers: &[i32]) -> i64 {
    if match_data.tickrate <= 0.0 || !match_data.tickrate.is_finite() {
        return 1;
    }

    let max_duration = match_data
        .rounds
        .iter()
        .filter(|r| round_numbers.is_empty() || round_numbers.contains(&r.number))
        .map(|r| (r.end_tick - r.freezetime_end_tick) as f64 / match_data.tickrate)
        .fold(0.0_f64, f64::max);

    (max_duration.ceil() as i64).max(1)
}

// ---------------------------------------------------------------------------
// match-heatmap-filters.tsx
// ---------------------------------------------------------------------------

/// Returns bomb plant time in seconds relative to freezetime end when exactly one round is selected.
pub fn compute_bomb_plant_seconds(match_data: &MatchData, selected_rounds: &[i32]) -> Option<f64> {
    if selected_rounds.len() != 1 || match_data.tickrate <= 0.0 {
        return None;
    }
    let round_number = selected_rounds[0];
    let round = match_data.rounds.iter().find(|r| r.number == round_number)?;
    let bomb = match_data
        .bombs_planted
        .iter()
        .find(|b| b.round_number == round_number)?;
    Some((bomb.tick - round.freezetime_end_tick) as f64 / match_data.tickrate)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFiltersView {
    pub event: HeatmapEvent,
    pub radar_level: RadarLevel,
    pub rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub team_names: Vec<String>,
    pub steam_ids: Vec<String>,
    pub time_range: HeatmapTimeRange,
    pub max_round_duration_seconds: i64,
    pub bomb_plant_seconds: Option<f64>,
    pub show_plant_phase_select: bool,
    pub plant_phase: Option<BombPlantPhase>,
}

pub fn build_match_heatmap_filters_view(
    match_data: &MatchData,
    state: &MatchHeatmapState,
) -> MatchHeatmapFiltersView {
    MatchHeatmapFiltersView {
        event: state.event,
        radar_level: state.radar_level,
        rounds: state.rounds.clone(),
        sides: state.sides.clone(),
        team_names: state.team_names.clone(),
        steam_ids: state.steam_ids.clone(),
        time_range: state.time_range,
        max_round_duration_seconds: get_max_round_duration_seconds(match_data, &state.rounds),
        bomb_plant_seconds: compute_bomb_plant_seconds(match_data, &state.rounds),
        show_plant_phase_select: !match_data.bombs_planted.is_empty(),
        plant_phase: state.plant_phase,
    }
}

// ---------------------------------------------------------------------------
// match-heatmap.tsx
// ---------------------------------------------------------------------------

/// Merges a partial filter update into the current heatmap state and clamps the time range.
pub fn build_heatmap_filter_payload(
    match_data: &MatchData,
    map: Option<&GameMap>,
    state: &MatchHeatmapState,
    filters: Option<&PartialMatchHeatmapFilter>,
) -> MatchHeatmapFilter {
    let selected_rounds = filters
        .and_then(|f| f.rounds.clone())
        .unwrap_or_else(|| state.rounds.clone());
    let max_seconds = get_max_round_duration_seconds(match_data, &selected_rounds) as f64;
    let raw_time_range = filters
        .and_then(|f| f.time_range)
        .unwrap_or(state.time_range);
    let threshold_z = filters
        .and_then(|f| f.threshold_z)
        .unwrap_or_else(|| map.map(|m| m.threshold_z));
    let plant_phase = match filters.and_then(|f| f.plant_phase) {
        Some(explicit) => explicit,
        None => state.plant_phase,
    };

    MatchHeatmapFilter {
        checksum: match_data.checksum.clone(),
        event: filters.and_then(|f| f.event).unwrap_or(state.event),
        rounds: selected_rounds,
        sides: filters
            .and_then(|f| f.sides.clone())
            .unwrap_or_else(|| state.sides.clone()),
        team_names: filters
            .and_then(|f| f.team_names.clone())
            .unwrap_or_else(|| state.team_names.clone()),
        steam_ids: filters
            .and_then(|f| f.steam_ids.clone())
            .unwrap_or_else(|| state.steam_ids.clone()),
        radar_level: filters
            .and_then(|f| f.radar_level)
            .unwrap_or(state.radar_level),
        threshold_z,
        time_range: clamp_heatmap_time_range(raw_time_range, max_seconds),
        plant_phase,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapProviderProps {
    pub game: Game,
    pub map_name: String,
    pub points: Vec<Point>,
    pub radar_level: RadarLevel,
    pub alpha: f64,
    pub blur: f64,
    pub radius: f64,
    pub filters: MatchHeatmapFiltersView,
}

pub fn build_match_heatmap_provider_props(
    match_data: &MatchData,
    state: &MatchHeatmapState,
    points: Vec<Point>,
) -> MatchHeatmapProviderProps {
    MatchHeatmapProviderProps {
        game: match_data.game,
        map_name: match_data.map_name.clone(),
        points,
        radar_level: state.radar_level,
        alpha: state.alpha,
        blur: state.blur,
        radius: state.radius,
        filters: build_match_heatmap_filters_view(match_data, state),
    }
}
