// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/team-bombs-stats.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamBombsStats {
    pub plant_count: u32,
    pub plant_count_site_a: u32,
    pub plant_count_site_b: u32,
    /// The team planted the bomb and it exploded.
    pub rounds_won_due_to_bomb_explosion: u32,
    /// The team planted the bomb and all players of the enemy team died.
    pub rounds_won_by_player_deaths: u32,
    /// The team planted the bomb and the enemy team defused it.
    pub rounds_lost_due_to_defusal: u32,
    /// The enemy team planted the bomb and it exploded.
    pub rounds_lost_due_to_bomb_explosion: u32,
    /// The enemy team planted the bomb and the team defused it.
    pub rounds_won_due_to_defusal: u32,
    /// The enemy team planted the bomb and all players of the team died.
    pub rounds_lost_due_to_player_deaths: u32,
}
