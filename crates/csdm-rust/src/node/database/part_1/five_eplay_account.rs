// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/5eplay-account-row.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/5eplay-account-row-to-5eplay-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/add-5eplay-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/delete-5eplay-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/fetch-5eplay-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/fetch-current-5eplay-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/update-current-5eplay-account.ts

use super::types::{SqlQuery, SqlValue};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "5eplay_accounts";

/// Row schema matching `FiveEPlayAccountTable` / `FiveEPlayAccountRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayAccountRow {
    pub id: String,
    pub domain_id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Domain DTO matching `FiveEPlayAccount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccount {
    pub id: String,
    pub domain_id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// External DTO returned by the 5EPlay lookup API (`FiveEPlayAccountDTO`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayAccountDto {
    pub id: String,
    pub username: String,
    pub avatar_url: String,
}

/// Port of `fiveEPlayAccountRowTo5EPlayAccount`.
pub fn five_eplay_account_row_to_5eplay_account(row: &FiveEPlayAccountRow) -> FiveEPlayAccount {
    FiveEPlayAccount {
        id: row.id.clone(),
        domain_id: row.domain_id.clone(),
        nickname: row.nickname.clone(),
        avatar_url: row.avatar_url.clone(),
        is_current: row.is_current,
    }
}

/// Port of `buildAccountFromDTO` inside `add-5eplay-account.ts`.
pub fn build_5eplay_account_from_dto(
    domain_id: &str,
    dto: &FiveEPlayAccountDto,
    existing_account_count: usize,
) -> FiveEPlayAccount {
    FiveEPlayAccount {
        id: dto.id.clone(),
        domain_id: domain_id.to_owned(),
        nickname: dto.username.clone(),
        avatar_url: dto.avatar_url.clone(),
        is_current: existing_account_count == 0,
    }
}

/// SQL builder for `add5EPlayAccount`.
pub fn build_insert_5eplay_account_query(account: &FiveEPlayAccount) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"5eplay_accounts\" (\"id\", \"domain_id\", \"nickname\", \"avatar_url\", \"is_current\") VALUES ($1, $2, $3, $4, $5)",
        vec![
            SqlValue::from(account.id.as_str()),
            SqlValue::from(account.domain_id.as_str()),
            SqlValue::from(account.nickname.as_str()),
            SqlValue::from(account.avatar_url.as_str()),
            SqlValue::from(account.is_current),
        ],
    )
}

/// SQL builder for `delete5EPlayAccount`.
pub fn build_delete_5eplay_account_query(account_id: &str) -> SqlQuery {
    SqlQuery::new(
        "DELETE FROM \"5eplay_accounts\" WHERE \"id\" = $1",
        vec![SqlValue::from(account_id)],
    )
}

/// Returns the account ID that should become current after deleting an account.
pub fn next_current_5eplay_account_after_delete(
    remaining_accounts: &[FiveEPlayAccount],
) -> Option<&str> {
    remaining_accounts.first().map(|a| a.id.as_str())
}

/// SQL builder for `fetch5EPlayAccounts`.
pub fn build_fetch_5eplay_accounts_query() -> SqlQuery {
    SqlQuery::simple("SELECT * FROM \"5eplay_accounts\" ORDER BY \"nickname\"")
}

/// SQL builder for `fetchCurrent5EPlayAccount`.
pub fn build_fetch_current_5eplay_account_query() -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"5eplay_accounts\" WHERE \"is_current\" = $1 LIMIT 1",
        vec![SqlValue::from(true)],
    )
}

/// Transactional SQL builders for `updateCurrent5EPlayAccount`.
pub fn build_update_current_5eplay_account_queries(account_id: &str) -> [SqlQuery; 2] {
    [
        SqlQuery::new(
            "UPDATE \"5eplay_accounts\" SET \"is_current\" = $1 WHERE \"id\" <> $2",
            vec![SqlValue::from(false), SqlValue::from(account_id)],
        ),
        SqlQuery::new(
            "UPDATE \"5eplay_accounts\" SET \"is_current\" = $1 WHERE \"id\" = $2",
            vec![SqlValue::from(true), SqlValue::from(account_id)],
        ),
    ]
}
