// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/shared-server-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::super::types::ErrorCode;

/// Message names sent from the WebSocket server to several kinds of client:
/// replies go to whichever client made the request (renderer, main, CLI or probe process).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SharedServerMessageName {
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl SharedServerMessageName {
    pub const ALL: [SharedServerMessageName; 4] = [
        Self::Reply,
        Self::ReplyError,
        Self::NewBannedAccounts,
        Self::NewBannedAccountsError,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
        }
    }
}

impl fmt::Display for SharedServerMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for SharedServerMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown SharedServerMessageName: {s}"))
    }
}

/// Wire payload for `reply-error`: either a numeric `ErrorCode` or a raw error string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReplyErrorPayload {
    Code(ErrorCode),
    Message(String),
}

/// Payloads for `SharedServerMessageName`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SharedServerMessagePayload {
    Reply(Value),
    ReplyError(ReplyErrorPayload),
    NewBannedAccounts(Vec<String>),
    NewBannedAccountsError(ErrorCode),
}
