// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/round-result.ts
use serde::{Deserialize, Serialize};

use super::super::counter_strike::Game;
use super::super::round::Round;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundResult {
    #[serde(flatten)]
    pub round: Round,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub game: Game,
}
