// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/download-status.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadStatus {
    #[serde(rename = "not-downloaded")]
    NotDownloaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "corrupted")]
    Corrupted,
}
