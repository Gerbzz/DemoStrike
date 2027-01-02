// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/last-match.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LastMatch {
    pub checksum: String,
    pub game: Game,
    pub date: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}
