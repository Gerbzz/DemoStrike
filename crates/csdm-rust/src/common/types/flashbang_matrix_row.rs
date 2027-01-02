// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/flashbang-matrix-row.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixRow {
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_team_side: TeamNumber,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_team_side: TeamNumber,
    pub duration: f64,
}
