//! Pure-Rust port of `node/database/` shard `db_part_4` (106 TypeScript source files).
//! Self-contained module using only `super::` relative imports and `std`/`serde`/`serde_json`/`thiserror`/`chrono`.

pub mod errors;
pub mod players;
pub mod renown_account;
pub mod rounds;
pub mod search;
pub mod shots;
pub mod smoke_started;
pub mod sql_builder;
pub mod steam_accounts;
pub mod tags;
pub mod team;
pub mod teams;
pub mod timestamps;
pub mod types;
pub mod watch;
pub mod xlsx;

#[cfg(test)]
mod tests;

/// Exact list of all 106 upstream TypeScript source files ported in `db_part_4`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-maps-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-round-count-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-utility-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-weapon-inspections-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/players-table-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/postgresql-error-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/add-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/delete-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/fetch-current-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/fetch-renown-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/renown-account-row-to-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/renown-account-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/renown-account/update-current-renown-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/reset-database.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/errors/round-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/fetch-round.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/fetch-rounds.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/round-row-to-round.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/rounds/round-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/schema.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-clutches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-kills.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-map-names.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-multi-kills.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-ninja-defuse.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/search/search-rounds.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/shots/fetch-shots.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/shots/shot-row-to-shot.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/shots/shot-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/fetch-smokes-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/smoke-start-row-to-smoke-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/smoke-started/smoke-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/add-ignored-steam-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/build-steam-accounts-from-steam-ids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/delete-ignored-steam-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/invalid-steam-community-url.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-already-ignored.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-name-too-long.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/errors/steam-account-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-banned-account-age-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-banned-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-ignored-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/fetch-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/ignored-steam-account-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/insert-steam-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/steam-account-overrides-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/steam-account-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/sync-steam-accounts-with-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/update-steam-account-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/steam-accounts/update-steam-accounts-from-steam.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/assert-valid-tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/checksum-tag-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/delete-tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/invalid-tag-color.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-already-taken.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-long.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-short.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-checksum-tag-ids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-checksum-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-players-tag-ids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-players-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-round-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/insert-default-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/insert-tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/round-tag-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/steam-account-tag-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/tag-row-to-tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/tag-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-checksums-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-players-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-round-tags.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-tag.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/error/team-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-bombs-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-clutches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-collateral-kill-count.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-economy-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-last-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-maps-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-match-count-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-match-side-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team-rounds-count.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/fetch-teams-economy-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/team/team-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/duplicate-team-name-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/errors/teams-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/fetch-teams-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/team-row-to-team.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/team-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/teams/teams-table-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/is-timestamp-expired.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/timestamp-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/timestamp-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/update-timestamp.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/watch/get-match-playback.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-clutches-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-kills-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-matches-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-players-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-rounds-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/xlsx/fetch-weapons-rows.ts",
];
