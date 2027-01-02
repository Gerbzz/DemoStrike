// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-death.ts
use serde::{Deserialize, Serialize};

use super::column_id::ColumnID;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChickenDeath {
    pub id: ColumnID,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
    pub weapon_name: String,
    pub killer_steam_id: String,
}
