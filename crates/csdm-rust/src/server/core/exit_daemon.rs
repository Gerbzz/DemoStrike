// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/exit-daemon.ts

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::time::Duration;

use super::types::ServerError;

/// Maximum time allowed for graceful daemon shutdown before forcing exit(1) (60s).
/// Stopping the embedded PostgreSQL server alone may take up to 40s (30s fast + 10s immediate).
pub const DAEMON_EXIT_TIMEOUT_MS: u64 = 60_000;

/// Resource-release and process-exit hooks used by `DaemonExiter`.
pub trait DaemonExitHooks: Send + Sync + 'static {
    fn pid(&self) -> u32 {
        std::process::id()
    }
    fn stop_background_tasks(&self);
    fn delete_daemon_info_file(&self, pid: u32) -> Result<(), ServerError>;
    fn close_server(&self) -> Result<(), ServerError>;
    fn destroy_database_connection(&self) -> Result<(), ServerError>;
    fn stop_embedded_postgresql(&self) -> Result<(), ServerError>;
    fn log_error(&self, message: &str);
    fn exit_process(&self, exit_code: i32);
}

#[derive(Default)]
struct ExitCompletion {
    finished_code: Mutex<Option<i32>>,
    condvar: Condvar,
}

impl ExitCompletion {
    fn mark_finished(&self, code: i32) {
        let mut guard = self
            .finished_code
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.is_none() {
            *guard = Some(code);
            self.condvar.notify_all();
        }
    }

    fn wait(&self) -> i32 {
        let mut guard = self
            .finished_code
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        while guard.is_none() {
            guard = self
                .condvar
                .wait(guard)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        guard.unwrap_or(0)
    }
}

/// Coordinates idempotent, ordered, deadline-bounded daemon shutdown.
///
/// Mirrors `exitDaemon` and `isDaemonExiting` in `src/server/exit-daemon.ts`:
/// 1. `stop_background_tasks`
/// 2. `delete_daemon_info_file(pid)` (before slow steps so new clients don't discover a dying daemon)
/// 3. `close_server()` (releases the port immediately)
/// 4. `destroy_database_connection()`
/// 5. `stop_embedded_postgresql()`
/// 6. `exit_process(exit_code)`
pub struct DaemonExiter {
    exiting: AtomicBool,
    timeout_ms: u64,
    completion: Arc<ExitCompletion>,
}

impl Default for DaemonExiter {
    fn default() -> Self {
        Self::new()
    }
}

impl DaemonExiter {
    pub fn new() -> Self {
        Self::with_timeout_ms(DAEMON_EXIT_TIMEOUT_MS)
    }

    pub fn with_timeout_ms(timeout_ms: u64) -> Self {
        Self {
            exiting: AtomicBool::new(false),
            timeout_ms,
            completion: Arc::new(ExitCompletion::default()),
        }
    }

    pub fn is_daemon_exiting(&self) -> bool {
        self.exiting.load(Ordering::SeqCst)
    }

    /// Releases daemon resources in strict order and invokes `exit_process(exit_code)`.
    /// Calling `exit_daemon` again while an exit is already in progress waits for and returns
    /// the pending exit code without executing cleanup steps twice.
    pub fn exit_daemon(&self, hooks: Arc<dyn DaemonExitHooks>, exit_code: i32) -> i32 {
        let already_exiting = self.exiting.swap(true, Ordering::SeqCst);
        if already_exiting {
            return self.completion.wait();
        }

        let timed_out = Arc::new(AtomicBool::new(false));
        let (done_tx, done_rx) = mpsc::channel::<()>();

        let worker_hooks = Arc::clone(&hooks);
        let worker_timed_out = Arc::clone(&timed_out);
        let worker_completion = Arc::clone(&self.completion);

        std::thread::spawn(move || {
            worker_hooks.stop_background_tasks();
            let _ = worker_hooks.delete_daemon_info_file(worker_hooks.pid());

            if let Err(err) = worker_hooks.close_server() {
                worker_hooks
                    .log_error("Error while closing the WebSocket server before exiting");
                worker_hooks.log_error(&err.to_string());
            }

            if let Err(err) = worker_hooks.destroy_database_connection() {
                worker_hooks
                    .log_error("Error while closing the database connection before exiting");
                worker_hooks.log_error(&err.to_string());
            }

            if worker_timed_out.load(Ordering::SeqCst) {
                return;
            }

            if let Err(err) = worker_hooks.stop_embedded_postgresql() {
                worker_hooks.log_error(
                    "Error while stopping the embedded database server before exiting",
                );
                worker_hooks.log_error(&err.to_string());
            }

            if worker_timed_out.load(Ordering::SeqCst) {
                return;
            }

            worker_hooks.exit_process(exit_code);
            worker_completion.mark_finished(exit_code);
            let _ = done_tx.send(());
        });

        match done_rx.recv_timeout(Duration::from_millis(self.timeout_ms)) {
            Ok(()) => self.completion.wait(),
            Err(_) => {
                timed_out.store(true, Ordering::SeqCst);
                hooks.log_error(&format!(
                    "The daemon did not exit within {}ms, forcing the exit",
                    self.timeout_ms
                ));
                hooks.exit_process(1);
                self.completion.mark_finished(1);
                1
            }
        }
    }
}
