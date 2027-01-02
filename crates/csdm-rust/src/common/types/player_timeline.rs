// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player-timeline.ts
use serde::{Deserialize, Serialize};

use super::player_movement::PlayerMovement;
use super::player_state::PlayerState;

/// Movements and states of a player during a round, both sorted by tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTimeline {
    pub movements: Vec<PlayerMovement>,
    pub states: Vec<PlayerState>,
}
