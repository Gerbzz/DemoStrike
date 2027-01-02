// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-watch-info.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWatchInfo {
    pub steam_id: String,
    pub slot: i32,
    pub user_id: i32,
    pub side: TeamNumber,
}
