// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/display-mode.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DisplayMode {
    #[serde(rename = "windowed")]
    Windowed,
    #[serde(rename = "fullscreen")]
    Fullscreen,
    #[serde(rename = "fullscreen-windowed")]
    FullscreenWindowed,
}
