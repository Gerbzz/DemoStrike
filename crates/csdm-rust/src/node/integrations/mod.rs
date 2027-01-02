//! Pure-Rust port of CS Demo Manager node integration modules:
//! `node/xlsx`, `node/settings`, `node/download`, `node/faceit-web-api`, `node/faceit`,
//! `node/renown`, `node/steam-web-api`, `node/5eplay`, `node/errors`, `node/daemon`, `node/json`.

pub mod daemon;
pub mod download;
pub mod errors;
pub mod faceit;
pub mod faceit_web_api;
pub mod five_eplay;
pub mod json_export;
pub mod renown;
pub mod settings;
pub mod steam_web_api;
pub mod types;
pub mod xlsx;

/// Exact manifest paths of all 140 TypeScript files ported across the 11 assigned buckets.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // node/xlsx (39)
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/cell-value.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/column.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/clutches-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/general-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/kills-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/players-flashbang-matrix-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/players-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/rounds-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/single-match-export-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/weapons-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-xlsx-export.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/clutches-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/kills-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/matches-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/multiple-match-export-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/players-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/rounds-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/weapons-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-xlsx-export.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/clutch-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/economy-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/general-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/maps-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/player-export.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/single-player-export-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/utility-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-sheet-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/clutch-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/economy-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/maps-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/multiple-player-export-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/players-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/players-xlsx-export.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/rounds-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/utility-sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/sheet-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/sheet.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/workbook.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/xlsx/xlsx-output.ts",
    // node/settings (36)
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/default-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/get-all-migrations.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/get-settings-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/get-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/initialize-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrate-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migration.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/initialize-locale.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v10.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v11.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v12.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v13.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v14.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v15.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v16.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v2.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v3.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v4.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v5.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v6.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v7.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v8.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/migrations/v9.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/page.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/remove-tag-id-from-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/reset-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/schema-version.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/column-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/get-table-state-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/read-table-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/reset-tables-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/table-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/table/write-table-state.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/update-settings.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/settings/write-settings.ts",
    // node/download (14)
    "rust-candidate/upstream/cs-demo-manager/src/node/download/assert-download-folder-is-valid.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/build-download-from-share-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/decode-sharecode-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-folder-not-defined.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-folder-not-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/download-link-expired.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/invalid-share-code.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/match-already-downloaded.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/match-already-in-download-queue.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/errors/write-info-file-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/get-archive-format-from-demo-url.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/get-archive-format-from-demo-url.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/get-download-status.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/download/is-download-link-expired.ts",
    // node/faceit-web-api (12)
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-api-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-forbidden-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-invalid-request.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-resource-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/errors/faceit-unauthorized.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/faceit-game-id.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/faceit-result.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-faceit-account.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-match-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/fetch-player-last-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit-web-api/get-faceit-api-key.ts",
    // node/faceit (3)
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit/download-last-faceit-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit/fetch-faceit-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/faceit/fetch-last-faceit-matches.ts",
    // node/renown (8)
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/assert-valid-renown-response.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/download-last-renown-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-api-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-invalid-request.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-resource-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/errors/renown-too-many-requests.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/fetch-last-renown-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/renown/fetch-renown-account-from-steamid.ts",
    // node/steam-web-api (8)
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-player-steam-id-from-steam-url.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-players-bans.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-steam-api-key.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/get-users-summary.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-api-forbidden-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-constants.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-too-many-requests.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steamapi-error.ts",
    // node/5eplay (7)
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/download-last-5eplay-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-api-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-invalid-request.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/errors/5eplay-resource-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-5eplay-match.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-5eplay-player-account-from-domain.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/5eplay/fetch-last-5eplay-matches.ts",
    // node/errors (6)
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/abort-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/base-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/invalid-file-extension.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/invalid-json.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/network-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/errors/player-not-found.ts",
    // node/daemon (5)
    "rust-candidate/upstream/cs-demo-manager/src/node/daemon/attach-or-spawn-daemon.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/daemon/attach-or-spawn-daemon.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/daemon/daemon-info-file.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/daemon/daemon-info-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/daemon/probe-daemon.ts",
    // node/json (2)
    "rust-candidate/upstream/cs-demo-manager/src/node/json/export-matches-to-json.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/json/match-json.ts",
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn ported_source_files_manifest_is_complete_and_unique() {
        assert_eq!(PORTED_SOURCE_FILES.len(), 140);
        let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
        assert_eq!(unique.len(), PORTED_SOURCE_FILES.len());
    }
}
