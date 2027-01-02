// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-blind.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerBlind {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub duration: f64,
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_side: TeamNumber,
    pub is_flasher_controlling_bot: bool,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_side: TeamNumber,
    pub is_flashed_controlling_bot: bool,
}
