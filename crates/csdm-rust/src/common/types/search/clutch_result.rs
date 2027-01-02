// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/search/clutch-result.ts
use serde::{Deserialize, Serialize};

use super::super::clutch::Clutch;
use super::super::counter_strike::Game;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClutchResult {
    #[serde(flatten)]
    pub clutch: Clutch,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub demo_path: String,
    pub round_comment: String,
}
