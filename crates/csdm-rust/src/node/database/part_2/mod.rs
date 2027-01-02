pub mod binary;
pub mod faceit_matches;
pub mod flashbang_exploded;
pub mod grenade_bounce;
pub mod grenade_position;
pub mod grenade_projectile_destroy;
pub mod he_grenade_exploded;
pub mod heatmap;
pub mod hostage_pick_up_start;
pub mod hostage_picked_up;
pub mod hostage_position;
pub mod hostage_rescued;
pub mod inferno_position;
pub mod json;
pub mod kills;
pub mod maps;
pub mod match_players;
pub mod match_queries;
pub mod matches;
pub mod migrations;
pub mod root;
pub mod sql;
pub mod types;

/// Exact manifest of all 109 upstream TypeScript files ported in `db_part_2`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/fetch-faceit-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/faceit-matches/insert-faceit-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/flashbang-exploded/fetch-flashbangs-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/flashbang-exploded/flashbang-explode-row-to-flashbang-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/flashbang-exploded/flashbang-explode-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/get-database-size.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/get-postgresql-version.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/fetch-grenade-bounces.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/grenade-bounce-row-to-grenade-bounce.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-bounce/grenade-bounce-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/decode-grenade-positions.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/decode-grenade-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/fetch-grenade-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-position/grenade-position-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/fetch-grenade-projectiles-destroy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/grenade-projectile-destroy-row-to-grenade-projectile-destroy.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/grenade-projectile-destroy/grenade-projectile-destroy-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/fetch-he-grenades-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/he-grenade-explode-row-to-he-grenade-explode.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/he-grenade-exploded/he-grenade-explode-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/build-match-heatmap-time-conditions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-grenade-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-kills-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-positions-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-match-shots-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-grenade-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-kills-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-positions-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-player-shots-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-grenade-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-kills-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-positions-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/heatmap/fetch-team-shots-points.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/fetch-hostages-pick-up-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/hostage-pick-up-start-row-to-hostage-pick-up-start.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-pick-up-start/hostage-pick-up-start-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-picked-up/fetch-hostages-picked-up.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-picked-up/hostage-picked-up-row-to-hostage-picked-up.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-picked-up/hostage-picked-up-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/decode-hostage-positions.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/decode-hostage-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/fetch-hostage-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-position/hostage-position-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/fetch-hostages-rescued.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/hostage-rescued-row-to-hostage-rescued.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/hostage-rescued/hostage-rescued-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/decode-inferno-positions.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/decode-inferno-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/fetch-inferno-timelines.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/inferno-position/inferno-position-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/json/fetch-matches-for-json-export.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/kills/fetch-kills.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/kills/kill-row-to-kill.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/kills/kill-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/delete-map.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/errors/map-already-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/fetch-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/insert-default-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/insert-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/map-row-to-map.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/map-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/reset-default-maps.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/maps/update-map.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match-players/fetch-match-players.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match-players/match-player-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/apply-match-filters.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-duels-matrix-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-flashbang-matrix-rows.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-highlights.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-players-slots.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-teams-economy-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/fetch-match-timeline.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/get-round-duration-seconds.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/match/get-round-duration-seconds.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/delete-matches-by-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/checksums-mismatch.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/duplicated-match-checksum.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/insert-rounds-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/invalid-match-date.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/errors/match-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-collateral-kill-count-per-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-count.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-team-a.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-match-team-b.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-matches-by-checksums.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-matches-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-players-per-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/fetch-team-names-per-checksum.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/generate-match-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/insert-match-positions.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/insert-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-insertion.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-row-to-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table-row-to-match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table-row.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/process-match-insertion.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/update-match-demo-location.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/matches/update-matches-teams-names.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-cameras-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-renown-accounts-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/create-table/create-round-comments-table.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/ensure-migrations-table-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/fetch-migrations.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/get-all-migrations.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/introspection.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/migrate-database.ts",
];

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn manifest_contains_109_unique_entries() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 109);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), 109);
    }
}
