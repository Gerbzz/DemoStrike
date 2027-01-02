// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-profile.ts
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::charts::competitive_rank_history::CompetitiveRankHistory;
use super::charts::player_charts_data::PlayerChartsData;
use super::charts::premier_rank_history::PremierRankHistory;
use super::clutch::Clutch;
use super::counter_strike::Rank;
use super::last_match::LastMatch;
use super::map_stats::MapStats;
use super::match_table::MatchTable;
use super::player::Player;

/// Full player profile combining `Player` (which already carries `PlayerUtilityStats` and
/// `PlayerOpeningDuelsStats`) with history, match tables, and rank distribution fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerProfile {
    #[serde(flatten)]
    pub player: Player,
    pub clutches: Vec<Clutch>,
    pub enemy_count_per_rank: BTreeMap<Rank, u32>,
    pub competitive_rank_history: Vec<CompetitiveRankHistory>,
    pub premier_rank_history: Vec<PremierRankHistory>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTable>,
    pub charts_data: Vec<PlayerChartsData>,
    pub tag_ids: Vec<String>,
}
