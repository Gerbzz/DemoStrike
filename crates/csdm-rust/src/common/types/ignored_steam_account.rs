// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/ignored-steam-account.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<String>,
}
