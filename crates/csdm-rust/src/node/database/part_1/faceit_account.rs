// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/add-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/delete-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/faceit-account-row.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/faceit-account-row-to-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/fetch-current-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/fetch-faceit-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/update-current-faceit-account.ts

use super::types::{SqlQuery, SqlValue};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "faceit_accounts";

/// Row schema matching `FaceitAccountTable` / `FaceitAccountRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitAccountRow {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Domain DTO matching `FaceitAccount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// External DTO returned by the FACEIT API (`FaceitAccountDTO`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitAccountDto {
    pub player_id: String,
    pub nickname: String,
    pub avatar: String,
}

/// Port of `faceitAccountRowToFaceitAccount`.
pub fn faceit_account_row_to_faceit_account(row: &FaceitAccountRow) -> FaceitAccount {
    FaceitAccount {
        id: row.id.clone(),
        nickname: row.nickname.clone(),
        avatar_url: row.avatar_url.clone(),
        is_current: row.is_current,
    }
}

/// Port of `buildAccountFromFaceitDTO`.
pub fn build_faceit_account_from_dto(
    dto: &FaceitAccountDto,
    existing_account_count: usize,
) -> FaceitAccount {
    FaceitAccount {
        id: dto.player_id.clone(),
        nickname: dto.nickname.clone(),
        avatar_url: dto.avatar.clone(),
        is_current: existing_account_count == 0,
    }
}

/// SQL builder for `addFaceitAccount`.
pub fn build_insert_faceit_account_query(account: &FaceitAccount) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"faceit_accounts\" (\"id\", \"nickname\", \"avatar_url\", \"is_current\") VALUES ($1, $2, $3, $4)",
        vec![
            SqlValue::from(account.id.as_str()),
            SqlValue::from(account.nickname.as_str()),
            SqlValue::from(account.avatar_url.as_str()),
            SqlValue::from(account.is_current),
        ],
    )
}

/// SQL builder for `deleteFaceitAccount`.
pub fn build_delete_faceit_account_query(account_id: &str) -> SqlQuery {
    SqlQuery::new(
        "DELETE FROM \"faceit_accounts\" WHERE \"id\" = $1",
        vec![SqlValue::from(account_id)],
    )
}

/// Returns the account ID that should become current after deleting an account.
pub fn next_current_faceit_account_after_delete(
    remaining_accounts: &[FaceitAccount],
) -> Option<&str> {
    remaining_accounts.first().map(|a| a.id.as_str())
}

/// SQL builder for `fetchFaceitAccounts`.
pub fn build_fetch_faceit_accounts_query() -> SqlQuery {
    SqlQuery::simple("SELECT * FROM \"faceit_accounts\" ORDER BY \"nickname\"")
}

/// SQL builder for `fetchCurrentFaceitAccount`.
pub fn build_fetch_current_faceit_account_query() -> SqlQuery {
    SqlQuery::new(
        "SELECT * FROM \"faceit_accounts\" WHERE \"is_current\" = $1 LIMIT 1",
        vec![SqlValue::from(true)],
    )
}

/// Transactional SQL builders for `updateCurrentFaceitAccount`.
pub fn build_update_current_faceit_account_queries(account_id: &str) -> [SqlQuery; 2] {
    [
        SqlQuery::new(
            "UPDATE \"faceit_accounts\" SET \"is_current\" = $1 WHERE \"id\" <> $2",
            vec![SqlValue::from(false), SqlValue::from(account_id)],
        ),
        SqlQuery::new(
            "UPDATE \"faceit_accounts\" SET \"is_current\" = $1 WHERE \"id\" = $2",
            vec![SqlValue::from(true), SqlValue::from(account_id)],
        ),
    ]
}
