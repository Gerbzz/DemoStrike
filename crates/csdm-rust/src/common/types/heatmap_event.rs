// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/heatmap-event.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeatmapEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "shots")]
    Shots,
    #[serde(rename = "positions")]
    Positions,
    #[serde(rename = "heGrenade")]
    HeGrenade,
    #[serde(rename = "flashbang")]
    Flashbang,
    #[serde(rename = "smoke")]
    Smoke,
    #[serde(rename = "molotov")]
    Molotov,
    #[serde(rename = "decoy")]
    Decoy,
}
