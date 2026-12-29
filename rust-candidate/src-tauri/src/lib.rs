pub mod capture_provider;
pub mod capture_queue;
pub mod csdm;
pub mod daily_cs_nades;
pub mod edit_handoff;
pub mod import;
pub mod import_queue;
pub mod library;
mod radar;

use library::{LibrarySnapshot, MatchDetail};

#[tauri::command(async)]
fn list_matches(path: String) -> Result<LibrarySnapshot, String> {
    library::list_matches(&path).map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn get_match_detail(path: String, match_id: i64) -> Result<MatchDetail, String> {
    library::get_match_detail(&path, match_id).map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn get_viewer_round(
    path: String,
    match_id: i64,
    round_number: i64,
) -> Result<library::ViewerRoundMeta, String> {
    library::get_viewer_round(&path, match_id, round_number).map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn get_viewer_frames(
    path: String,
    match_id: i64,
    round_number: i64,
    start_tick: i64,
    end_tick: i64,
) -> Result<library::ViewerFrameChunk, String> {
    library::get_viewer_frames(&path, match_id, round_number, start_tick, end_tick)
        .map_err(|error| error.to_string())
}

#[tauri::command(async)]
fn get_utility_finder(path: String, match_id: i64) -> Result<Vec<library::FinderThrow>, String> {
    library::get_utility_finder(&path, match_id).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::Manager;
            let directory = app.path().app_data_dir()?;
            // Finish migrations before either background worker touches a new library.
            csdm::Store::new(directory.clone())
                .database()
                .map_err(std::io::Error::other)?;
            let queue = std::sync::Arc::new(
                import_queue::ImportQueue::new(&directory).map_err(std::io::Error::other)?,
            );
            queue.start();
            app.manage(queue);
            let capture_queue =
                capture_queue::CaptureQueueState::new(&directory).map_err(std::io::Error::other)?;
            capture_queue
                .recover_on_startup()
                .map_err(std::io::Error::other)?;
            capture_queue.start_radar_worker();
            app.manage(capture_queue);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_matches,
            get_match_detail,
            get_viewer_round,
            get_viewer_frames,
            get_utility_finder,
            edit_handoff::csdm_export_edit_handoff,
            edit_handoff::assemble_and_open_filmstrike,
            edit_handoff::open_in_filmstrike,
            import::csdm_import_demo,
            import::csdm_choose_demo,
            import_queue::csdm_enqueue_demo,
            import_queue::csdm_list_import_jobs,
            import_queue::csdm_cancel_import,
            csdm::csdm_load_settings,
            csdm::csdm_save_settings,
            csdm::csdm_request,
            csdm::csdm_init_application,
            csdm::csdm_fetch_matches_table,
            csdm::csdm_fetch_match_by_checksum,
            csdm::csdm_fetch_2d_viewer_data,
            csdm::csdm_fetch_match_heatmap_points,
            csdm::csdm_fetch_player_heatmap_points,
            csdm::csdm_fetch_team_heatmap_points,
            csdm::csdm_fetch_match_grenades_throw,
            csdm::csdm_fetch_players_table,
            csdm::csdm_fetch_player_stats,
            csdm::csdm_fetch_teams_table,
            csdm::csdm_fetch_team,
            csdm::csdm_resolve_source_match,
            csdm::csdm_list_utility_events,
            csdm::csdm_list_match_utility_events,
            csdm::csdm_get_utility_event_detail,
            csdm::csdm_set_utility_favorite,
            csdm::csdm_list_utility_tags,
            csdm::csdm_tag_utility_event,
            csdm::csdm_untag_utility_event,
            csdm::csdm_list_utility_collections,
            csdm::csdm_create_utility_collection,
            csdm::csdm_delete_utility_collection,
            csdm::csdm_add_to_utility_collection,
            csdm::csdm_remove_from_utility_collection,
            csdm::csdm_queue_utility_for_capture,
            csdm::csdm_list_utility_capture_jobs,
            csdm::csdm_window_action,
            csdm::csdm_choose_library,
            csdm::csdm_choose_file,
            csdm::csdm_choose_save_file,
            csdm::csdm_reveal_path,
            csdm::csdm_path_exists,
            csdm::csdm_get_library_info,
            csdm::csdm_export_dcn_catalog_json,
            csdm::csdm_export_heatmap_png,
            csdm::csdm_list_demo_files,
            csdm::csdm_choose_demo_folder,
            daily_cs_nades::csdm_capture_preflight,
            daily_cs_nades::csdm_locate_filmstrike,
            daily_cs_nades::csdm_export_dcn_handoff,
            radar::csdm_render_radar_pip,
            capture_queue::csdm_enqueue_capture_batch,
            capture_queue::csdm_list_capture_jobs,
            capture_queue::csdm_get_capture_job,
            capture_queue::csdm_pause_capture_job,
            capture_queue::csdm_resume_capture_job,
            capture_queue::csdm_cancel_capture_job,
            capture_queue::csdm_recover_capture_queue,
            capture_queue::csdm_upgrade_legacy_demo,
            capture_queue::csdm_diagnose_controlled_folder_access,
            capture_queue::csdm_fallback_capability_notice
        ])
        .run(tauri::generate_context!())
        .expect("DemoStrike candidate failed to start");
}
