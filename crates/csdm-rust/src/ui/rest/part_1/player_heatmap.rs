//! Pure-Rust port of `ui/player/heatmap/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap-filters.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/player-heatmap.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/heatmap/use-heatmap-state.ts

use serde::{Deserialize, Serialize};

use super::player_core::PlayerState;
use super::types::{
    Game, HeatmapEvent, MapDefinition, MapStats, PlayerHeatmapFilter, PlayerHeatmapFilterPatch,
    PlayerProfileSettings, RadarLevel, TeamNumber,
};

/// State slice matching `HeatmapState` in `player-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerHeatmapState {
    pub map_name: String,
    pub radius: f64,
    pub blur: f64,
    pub alpha: f64,
    pub event: HeatmapEvent,
    pub radar_level: RadarLevel,
    /// Empty means all sides.
    pub sides: Vec<TeamNumber>,
}

impl Default for PlayerHeatmapState {
    fn default() -> Self {
        Self {
            map_name: String::new(),
            radius: 14.0,
            blur: 20.0,
            alpha: 1.0,
            event: HeatmapEvent::Kills,
            radar_level: RadarLevel::Upper,
            sides: Vec::new(),
        }
    }
}

/// Actions matching `player-heatmap-actions.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlayerHeatmapAction {
    RadiusChanged(f64),
    BlurChanged(f64),
    OpacityChanged(f64),
    FetchPointsSuccess(PlayerHeatmapFilter),
}

/// Selector matching `useHeatmapState` in `use-heatmap-state.ts`.
pub fn select_heatmap_state(state: &PlayerState) -> &PlayerHeatmapState {
    &state.heatmap
}

/// Applies heatmap actions matching `playerReducer` heatmap cases.
pub fn apply_heatmap_action(state: &mut PlayerHeatmapState, action: PlayerHeatmapAction) {
    match action {
        PlayerHeatmapAction::RadiusChanged(radius) => state.radius = radius,
        PlayerHeatmapAction::BlurChanged(blur) => state.blur = blur,
        PlayerHeatmapAction::OpacityChanged(alpha) => state.alpha = alpha,
        PlayerHeatmapAction::FetchPointsSuccess(filter) => {
            if state.map_name != filter.map_name {
                state.radar_level = RadarLevel::Upper;
            } else {
                state.radar_level = filter.radar_level;
            }
            state.event = filter.event;
            state.map_name = filter.map_name;
            state.sides = filter.sides;
        }
    }
}

/// Resolves active game matching `player-heatmap.tsx`.
pub fn resolve_heatmap_game(games: &[Game]) -> Game {
    if games.contains(&Game::CSGO) {
        Game::CSGO
    } else {
        Game::CS2
    }
}

/// Builds a `PlayerHeatmapFilter` request payload matching `fetchPoints` in `player-heatmap.tsx`.
pub fn build_player_heatmap_filter(
    steam_id: &str,
    settings: &PlayerProfileSettings,
    state: &PlayerHeatmapState,
    maps: &[MapDefinition],
    patch: Option<&PlayerHeatmapFilterPatch>,
) -> PlayerHeatmapFilter {
    let game = resolve_heatmap_game(&settings.games);
    let new_map_name = patch
        .and_then(|p| p.map_name.as_deref())
        .unwrap_or(&state.map_name)
        .to_string();
    let threshold_z = maps
        .iter()
        .find(|m| m.name == new_map_name && m.game == game)
        .and_then(|m| m.threshold_z);

    PlayerHeatmapFilter {
        steam_id: steam_id.to_string(),
        event: patch.and_then(|p| p.event).unwrap_or(state.event),
        map_name: new_map_name,
        games: settings.games.clone(),
        start_date: settings.start_date.clone(),
        end_date: settings.end_date.clone(),
        demo_types: settings.demo_types.clone(),
        game_modes: settings.game_modes.clone(),
        max_rounds: settings.max_rounds.clone(),
        sides: patch
            .and_then(|p| p.sides.clone())
            .unwrap_or_else(|| state.sides.clone()),
        radar_level: patch.and_then(|p| p.radar_level).unwrap_or(state.radar_level),
        sources: settings.demo_sources.clone(),
        tag_ids: settings.tag_ids.clone(),
        threshold_z,
    }
}

/// Filter controls descriptor matching `PlayerHeatmapFilters`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerHeatmapFiltersView {
    pub map_names: Vec<String>,
    pub selected_map_name: String,
    pub game: Game,
    pub event: HeatmapEvent,
    pub radar_level: RadarLevel,
    pub sides: Vec<TeamNumber>,
    pub radius: f64,
    pub blur: f64,
    pub alpha: f64,
}

pub fn build_player_heatmap_filters_view(
    state: &PlayerHeatmapState,
    settings: &PlayerProfileSettings,
    maps_stats: &[MapStats],
) -> PlayerHeatmapFiltersView {
    PlayerHeatmapFiltersView {
        map_names: maps_stats.iter().map(|m| m.map_name.clone()).collect(),
        selected_map_name: state.map_name.clone(),
        game: resolve_heatmap_game(&settings.games),
        event: state.event,
        radar_level: state.radar_level,
        sides: state.sides.clone(),
        radius: state.radius,
        blur: state.blur,
        alpha: state.alpha,
    }
}
