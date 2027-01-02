// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/duel-matrix-row.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelMatrixRow {
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_team_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_team_side: TeamNumber,
    pub kill_count: u32,
    pub death_count: u32,
}
