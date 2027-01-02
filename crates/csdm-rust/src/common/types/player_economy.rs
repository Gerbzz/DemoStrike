// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-economy.ts
use serde::{Deserialize, Serialize};

use super::column_id::ColumnID;
use super::counter_strike::{EconomyType, TeamNumber};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEconomy {
    pub id: ColumnID,
    pub match_checksum: String,
    pub round_number: i32,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_side: TeamNumber,
    pub start_money: i32,
    pub money_spent: i32,
    pub equipment_value: i32,
    #[serde(rename = "type")]
    pub economy_type: EconomyType,
}
