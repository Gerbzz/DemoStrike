// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/chicken-position.ts
use serde::{Deserialize, Serialize};

use super::base_event::BaseEvent;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChickenPosition {
    #[serde(flatten)]
    pub base: BaseEvent,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
