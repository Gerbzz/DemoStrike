// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/idle-monitor.ts

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use super::create_idle_monitor::{create_idle_monitor, IdleMonitor};
use super::super::analyses_listener::AnalysesListener;
use super::super::download_queue::DownloadDemoQueue;
use super::super::ensure_database_connection::DatabaseConnectionCoordinator;
use super::super::server::WebSocketServer;
use super::super::video_queue::VideoQueue;

/// Returns `true` if any daemon subsystem currently has work in progress, regardless of connected clients.
/// A pending database connection counts because it may be starting the embedded server or running migrations.
pub fn has_work_in_progress(
    analyses_in_progress: bool,
    video_queue_busy: bool,
    has_downloads: bool,
    database_connection_pending: bool,
) -> bool {
    analyses_in_progress
        || video_queue_busy
        || has_downloads
        || database_connection_pending
}

/// Convenience helper evaluating `has_work_in_progress` directly from live daemon subsystems.
pub fn has_daemon_work_in_progress(
    analyses: &AnalysesListener,
    videos: &VideoQueue,
    downloads: &DownloadDemoQueue,
    db_coordinator: &DatabaseConnectionCoordinator,
) -> bool {
    has_work_in_progress(
        analyses.has_analyses_in_progress(),
        videos.is_busy(),
        downloads.has_downloads(),
        db_coordinator.is_database_connection_pending(),
    )
}

/// Creates and starts an `IdleMonitor` that considers the daemon busy whenever at least one
/// non-probe client is connected OR `has_work()` returns `true`.
/// Once idle, triggers `on_idle_exit` at most once (matching `monitor.stop(); await exitDaemon();`).
pub fn start_idle_monitor<W, E>(
    server: Arc<WebSocketServer>,
    mut has_work: W,
    mut on_idle_exit: E,
) -> IdleMonitor
where
    W: FnMut() -> bool + Send + 'static,
    E: FnMut() + Send + 'static,
{
    let already_triggered = Arc::new(AtomicBool::new(false));
    let triggered_for_busy = Arc::clone(&already_triggered);
    let triggered_for_idle = Arc::clone(&already_triggered);

    let mut monitor = create_idle_monitor(
        move || {
            if triggered_for_busy.load(Ordering::SeqCst) {
                return true;
            }
            server.get_client_count() > 0 || has_work()
        },
        move || {
            if !triggered_for_idle.swap(true, Ordering::SeqCst) {
                on_idle_exit();
            }
        },
    );
    monitor.start();
    monitor
}
