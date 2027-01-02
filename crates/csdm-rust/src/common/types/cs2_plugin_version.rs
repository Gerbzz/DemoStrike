// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/cs2-plugin-version.ts
use serde::{Deserialize, Serialize};

/// CS2 network protocol / Steam "PatchVersion" snapshots supported by the CS2 server plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CS2PluginVersion {
    /// Support from the beta to the 3rd October 2024 update ("Armory").
    #[serde(rename = "14030")]
    V14030,
    /// Support between the "Armory" update and the 28th July 2025 update ("Animation").
    #[serde(rename = "14088")]
    V14088,
    /// Support between the 28th July 2025 update ("Animation") and the 14th August 2025 update.
    #[serde(rename = "14094")]
    V14094,
    /// Support between the 14th August 2025 update and the 17th September 2025 update.
    #[serde(rename = "14103")]
    V14103,
    /// Support between the 17th September 2025 update and the 15th October 2025 update.
    #[serde(rename = "14112")]
    V14112,
    /// Support between the 15th October 2025 update and the 8th April 2026 update ("Animgraph 2").
    #[serde(rename = "14152")]
    V14152,
    /// Support between "Animgraph 2" update (8th April 2026) and the 09/07/2026 update (1.41.6.8).
    #[serde(rename = "14168")]
    V14168,
    /// Support between the 09/07/2026 update and the 11/11/2026 update (1.41.9.6).
    #[serde(rename = "14196")]
    V14196,
    #[serde(rename = "latest")]
    Latest,
}

impl CS2PluginVersion {
    pub const ALL: &'static [Self] = &[
        Self::V14030,
        Self::V14088,
        Self::V14094,
        Self::V14103,
        Self::V14112,
        Self::V14152,
        Self::V14168,
        Self::V14196,
        Self::Latest,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V14030 => "14030",
            Self::V14088 => "14088",
            Self::V14094 => "14094",
            Self::V14103 => "14103",
            Self::V14112 => "14112",
            Self::V14152 => "14152",
            Self::V14168 => "14168",
            Self::V14196 => "14196",
            Self::Latest => "latest",
        }
    }
}
