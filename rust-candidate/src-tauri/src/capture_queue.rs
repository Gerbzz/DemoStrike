//! Tauri command bridge for the Wave 5A SQLite batch capture queue,
//! Wave 5B opt-in D2 legacy demo upgrade (`cs2-demo-upgrade`), `Cs2GdigrabFallback`,
//! and read-only Windows Controlled Folder Access diagnosis.

use demostrike::capture_queue::{
    BatchEnqueueOptions, BatchRecoveryReport, CaptureJobDetail, CaptureJobRecord,
    CaptureQueueStore, RuntimeTierSelection,
};
use demostrike::capture_request::{
    CaptureRequest, CaptureRequestOptions, CrosshairMode, ThirdPersonPreset,
};
use demostrike::cs2_fallback::{
    CfaDiagnosticReport, FallbackProviderCapabilities, diagnose_controlled_folder_access,
};
use demostrike::demo_upgrade::{
    DemoUpgradeManifest, DemoUpgradeRequest, UPGRADE_TOOL_VERSION_LABEL,
    run_demo_upgrade_with_cancel,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use tauri::State;

#[derive(Clone)]
pub struct CaptureQueueState {
    pub(crate) db_path: PathBuf,
    pub(crate) default_batch_root: PathBuf,
    pub(crate) radar_lock: Arc<Mutex<()>>,
}

impl CaptureQueueState {
    pub fn new(app_data_dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(app_data_dir).map_err(|e| e.to_string())?;
        let db_path = app_data_dir.join("demostrike.sqlite");
        let default_batch_root = app_data_dir.join("capture-batches");
        let store = CaptureQueueStore::open(&db_path)?;
        drop(store);
        Ok(Self {
            db_path,
            default_batch_root,
            radar_lock: Arc::new(Mutex::new(())),
        })
    }

    pub(crate) fn store(&self) -> Result<CaptureQueueStore, String> {
        CaptureQueueStore::open(&self.db_path)
    }

    pub fn recover_on_startup(&self) -> Result<Vec<BatchRecoveryReport>, String> {
        let store = self.store()?;
        store
            .connect()?
            .execute(
                "UPDATE capture_radar_tasks SET status='queued' WHERE status='rendering'",
                [],
            )
            .map_err(|e| e.to_string())?;
        store.reconcile_and_recover_crashed_jobs()
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnqueueCaptureBatchPayload {
    pub library_path: Option<String>,
    #[serde(default)]
    pub event_ids: Vec<i64>,
    #[serde(default)]
    pub requests: Vec<CaptureRequest>,
    pub batch_root: Option<PathBuf>,
    #[serde(default)]
    pub runtime_tier: RuntimeTierSelection,
    pub demo_network_protocol: Option<i32>,
    #[serde(default = "default_true")]
    pub keep_raw_on_crash: bool,
    #[serde(default)]
    pub crosshair_mode: CrosshairMode,
    #[serde(default)]
    pub third_person_preset: ThirdPersonPreset,
    #[serde(default)]
    pub effect_tail_secs_override: Option<f64>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeLegacyDemoPayload {
    pub input_demo: PathBuf,
    pub tool_exe: PathBuf,
    pub user_consented: bool,
    pub output_dir: Option<PathBuf>,
    #[serde(default)]
    pub overwrite_existing: bool,
    pub upgrade_tool_label: Option<String>,
    pub timeout_seconds: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeLegacyDemoResult {
    pub manifest: DemoUpgradeManifest,
    pub manifest_path: PathBuf,
}

#[tauri::command]
pub async fn csdm_enqueue_capture_batch(
    app: tauri::AppHandle,
    state: State<'_, CaptureQueueState>,
    payload: EnqueueCaptureBatchPayload,
) -> Result<Vec<CaptureJobRecord>, String> {
    let library = crate::csdm::app_store(&app)?;
    let queue = state.inner().clone();
    let jobs = tauri::async_runtime::spawn_blocking(move || {
        library.open_for_write(payload.library_path.as_deref())?;
        enqueue_batch(&queue, payload)
    })
    .await
    .map_err(|e| format!("Capture planning failed: {e}"))??;
    state.start_radar_worker();
    Ok(jobs)
}

fn enqueue_batch(
    state: &CaptureQueueState,
    payload: EnqueueCaptureBatchPayload,
) -> Result<Vec<CaptureJobRecord>, String> {
    let store = state.store()?;
    let batch_root = payload
        .batch_root
        .unwrap_or_else(|| state.default_batch_root.clone());
    let options = BatchEnqueueOptions {
        batch_root,
        runtime_tier: payload.runtime_tier,
        demo_network_protocol: payload.demo_network_protocol,
        keep_raw_on_crash: payload.keep_raw_on_crash,
    };
    if !payload.requests.is_empty() {
        if !payload.event_ids.is_empty() {
            return Err("Supply eventIds or requests, not both.".into());
        }
        return store.enqueue_capture_requests(&payload.requests, &options);
    }
    let request_options = CaptureRequestOptions {
        crosshair_mode: payload.crosshair_mode,
        third_person_preset: payload.third_person_preset,
        effect_tail_secs_override: payload.effect_tail_secs_override,
    };
    store.enqueue_event_ids(
        &state.db_path,
        &payload.event_ids,
        request_options,
        &options,
    )
}

#[tauri::command]
pub fn csdm_list_capture_jobs(
    state: State<'_, CaptureQueueState>,
) -> Result<Vec<CaptureJobRecord>, String> {
    state.store()?.list_jobs()
}

#[tauri::command]
pub fn csdm_get_capture_job(
    state: State<'_, CaptureQueueState>,
    job_id: i64,
) -> Result<CaptureJobDetail, String> {
    state.store()?.get_job_detail(job_id)
}

#[tauri::command]
pub fn csdm_pause_capture_job(
    state: State<'_, CaptureQueueState>,
    job_id: i64,
) -> Result<CaptureJobRecord, String> {
    state.store()?.pause_job(job_id)
}

#[tauri::command]
pub fn csdm_resume_capture_job(
    state: State<'_, CaptureQueueState>,
    job_id: i64,
) -> Result<CaptureJobDetail, String> {
    let detail = state.store()?.resume_job(job_id)?;
    state.start_radar_worker();
    Ok(detail)
}

#[tauri::command]
pub fn csdm_cancel_capture_job(
    state: State<'_, CaptureQueueState>,
    job_id: i64,
) -> Result<CaptureJobRecord, String> {
    state.store()?.cancel_job(job_id)
}

#[tauri::command(async)]
pub fn csdm_recover_capture_queue(
    state: State<'_, CaptureQueueState>,
) -> Result<Vec<BatchRecoveryReport>, String> {
    state.store()?.reconcile_and_recover_crashed_jobs()
}

#[tauri::command(async)]
pub fn csdm_upgrade_legacy_demo(
    payload: UpgradeLegacyDemoPayload,
) -> Result<UpgradeLegacyDemoResult, String> {
    let request = DemoUpgradeRequest {
        input_demo: payload.input_demo,
        tool_exe: payload.tool_exe,
        user_consented: payload.user_consented,
        output_dir: payload.output_dir,
        overwrite_existing: payload.overwrite_existing,
        upgrade_tool_label: payload
            .upgrade_tool_label
            .unwrap_or_else(|| UPGRADE_TOOL_VERSION_LABEL.to_string()),
        timeout_seconds: payload.timeout_seconds.unwrap_or(180),
    };
    let cancel = AtomicBool::new(false);
    let (manifest, manifest_path) = run_demo_upgrade_with_cancel(&request, &cancel, |_| {})?;
    Ok(UpgradeLegacyDemoResult {
        manifest,
        manifest_path,
    })
}

#[tauri::command(async)]
pub fn csdm_diagnose_controlled_folder_access(
    protected_paths: Option<Vec<PathBuf>>,
    tool_paths: Option<Vec<PathBuf>>,
    recent_error_text: Option<String>,
) -> Result<CfaDiagnosticReport, String> {
    let paths = protected_paths.unwrap_or_default();
    let tools = tool_paths.unwrap_or_default();
    let path_refs: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    let tool_refs: Vec<&Path> = tools.iter().map(PathBuf::as_path).collect();
    Ok(diagnose_controlled_folder_access(
        &path_refs,
        &tool_refs,
        recent_error_text.as_deref(),
    ))
}

#[tauri::command]
pub fn csdm_fallback_capability_notice() -> FallbackProviderCapabilities {
    FallbackProviderCapabilities::default()
}
