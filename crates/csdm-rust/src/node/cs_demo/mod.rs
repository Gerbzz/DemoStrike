//! Pure-Rust file-by-file port of the DemoStrike / CS Demo Manager `node` CS/demo subsystem.
//!
//! Covers all 8 assigned buckets from `demostrike_ts_manifest.json`:
//! - `node/counter-strike` (63 files)
//! - `node/demo` (16 files)
//! - `node/demo-analyzer` (3 files)
//! - `node/boiler` (11 files)
//! - `node/valve-match` (6 files)
//! - `node/map-geometry` (2 files)
//! - `node/chat-messages` (3 files)
//! - `node` (2 files)
//!
//! Total exact `.ts` files ported: **106 / 106**.

pub mod app_info;
pub mod boiler;
pub mod chat_messages;
pub mod counter_strike;
pub mod crypto_hash;
pub mod demo;
pub mod demo_analyzer;
pub mod map_geometry;
pub mod protobuf;
pub mod sharecode;
pub mod types;
pub mod valve_match;
pub mod vdf;

#[cfg(test)]
mod tests;

/// Complete list of every exact `.ts` source file ported into `crates/csdm-rust/src/node/cs_demo/`
/// across the 8 assigned buckets of `demostrike_ts_manifest.json`.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    // node/counter-strike (63 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/assert-counter-strike-is-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-executable-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-log-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-process-names.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-csgo-folder-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-custom-counter-strike-executable-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-default-counter-strike-folders.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-recording-folder-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/is-counter-strike-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/is-steam-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/cameras-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/delete-playback-files.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-highlights-json-file.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-highlights-json-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-lowlights-json-file.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-lowlights-json-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-rounds-json-file.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/generate-player-rounds-json-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/json-actions-file-generator.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/timeline-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/json-actions-file/write-playback-files.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/kill-counter-strike-processes.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-demo-exists.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-demo-path-is-valid.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-players-slots-are-defined.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/assert-steam-is-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/capture-player-view.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/cs-server-plugin.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/cs2-server-plugin.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/csgo-server-plugin.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/define-cfg-folder-location.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/detect-demo-game.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/access-denied-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-already-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-executable-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-no-response.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-not-connected.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/counter-strike-not-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/custom-counter-strike-executable-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/demo-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/game-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/hlae-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/invalid-demo-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/missing-player-slot-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/no-deaths-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/no-kills-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/not-rounds-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/start-counter-strike-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/steam-not-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/unsupported-game.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/errors/video-config-file-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/game-launch.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/generate-player-voices-values.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/start-counter-strike-with-hlae.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/start-counter-strike.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/try-starting-demo-through-web-socket.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/video-config-file.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-demo-with-hlae.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-as-suspect.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-highlights.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-lowlights.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/watch-player-rounds.ts",
    // node/demo (16 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/analyze-demo.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/create-decompress-stream.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/delete-demos.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/demo-archive-extraction.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/demo-archive-extraction.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/errors/invalid-demo-header.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/find-demos-in-folders.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-audio-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-checksum-from-demo-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-checksum-from-file-stats.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-from-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-header.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-header.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demo-info-file-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/get-demos-file-paths-to-load.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo/load-demo-by-path.ts",
    // node/demo-analyzer (3 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/corrupted-demo-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/player-color-to-string.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/demo-analyzer/run-demo-analyzer.ts",
    // node/boiler (11 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/already-connected.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/boiler-steam-not-running.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/boiler-unknown-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/invalid-args.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/matches-info-file-not-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/no-matches-found.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/steam-communication-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/steam-restart-required.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/user-not-connected.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/errors/write-file-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/boiler/start-boiler.ts",
    // node/valve-match (6 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/fetch-last-valve-matches.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-map-name.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-match-demo-path.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-valve-match-from-match-info-protobuf-message.test.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/get-valve-match-from-match-info-protobuf-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/valve-match/update-valve-players-from-steam.ts",
    // node/map-geometry (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/map-geometry/map-geometry-manifest.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/map-geometry/prepare-map-geometry.ts",
    // node/chat-messages (3 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/export-match-chat-messages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/export-matches-chat-messages.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/write-chat-messages-to-file.ts",
    // node (2 files)
    "rust-candidate/upstream/cs-demo-manager/src/node/get-app-information.ts",
    "rust-candidate/upstream/cs-demo-manager/src/node/logger.ts",
];
