// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/team-table.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamTable {
    pub name: String,
    pub match_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub average_damage_per_round: f64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub last_match_date: String,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
}
