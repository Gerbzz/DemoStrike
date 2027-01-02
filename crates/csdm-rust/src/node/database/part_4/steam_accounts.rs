// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/add-ignored-steam-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/build-steam-accounts-from-steam-ids.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/delete-ignored-steam-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/invalid-steam-community-url.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-already-ignored.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-name-too-long.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-banned-account-age-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-banned-steam-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-ignored-steam-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-steam-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/ignored-steam-account-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/insert-steam-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/steam-account-overrides-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/steam-account-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/sync-steam-accounts-with-players.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/update-steam-account-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/update-steam-accounts-from-steam.ts

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use super::errors::DatabaseDomainError;
use super::sql_builder::{BuiltQuery, ParamCollector, SelectQueryBuilder, SqlParam};
use super::types::{EconomyBan, PostgresqlErrorCode, Rank, format_iso_millis};

/// Maximum override name length (`update-steam-account-name.ts`).
pub const MAX_STEAM_ACCOUNT_NAME_LENGTH: usize = 32;

/// Batch size for `insertSteamAccounts` (`insert-steam-accounts.ts`).
pub const INSERT_STEAM_ACCOUNTS_BATCH_SIZE: usize = 1000;

/// Database row DTO for `steam_accounts` (`steam-account-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccountTableRow {
    pub steam_id: String,
    pub is_community_banned: bool,
    pub has_private_profile: bool,
    pub vac_ban_count: i32,
    pub last_ban_date: Option<DateTime<Utc>>,
    pub game_ban_count: i32,
    pub economy_ban: EconomyBan,
    pub avatar: String,
    pub name: String,
    pub creation_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Insertable / updateable DTO for `steam_accounts` (`steam-account-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertableSteamAccount {
    pub steam_id: String,
    pub is_community_banned: bool,
    pub has_private_profile: bool,
    pub vac_ban_count: i32,
    pub last_ban_date: Option<DateTime<Utc>>,
    pub game_ban_count: i32,
    pub economy_ban: EconomyBan,
    pub avatar: String,
    pub name: String,
    pub creation_date: Option<DateTime<Utc>>,
}

/// Database row DTO for `ignored_steam_accounts` (`ignored-steam-account-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IgnoredSteamAccountRow {
    pub steam_id: String,
}

/// Database row DTO for `steam_account_overrides` (`steam-account-overrides-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccountOverridesRow {
    pub steam_id: String,
    pub name: String,
}

/// Domain DTO for banned Steam account (`common/types/banned-steam-account.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: String,
    pub rank: Rank,
}

/// Query result row consumed by `map_banned_steam_account_rows`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BannedSteamAccountQueryRow {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<DateTime<Utc>>,
    pub rank: Option<Rank>,
    pub match_date: Option<DateTime<Utc>>,
}

/// Domain DTO for ignored Steam account (`common/types/ignored-steam-account.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<String>,
}

/// Query result row consumed by `map_ignored_steam_account_rows`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IgnoredSteamAccountQueryRow {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<DateTime<Utc>>,
}

/// Age stats returned by `fetchBannedAccountAgeStats` (`fetch-banned-account-age-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BannedAccountAgeStats {
    pub average: Option<String>,
    pub median: Option<String>,
}

/// Steam Web API user summary DTO subset used by `buildSteamAccountsFromSteamIds`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamUserSummaryDto {
    pub steamid: String,
    pub personaname: String,
    pub avatarfull: String,
    pub communityvisibilitystate: i32,
    pub timecreated: Option<i64>,
}

/// Steam Web API ban record DTO subset used by `buildSteamAccountsFromSteamIds` & updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SteamUserBanDto {
    pub steam_id: String,
    pub community_banned: bool,
    pub economy_ban: EconomyBan,
    pub days_since_last_ban: i64,
    pub number_of_game_bans: i32,
    #[serde(rename = "NumberOfVACBans")]
    pub number_of_vac_bans: i32,
}

/// Result of diffing fetched Steam API rows against stored `steam_accounts`.
#[derive(Debug, Clone, PartialEq)]
pub struct SteamAccountsRefreshPlan {
    pub new_banned_steam_ids: Vec<String>,
    pub updates: Vec<(InsertableSteamAccount, BuiltQuery)>,
}

/// Computes `now - days` matching `common/date/get-date-days-ago.ts`.
pub fn date_days_ago(now: DateTime<Utc>, days: i64) -> DateTime<Utc> {
    now - Duration::days(days)
}

/// Checks if a Steam identifier parses as a leading numeric SteamID64 (`add-ignored-steam-account.ts`).
pub fn is_numeric_steam_identifier(identifier: &str) -> bool {
    let trimmed = identifier.trim();
    if trimmed.is_empty() {
        return false;
    }
    let prefix: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
    !prefix.is_empty() && prefix.parse::<u128>().is_ok()
}

/// Maps a PostgreSQL error code during `addIgnoredSteamAccount` into a domain error.
pub fn map_ignored_steam_account_pg_error(pg_code: &str) -> Option<DatabaseDomainError> {
    match PostgresqlErrorCode::from_code(pg_code) {
        Some(PostgresqlErrorCode::UniqueViolation) => {
            Some(DatabaseDomainError::SteamAccountAlreadyIgnored)
        }
        _ => None,
    }
}

/// Builds SQL INSERT for `ignored_steam_accounts` (`add-ignored-steam-account.ts`).
pub fn build_add_ignored_steam_account_query(steam_id: &str) -> BuiltQuery {
    BuiltQuery::new(
        "INSERT INTO ignored_steam_accounts (steam_id) VALUES ($1)",
        vec![SqlParam::from(steam_id)],
    )
}

/// Builds SQL DELETE for `deleteIgnoredSteamAccount` (`delete-ignored-steam-account.ts`).
pub fn build_delete_ignored_steam_account_query(steam_id: &str) -> BuiltQuery {
    BuiltQuery::new(
        "DELETE FROM ignored_steam_accounts WHERE steam_id = $1",
        vec![SqlParam::from(steam_id)],
    )
}

/// Combines Steam summary and ban DTOs into insertable rows (`build-steam-accounts-from-steam-ids.ts`).
pub fn build_steam_accounts_from_dtos(
    steam_ids: &[String],
    users: &[SteamUserSummaryDto],
    bans: &[SteamUserBanDto],
    now: DateTime<Utc>,
) -> Vec<InsertableSteamAccount> {
    let mut rows = Vec::new();
    for steam_id in steam_ids {
        let Some(user) = users.iter().find(|u| &u.steamid == steam_id) else {
            continue;
        };
        let ban = bans.iter().find(|b| &b.steam_id == steam_id);
        let creation_date = user
            .timecreated
            .filter(|&ts| ts != 0)
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0));
        let last_ban_date = ban
            .filter(|b| b.days_since_last_ban > 0)
            .map(|b| date_days_ago(now, b.days_since_last_ban));

        rows.push(InsertableSteamAccount {
            steam_id: steam_id.clone(),
            name: user.personaname.clone(),
            avatar: user.avatarfull.clone(),
            has_private_profile: user.communityvisibilitystate != 3,
            is_community_banned: ban.is_some_and(|b| b.community_banned),
            economy_ban: ban.map_or(EconomyBan::None, |b| b.economy_ban),
            last_ban_date,
            game_ban_count: ban.map_or(0, |b| b.number_of_game_bans),
            vac_ban_count: ban.map_or(0, |b| b.number_of_vac_bans),
            creation_date,
        });
    }
    rows
}

/// Builds SQL SELECT for `fetchBannedAccountAgeStats` (`fetch-banned-account-age-stats.ts`).
pub fn build_fetch_banned_account_age_stats_query(ignore_ban_before_first_seen: bool) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("steam_accounts")
        .select_many(&[
            "CURRENT_DATE - AVG(AGE(NOW(), creation_date)) AS average",
            "CURRENT_DATE - percentile_cont(0.5) WITHIN GROUP (ORDER BY AGE(NOW(), creation_date)) AS median",
        ])
        .where_raw("steam_accounts.last_ban_date IS NOT NULL")
        .where_raw("steam_accounts.creation_date IS NOT NULL")
        .left_join("players", "players.steam_id = steam_accounts.steam_id")
        .left_join("demos", "demos.checksum = players.match_checksum");

    if ignore_ban_before_first_seen {
        query = query.where_raw("steam_accounts.last_ban_date >= demos.date");
    }

    query.build()
}

/// Maps optional average/median timestamps into ISO strings (`fetch-banned-account-age-stats.ts`).
pub fn map_banned_account_age_stats(
    average: Option<&DateTime<Utc>>,
    median: Option<&DateTime<Utc>>,
) -> BannedAccountAgeStats {
    BannedAccountAgeStats {
        average: average.map(format_iso_millis),
        median: median.map(format_iso_millis),
    }
}

/// Builds SQL SELECT for `fetchBannedSteamAccounts` (`fetch-banned-steam-accounts.ts`).
pub fn build_fetch_banned_steam_accounts_query(ignore_ban_before_first_seen: bool) -> BuiltQuery {
    let ignored_subquery = SelectQueryBuilder::new("ignored_steam_accounts")
        .select("ignored_steam_accounts.steam_id")
        .build();

    let mut query = SelectQueryBuilder::new("steam_accounts")
        .distinct_on("steam_accounts.steam_id")
        .distinct_on("steam_accounts.last_ban_date")
        .select_many(&[
            "steam_accounts.steam_id",
            "steam_accounts.avatar",
            "steam_accounts.name",
            "steam_accounts.last_ban_date",
            "players.rank",
            "demos.date AS match_date",
        ])
        .where_raw("steam_accounts.last_ban_date IS NOT NULL")
        .where_subquery("steam_accounts.steam_id NOT IN ", ignored_subquery, "")
        .left_join("players", "players.steam_id = steam_accounts.steam_id")
        .left_join("demos", "demos.checksum = players.match_checksum")
        .order_by("steam_accounts.last_ban_date DESC")
        .order_by("steam_accounts.steam_id ASC")
        .order_by("demos.date DESC");

    if ignore_ban_before_first_seen {
        query = query.where_raw("steam_accounts.last_ban_date >= demos.date");
    }

    query.build()
}

/// Maps banned Steam account query rows into domain DTOs (`fetch-banned-steam-accounts.ts`).
pub fn map_banned_steam_account_rows(
    rows: Vec<BannedSteamAccountQueryRow>,
) -> Vec<BannedSteamAccount> {
    rows.into_iter()
        .map(|row| BannedSteamAccount {
            steam_id: row.steam_id,
            name: row.name,
            avatar: row.avatar,
            last_ban_date: row
                .last_ban_date
                .as_ref()
                .map(format_iso_millis)
                .unwrap_or_default(),
            rank: row.rank.unwrap_or(0),
        })
        .collect()
}

/// Builds SQL SELECT for `fetchIgnoredSteamAccounts` (`fetch-ignored-steam-accounts.ts`).
pub fn build_fetch_ignored_steam_accounts_query(steam_ids: Option<&[String]>) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("ignored_steam_accounts")
        .select_many(&[
            "ignored_steam_accounts.steam_id",
            "steam_accounts.name AS name",
            "steam_accounts.avatar AS avatar",
            "steam_accounts.last_ban_date AS last_ban_date",
        ])
        .inner_join(
            "steam_accounts",
            "steam_accounts.steam_id = ignored_steam_accounts.steam_id",
        );

    if let Some(ids) = steam_ids
        && !ids.is_empty()
    {
        query = query.where_in_strings("ignored_steam_accounts.steam_id", ids);
    }

    query.build()
}

/// Maps ignored Steam account rows into domain DTOs (`fetch-ignored-steam-accounts.ts`).
pub fn map_ignored_steam_account_rows(
    rows: Vec<IgnoredSteamAccountQueryRow>,
) -> Vec<IgnoredSteamAccount> {
    rows.into_iter()
        .map(|row| IgnoredSteamAccount {
            steam_id: row.steam_id,
            name: row.name,
            avatar: row.avatar,
            last_ban_date: row.last_ban_date.as_ref().map(format_iso_millis),
        })
        .collect()
}

/// Builds SQL SELECT for `fetchSteamAccounts` (`fetch-steam-accounts.ts`).
pub fn build_fetch_steam_accounts_query(steam_ids: &[String]) -> BuiltQuery {
    SelectQueryBuilder::new("steam_accounts")
        .where_in_strings("steam_id", steam_ids)
        .build()
}

/// Builds batched UPSERT queries for `insertSteamAccounts` (`insert-steam-accounts.ts`).
pub fn build_insert_steam_accounts_queries(accounts: &[InsertableSteamAccount]) -> Vec<BuiltQuery> {
    accounts
        .chunks(INSERT_STEAM_ACCOUNTS_BATCH_SIZE)
        .map(|chunk| {
            let mut pc = ParamCollector::new();
            let mut tuples = Vec::with_capacity(chunk.len());
            for acc in chunk {
                let p = [
                    pc.push(acc.steam_id.clone()),
                    pc.push(acc.name.clone()),
                    pc.push(acc.avatar.clone()),
                    pc.push(acc.has_private_profile),
                    pc.push(acc.is_community_banned),
                    pc.push(acc.economy_ban.as_str()),
                    pc.push(
                        acc.last_ban_date
                            .as_ref()
                            .map_or(SqlParam::Null, |d| SqlParam::from(format_iso_millis(d))),
                    ),
                    pc.push(acc.game_ban_count),
                    pc.push(acc.vac_ban_count),
                    pc.push(
                        acc.creation_date
                            .as_ref()
                            .map_or(SqlParam::Null, |d| SqlParam::from(format_iso_millis(d))),
                    ),
                ];
                tuples.push(format!("({})", p.join(", ")));
            }

            BuiltQuery::new(
                format!(
                    "INSERT INTO steam_accounts (steam_id, name, avatar, has_private_profile, is_community_banned, economy_ban, last_ban_date, game_ban_count, vac_ban_count, creation_date) VALUES {} ON CONFLICT (steam_id) DO UPDATE SET name = EXCLUDED.name, avatar = EXCLUDED.avatar, creation_date = EXCLUDED.creation_date, economy_ban = EXCLUDED.economy_ban, game_ban_count = EXCLUDED.game_ban_count, has_private_profile = EXCLUDED.has_private_profile, is_community_banned = EXCLUDED.is_community_banned, last_ban_date = EXCLUDED.last_ban_date, vac_ban_count = EXCLUDED.vac_ban_count",
                    tuples.join(", ")
                ),
                pc.into_params(),
            )
        })
        .collect()
}

/// Builds SQL SELECT finding players without a `steam_accounts` entry (`sync-steam-accounts-with-players.ts`).
pub fn build_missing_steam_account_ids_query() -> BuiltQuery {
    let exists_subquery = SelectQueryBuilder::new("steam_accounts")
        .select("steam_accounts.steam_id")
        .where_raw("players.steam_id = steam_accounts.steam_id")
        .build();

    SelectQueryBuilder::new("players")
        .distinct()
        .select("steam_id")
        .where_subquery("NOT EXISTS ", exists_subquery, "")
        .build()
}

/// Planned DB actions for `updateSteamAccountName` (`update-steam-account-name.ts`).
#[derive(Debug, Clone, PartialEq)]
pub enum UpdateSteamAccountNamePlan {
    DeleteOverride {
        delete_query: BuiltQuery,
        fetch_default_name_query: BuiltQuery,
    },
    UpsertOverride {
        upsert_query: BuiltQuery,
        name: String,
    },
}

/// Validates and builds SQL actions for `updateSteamAccountName` (`update-steam-account-name.ts`).
pub fn plan_update_steam_account_name(
    steam_id: &str,
    name: &str,
) -> Result<UpdateSteamAccountNamePlan, DatabaseDomainError> {
    if name.trim().is_empty() {
        return Ok(UpdateSteamAccountNamePlan::DeleteOverride {
            delete_query: BuiltQuery::new(
                "DELETE FROM steam_account_overrides WHERE steam_id = $1",
                vec![SqlParam::from(steam_id)],
            ),
            fetch_default_name_query: SelectQueryBuilder::new("steam_accounts")
                .select("name")
                .where_eq("steam_accounts.steam_id", steam_id)
                .build(),
        });
    }

    if name.chars().count() > MAX_STEAM_ACCOUNT_NAME_LENGTH {
        return Err(DatabaseDomainError::SteamAccountNameTooLong);
    }

    Ok(UpdateSteamAccountNamePlan::UpsertOverride {
        upsert_query: BuiltQuery::new(
            "INSERT INTO steam_account_overrides (steam_id, name) VALUES ($1, $2) ON CONFLICT (steam_id) DO UPDATE SET name = $3",
            vec![
                SqlParam::from(steam_id),
                SqlParam::from(name),
                SqlParam::from(name),
            ],
        ),
        name: name.to_owned(),
    })
}

/// Determines whether a Steam account received a new ban since `updated_at` (`update-steam-accounts-from-steam.ts`).
pub fn has_account_been_banned(
    current_vac_ban_count: i32,
    new_vac_ban_count: i32,
    current_game_ban_count: i32,
    new_game_ban_count: i32,
    days_since_last_ban: i64,
    updated_at: DateTime<Utc>,
    now: DateTime<Utc>,
) -> bool {
    let ban_count_changed =
        new_vac_ban_count != current_vac_ban_count || new_game_ban_count != current_game_ban_count;
    if !ban_count_changed {
        return false;
    }
    date_days_ago(now, days_since_last_ban) > updated_at
}

/// Builds SQL SELECT fetching accounts eligible for Steam API refresh (`update-steam-accounts-from-steam.ts`).
pub fn build_fetch_steam_accounts_for_update_query(steam_ids_to_ignore: &[String]) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("steam_accounts");
    if !steam_ids_to_ignore.is_empty() {
        query = query.where_not_in_strings("steam_id", steam_ids_to_ignore);
    }
    query.build()
}

/// Builds the refresh plan comparing existing rows against Steam API DTOs (`update-steam-accounts-from-steam.ts`).
pub fn plan_steam_accounts_refresh(
    current_rows: &[SteamAccountTableRow],
    users: &[SteamUserSummaryDto],
    bans: &[SteamUserBanDto],
    now: DateTime<Utc>,
) -> SteamAccountsRefreshPlan {
    let mut new_banned_steam_ids = Vec::new();
    let mut updates = Vec::new();

    for current in current_rows {
        let Some(user) = users.iter().find(|u| u.steamid == current.steam_id) else {
            continue;
        };
        let Some(ban) = bans.iter().find(|b| b.steam_id == current.steam_id) else {
            continue;
        };

        if has_account_been_banned(
            current.vac_ban_count,
            ban.number_of_vac_bans,
            current.game_ban_count,
            ban.number_of_game_bans,
            ban.days_since_last_ban,
            current.updated_at,
            now,
        ) {
            new_banned_steam_ids.push(ban.steam_id.clone());
        }

        let creation_date = user
            .timecreated
            .filter(|&ts| ts != 0)
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0));
        let last_ban_date =
            (ban.days_since_last_ban > 0).then(|| date_days_ago(now, ban.days_since_last_ban));

        let row = InsertableSteamAccount {
            steam_id: current.steam_id.clone(),
            name: user.personaname.clone(),
            avatar: user.avatarfull.clone(),
            has_private_profile: user.communityvisibilitystate != 3,
            is_community_banned: ban.community_banned,
            economy_ban: ban.economy_ban,
            last_ban_date,
            game_ban_count: ban.number_of_game_bans,
            vac_ban_count: ban.number_of_vac_bans,
            creation_date,
        };

        let query = BuiltQuery::new(
            "UPDATE steam_accounts SET steam_id = $1, name = $2, avatar = $3, has_private_profile = $4, is_community_banned = $5, economy_ban = $6, last_ban_date = $7, game_ban_count = $8, vac_ban_count = $9, creation_date = $10 WHERE steam_id = $11",
            vec![
                SqlParam::from(row.steam_id.clone()),
                SqlParam::from(row.name.clone()),
                SqlParam::from(row.avatar.clone()),
                SqlParam::from(row.has_private_profile),
                SqlParam::from(row.is_community_banned),
                SqlParam::from(row.economy_ban.as_str()),
                row.last_ban_date
                    .as_ref()
                    .map_or(SqlParam::Null, |d| SqlParam::from(format_iso_millis(d))),
                SqlParam::from(row.game_ban_count),
                SqlParam::from(row.vac_ban_count),
                row.creation_date
                    .as_ref()
                    .map_or(SqlParam::Null, |d| SqlParam::from(format_iso_millis(d))),
                SqlParam::from(row.steam_id.clone()),
            ],
        );

        updates.push((row, query));
    }

    SteamAccountsRefreshPlan {
        new_banned_steam_ids,
        updates,
    }
}
