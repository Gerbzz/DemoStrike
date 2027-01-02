// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/grenade-timeline.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{GrenadeName, TeamNumber};
use super::timeline_position::TimelinePosition;

/// Positions of a grenade projectile sorted by tick.
/// A position is stored only when it changes; the last one is when the projectile disappeared.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeTimeline {
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: GrenadeName,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: TeamNumber,
    pub thrower_team_name: String,
    /// Thrower values at the time of the throw.
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub positions: Vec<TimelinePosition>,
}
