//! Pure-Rust file-by-file port of shard `db_part_1` (109 TypeScript files under `node/database/`).
//!
//! This module is 100% self-contained using only `std`, `serde`, `serde_json`, `thiserror`,
//! and `chrono` with `super::` relative imports only.

pub mod backup_v2;
pub mod bans;
pub mod bombs;
pub mod cameras;
pub mod chat_messages;
pub mod chicken;
pub mod clutches;
pub mod comments;
pub mod core;
pub mod damages;
pub mod decoy_started;
pub mod demos;
pub mod download_history;
pub mod embedded;
pub mod faceit_account;
pub mod faceit_matches;
pub mod five_eplay_account;
pub mod positions;
pub mod types;

#[cfg(test)]
mod tests;

/// Exact list of all 109 TypeScript source files ported into `node::database::part_1`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/5eplay-account-row-to-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/5eplay-account-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/add-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/delete-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/fetch-5eplay-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/fetch-current-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/5play-account/update-current-5eplay-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bans/fetch-ban-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bans/player-ban-per-match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/bomb-defuse-start-row-to-bomb-defuse-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/bomb-defuse-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defuse-start/fetch-bombs-defuse-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/bomb-defused-row-to-bomb-defused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/bomb-defused-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/fetch-bomb-defused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-defused/fetch-bombs-defused.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/bomb-exploded-row-to-bomb-exploded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/bomb-exploded-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/fetch-bomb-exploded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-exploded/fetch-bombs-exploded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/bomb-plant-start-row-to-bomb-plant-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/bomb-plant-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-plant-start/fetch-bombs-plant-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/bomb-planted-row-to-bomb-planted.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/bomb-planted-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/fetch-bomb-planted.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/bomb-planted/fetch-bombs-planted.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/camera-row-to-camera.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/cameras-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/delete-camera.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/errors/camera-already-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/fetch-cameras.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/fetch-map-cameras.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/insert-cameras.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/insert-default-cameras.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/update-camera.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/chat-message-row-to-chat-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/chat-message-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/fetch-chat-messages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/chicken-death-row-to-chicken-death.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/chicken-death-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-death/fetch-chicken-deaths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-position/chicken-position-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/chicken-position/fetch-chicken-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/clutch-row-to-clutch.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/clutch-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/clutches/fetch-cluches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/comment-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/fetch-comments.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/fetch-rounds-comment.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-comment.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-player-comment.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/insert-or-update-round-comment.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/player-comments-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/comments/round-comments-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/connect-database.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/copy-csv-into-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/create-data-view.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/create-database-if-not-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/damages/damage-row-to-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/damages/damage-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/damages/fetch-damages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/database-schema-version-mismatch-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/database.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/database/errors/invalid-backup-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/database/import-data-from-v2-backup.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/decode-packed-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/decoy-start-row-to-decoy-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/decoy-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/decoy-started/fetch-decoys-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/delete-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/delete-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/delete-orphan-demo-paths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-path-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-row-to-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-to-demo-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demos-table-filter.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/errors/invalid-demo-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demo-by-checksum.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demos-by-file-paths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demos-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/insert-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/is-demo-by-path-in-database.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/rename-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/update-demos-source.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/demos/update-demos-type.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/delete-old-download-histories.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/download-history-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/fetch-download-histories.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/insert-download-history.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/embedded-postgresql-paths.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/embedded-postgresql.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-binaries-not-found-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-initialization-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-start-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/errors/embedded-database-version-mismatch-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/embedded/run-embedded-postgresql-executable.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/add-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/delete-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/faceit-account-row-to-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/faceit-account-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/fetch-current-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/fetch-faceit-accounts.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-account/update-current-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-player-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-row-to-faceit-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/faceit-match-team-table.ts",
];
