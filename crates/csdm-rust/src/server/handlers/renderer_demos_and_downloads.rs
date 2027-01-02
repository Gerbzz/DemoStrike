// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/add-demos-to-analyses-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/delete-demos-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/export-demo-players-voice-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/fetch-demos-table-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/load-demo-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/remove-demos-from-analyses-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/rename-demo-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-source-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-type-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-download-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-downloads-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-from-share-code-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-downloads-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/fetch-last-valve-matches-handler.ts

use serde::{Deserialize, Serialize};

use super::error::{handle_error, throw_error_message, ErrorCode, HandlerResult, RuntimeError};
use super::runtime::{AddDemosToAnalysesOptions, HandlerRuntime};
use super::types::{
    Demo, DemoSource, DemoType, DemosTableFilter, Download, ExportVoiceMode, LoadDemosProgress,
    ServerPushMessage, ServerPushMessageName,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/add-demos-to-analyses-handler.ts
fn refresh_demo_checksum(runtime: &impl HandlerRuntime, mut demo: Demo) -> Demo {
    if let Ok(checksum) = runtime.get_demo_checksum_from_demo_path(&demo.file_path)
        && checksum != demo.checksum
    {
        demo.checksum = checksum;
    }
    demo
}

pub fn add_demos_to_analyses_handler(
    runtime: &mut impl HandlerRuntime,
    demos: Vec<Demo>,
) -> HandlerResult<()> {
    let refreshed: Vec<Demo> = demos
        .into_iter()
        .map(|demo| refresh_demo_checksum(runtime, demo))
        .collect();

    runtime
        .add_demos_to_analyses(refreshed, AddDemosToAnalysesOptions::default())
        .map_err(|err| handle_error(&err, "Error while adding demos to analyses"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/delete-demos-handler.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteDemosResultPayload {
    pub deleted_demos: Vec<Demo>,
    pub not_deleted_demos: Vec<Demo>,
}

pub fn delete_demos_handler(
    runtime: &mut impl HandlerRuntime,
    demos: Vec<Demo>,
) -> HandlerResult<DeleteDemosResultPayload> {
    let (deleted_demos, not_deleted_demos) = runtime
        .delete_demos(demos)
        .map_err(|err| throw_error_message(&err, "Error while deleting demos"))?;

    Ok(DeleteDemosResultPayload {
        deleted_demos,
        not_deleted_demos,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/export-demo-players-voice-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemoPlayersVoiceProgressPayload {
    pub demo_number: usize,
    pub total_demo_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemoPlayersVoiceErrorPayload {
    pub error_code: ErrorCode,
    pub demo_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemoPlayersVoicePayload {
    pub demo_paths: Vec<String>,
    pub output_path: String,
    pub mode: ExportVoiceMode,
    pub steam_ids: Vec<String>,
}

/// Fatal voice-extraction error codes that abort remaining demos immediately.
pub fn is_fatal_voice_export_error(code: ErrorCode) -> bool {
    matches!(
        code,
        ErrorCode::CounterStrikeExecutableNotFound
            | ErrorCode::CsVoiceExtractorLoadCsgoLibError
            | ErrorCode::CsVoiceExtractorInvalidArgs
            | ErrorCode::UnknownError
    )
}

pub fn export_demo_players_voice_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportDemoPlayersVoicePayload,
) -> HandlerResult<()> {
    let total_demo_count = payload.demo_paths.len();
    for (demo_index, demo_path) in payload.demo_paths.iter().enumerate() {
        runtime.send_push_message(ServerPushMessage::with_payload(
            ServerPushMessageName::ExportDemoPlayersVoiceProgress,
            &ExportDemoPlayersVoiceProgressPayload {
                demo_number: demo_index + 1,
                total_demo_count,
            },
        ));

        let mut stopped_early = false;
        if let Err(err) = runtime.start_csgo_voice_extractor(
            demo_path,
            &payload.output_path,
            payload.mode,
            &payload.steam_ids,
        ) {
            let error_code = err.error_code();
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::ExportDemoPlayersVoiceError,
                &ExportDemoPlayersVoiceErrorPayload {
                    demo_path: demo_path.clone(),
                    error_code,
                },
            ));

            if is_fatal_voice_export_error(error_code) {
                runtime.send_push_message(ServerPushMessage::empty(
                    ServerPushMessageName::ExportDemoPlayersVoiceDone,
                ));
                stopped_early = true;
            }
        }

        if stopped_early {
            break;
        }

        if demo_index + 1 == total_demo_count {
            runtime.send_push_message(ServerPushMessage::empty(
                ServerPushMessageName::ExportDemoPlayersVoiceDone,
            ));
        }
    }

    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/fetch-demos-table-handler.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchDemosTableResponse {
    pub demos: Vec<Demo>,
    pub match_checksums: Vec<String>,
}

pub fn fetch_demos_table_handler(
    runtime: &mut impl HandlerRuntime,
    filter: DemosTableFilter,
) -> HandlerResult<FetchDemosTableResponse> {
    let mut run = || -> Result<FetchDemosTableResponse, RuntimeError> {
        let mut progress_events: Vec<LoadDemosProgress> = Vec::new();
        let demos = runtime.fetch_demos_table(&filter, &mut |progress| {
            progress_events.push(progress);
        })?;
        for progress in progress_events {
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::FetchDemosProgress,
                &progress,
            ));
        }
        let match_checksums = runtime.fetch_match_checksums()?;
        Ok(FetchDemosTableResponse {
            demos,
            match_checksums,
        })
    };

    run().map_err(|err| handle_error(&err, "Error while fetching demos table"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/load-demo-handler.ts
pub fn load_demo_handler(
    runtime: &impl HandlerRuntime,
    demo_path: String,
) -> HandlerResult<Demo> {
    runtime
        .load_demo_by_path(&demo_path)
        .map_err(|err| handle_error(&err, &format!("Error while loading demo {demo_path}")))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/remove-demos-from-analyses-handler.ts
pub fn remove_demos_from_analyses_handler(
    runtime: &mut impl HandlerRuntime,
    checksums: Vec<String>,
) -> HandlerResult<()> {
    runtime.remove_demos_from_analyses(&checksums);
    runtime.send_push_message(ServerPushMessage::with_payload(
        ServerPushMessageName::DemosRemovedFromAnalyses,
        &checksums,
    ));
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/rename-demo-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameDemoPayload {
    pub checksum: String,
    pub name: String,
}

pub fn rename_demo_handler(
    runtime: &mut impl HandlerRuntime,
    payload: RenameDemoPayload,
) -> HandlerResult<()> {
    runtime
        .rename_demo(&payload.checksum, &payload.name)
        .map_err(|err| {
            handle_error(
                &err,
                &format!(
                    "Error while renaming demo with checksum {} to {}",
                    payload.checksum, payload.name
                ),
            )
        })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-source-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemosSourcePayload {
    pub checksums: Vec<String>,
    pub source: DemoSource,
}

pub fn update_demos_source_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateDemosSourcePayload,
) -> HandlerResult<()> {
    runtime
        .update_demos_source(&payload.checksums, payload.source)
        .map_err(|err| handle_error(&err, "Error while updating demos source"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/demo/update-demos-type-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemosTypePayload {
    pub checksums: Vec<String>,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
}

pub fn update_demos_type_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateDemosTypePayload,
) -> HandlerResult<()> {
    runtime
        .update_demos_type(&payload.checksums, payload.demo_type)
        .map_err(|err| handle_error(&err, "Error while updating demos type"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-download-handler.ts
pub fn abort_download_handler(
    runtime: &mut impl HandlerRuntime,
    match_id: String,
) -> HandlerResult<()> {
    runtime.abort_download(&match_id).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while aborting download with match id {match_id}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/abort-downloads-handler.ts
pub fn abort_downloads_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime
        .abort_downloads()
        .map_err(|err| handle_error(&err, "Error while aborting downloads"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-from-share-code-handler.ts
pub fn add_download_from_share_code_handler(
    runtime: &mut impl HandlerRuntime,
    share_code: String,
) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        let download = runtime.build_download_from_share_code(&share_code)?;
        runtime.add_download(download)
    };

    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while adding demo download from share code {share_code}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-download-handler.ts
pub fn add_download_handler(
    runtime: &mut impl HandlerRuntime,
    download: Download,
) -> HandlerResult<()> {
    runtime
        .add_download(download)
        .map_err(|err| handle_error(&err, "Error while adding download"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/add-downloads-handler.ts
pub fn add_downloads_handler(
    runtime: &mut impl HandlerRuntime,
    downloads: Vec<Download>,
) -> HandlerResult<()> {
    runtime
        .add_downloads(downloads)
        .map_err(|err| handle_error(&err, "Error while adding downloads"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/download/fetch-last-valve-matches-handler.ts
pub fn fetch_last_valve_matches_handler(runtime: &mut impl HandlerRuntime) -> HandlerResult<()> {
    runtime.send_push_message(ServerPushMessage::empty(
        ServerPushMessageName::FetchLastValveMatchesStart,
    ));

    let mut detected_steam_ids: Vec<String> = Vec::new();
    match runtime.fetch_last_valve_matches(&mut |steam_id| {
        detected_steam_ids.push(steam_id.to_string());
    }) {
        Ok(matches) => {
            for steam_id in detected_steam_ids {
                runtime.send_push_message(ServerPushMessage::with_payload(
                    ServerPushMessageName::FetchLastValveMatchesSteamIdDetected,
                    &steam_id,
                ));
            }
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::FetchLastValveMatchesSuccess,
                &matches,
            ));
        }
        Err(err) => {
            for steam_id in detected_steam_ids {
                runtime.send_push_message(ServerPushMessage::with_payload(
                    ServerPushMessageName::FetchLastValveMatchesSteamIdDetected,
                    &steam_id,
                ));
            }
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::FetchLastValveMatchesError,
                &err.error_code(),
            ));
        }
    }

    Ok(())
}
