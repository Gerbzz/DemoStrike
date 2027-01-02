// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/map.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Map {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    /// Since the May 9, 2025 CS2 update some maps have a 2048px radar size instead of 1024px.
    pub radar_size: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radar_file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lower_radar_file_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail_file_path: Option<String>,
}
