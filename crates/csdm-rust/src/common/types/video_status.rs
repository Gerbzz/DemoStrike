// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/video-status.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VideoStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "recording")]
    Recording,
    #[serde(rename = "moving-files")]
    MovingFiles,
    #[serde(rename = "converting")]
    Converting,
    #[serde(rename = "concatenating")]
    Concatenating,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}
