// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/main-server-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::shared_server_message_name::{SharedServerMessageName, SharedServerMessagePayload};
use super::super::types::Size;

/// Message names sent from the WebSocket server to the main Electron process,
/// including shared server messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MainServerMessageName {
    #[serde(rename = "download-valve-demo-started")]
    DownloadValveDemoStarted,
    #[serde(rename = "download-faceit-demo-started")]
    DownloadFaceitDemoStarted,
    #[serde(rename = "download-5eplay-demo-started")]
    Download5EPlayDemoStarted,
    #[serde(rename = "download-renown-demos-started")]
    DownloadRenownDemosStarted,
    #[serde(rename = "get-screen-size")]
    GetScreenSize,
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl MainServerMessageName {
    pub const ALL: [MainServerMessageName; 9] = [
        Self::DownloadValveDemoStarted,
        Self::DownloadFaceitDemoStarted,
        Self::Download5EPlayDemoStarted,
        Self::DownloadRenownDemosStarted,
        Self::GetScreenSize,
        Self::Reply,
        Self::ReplyError,
        Self::NewBannedAccounts,
        Self::NewBannedAccountsError,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DownloadValveDemoStarted => "download-valve-demo-started",
            Self::DownloadFaceitDemoStarted => "download-faceit-demo-started",
            Self::Download5EPlayDemoStarted => "download-5eplay-demo-started",
            Self::DownloadRenownDemosStarted => "download-renown-demos-started",
            Self::GetScreenSize => "get-screen-size",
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
            _ => None,
        }
    }
}

impl From<SharedServerMessageName> for MainServerMessageName {
    fn from(shared: SharedServerMessageName) -> Self {
        match shared {
            SharedServerMessageName::Reply => Self::Reply,
            SharedServerMessageName::ReplyError => Self::ReplyError,
            SharedServerMessageName::NewBannedAccounts => Self::NewBannedAccounts,
            SharedServerMessageName::NewBannedAccountsError => Self::NewBannedAccountsError,
        }
    }
}

impl fmt::Display for MainServerMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MainServerMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown MainServerMessageName: {s}"))
    }
}

/// Request payload sent from WebSocket server to main process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MainServerMessagePayload {
    DownloadCount(usize),
    Empty,
    Shared(SharedServerMessagePayload),
}

/// Response payload returned from main process to WebSocket server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MainServerMessageResponse {
    GetScreenSize(Size),
}
