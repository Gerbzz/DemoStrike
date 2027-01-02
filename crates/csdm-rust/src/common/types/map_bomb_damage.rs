// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/map-bomb-damage.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombSiteLetter {
    #[serde(rename = "A")]
    A,
    #[serde(rename = "B")]
    B,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageSite {
    pub letter: BombSiteLetter,
    pub min: Vector3,
    pub max: Vector3,
    /// Travel distance (in game units) at which the shockwave stops being lethal.
    pub lethal_reach: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombDamageLayerLevel {
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageLayer {
    pub level: BombDamageLayerLevel,
    /// `Int16Array` (base64) of `columns * rows` cells, the Z coordinate of the floor at each cell.
    pub floor_z: String,
    /// One `Uint16Array` (base64) per site of `columns * rows` cells, the shockwave travel distance from the site.
    pub distances: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageGrid {
    /// World coordinates of the top-left corner of the top-left cell.
    pub origin_x: f64,
    pub origin_y: f64,
    pub cell_size: f64,
    pub columns: u32,
    pub rows: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamage {
    pub version: u32,
    /// SHA-256 of the `baked_bomb_damage.vdata` file used to generate the data, to know when it needs a refresh.
    pub source_sha256: String,
    /// Network protocol of the CS2 update that baked the shockwave data into the map for the first time.
    /// Older demos of the map used the legacy radial model.
    pub min_network_protocol: i32,
    pub grid: MapBombDamageGrid,
    pub sites: Vec<MapBombDamageSite>,
    pub layers: Vec<MapBombDamageLayer>,
}
