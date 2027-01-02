// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/map-stats.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStats {
    pub map_name: String,
    pub match_count: u32,
    pub win_count: u32,
    pub lost_count: u32,
    pub tied_count: u32,
    pub round_count: u32,
    pub round_count_as_t: u32,
    pub round_count_as_ct: u32,
    pub round_win_count: u32,
    pub round_lost_count: u32,
    pub round_win_count_as_ct: u32,
    pub round_win_count_as_t: u32,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMapsStats {
    #[serde(flatten)]
    pub stats: MapStats,
    pub steam_id: String,
}
