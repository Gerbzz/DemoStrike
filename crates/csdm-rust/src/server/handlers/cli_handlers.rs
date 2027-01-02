// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-handlers-mapping.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-demo-paths-to-analyses-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-video-to-queue-from-cli-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/ensure-database-connection-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-daemon-status-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-database-connection-settings-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-video-queue-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/shutdown-daemon-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/watch-demo-from-cli-handler.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{handle_error, throw_error_code_or_message, HandlerError, HandlerResult};
use super::renderer_counter_strike::WatchDemoPayload;
use super::renderer_settings_and_video::{
    install_ffmpeg_handler, install_hlae_handler, install_virtual_dub_handler,
    pause_video_queue_handler, resume_video_queue_handler,
};
use super::runtime::{AddDemosToAnalysesOptions, HandlerRuntime};
use super::types::{
    supported_demo_sources_for_game, AddVideoPayload, Daemon, DatabaseConnectionSettings, Demo,
    DemoSource, DemoType, Game, HandlerContext, ServerPushMessage, ServerPushMessageName, Video,
};

/// Delay before `exitDaemon()` is called after returning `true` to the requester.
pub const SHUTDOWN_EXIT_DELAY_MS: u64 = 100;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-handlers-mapping.ts
/// Message names sent from the CLI process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CliClientMessageName {
    #[serde(rename = "get-daemon-status")]
    GetDaemonStatus,
    #[serde(rename = "shutdown-daemon")]
    ShutdownDaemon,
    #[serde(rename = "cli-get-database-connection-settings")]
    GetDatabaseConnectionSettings,
    #[serde(rename = "cli-ensure-database-connection")]
    EnsureDatabaseConnection,
    #[serde(rename = "cli-add-demo-paths-to-analyses")]
    AddDemoPathsToAnalyses,
    #[serde(rename = "cli-add-video-to-queue")]
    AddVideoToQueue,
    #[serde(rename = "cli-pause-video-queue")]
    PauseVideoQueue,
    #[serde(rename = "cli-resume-video-queue")]
    ResumeVideoQueue,
    #[serde(rename = "cli-get-video-queue")]
    GetVideoQueue,
    #[serde(rename = "cli-install-hlae")]
    InstallHlae,
    #[serde(rename = "cli-install-virtual-dub")]
    InstallVirtualDub,
    #[serde(rename = "cli-install-ffmpeg")]
    InstallFfmpeg,
    #[serde(rename = "cli-watch-demo")]
    WatchDemo,
}

impl CliClientMessageName {
    pub const ALL: &'static [CliClientMessageName] = &[
        Self::GetDaemonStatus,
        Self::ShutdownDaemon,
        Self::GetDatabaseConnectionSettings,
        Self::EnsureDatabaseConnection,
        Self::AddDemoPathsToAnalyses,
        Self::AddVideoToQueue,
        Self::PauseVideoQueue,
        Self::ResumeVideoQueue,
        Self::GetVideoQueue,
        Self::InstallHlae,
        Self::InstallVirtualDub,
        Self::InstallFfmpeg,
        Self::WatchDemo,
    ];

    pub const PROBE_ALLOWED: &'static [CliClientMessageName] =
        &[Self::GetDaemonStatus, Self::ShutdownDaemon];

    pub fn from_wire_name(name: &str) -> Option<Self> {
        match name {
            "get-daemon-status" => Some(Self::GetDaemonStatus),
            "shutdown-daemon" => Some(Self::ShutdownDaemon),
            "cli-get-database-connection-settings" => Some(Self::GetDatabaseConnectionSettings),
            "cli-ensure-database-connection" => Some(Self::EnsureDatabaseConnection),
            "cli-add-demo-paths-to-analyses" => Some(Self::AddDemoPathsToAnalyses),
            "cli-add-video-to-queue" => Some(Self::AddVideoToQueue),
            "cli-pause-video-queue" => Some(Self::PauseVideoQueue),
            "cli-resume-video-queue" => Some(Self::ResumeVideoQueue),
            "cli-get-video-queue" => Some(Self::GetVideoQueue),
            "cli-install-hlae" => Some(Self::InstallHlae),
            "cli-install-virtual-dub" => Some(Self::InstallVirtualDub),
            "cli-install-ffmpeg" => Some(Self::InstallFfmpeg),
            "cli-watch-demo" => Some(Self::WatchDemo),
            _ => None,
        }
    }

    pub const fn as_wire_name(self) -> &'static str {
        match self {
            Self::GetDaemonStatus => "get-daemon-status",
            Self::ShutdownDaemon => "shutdown-daemon",
            Self::GetDatabaseConnectionSettings => "cli-get-database-connection-settings",
            Self::EnsureDatabaseConnection => "cli-ensure-database-connection",
            Self::AddDemoPathsToAnalyses => "cli-add-demo-paths-to-analyses",
            Self::AddVideoToQueue => "cli-add-video-to-queue",
            Self::PauseVideoQueue => "cli-pause-video-queue",
            Self::ResumeVideoQueue => "cli-resume-video-queue",
            Self::GetVideoQueue => "cli-get-video-queue",
            Self::InstallHlae => "cli-install-hlae",
            Self::InstallVirtualDub => "cli-install-virtual-dub",
            Self::InstallFfmpeg => "cli-install-ffmpeg",
            Self::WatchDemo => "cli-watch-demo",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-demo-paths-to-analyses-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddDemoPathsToAnalysesPayload {
    pub demo_paths: Vec<String>,
    pub force: bool,
    pub analyze_positions: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<DemoSource>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedDemoEntry {
    pub checksum: String,
    pub demo_path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnsupportedDemoReason {
    #[serde(rename = "source")]
    Source,
    #[serde(rename = "pov")]
    Pov,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedDemoEntry {
    pub demo_path: String,
    pub source: DemoSource,
    pub reason: UnsupportedDemoReason,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddDemoPathsToAnalysesResult {
    pub added_demos: Vec<AddedDemoEntry>,
    pub skipped_demo_paths: Vec<String>,
    pub unsupported_demos: Vec<UnsupportedDemoEntry>,
}

pub fn add_demo_paths_to_analyses_handler(
    runtime: &mut impl HandlerRuntime,
    payload: AddDemoPathsToAnalysesPayload,
    context: Option<&HandlerContext>,
) -> HandlerResult<AddDemoPathsToAnalysesResult> {
    let run = || -> Result<AddDemoPathsToAnalysesResult, super::error::RuntimeError> {
        runtime.ensure_database_connection()?;
        let checksums = runtime.fetch_match_checksums()?;
        let mut demos: Vec<Demo> = Vec::new();
        let mut added_demos: Vec<AddedDemoEntry> = Vec::new();
        let mut skipped_demo_paths: Vec<String> = Vec::new();
        let mut unsupported_demos: Vec<UnsupportedDemoEntry> = Vec::new();

        for demo_path in payload.demo_paths {
            let mut demo = runtime.get_demo_from_file_path(&demo_path)?;
            if let Some(source) = payload.source {
                demo.source = source;
            }
            if !supported_demo_sources_for_game(demo.game).contains(&demo.source) {
                unsupported_demos.push(UnsupportedDemoEntry {
                    demo_path,
                    source: demo.source,
                    reason: UnsupportedDemoReason::Source,
                });
                continue;
            }
            if demo.demo_type == DemoType::Pov && demo.game != Game::Csgo {
                unsupported_demos.push(UnsupportedDemoEntry {
                    demo_path,
                    source: demo.source,
                    reason: UnsupportedDemoReason::Pov,
                });
                continue;
            }
            if !payload.force && checksums.contains(&demo.checksum) {
                skipped_demo_paths.push(demo_path);
                continue;
            }
            if added_demos.iter().any(|entry| entry.checksum == demo.checksum) {
                continue;
            }
            let checksum = demo.checksum.clone();
            demos.push(demo);
            added_demos.push(AddedDemoEntry {
                checksum,
                demo_path,
            });
        }

        let client_id = context.and_then(|c| c.client_id.clone());
        if let Some(ref cid) = client_id
            && !runtime.is_cli_client_connected(cid)
        {
            return Ok(AddDemoPathsToAnalysesResult {
                added_demos: Vec::new(),
                skipped_demo_paths,
                unsupported_demos,
            });
        }

        let _ = runtime.add_demos_to_analyses(
            demos,
            AddDemosToAnalysesOptions {
                analyze_positions: Some(payload.analyze_positions),
                client_id,
            },
        );

        Ok(AddDemoPathsToAnalysesResult {
            added_demos,
            skipped_demo_paths,
            unsupported_demos,
        })
    };

    run().map_err(|err| handle_error(&err, "Error while adding demo paths to analyses"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/add-video-to-queue-from-cli-handler.ts
pub fn add_video_to_queue_from_cli_handler(
    runtime: &mut impl HandlerRuntime,
    payload: AddVideoPayload,
    context: Option<&HandlerContext>,
) -> HandlerResult<Video> {
    let run = || -> Result<Video, super::error::RuntimeError> {
        runtime.ensure_database_connection()?;
        runtime.assert_video_generation_is_possible(&payload)?;
        runtime.add_video_to_queue(payload, context.and_then(|c| c.client_id.as_deref()))
    };

    run().map_err(|err| handle_error(&err, "Error while adding video to queue from CLI"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/ensure-database-connection-handler.ts
pub fn ensure_database_connection_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime
        .ensure_database_connection()
        .map_err(|err| throw_error_code_or_message(&err, "Error while connecting to the database"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-daemon-status-handler.ts
pub fn get_daemon_status_handler(runtime: &impl HandlerRuntime) -> HandlerResult<Daemon> {
    Ok(Daemon {
        version: runtime.daemon_version(),
        busy: runtime.has_work_in_progress(),
        client_count: runtime.client_count(),
        is_dev: runtime.is_dev(),
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-database-connection-settings-handler.ts
pub fn get_database_connection_settings_handler(
    runtime: &mut impl HandlerRuntime,
) -> HandlerResult<DatabaseConnectionSettings> {
    let mut run = || -> Result<DatabaseConnectionSettings, super::error::RuntimeError> {
        runtime.ensure_database_connection()?;
        runtime.get_database_connection_settings()
    };

    run().map_err(|err| {
        throw_error_code_or_message(
            &err,
            "Error while retrieving the database connection settings",
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/get-video-queue-handler.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoQueueState {
    pub videos: Vec<Video>,
    pub is_paused: bool,
}

pub fn get_video_queue_handler(runtime: &impl HandlerRuntime) -> HandlerResult<VideoQueueState> {
    Ok(VideoQueueState {
        videos: runtime.get_videos(),
        is_paused: runtime.is_video_queue_paused(),
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/shutdown-daemon-handler.ts
pub fn shutdown_daemon_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<bool> {
    if runtime.client_count() > 0 || runtime.has_work_in_progress() {
        return Ok(false);
    }

    runtime
        .delete_daemon_info_file()
        .map_err(|err| throw_error_code_or_message(&err, "Error while deleting daemon info file"))?;
    runtime.schedule_exit_daemon(SHUTDOWN_EXIT_DELAY_MS);
    Ok(true)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/cli-process/watch-demo-from-cli-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoFromCliResult {
    pub has_started_game: bool,
}

pub fn watch_demo_from_cli_handler(
    runtime: &mut impl HandlerRuntime,
    payload: WatchDemoPayload,
) -> HandlerResult<WatchDemoFromCliResult> {
    let mut run = || -> Result<WatchDemoFromCliResult, super::error::RuntimeError> {
        if let Err(err) = runtime.ensure_database_connection() {
            let has_focus = payload
                .focus_steam_id
                .as_deref()
                .is_some_and(|id| !id.is_empty());
            if has_focus {
                return Err(err);
            }
        }

        let mut has_started_game = false;
        let mut started_game_signal = false;
        runtime.watch_demo(&payload, &mut || {
            has_started_game = true;
            started_game_signal = true;
        })?;
        if started_game_signal {
            runtime.send_push_message(ServerPushMessage::empty(
                ServerPushMessageName::StartingCounterStrike,
            ));
        }

        Ok(WatchDemoFromCliResult { has_started_game })
    };

    run().map_err(|err| throw_error_code_or_message(&err, "Error watching demo from CLI"))
}

fn parse_payload<T: for<'de> Deserialize<'de>>(
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<T> {
    let val = payload.unwrap_or(Value::Null);
    serde_json::from_value(val).map_err(|e| HandlerError::InvalidPayload {
        message: name.to_string(),
        details: e.to_string(),
    })
}

fn to_value<T: Serialize>(value: T) -> HandlerResult<Option<Value>> {
    serde_json::to_value(value)
        .map(Some)
        .map_err(|e| HandlerError::Message(e.to_string()))
}

/// Dispatches a CLI WebSocket message according to `cliHandlers`.
pub fn dispatch_cli_message(
    runtime: &mut impl HandlerRuntime,
    name: &str,
    payload: Option<Value>,
    context: Option<&HandlerContext>,
) -> HandlerResult<Option<Value>> {
    let Some(msg) = CliClientMessageName::from_wire_name(name) else {
        return Err(HandlerError::UnknownMessage(name.to_string()));
    };

    match msg {
        CliClientMessageName::GetDaemonStatus => to_value(get_daemon_status_handler(runtime)?),
        CliClientMessageName::ShutdownDaemon => to_value(shutdown_daemon_handler(runtime)?),
        CliClientMessageName::GetDatabaseConnectionSettings => {
            to_value(get_database_connection_settings_handler(runtime)?)
        }
        CliClientMessageName::EnsureDatabaseConnection => {
            ensure_database_connection_handler(runtime)?;
            Ok(None)
        }
        CliClientMessageName::AddDemoPathsToAnalyses => {
            let req: AddDemoPathsToAnalysesPayload = parse_payload(name, payload)?;
            to_value(add_demo_paths_to_analyses_handler(runtime, req, context)?)
        }
        CliClientMessageName::AddVideoToQueue => {
            let req: AddVideoPayload = parse_payload(name, payload)?;
            to_value(add_video_to_queue_from_cli_handler(runtime, req, context)?)
        }
        CliClientMessageName::PauseVideoQueue => {
            pause_video_queue_handler(runtime)?;
            Ok(None)
        }
        CliClientMessageName::ResumeVideoQueue => {
            resume_video_queue_handler(runtime)?;
            Ok(None)
        }
        CliClientMessageName::GetVideoQueue => to_value(get_video_queue_handler(runtime)?),
        CliClientMessageName::InstallHlae => to_value(install_hlae_handler(runtime)?),
        CliClientMessageName::InstallVirtualDub => to_value(install_virtual_dub_handler(runtime)?),
        CliClientMessageName::InstallFfmpeg => to_value(install_ffmpeg_handler(runtime)?),
        CliClientMessageName::WatchDemo => {
            let req: WatchDemoPayload = parse_payload(name, payload)?;
            to_value(watch_demo_from_cli_handler(runtime, req)?)
        }
    }
}

/// Dispatches a short-lived probe socket message (`probeHandlers`: status + shutdown only).
pub fn dispatch_probe_message(
    runtime: &mut impl HandlerRuntime,
    name: &str,
    _payload: Option<Value>,
) -> HandlerResult<Option<Value>> {
    match CliClientMessageName::from_wire_name(name) {
        Some(CliClientMessageName::GetDaemonStatus) => {
            to_value(get_daemon_status_handler(runtime)?)
        }
        Some(CliClientMessageName::ShutdownDaemon) => to_value(shutdown_daemon_handler(runtime)?),
        _ => Err(HandlerError::UnknownMessage(name.to_string())),
    }
}
