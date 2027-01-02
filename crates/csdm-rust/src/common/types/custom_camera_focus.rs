// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/custom-camera-focus.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomCameraFocus {
    pub tick: i64,
    pub id: String,
    pub name: String,
    pub color: String,
}
