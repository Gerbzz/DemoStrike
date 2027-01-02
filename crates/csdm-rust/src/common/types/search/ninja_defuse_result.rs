// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/ninja-defuse-result.ts
use serde::{Deserialize, Serialize};

use super::super::bomb_defused::BombDefused;
use super::super::counter_strike::Game;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NinjaDefuseResult {
    #[serde(flatten)]
    pub bomb_defused: BombDefused,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
    pub round_comment: String,
}
