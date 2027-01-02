// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/clutch.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;
use super::counter_strike::TeamNumber;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clutch {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub opponent_count: u32,
    pub side: TeamNumber,
    pub won: bool,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub has_clutcher_survived: bool,
    pub clutcher_kill_count: u32,
}
