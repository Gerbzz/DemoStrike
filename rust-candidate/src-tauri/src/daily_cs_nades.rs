//! Desktop entry points for read-only runtime checks and validated site exports.
use crate::csdm::{Store, app_store};
use demostrike::capture_preflight::{
    CapturePreflight, CaptureTools, PreflightOptions, WindowsServiceState, inspect_capture_runtime,
    preflight_capture,
};
use demostrike::capture_queue::{RuntimeTierSelection, resolve_runtime_pair_for_tier};
use demostrike::capture_request::build_capture_request;
use demostrike::dcn_export::{DcnHandoffReceipt, DcnHandoffRequest, export_dcn_handoff};
use demostrike::film_assembler::create_unique_assembly_dir;
use demostrike::filmstrike_locator::{
    FilmStrikeLocatorConfig, LocatedFilmStrike, locate_filmstrike,
};
use demostrike::replay2d::extract_radar;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::Manager;

pub(crate) fn tools_root() -> PathBuf {
    std::env::var_os("DEMOSTRIKE_TOOLS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Dev\DemoStrikeTools"))
}

fn default_tools() -> CaptureTools {
    let root = tools_root();
    let cs2_exe = extract_radar::discover()
        .map(|install| install.exe)
        .unwrap_or_else(|_| {
            PathBuf::from(
                std::env::var_os("ProgramFiles(x86)")
                    .unwrap_or_else(|| r"C:\Program Files (x86)".into()),
            )
            .join("Steam/steamapps/common/Counter-Strike Global Offensive/game/bin/win64/cs2.exe")
        });
    CaptureTools {
        cs2_exe,
        hlae_exe: root.join("hlae/HLAE.exe"),
        ffmpeg_exe: root.join("ffmpeg/ffmpeg.exe"),
        ffprobe_exe: root.join("ffmpeg/ffprobe.exe"),
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PreflightPayload {
    pub tools: Option<CaptureTools>,
    pub event_id: Option<i64>,
    pub library_path: Option<String>,
    pub request_path: Option<PathBuf>,
    #[serde(default)]
    pub runtime_tier: RuntimeTierSelection,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PreflightState {
    Ready,
    Advisory,
    Blocked,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightStatus {
    pub state: PreflightState,
    pub tools: CaptureTools,
    pub target_cs2_patch: String,
    pub target_hlae_version: String,
    #[serde(flatten)]
    pub report: CapturePreflight,
}

fn check_runtime(store: &Store, payload: PreflightPayload) -> Result<PreflightStatus, String> {
    let tools = payload.tools.unwrap_or_else(default_tools);
    let mut report = match (payload.event_id, payload.request_path) {
        (Some(_), Some(_)) => return Err("Select an event or a request file, not both.".into()),
        (None, Some(path)) => preflight_capture(&path, &tools)?,
        (event_id, None) => {
            let request = event_id
                .map(|id| {
                    let (_, db, _) = store.open_for_read(payload.library_path.as_deref())?;
                    build_capture_request(&db, id)
                })
                .transpose()?;
            inspect_capture_runtime(request.as_ref(), &tools, &PreflightOptions::default())?
        }
    };
    let target = resolve_runtime_pair_for_tier(&payload.runtime_tier, report.demo_network_protocol)
        .or_else(|issue| {
            report.issues.push(issue);
            resolve_runtime_pair_for_tier(&payload.runtime_tier, None)
        })?;
    if report
        .hlae_version
        .as_deref()
        .is_some_and(|v| v != target.hlae_version)
        || report
            .cs2_patch_version
            .as_deref()
            .is_some_and(|v| v != target.cs2_patch_version)
    {
        report.issues.push(format!(
            "This queue targets CS2 {} and HLAE {}.",
            target.cs2_patch_version, target.hlae_version
        ));
    }
    if matches!(
        report.faceit_status.service_state,
        WindowsServiceState::Unknown(_)
    ) || matches!(
        report.faceit_status.driver_state,
        WindowsServiceState::Unknown(_)
    ) {
        report
            .warnings
            .push("FACEIT service or driver status could not be verified.".into());
    }
    if report.ffmpeg_version.is_none() && report.tool_paths_present {
        report
            .issues
            .push("FFmpeg version could not be verified.".into());
    }
    let state = if !report.issues.is_empty() {
        PreflightState::Blocked
    } else if !report.warnings.is_empty() || report.demo_requires_supervised_test {
        PreflightState::Advisory
    } else {
        PreflightState::Ready
    };
    Ok(PreflightStatus {
        state,
        tools,
        report,
        target_cs2_patch: target.cs2_patch_version.into(),
        target_hlae_version: target.hlae_version.into(),
    })
}

/// Diagnostic only. No Steam account approval, config changes, CS2 or HLAE launch.
#[tauri::command]
pub async fn csdm_capture_preflight(
    app: tauri::AppHandle,
    payload: Option<PreflightPayload>,
) -> Result<PreflightStatus, String> {
    let store = app_store(&app)?;
    tauri::async_runtime::spawn_blocking(move || check_runtime(&store, payload.unwrap_or_default()))
        .await
        .map_err(|e| format!("Capture preflight failed: {e}"))?
}

#[tauri::command]
pub async fn csdm_locate_filmstrike(
    locator: Option<FilmStrikeLocatorConfig>,
) -> Result<LocatedFilmStrike, String> {
    tauri::async_runtime::spawn_blocking(move || locate_filmstrike(&locator.unwrap_or_default()))
        .await
        .map_err(|e| format!("FilmStrike verification failed: {e}"))?
}

fn export_catalog(
    store: &Store,
    default_parent: &Path,
    mut request: DcnHandoffRequest,
) -> Result<DcnHandoffReceipt, String> {
    if request.matches.is_empty() {
        return Err("Select at least one match to export.".into());
    }
    if request.source_db_path.as_os_str().is_empty() {
        request.source_db_path = store.open_for_read(None)?.1;
    }
    if request.output_dir.as_os_str().is_empty() {
        request.output_dir = create_unique_assembly_dir(default_parent, "catalog")?;
    } else if !request.output_dir.is_absolute() {
        return Err("Choose an absolute output directory for the website catalog.".into());
    } else if request.output_dir.exists()
        && std::fs::read_dir(&request.output_dir)
            .map_err(|e| format!("Cannot inspect catalog directory: {e}"))?
            .next()
            .is_some()
    {
        return Err("Select an empty directory to avoid overwriting an earlier export.".into());
    }
    if let Some(vrf) = &request.vrf_cli_path {
        if !vrf.is_absolute()
            || !vrf.is_file()
            || !vrf
                .file_stem()
                .is_some_and(|s| s.eq_ignore_ascii_case("Source2Viewer-CLI"))
        {
            return Err(
                "Select an installed Source2Viewer-CLI executable for map extraction.".into(),
            );
        }
    }
    export_dcn_handoff(&request).map_err(|e| format!("Daily CS Nades export failed: {e}"))
}

#[tauri::command]
pub async fn csdm_export_dcn_handoff(
    app: tauri::AppHandle,
    request: DcnHandoffRequest,
) -> Result<DcnHandoffReceipt, String> {
    let store = app_store(&app)?;
    let parent = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("dcn-exports");
    tauri::async_runtime::spawn_blocking(move || export_catalog(&store, &parent, request))
        .await
        .map_err(|e| format!("Catalog export worker failed: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture_queue::CaptureQueueState;
    use crate::edit_handoff::{AssembleAndOpenRequest, assembly_plan};
    use demostrike::filmstrike_locator::sha256_file;
    use serde_json::json;
    use std::fs;

    fn queue_throw(dir: &Path) -> (Store, CaptureQueueState, i64) {
        let library = Store::new(dir.to_owned());
        let conn = library.database().unwrap();
        let path = dir.join("round one.dem");
        fs::write(
            &path,
            demostrike::capture_preflight::build_synthetic_cs2_demo_bytes(14202, "de_mirage"),
        )
        .unwrap();
        conn.execute(
            "INSERT INTO matches(id,file_path,file_name,map_name,tick_rate,imported_at,parser_capability,source_sha256)
             VALUES(1001,?1,'round one.dem','de_mirage',64,'2026-12-12','native-full-v3',?2)",
            rusqlite::params![path.to_str(),sha256_file(&path).unwrap()]
        ).unwrap();
        conn.execute_batch(
            "INSERT INTO utility_events(id,match_id,round_number,utility_type,thrower_steamid,thrower_name,
                thrower_team,observer_slot,throw_tick,throw_x,throw_y,throw_z,detonate_tick,detonate_x,
                detonate_y,detonate_z,projectile_entity_id,trajectory)
             VALUES(1000001,1001,1,'flash','76561198000000001','Test','T',2,1000,0,0,0,1064,100,100,50,77,
                '[[1000,0,0,0],[1032,50,50,80],[1064,100,100,50]]');"
        ).unwrap();
        let state = CaptureQueueState::new(dir).unwrap();
        let receipt = library
            .queue_utility_for_capture(vec![1000001], false, None, None, None)
            .unwrap();
        (library, state, receipt.job_id)
    }

    #[test]
    fn preflight_is_honest_without_a_library_or_installed_tools() {
        let temp = tempfile::tempdir().unwrap();
        let store = Store::new(temp.path().to_owned());
        let tools = CaptureTools {
            cs2_exe: temp.path().join("game/bin/win64/cs2.exe"),
            hlae_exe: temp.path().join("HLAE.exe"),
            ffmpeg_exe: temp.path().join("ffmpeg.exe"),
            ffprobe_exe: temp.path().join("ffprobe.exe"),
        };
        let payload = serde_json::from_value(json!({"tools":tools})).unwrap();
        let out = serde_json::to_value(check_runtime(&store, payload).unwrap()).unwrap();
        assert_eq!(out["state"], "blocked");
        assert_eq!(out["targetHlaeVersion"], "2.194.0");
        assert_eq!(out["toolPathsPresent"], false);
        assert!(out["eventId"].is_null() && out["hlaeVersion"].is_null());
        assert!(!temp.path().join("demostrike.sqlite").exists());
        assert!(
            store
                .utility_events(&Default::default(), None)
                .unwrap()
                .is_empty()
        );
        assert!(store.utility_capture_jobs(None).unwrap().is_empty());
        let payload = serde_json::from_value(json!({"tools":tools,"eventId":1000001})).unwrap();
        assert!(
            check_runtime(&store, payload)
                .unwrap_err()
                .contains("1000001")
        );
        let request = serde_json::from_value(json!({"matches":[]})).unwrap();
        assert!(
            export_catalog(&store, temp.path(), request)
                .unwrap_err()
                .contains("at least one")
        );
    }

    #[test]
    fn catalog_preserves_earlier_exports_and_assembly_rejects_replaced_takes() {
        let temp = tempfile::tempdir().unwrap();
        let (library, state, job) = queue_throw(temp.path());
        let previous = temp.path().join("catalog.json");
        fs::write(&previous, b"previous").unwrap();
        let catalog = serde_json::from_value(json!({
            "outputDir":temp.path(),
            "matches":[{"matchId":1001,"teamA":"Alpha","teamB":"Bravo","mapOrder":1}]
        }))
        .unwrap();
        assert!(
            export_catalog(&library, temp.path(), catalog)
                .unwrap_err()
                .contains("empty directory")
        );
        assert_eq!(fs::read(previous).unwrap(), b"previous");
        let queue = state.store().unwrap();
        let detail = queue.get_job_detail(job).unwrap();
        let item = &detail.items[0];
        fs::create_dir_all(item.raw_video_path.parent().unwrap()).unwrap();
        fs::write(&item.raw_video_path, b"replaced").unwrap();
        queue
            .mark_take_captured(
                item.id,
                item.start_tick,
                item.end_tick,
                &"0".repeat(64),
                &"0".repeat(64),
            )
            .unwrap();
        let request = serde_json::from_value(json!({
            "matchId":1001,"eventId":1000001,"captureJobId":job,"lineupHoldMs":1200,
            "openEditor":false,"mediaBindings":{"radarPip":temp.path().join("radar.mp4")}
        }))
        .unwrap();
        assert!(
            assembly_plan(&state.db_path, &queue, &request)
                .unwrap_err()
                .contains("changed after recording")
        );
    }

    #[test]
    fn radar_worker_recovers_an_interrupted_task_and_reports_modified_requests() {
        let temp = tempfile::tempdir().unwrap();
        let (_, state, id) = queue_throw(temp.path());
        let queue = state.store().unwrap();
        queue
            .connect()
            .unwrap()
            .execute("UPDATE capture_radar_tasks SET status='rendering'", [])
            .unwrap();
        state.recover_on_startup().unwrap();
        let detail = queue.get_job_detail(id).unwrap();
        assert_eq!(detail.radar[0].status, "queued");
        fs::write(&detail.items[0].request_json_path, b"changed").unwrap();
        state.drain_radar().unwrap();
        let detail = queue.get_job_detail(id).unwrap();
        assert_eq!(detail.radar[0].status, "failed");
        assert!(
            detail.radar[0]
                .error
                .as_deref()
                .unwrap()
                .contains("changed")
        );
        assert_eq!(detail.job.launch_count, 0);
    }

    #[test]
    #[ignore = "requires staged FilmStrike and DEMOSTRIKE_WORKFLOW_FIXTURE media"]
    fn staged_offline_guide_short_and_validated_catalog() {
        use demostrike::film_assembler::{AssembleThrowRequest, assemble_throw_project};
        let root = PathBuf::from(std::env::var_os("DEMOSTRIKE_WORKFLOW_FIXTURE").unwrap());
        let dir = tempfile::tempdir().unwrap();
        let (library, state, job) = queue_throw(dir.path());
        let queue = state.store().unwrap();
        let status = check_runtime(
            &library,
            PreflightPayload {
                event_id: Some(1000001),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(status.report.demo_network_protocol, Some(14202));
        println!(
            "Read-only runtime check: {:?}, HLAE {:?}, CS2 {:?}, FFmpeg {:?}, issues {:?}, warnings {:?}",
            status.state,
            status.report.hlae_version,
            status.report.cs2_patch_version,
            status.report.ffmpeg_version,
            status.report.issues,
            status.report.warnings
        );
        state.drain_radar().unwrap();
        let detail = queue.get_job_detail(job).unwrap();
        let radar = detail.radar[0].report.as_ref().expect("encoded PiP");
        assert!(radar.output_path.is_file());
        assert_eq!((radar.width, radar.height, radar.fps), (512, 512, 60));
        let media = root.join("media");
        // Exercise the actual raw take layout, including duplicate basenames.
        for item in &detail.items {
            let (video, audio) = match item.camera_role.as_str() {
                "player_pov" => ("pov.mp4", "pov.wav"),
                "third_person_reference" => ("third.mp4", "pov.wav"),
                "projectile" => ("projectile.mp4", "projectile.wav"),
                role => panic!("unexpected role {role}"),
            };
            fs::create_dir_all(item.raw_video_path.parent().unwrap()).unwrap();
            fs::create_dir_all(item.raw_wav_path.parent().unwrap()).unwrap();
            fs::copy(media.join(video), &item.raw_video_path).unwrap();
            fs::copy(media.join(audio), &item.raw_wav_path).unwrap();
            queue
                .mark_take_captured(
                    item.id,
                    item.start_tick,
                    item.end_tick,
                    &sha256_file(&item.raw_video_path).unwrap(),
                    &sha256_file(&item.raw_wav_path).unwrap(),
                )
                .unwrap();
        }
        let request: AssembleAndOpenRequest = serde_json::from_value(json!({
            "matchId":1001,"eventId":1000001,"captureJobId":job,"lineupHoldMs":1200,
            "openEditor":false
        }))
        .unwrap();
        let plan = assembly_plan(&state.db_path, &queue, &request).unwrap();
        assert_eq!(
            plan.total_timeline_frames().unwrap() as u64,
            radar.total_frames
        );
        let located = locate_filmstrike(&request.locator).unwrap();
        let templates = located
            .editor
            .path
            .parent()
            .unwrap()
            .join("templates/daily-cs-nades");
        let assembled = assemble_throw_project(
            &located.cli.path,
            &AssembleThrowRequest {
                plan,
                output_parent_dir: dir.path().join("projects"),
                lower_third_template: templates.join("dcn-lower-third.fcgt"),
                short_title_template: Some(templates.join("dcn-short-title.fcgt")),
                title: Default::default(),
                build_short: true,
                run_export: true,
            },
        )
        .unwrap();
        assert!(assembled.project_path.is_file());
        for (file, width, height) in [
            (assembled.guide_mp4.unwrap(), 1920, 1080),
            (assembled.short_mp4.unwrap(), 1080, 1920),
        ] {
            let probe = std::process::Command::new(&status.tools.ffprobe_exe)
                .args(["-v", "error", "-show_streams", "-of", "json"])
                .arg(&file)
                .output()
                .unwrap();
            assert!(
                probe.status.success(),
                "{}",
                String::from_utf8_lossy(&probe.stderr)
            );
            let info: serde_json::Value = serde_json::from_slice(&probe.stdout).unwrap();
            let streams = info["streams"].as_array().unwrap();
            let video = streams.iter().find(|s| s["codec_type"] == "video").unwrap();
            assert_eq!(video["width"], width);
            assert_eq!(video["height"], height);
            assert_eq!(video["r_frame_rate"], "60/1");
            assert_eq!(video["codec_name"], "h264");
            assert!(
                streams
                    .iter()
                    .any(|s| s["codec_type"] == "audio" && s["codec_name"] == "aac")
            );
        }
        let input = root.join("handoff-input");
        let mut catalog: DcnHandoffRequest =
            serde_json::from_slice(&fs::read(input.join("handoff-config.json")).unwrap()).unwrap();
        let copy = dir.path().join("site.sqlite");
        fs::copy(&catalog.source_db_path, &copy).unwrap();
        catalog.source_db_path = copy;
        catalog.output_dir = dir.path().join("site");
        let receipt = export_catalog(&library, dir.path(), catalog).unwrap();
        assert!(receipt.public_catalog_path.is_file());
        assert!(
            receipt.path_b_baseline_used
                && receipt.appended_events > 0
                && receipt.appended_videos > 0
        );
        assert_eq!(queue.get_job_detail(job).unwrap().job.launch_count, 0);
    }
}
