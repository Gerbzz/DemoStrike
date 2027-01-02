// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/sequence-player-options.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SequencePlayerOptions {
    /// `@platform win32` Requires HLAE.
    pub player_name: String,
    pub steam_id: String,
    /// `@platform win32` Requires HLAE.
    pub show_kill: bool,
    /// `@platform win32` Requires HLAE.
    pub highlight_kill: bool,
    pub is_voice_enabled: bool,
}
