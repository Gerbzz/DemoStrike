// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bans/fetch-ban-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/bans/player-ban-per-match-table.ts

use super::types::{round_number, SqlQuery};
use serde::{Deserialize, Serialize};

pub const PLAYER_BAN_PER_MATCH_TABLE: &str = "player_ban_per_match";

/// Row schema matching `PlayerBanPerMatchTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerBanPerMatchRow {
    pub match_checksum: String,
    pub player_ban_count: i64,
}

/// Minimal representation of `BannedSteamAccount` used by `BanStats`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: String,
    pub rank: serde_json::Value,
}

/// Age summary returned by `fetchBannedAccountAgeStats`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BannedAccountAgeStats {
    pub average: Option<String>,
    pub median: Option<String>,
}

/// Domain DTO matching `csdm/common/types/ban-stats.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BanStats {
    pub banned_accounts: Vec<BannedSteamAccount>,
    pub banned_account_count: usize,
    pub account_count: u64,
    pub banned_account_percentage: f64,
    pub average_banned_account_per_match: f64,
    pub average_banned_account_age_in_months: Option<String>,
    pub median_banned_account_age_in_months: Option<String>,
}

/// SQL builder for `fetchAccountCount` inside `fetch-ban-stats.ts`.
pub fn build_fetch_non_ignored_account_count_query() -> SqlQuery {
    SqlQuery::simple(
        "SELECT COUNT(DISTINCT \"players\".\"steam_id\") AS \"accountCount\" FROM \"players\" LEFT JOIN \"ignored_steam_accounts\" ON \"ignored_steam_accounts\".\"steam_id\" = \"players\".\"steam_id\" WHERE \"ignored_steam_accounts\".\"steam_id\" IS NULL",
    )
}

/// Computes `BanStats` using the exact rounding rules from `fetch-ban-stats.ts`.
pub fn compute_ban_stats(
    banned_accounts: Vec<BannedSteamAccount>,
    account_count: u64,
    match_count: u64,
    age: BannedAccountAgeStats,
) -> BanStats {
    let banned_account_count = banned_accounts.len();
    let banned_account_percentage = if account_count > 0 {
        round_number((banned_account_count as f64 / account_count as f64) * 100.0, None)
    } else {
        0.0
    };
    let average_banned_account_per_match = if match_count > 0 {
        round_number(banned_account_count as f64 / match_count as f64, Some(1))
    } else {
        0.0
    };

    BanStats {
        banned_accounts,
        banned_account_count,
        account_count,
        banned_account_percentage,
        average_banned_account_per_match,
        average_banned_account_age_in_months: age.average,
        median_banned_account_age_in_months: age.median,
    }
}
