// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/csgo-voice-extractor/export-voice-mode.ts

//! Export mode enumeration for CS:GO/CS2 voice audio extraction.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Voice extraction output mode matching `ExportVoiceMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExportVoiceMode {
    #[serde(rename = "split-compact")]
    SplitCompact,
    #[serde(rename = "split-full")]
    SplitFull,
    #[serde(rename = "single-full")]
    SingleFull,
}

impl ExportVoiceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SplitCompact => "split-compact",
            Self::SplitFull => "split-full",
            Self::SingleFull => "single-full",
        }
    }
}

impl fmt::Display for ExportVoiceMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ExportVoiceMode {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "split-compact" => Ok(Self::SplitCompact),
            "split-full" => Ok(Self::SplitFull),
            "single-full" => Ok(Self::SingleFull),
            other => Err(format!("Unknown export voice mode: {other}")),
        }
    }
}
