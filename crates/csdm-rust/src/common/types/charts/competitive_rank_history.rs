// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/charts/competitive-rank-history.ts
use serde::{Deserialize, Serialize};

use super::super::counter_strike::CompetitiveRank;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompetitiveRankHistory {
    pub match_date: String,
    pub old_rank: CompetitiveRank,
    pub rank: CompetitiveRank,
    pub win_count: u32,
}
