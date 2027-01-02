// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-buy.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::WeaponName;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBuy {
    pub player_steam_id: String,
    pub weapon_name: WeaponName,
    pub weapon_unique_id: String,
}
