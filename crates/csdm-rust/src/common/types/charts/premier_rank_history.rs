// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/charts/premier-rank-history.ts
use serde::{Deserialize, Serialize};

use super::super::counter_strike::PremierRank;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PremierRankHistory {
    pub match_date: String,
    pub rank: PremierRank,
    pub win_count: u32,
}
