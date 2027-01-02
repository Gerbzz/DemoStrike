//! 100% pure-Rust port of all 135 TypeScript WebSocket server handler modules
//! from `rust-candidate/upstream/cs-demo-manager/src/server/handlers/`.
//!
//! Organized cleanly by client process and domain:
//! - `error`: Error codes, error normalization (`handleError`, `throwErrorMessage`, `throwErrorCodeOrMessage`)
//! - `types`: Self-contained JSON wire payloads, enums, and validation helpers
//! - `runtime`: `HandlerRuntime` service trait + deterministic `InMemoryHandlerRuntime`
//! - `cli_handlers`: CLI & probe client dispatch mapping + all CLI process handlers
//! - `game_handlers`: CS2/CS:GO game plugin dispatch mapping + video sequence handler
//! - `main_handlers`: Electron main process dispatch mapping + minimized mode & CS launcher
//! - `renderer_handlers`: Electron renderer dispatch mapping (all 113 messages)
//! - `renderer_*`: Domain-grouped renderer handler implementations

pub mod cli_handlers;
pub mod error;
pub mod game_handlers;
pub mod main_handlers;
pub mod renderer_app_and_accounts;
pub mod renderer_cameras_and_maps;
pub mod renderer_counter_strike;
pub mod renderer_database_and_migrations;
pub mod renderer_demos_and_downloads;
pub mod renderer_handlers;
pub mod renderer_matches_and_rounds;
pub mod renderer_players_teams_search_tags;
pub mod renderer_settings_and_video;
pub mod runtime;
pub mod types;

#[cfg(test)]
mod tests;

pub use cli_handlers::{
    dispatch_cli_message, dispatch_probe_message, CliClientMessageName,
};
pub use error::{
    handle_error, throw_error_code_or_message, throw_error_message, CounterStrikeErrorPayload,
    ErrorCode, ErrorReplyPayload, HandlerError, HandlerResult, RuntimeError, WatchDemoErrorPayload,
};
pub use game_handlers::{
    dispatch_game_message, FocusedPlayer, GameClientMessageName, GameVideoSequencePayload,
};
pub use main_handlers::{dispatch_main_message, MainClientMessageName};
pub use renderer_handlers::{dispatch_renderer_message, RendererClientMessageName};
pub use runtime::{AddDemosToAnalysesOptions, HandlerRuntime, InMemoryHandlerRuntime};
pub use types::{
    HandlerContext, IdentifiableClientMessage, ServerPushMessage, ServerPushMessageName,
    ServerReplyEnvelope,
};

/// Client WebSocket channel corresponding to `?process=<channel>` in `server.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClientChannel {
    Cli,
    Probe,
    Game,
    Main,
    Renderer,
}

/// Dispatches an `IdentifiableClientMessage` on the specified client channel and
/// wraps the result into a `ServerReplyEnvelope` (`reply` or `reply-error`),
/// matching `WebSocketServer.dispatchMessageToHandlers` in `server.ts`.
pub fn dispatch_envelope(
    runtime: &mut impl HandlerRuntime,
    channel: ClientChannel,
    message: IdentifiableClientMessage,
    context: Option<&HandlerContext>,
) -> Option<ServerReplyEnvelope> {
    let IdentifiableClientMessage {
        name,
        payload,
        uuid,
    } = message;

    let result = match channel {
        ClientChannel::Cli => dispatch_cli_message(runtime, &name, payload, context),
        ClientChannel::Probe => dispatch_probe_message(runtime, &name, payload),
        ClientChannel::Main => dispatch_main_message(runtime, &name, payload),
        ClientChannel::Renderer => dispatch_renderer_message(runtime, &name, payload),
        ClientChannel::Game => {
            // Game process messages do not expect a reply envelope.
            let _ = dispatch_game_message(runtime, &name, payload);
            return None;
        }
    };

    match result {
        Ok(reply_payload) => Some(ServerReplyEnvelope::Reply {
            payload: reply_payload,
            uuid,
        }),
        Err(HandlerError::UnknownMessage(_)) => None,
        Err(err) => Some(ServerReplyEnvelope::ReplyError {
            payload: err.to_wire_payload(),
            uuid,
        }),
    }
}

/// Exhaustive manifest of all 135 upstream TypeScript handler source files ported by this module.
pub const PORTED_SOURCE_FILES: &[&str] = &[
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-handlers-mapping.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-demo-paths-to-analyses-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-video-to-queue-from-cli-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/ensure-database-connection-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-daemon-status-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-database-connection-settings-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-video-queue-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/shutdown-daemon-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/throw-error-code-or-message.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/watch-demo-from-cli-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-handlers-mapping.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/game-process/add-video-sequence-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/handle-error.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-handlers-mapping.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-counter-strike-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/main-process/start-minimized-mode-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-handlers-mapping.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/add-5eplay-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/delete-5eplay-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/fetch-last-5eplay-matches-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/5eplay/update-current-5eplay-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/abort-current-task-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/bans/fetch-ban-stats-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/add-camera-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/camera-payload.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/delete-camera-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/update-camera-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/capture-player-view-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-counter-strike-running-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/is-cs2-connected-to-server-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/start-counter-strike-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-demo-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-as-suspect-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-highlights-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-lowlights-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/counter-strike/watch-player-rounds-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/connect-database-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/delete-embedded-database-data-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/disconnect-database-connection-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/fetch-postgresql-version-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/get-database-size-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/import-data-from-v2-backup-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/optimize-database-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/database/reset-database-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/add-demos-to-analyses-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/delete-demos-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/export-demo-players-voice-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/fetch-demos-table-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/load-demo-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/remove-demos-from-analyses-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/rename-demo-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-source-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-type-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-download-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-downloads-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-from-share-code-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-downloads-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/fetch-last-valve-matches-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/add-faceit-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/delete-faceit-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/fetch-last-faceit-matches-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/faceit/update-current-faceit-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/filesystem/write-base64-file-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/initialize-application-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/add-map-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/delete-map-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/map-payload.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/reset-maps-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/update-map-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/delete-matches-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-match-chat-messages-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-chat-messages-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-json-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-xlsx-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-2d-viewer-data-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-map-bomb-damage-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-by-checksum-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-duels-matrix-rows-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-flashbang-matrix-rows-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-grenades-throw-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-heatmap-points-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-matches-table-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/generate-match-positions-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-comment-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-match-demo-location-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-team-names-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-type-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/migrations/fetch-migrations-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/navigate-to-demo-or-match-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/export-players-to-xlsx-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-heatmap-points-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-sprays-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-players-table-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/update-player-comment-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/add-renown-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/delete-renown-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/fetch-last-renown-matches-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/renown/update-current-renown-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/round/update-round-comment-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-map-names-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-players-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-ffmpeg-custom-location-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/disable-hlae-custom-location-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-ffmpeg-custom-location-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/enable-hlae-custom-location-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/ffmpeg-version-changed-payload.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/hlae-version-changed-payload.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/settings/reset-tables-state-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/add-ignored-steam-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/delete-ignored-steam-account-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/steam-accounts/update-steam-account-name-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/delete-tag-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/insert-tag-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-checksums-tags-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-players-tags-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-round-tags-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-tag-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-heatmap-points-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-teams-table-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/add-video-to-queue-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/initialize-video-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-ffmpeg-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-hlae-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/install-virtual-dub-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/pause-video-queue-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/remove-videos-from-queue-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/resume-video-queue-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-ffmpeg-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/update-hlae-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/video/watch-video-sequences-handler.ts",
    "rust-candidate/upstream/cs-demo-manager/src/server/handlers/throw-error-message.ts",
];
