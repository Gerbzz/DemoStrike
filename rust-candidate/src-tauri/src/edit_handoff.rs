use demostrike::edit_handoff::{
    EditMediaBindings, EditPlanOptions, SavedEditHandoff, build_from_library,
    build_from_library_v3, save_handoff_noclobber,
};
use demostrike::film_assembler::{
    AssembleThrowRequest, AssembledProject, TitleMetadata, assemble_throw_project,
};
use demostrike::filmstrike_locator::{
    FilmStrikeLocatorConfig, launch_filmstrike, locate_editor, locate_filmstrike,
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
    pub database_path: String,
    pub match_id: i64,
    pub event_id: i64,
    pub lineup_hold_ms: i64,
    #[serde(default)]
    pub hold_tick: Option<i64>,
    #[serde(default)]
    pub observed_start_ticks: BTreeMap<String, i64>,
    pub media_bindings: EditMediaBindings,
    pub lower_third_template: PathBuf,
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
    tauri::async_runtime::spawn_blocking(move || {
        let located = locate_filmstrike(&request.locator)?;
        let plan = build_from_library_v3(
            Path::new(&request.database_path),
            request.event_id,
            request.lineup_hold_ms,
            EditPlanOptions {
                hold_tick: request.hold_tick,
                observed_start_ticks: request.observed_start_ticks,
                media_bindings: Some(request.media_bindings),
            },
        )?;
        if plan.capture_request.match_id != request.match_id {
            return Err("selected throw does not belong to this recorded match".into());
        }
        let parent_dir = request.output_parent_dir.unwrap_or(default_parent);
        let assembled = assemble_throw_project(
            &located.cli.path,
            &AssembleThrowRequest {
                plan,
                output_parent_dir: parent_dir,
                lower_third_template: request.lower_third_template,
                short_title_template: request.short_title_template,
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
