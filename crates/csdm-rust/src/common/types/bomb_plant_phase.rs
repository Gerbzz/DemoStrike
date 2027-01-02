// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/bomb-plant-phase.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombPlantPhase {
    /// Before the bomb has been planted, includes rounds where the bomb was never planted.
    #[serde(rename = "pre-plant")]
    PrePlant,
    /// After the bomb has been planted, excludes rounds where the bomb was never planted.
    #[serde(rename = "post-plant")]
    PostPlant,
}
