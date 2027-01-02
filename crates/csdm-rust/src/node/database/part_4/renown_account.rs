// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/add-renown-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/delete-renown-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/fetch-current-renown-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/fetch-renown-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/renown-account-row-to-renown-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/renown-account-row.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/update-current-renown-account.ts

use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder, SqlParam};

/// Database row DTO for `renown_accounts` (`renown-account-row.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownAccountRow {
    pub steam_id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Domain Renown account DTO (`common/types/renown-account.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownAccount {
    pub id: String,
    pub nickname: String,
    pub avatar_url: String,
    pub is_current: bool,
}

/// Upstream Renown API DTO consumed by `addRenownAccount` (`add-renown-account.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownAccountDto {
    pub steam_id: String,
    pub nickname: String,
    pub steam_avatar: String,
}

/// Converts a `RenownAccountRow` into `RenownAccount` (`renown-account-row-to-renown-account.ts`).
pub fn renown_account_row_to_renown_account(row: RenownAccountRow) -> RenownAccount {
    RenownAccount {
        id: row.steam_id,
        nickname: row.nickname,
        avatar_url: row.avatar_url,
        is_current: row.is_current,
    }
}

/// Builds a `RenownAccount` from a DTO; marks it current when no accounts exist yet.
pub fn build_renown_account_from_dto(
    dto: RenownAccountDto,
    existing_accounts: &[RenownAccount],
) -> RenownAccount {
    RenownAccount {
        id: dto.steam_id,
        nickname: dto.nickname,
        avatar_url: dto.steam_avatar,
        is_current: existing_accounts.is_empty(),
    }
}

/// Builds SQL INSERT for `addRenownAccount` (`add-renown-account.ts`).
pub fn build_add_renown_account_query(account: &RenownAccount) -> BuiltQuery {
    BuiltQuery::new(
        "INSERT INTO renown_accounts (steam_id, nickname, avatar_url, is_current) VALUES ($1, $2, $3, $4)",
        vec![
            SqlParam::from(account.id.clone()),
            SqlParam::from(account.nickname.clone()),
            SqlParam::from(account.avatar_url.clone()),
            SqlParam::from(account.is_current),
        ],
    )
}

/// Builds SQL DELETE for `deleteRenownAccount` (`delete-renown-account.ts`).
pub fn build_delete_renown_account_query(steam_id: &str) -> BuiltQuery {
    BuiltQuery::new(
        "DELETE FROM renown_accounts WHERE steam_id = $1",
        vec![SqlParam::from(steam_id)],
    )
}

/// Computes the follow-up update queries needed after deleting a Renown account.
pub fn build_delete_renown_followup_queries(
    remaining_accounts: &[RenownAccount],
) -> Option<[BuiltQuery; 2]> {
    remaining_accounts
        .first()
        .map(|first| build_update_current_renown_account_queries(&first.id))
}

/// Builds SQL SELECT for `fetchCurrentRenownAccount` (`fetch-current-renown-account.ts`).
pub fn build_fetch_current_renown_account_query() -> BuiltQuery {
    SelectQueryBuilder::new("renown_accounts")
        .where_eq("is_current", true)
        .build()
}

/// Builds SQL SELECT for `fetchRenownAccounts` (`fetch-renown-accounts.ts`).
pub fn build_fetch_renown_accounts_query() -> BuiltQuery {
    SelectQueryBuilder::new("renown_accounts")
        .order_by("nickname")
        .build()
}

/// Builds transactional SQL UPDATEs for `updateCurrentRenownAccount` (`update-current-renown-account.ts`).
pub fn build_update_current_renown_account_queries(steam_id: &str) -> [BuiltQuery; 2] {
    [
        BuiltQuery::new(
            "UPDATE renown_accounts SET is_current = $1 WHERE steam_id <> $2",
            vec![SqlParam::from(false), SqlParam::from(steam_id)],
        ),
        BuiltQuery::new(
            "UPDATE renown_accounts SET is_current = $1 WHERE steam_id = $2",
            vec![SqlParam::from(true), SqlParam::from(steam_id)],
        ),
    ]
}
