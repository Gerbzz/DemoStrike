//! Process the offline PiP independently of supervised game recording.
use crate::capture_queue::CaptureQueueState;
use crate::daily_cs_nades::tools_root;
use demostrike::capture_queue::CaptureQueueStore;
use demostrike::db::queries;
use demostrike::edit_handoff::{DEFAULT_LINEUP_HOLD_MS, EditPlanOptions, build_edit_plan_v3};
use demostrike::film_assembler::create_unique_assembly_dir;
use demostrike::replay2d::{RadarRenderConfig, RadarRenderReport, render_radar_pip};
use rusqlite::{OptionalExtension, params};
use serde::Deserialize;
use std::path::PathBuf;
use tauri::State;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RadarPayload {
    pub job_id: i64,
    pub event_id: i64,
    pub lineup_hold_ms: Option<i64>,
    pub hold_tick: Option<i64>,
    pub maps_dir: Option<PathBuf>,
}

impl CaptureQueueState {
    pub(crate) fn start_radar_worker(&self) {
        let state = self.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(error) = state.drain_radar() {
                eprintln!("Could not process queued radar clips: {error}");
            }
        });
    }

    pub(crate) fn drain_radar(&self) -> Result<(), String> {
        let store = self.store()?;
        loop {
            // Serialize renders, including explicit retries, without holding a
            // SQLite write lock while FFmpeg or map extraction is running.
            let _guard = self.radar_lock.lock().map_err(|e| e.to_string())?;
            let task = store
                .connect()?
                .query_row(
                    "SELECT r.job_id,r.event_id,r.lineup_hold_ms,r.hold_tick
                 FROM capture_radar_tasks r JOIN capture_jobs j ON j.id=r.job_id
                 WHERE r.status='queued' AND j.status NOT IN ('paused','canceled')
                 ORDER BY r.job_id,r.event_id LIMIT 1",
                    [],
                    |row| {
                        Ok(RadarPayload {
                            job_id: row.get(0)?,
                            event_id: row.get(1)?,
                            lineup_hold_ms: row.get(2)?,
                            hold_tick: row.get(3)?,
                            maps_dir: None,
                        })
                    },
                )
                .optional()
                .map_err(|e| e.to_string())?;
            let Some(task) = task else { return Ok(()) };
            // An individual encoding failure is persisted and must not prevent
            // processing the next throw. Database failures stop the worker.
            let _outcome = self.process_radar(&store, &task, false)?;
        }
    }

    fn process_radar(
        &self,
        store: &CaptureQueueStore,
        task: &RadarPayload,
        retry: bool,
    ) -> Result<Result<RadarRenderReport, String>, String> {
        let conn = store.connect()?;
        let hold = task.lineup_hold_ms.unwrap_or(DEFAULT_LINEUP_HOLD_MS);
        if !(250..=5000).contains(&hold) {
            return Err("Lineup pause must be between 250 and 5000 milliseconds.".into());
        }
        let claimed = conn.execute(
            "UPDATE capture_radar_tasks SET status='rendering',lineup_hold_ms=?3,hold_tick=?4,report=NULL,error=NULL
             WHERE job_id=?1 AND event_id=?2 AND (status='queued' OR (?5 AND status!='rendering'))
               AND job_id IN (SELECT id FROM capture_jobs WHERE status NOT IN ('paused','canceled'))",
            params![task.job_id,task.event_id,hold,task.hold_tick,retry],
        ).map_err(|e| e.to_string())?;
        if claimed == 0 {
            return Ok(Err(format!(
                "Radar for job {}, throw {} is unavailable, paused, canceled or already rendering.",
                task.job_id, task.event_id
            )));
        }
        let result = self.encode_radar(store, task, hold);
        let report = result
            .as_ref()
            .ok()
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| e.to_string())?;
        let status = if result.is_ok() {
            "completed"
        } else {
            "failed"
        };
        conn.execute(
            "UPDATE capture_radar_tasks SET status=?3,report=?4,error=?5 WHERE job_id=?1 AND event_id=?2",
            params![task.job_id,task.event_id,status,report,result.as_ref().err()],
        ).map_err(|e| format!("Cannot save radar result: {e}"))?;
        Ok(result)
    }

    fn encode_radar(
        &self,
        store: &CaptureQueueStore,
        task: &RadarPayload,
        hold_ms: i64,
    ) -> Result<RadarRenderReport, String> {
        let request = store.radar_request(task.job_id, task.event_id)?;
        let job = store.get_job_detail(task.job_id)?.job;
        let mut config = RadarRenderConfig::default();
        let tools = tools_root();
        let ffmpeg = tools.join("ffmpeg/ffmpeg.exe");
        config.ffmpeg_path = ffmpeg.is_file().then_some(ffmpeg);
        if let Some(maps) = &task.maps_dir {
            if !maps.is_dir() {
                return Err(format!(
                    "Radar image directory not found: {}",
                    maps.display()
                ));
            }
            // Custom image directories are read-only. Versioned extraction
            // and cache eviction are restricted to our private cache.
            config.maps_dir = Some(maps.clone());
        } else {
            config.maps_dir = Some(self.default_batch_root.join("radar-cache"));
            let vrf = tools.join("vrf/Source2Viewer-CLI.exe");
            config.vrf_cli = vrf.is_file().then_some(vrf);
        }
        let conn = store.connect()?;
        let matches_source: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM matches m JOIN utility_events e ON e.match_id=m.id
             WHERE e.id=?1 AND m.id=?2 AND lower(m.source_sha256)=?3)",
                params![task.event_id, request.match_id, request.demo_sha256],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if matches_source {
            config.bounces = queries::get_event_detail(&conn, task.event_id)
                .map_err(|e| e.to_string())?
                .bounces;
        }
        let plan = build_edit_plan_v3(
            request,
            hold_ms,
            EditPlanOptions {
                hold_tick: task.hold_tick,
                ..Default::default()
            },
        )?;
        let dir = create_unique_assembly_dir(
            &job.job_root.join("radar"),
            &format!("event-{}", task.event_id),
        )?;
        render_radar_pip(&plan, &config, &dir.join("radar_pip.mp4")).map_err(|e| e.to_string())
    }
}

/// Explicitly retry a failed PiP or render a different lineup pause. Existing
/// media stays intact because every render has a separate output directory.
#[tauri::command]
pub async fn csdm_render_radar_pip(
    state: State<'_, CaptureQueueState>,
    payload: RadarPayload,
) -> Result<RadarRenderReport, String> {
    let queue = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = queue.radar_lock.lock().map_err(|e| e.to_string())?;
        queue.process_radar(&queue.store()?, &payload, true)?
    })
    .await
    .map_err(|e| format!("Radar worker failed: {e}"))?
}
