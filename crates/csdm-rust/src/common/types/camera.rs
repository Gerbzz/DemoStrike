// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/camera.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::Game;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    #[serde(flatten)]
    pub coordinates: CameraCoordinates,
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub comment: String,
    pub color: String,
    pub image_path: Option<String>,
}
