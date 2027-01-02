// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/charts/player-charts-data.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerChartsData {
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub clutch_won_percentage: f64,
    pub match_date: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerChartDataField {
    HeadshotPercentage,
    KillDeathRatio,
    AverageDamagePerRound,
    ClutchWonPercentage,
}
