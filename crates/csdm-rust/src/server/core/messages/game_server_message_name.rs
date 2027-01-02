// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/game-server-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::shared_server_message_name::{SharedServerMessageName, SharedServerMessagePayload};

/// Message names sent from the WebSocket server to Counter-Strike (CS2 / CS:GO),
/// including shared server messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameServerMessageName {
    #[serde(rename = "playdemo")]
    PlayDemo,
    #[serde(rename = "capture-player-view")]
    CapturePlayerView,
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl GameServerMessageName {
    pub const ALL: [GameServerMessageName; 6] = [
        Self::PlayDemo,
        Self::CapturePlayerView,
        Self::Reply,
        Self::ReplyError,
        Self::NewBannedAccounts,
        Self::NewBannedAccountsError,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PlayDemo => "playdemo",
            Self::CapturePlayerView => "capture-player-view",
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
        }
    }

    pub const fn to_shared(self) -> Option<SharedServerMessageName> {
        match self {
            Self::Reply => Some(SharedServerMessageName::Reply),
            Self::ReplyError => Some(SharedServerMessageName::ReplyError),
            Self::NewBannedAccounts => Some(SharedServerMessageName::NewBannedAccounts),
            Self::NewBannedAccountsError => Some(SharedServerMessageName::NewBannedAccountsError),
            Self::PlayDemo | Self::CapturePlayerView => None,
        }
    }
}

impl From<SharedServerMessageName> for GameServerMessageName {
    fn from(shared: SharedServerMessageName) -> Self {
        match shared {
            SharedServerMessageName::Reply => Self::Reply,
            SharedServerMessageName::ReplyError => Self::ReplyError,
            SharedServerMessageName::NewBannedAccounts => Self::NewBannedAccounts,
            SharedServerMessageName::NewBannedAccountsError => Self::NewBannedAccountsError,
        }
    }
}

impl fmt::Display for GameServerMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for GameServerMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown GameServerMessageName: {s}"))
    }
}

/// Typed payloads sent from the WebSocket server to the game process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GameServerMessagePayload {
    PlayDemo(String),
    CapturePlayerView,
    Shared(SharedServerMessagePayload),
}
