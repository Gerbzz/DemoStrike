// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/image-information.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageInformation {
    pub width: u32,
    pub height: u32,
    pub base64: String,
}
