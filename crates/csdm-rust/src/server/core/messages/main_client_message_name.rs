// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/main-client-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Message names sent from the main Electron process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MainClientMessageName {
    #[serde(rename = "start-minimized-mode")]
    StartMinimizedMode,
    #[serde(rename = "start-counter-strike")]
    StartCounterStrike,
}

impl MainClientMessageName {
    pub const ALL: [MainClientMessageName; 2] = [
        Self::StartMinimizedMode,
        Self::StartCounterStrike,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StartMinimizedMode => "start-minimized-mode",
            Self::StartCounterStrike => "start-counter-strike",
        }
    }
}

impl fmt::Display for MainClientMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MainClientMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown MainClientMessageName: {s}"))
    }
}
