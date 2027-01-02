// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/startup-behavior.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StartupBehavior {
    #[serde(rename = "minimized")]
    Minimized,
    #[serde(rename = "on")]
    On,
    #[serde(rename = "off")]
    Off,
}
