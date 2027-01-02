// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/team-match-side-stats.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMatchSideStats {
    pub match_count: u32,
    pub match_count_started_as_t: u32,
    pub match_count_started_as_ct: u32,
    pub match_won_count_started_as_t: u32,
    pub match_won_count_started_as_ct: u32,
    pub match_tie_count_started_as_t: u32,
    pub match_tie_count_started_as_ct: u32,
}
