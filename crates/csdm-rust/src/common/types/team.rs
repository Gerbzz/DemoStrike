// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/team.ts
use serde::{Deserialize, Serialize};

use super::column_id::ColumnID;
use super::counter_strike::{TeamLetter, TeamNumber};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: ColumnID,
    pub match_checksum: String,
    pub current_side: TeamNumber,
    pub name: String,
    pub letter: TeamLetter,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}
