// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/base-event.ts
use serde::{Deserialize, Serialize};

use super::column_id::ColumnID;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseEvent {
    pub id: ColumnID,
    pub match_checksum: String,
    pub tick: i64,
    pub round_number: i32,
}
