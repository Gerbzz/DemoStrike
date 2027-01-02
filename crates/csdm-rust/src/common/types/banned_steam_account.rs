// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/banned-steam-account.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Rank;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: String,
    pub rank: Rank,
}
