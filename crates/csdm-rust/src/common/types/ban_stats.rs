// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/ban-stats.ts
use serde::{Deserialize, Serialize};

use super::banned_steam_account::BannedSteamAccount;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanStats {
    pub account_count: u32,
    pub banned_account_count: u32,
    pub banned_account_percentage: f64,
    pub banned_accounts: Vec<BannedSteamAccount>,
    pub average_banned_account_per_match: f64,
    pub average_banned_account_age_in_months: Option<String>,
    pub median_banned_account_age_in_months: Option<String>,
}
