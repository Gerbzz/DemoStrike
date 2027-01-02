//! Pure-Rust file-by-file port of `cs-demo-manager` `node/database` shard `db_part_3` (109 `.ts` files).
//!
//! Covers:
//! - `node/database/migrations/` (66 files: migration contracts, v1 tables, v2..v18)
//! - `node/database/pack-values.ts` (1 file)
//! - `node/database/player-blinds/` (3 files)
//! - `node/database/player-buy/` (2 files)
//! - `node/database/player-economies/` (3 files)
//! - `node/database/player-position-samples/` (3 files)
//! - `node/database/player-position/` (6 files)
//! - `node/database/player/` (19 files)
//! - `node/database/players/` (6 files)

pub mod migrations;
pub mod pack_values;
pub mod player;
pub mod player_blinds;
pub mod player_buy;
pub mod player_economies;
pub mod player_position;
pub mod player_position_samples;
pub mod players;
pub mod sql;
pub mod types;

#[cfg(test)]
mod tests;

/// Complete list of all 109 exact `.ts` source paths from shard `db_part_3`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migration-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migration.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-defuse-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-defused-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-exploded-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-plant-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-planted-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chat-messages-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-checksum-tags-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chicken-deaths-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chicken-positions-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-clutches-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-comments-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-damages-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-decoys-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-demo-paths-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-demos-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-downloads-history-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-accounts-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-match-players-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-match-teams-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-matches-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-flashbangs-explode-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-bounces-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-positions-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-projectiles-destroy-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-he-grenades-explode-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-pick-up-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-picked-up-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-positions-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-rescued-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-ignored-steam-accounts-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-inferno-positions-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-kills-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-maps-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-matches-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-blinds-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-buys-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-comments-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-economies-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-positions-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-players-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-rounds-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-shots-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-smokes-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-steam-accounts-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-tags-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-teams-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-timestamps-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v10.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v11.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v12.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v13.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v14.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v15.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v16.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v17.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v18.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v2/create-round-tags-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v3.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v4.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v5.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v6.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v7.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v8.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v9.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/pack-values.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/fetch-player-blinds.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/player-blind-row-to-player-blind.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-blinds/player-blind-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-buy/fetch-grenade-buys.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-buy/player-buy-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/fetch-player-economies.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/player-economy-row-to-player-economy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-economies/player-economy-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/player-position-sample-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/read-position-sample-points.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position-samples/read-position-sample-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/decode-player-positions.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/decode-player-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/fetch-players-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/player-position-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/sample-player-movements.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player-position/sample-player-movements.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-collateral-kill-count-per-steam-ids.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-last-player-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-charts-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-clutches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-collateral-kill-count.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-competitive-rank-history.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-enemy-count-per-rank.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-competitive-rank.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-last-premier-rank.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-maps-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-match-count-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-opening-duels-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-premier-rank-history.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-profile.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-round-count-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-sprays.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-utility-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-last-players-data.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-player-steam-ids-in-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-average-times-to-damage.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-clutch-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-economy-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-enemies-flashed-count.ts",
];
