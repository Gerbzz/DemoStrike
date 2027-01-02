// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-filters.ts
use serde::{Deserialize, Serialize};

use super::bomb_plant_phase::BombPlantPhase;
use super::counter_strike::{DemoSource, DemoType, Game, GameMode, TeamNumber};
use super::external_types::RadarLevel;
use super::heatmap_event::HeatmapEvent;
use super::heatmap_time_range::HeatmapTimeRange;
use super::search::player_result::PlayerResult;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFilter {
    pub checksum: String,
    pub event: HeatmapEvent,
    pub rounds: Vec<i32>,
    pub sides: Vec<TeamNumber>,
    pub steam_ids: Vec<String>,
    pub team_names: Vec<String>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub time_range: HeatmapTimeRange,
    /// `None` => whole round.
    pub plant_phase: Option<BombPlantPhase>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamHeatmapFilter {
    pub demo_types: Vec<DemoType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub event: HeatmapEvent,
    pub game_modes: Vec<GameMode>,
    pub games: Vec<Game>,
    pub map_name: String,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    pub tag_ids: Vec<String>,
    pub team_name: String,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub players: Vec<PlayerResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHeatmapFilter {
    pub steam_id: String,
    pub event: HeatmapEvent,
    pub games: Vec<Game>,
    pub map_name: String,
    pub demo_types: Vec<DemoType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub game_modes: Vec<GameMode>,
    pub max_rounds: Vec<u32>,
    pub sides: Vec<TeamNumber>,
    pub sources: Vec<DemoSource>,
    pub radar_level: RadarLevel,
    pub threshold_z: Option<f64>,
    pub tag_ids: Vec<String>,
}
