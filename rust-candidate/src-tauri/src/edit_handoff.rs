use demostrike::capture_queue::CaptureQueueStore;
use demostrike::capture_request::{CaptureRequestOptions, build_capture_request_with_options};
use demostrike::edit_handoff::{
    EditMediaBindings, EditPlanOptions, OfflineEditPlan, SavedEditHandoff, build_edit_plan_v3,
    build_from_library, save_handoff_noclobber,
};
use demostrike::film_assembler::{
    AssembleThrowRequest, AssembledProject, TitleMetadata, assemble_throw_project,
};
use demostrike::filmstrike_locator::{
    FilmStrikeLocatorConfig, launch_filmstrike, locate_editor, locate_filmstrike, sha256_file,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tauri::Manager;

/// Hashes the original demo and checks the selected imported event before
/// writing a local-only plan and a native, media-empty ClipStrike project.
#[tauri::command]
pub async fn csdm_export_edit_handoff(
    app: tauri::AppHandle,
    path: String,
    match_id: i64,
    event_id: i64,
    lineup_hold_ms: i64,
) -> Result<SavedEditHandoff, String> {
    let parent = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("offline-edit-handoffs");
    tauri::async_runtime::spawn_blocking(move || {
        let plan = build_from_library(Path::new(&path), event_id, lineup_hold_ms)?;
        if plan.capture_request.match_id != match_id {
            return Err("selected throw does not belong to this recorded match".into());
        }
        std::fs::create_dir_all(&parent)
            .map_err(|error| format!("cannot create local handoff directory: {error}"))?;
        let source = &plan.capture_request.demo_sha256[..12];
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_millis();
        let destination = parent.join(format!("event-{event_id}-{source}-{now}"));
        save_handoff_noclobber(&plan, &destination)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenRequest {
    pub database_path: Option<String>,
    pub capture_job_id: Option<i64>,
    pub match_id: i64,
    pub event_id: i64,
    pub lineup_hold_ms: i64,
    #[serde(default)]
    pub hold_tick: Option<i64>,
    #[serde(default)]
    pub observed_start_ticks: BTreeMap<String, i64>,
    #[serde(default)]
    pub media_bindings: EditMediaBindings,
    pub lower_third_template: Option<PathBuf>,
    #[serde(default)]
    pub short_title_template: Option<PathBuf>,
    #[serde(default)]
    pub title: TitleMetadata,
    #[serde(default = "default_true")]
    pub build_short: bool,
    #[serde(default)]
    pub run_export: bool,
    #[serde(default = "default_true")]
    pub open_editor: bool,
    #[serde(default)]
    pub output_parent_dir: Option<PathBuf>,
    #[serde(default)]
    pub locator: FilmStrikeLocatorConfig,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenResult {
    pub assembled: AssembledProject,
    pub editor_path: PathBuf,
    pub editor_sha256: String,
    pub cli_path: PathBuf,
    pub cli_sha256: String,
    pub launched_pid: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFilmStrikeResult {
    pub project_path: PathBuf,
    pub editor_path: PathBuf,
    pub editor_sha256: String,
    pub launched_pid: u32,
}

fn bind_recorded_file(
    binding: &mut Option<PathBuf>,
    path: PathBuf,
    recorded_digest: Option<&str>,
) -> Result<(), String> {
    if binding.as_ref().is_some_and(|selected| selected != &path) {
        return Ok(());
    }
    let digest = recorded_digest
        .ok_or_else(|| format!("Missing capture checksum for {}", path.display()))?;
    if !sha256_file(&path)?.eq_ignore_ascii_case(digest) {
        return Err(format!(
            "Captured media changed after recording: {}",
            path.display()
        ));
    }
    *binding = Some(path);
    Ok(())
}

pub(crate) fn assembly_plan(
    db: &Path,
    queue: &CaptureQueueStore,
    request: &AssembleAndOpenRequest,
) -> Result<OfflineEditPlan, String> {
    let mut bindings = request.media_bindings.clone();
    let mut observed = request.observed_start_ticks.clone();
    let mut options = CaptureRequestOptions::default();
    let mut queued = None;
    if let Some(id) = request.capture_job_id {
        let detail = queue.get_job_detail(id)?;
        let capture = queue.radar_request(id, request.event_id)?;
        if capture.match_id != request.match_id || detail.job.demo_sha256 != capture.demo_sha256 {
            return Err("Capture job does not belong to the selected match.".into());
        }
        options = CaptureRequestOptions {
            crosshair_mode: capture.crosshair_mode,
            third_person_preset: capture.third_person_preset,
            effect_tail_secs_override: capture.effect_tail_secs,
        };
        queued = Some(capture);
        if bindings.radar_pip.is_none() {
            let task = detail
                .radar
                .iter()
                .find(|r| r.event_id == request.event_id)
                .ok_or("Missing radar task for selected throw.")?;
            if task.lineup_hold_ms != request.lineup_hold_ms || task.hold_tick != request.hold_tick
            {
                return Err("Render the radar PiP again with the selected lineup pause.".into());
            }
            let report = task.report.as_ref().ok_or_else(|| {
                task.error
                    .clone()
                    .unwrap_or_else(|| format!("Radar PiP is {}.", task.status))
            })?;
            bindings.radar_pip = Some(report.output_path.clone());
        }
        for item in detail
            .items
            .into_iter()
            .filter(|i| i.event_id == request.event_id && i.status.is_finished())
        {
            if let Some(start) = item.observed_start_tick {
                observed.entry(item.camera_role.clone()).or_insert(start);
            }
            let (video, audio) = match item.camera_role.as_str() {
                "player_pov" => (&mut bindings.pov, Some(&mut bindings.pov_wav)),
                "third_person_reference" => (&mut bindings.third, None),
                "projectile" => (&mut bindings.projectile, Some(&mut bindings.projectile_wav)),
                role => return Err(format!("Unknown queued role '{role}'.")),
            };
            bind_recorded_file(video, item.raw_video_path, item.raw_video_sha256.as_deref())?;
            if let Some(audio) = audio {
                bind_recorded_file(audio, item.raw_wav_path, item.raw_wav_sha256.as_deref())?;
            }
        }
    }
    bindings.validate_complete()?;
    let capture = build_capture_request_with_options(db, request.event_id, options)?;
    if capture.match_id != request.match_id {
        return Err("Selected throw does not belong to this recorded match.".into());
    }
    if queued.as_ref().is_some_and(|q| {
        q.demo_sha256 != capture.demo_sha256
            || q.projectile_entity_id != capture.projectile_entity_id
            || q.takes != capture.takes
            || q.player_steamid64 != capture.player_steamid64
    }) {
        return Err("Queued media no longer matches the selected library throw.".into());
    }
    build_edit_plan_v3(
        capture,
        request.lineup_hold_ms,
        EditPlanOptions {
            hold_tick: request.hold_tick,
            observed_start_ticks: observed,
            media_bindings: Some(bindings),
        },
    )
}

/// Assembles a populated `.fcproj` v20 project via staged `filmcraft-cli` scripts
/// in a brand-new unique folder (Trap T-19), verifies both binaries against
/// `build-manifest.json` (Trap T-39), and optionally launches FilmStrike desktop
/// with the `.fcproj` path as a plain positional argument (no `--open`, §6.2).
#[tauri::command]
pub async fn assemble_and_open_filmstrike(
    app: tauri::AppHandle,
    request: AssembleAndOpenRequest,
) -> Result<AssembleAndOpenResult, String> {
    let default_parent = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?
        .join("filmstrike-assemblies");
    let library = crate::csdm::app_store(&app)?;
    let queue = app
        .state::<crate::capture_queue::CaptureQueueState>()
        .inner()
        .clone();
    tauri::async_runtime::spawn_blocking(move || {
        let (_, db, _) = library.open_for_read(request.database_path.as_deref())?;
        let plan = assembly_plan(&db, &queue.store()?, &request)?;
        let located = locate_filmstrike(&request.locator)?;
        let templates = located
            .editor
            .path
            .parent()
            .ok_or("Missing FilmStrike directory.")?
            .join("templates/daily-cs-nades");
        let lower = request
            .lower_third_template
            .unwrap_or_else(|| templates.join("dcn-lower-third.fcgt"));
        let short = request.short_title_template.or_else(|| {
            request
                .build_short
                .then(|| templates.join("dcn-short-title.fcgt"))
        });
        for template in std::iter::once(&lower).chain(short.iter().filter(|_| request.build_short))
        {
            if !template.is_file() {
                return Err(format!(
                    "FilmStrike template not found: {}",
                    template.display()
                ));
            }
        }
        let parent_dir = request.output_parent_dir.unwrap_or(default_parent);
        let assembled = assemble_throw_project(
            &located.cli.path,
            &AssembleThrowRequest {
                plan,
                output_parent_dir: parent_dir,
                lower_third_template: lower,
                short_title_template: short,
                title: request.title,
                build_short: request.build_short,
                run_export: request.run_export,
            },
        )?;
        let launched_pid = if request.open_editor {
            let child = launch_filmstrike(&located.editor, &assembled.project_path)?;
            Some(child.id())
        } else {
            None
        };
        Ok(AssembleAndOpenResult {
            assembled,
            editor_path: located.editor.path,
            editor_sha256: located.editor.sha256,
            cli_path: located.cli.path,
            cli_sha256: located.cli.sha256,
            launched_pid,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Opens an existing `.fcproj` (or `.cstrike`) project in a SHA-256-verified
/// FilmStrike desktop executable using a plain positional path argument.
#[tauri::command]
pub async fn open_in_filmstrike(
    project_path: String,
    locator: Option<FilmStrikeLocatorConfig>,
) -> Result<OpenFilmStrikeResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let config = locator.unwrap_or_default();
        let editor = locate_editor(&config)?;
        let project = PathBuf::from(&project_path);
        let child = launch_filmstrike(&editor, &project)?;
        Ok(OpenFilmStrikeResult {
            project_path: project,
            editor_path: editor.path,
            editor_sha256: editor.sha256,
            launched_pid: child.id(),
        })
    })
    .await
    .map_err(|error| error.to_string())?
}
