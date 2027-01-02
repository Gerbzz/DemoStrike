// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/exit-daemon.test.ts

use std::sync::{Arc, Condvar, Mutex};

use super::exit_daemon::{DaemonExitHooks, DaemonExiter};
use super::types::ServerError;

#[derive(Default)]
struct MockExitHooks {
    calls: Mutex<Vec<String>>,
    errors: Mutex<Vec<String>>,
    exit_codes: Mutex<Vec<i32>>,
    deleted_pids: Mutex<Vec<u32>>,
    fail_close_server: bool,
    fail_destroy_db: bool,
    fail_stop_embedded_pg: bool,
    block_destroy_db: Option<Arc<(Mutex<bool>, Condvar)>>,
    test_pid: u32,
}

impl MockExitHooks {
    fn new() -> Self {
        Self {
            test_pid: std::process::id(),
            ..Self::default()
        }
    }

    fn record(&self, step: &str) {
        self.calls.lock().unwrap().push(step.to_owned());
    }
}

impl DaemonExitHooks for MockExitHooks {
    fn pid(&self) -> u32 {
        self.test_pid
    }

    fn stop_background_tasks(&self) {
        self.record("stopBackgroundTasks");
    }

    fn delete_daemon_info_file(&self, pid: u32) -> Result<(), ServerError> {
        self.record("deleteDaemonInfoFile");
        self.deleted_pids.lock().unwrap().push(pid);
        Ok(())
    }

    fn close_server(&self) -> Result<(), ServerError> {
        self.record("closeServer");
        if self.fail_close_server {
            return Err(ServerError::Unknown("close failed".to_owned()));
        }
        Ok(())
    }

    fn destroy_database_connection(&self) -> Result<(), ServerError> {
        self.record("destroyDatabaseConnection");
        if let Some(gate) = &self.block_destroy_db {
            let (lock, cvar) = &**gate;
            let mut released = lock.lock().unwrap();
            while !*released {
                released = cvar.wait(released).unwrap();
            }
        }
        if self.fail_destroy_db {
            return Err(ServerError::Unknown("destroy failed".to_owned()));
        }
        Ok(())
    }

    fn stop_embedded_postgresql(&self) -> Result<(), ServerError> {
        self.record("stopEmbeddedPostgreSql");
        if self.fail_stop_embedded_pg {
            return Err(ServerError::Unknown("stop failed".to_owned()));
        }
        Ok(())
    }

    fn log_error(&self, message: &str) {
        self.errors.lock().unwrap().push(message.to_owned());
    }

    fn exit_process(&self, exit_code: i32) {
        self.exit_codes.lock().unwrap().push(exit_code);
    }
}

#[test]
fn releases_daemon_resources_in_order_then_exits_with_given_code() {
    let exiter = DaemonExiter::new();
    let hooks = Arc::new(MockExitHooks::new());
    assert!(!exiter.is_daemon_exiting());

    let code = exiter.exit_daemon(hooks.clone(), 3);
    assert_eq!(code, 3);
    assert!(exiter.is_daemon_exiting());

    let calls = hooks.calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![
            "stopBackgroundTasks",
            "deleteDaemonInfoFile",
            "closeServer",
            "destroyDatabaseConnection",
            "stopEmbeddedPostgreSql",
        ]
    );
    assert_eq!(*hooks.deleted_pids.lock().unwrap(), vec![hooks.test_pid]);
    assert_eq!(*hooks.exit_codes.lock().unwrap(), vec![3]);
}

#[test]
fn returns_pending_exit_when_called_again() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let mut mock = MockExitHooks::new();
    mock.block_destroy_db = Some(Arc::clone(&gate));
    let hooks = Arc::new(mock);

    let exiter = Arc::new(DaemonExiter::with_timeout_ms(5_000));

    let exiter_1 = Arc::clone(&exiter);
    let hooks_1 = Arc::clone(&hooks);
    let t1 = std::thread::spawn(move || exiter_1.exit_daemon(hooks_1, 0));

    // Wait until first exit reaches destroyDatabaseConnection.
    while !hooks
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c == "destroyDatabaseConnection")
    {
        std::thread::yield_now();
    }
    assert!(exiter.is_daemon_exiting());

    let exiter_2 = Arc::clone(&exiter);
    let hooks_2 = Arc::clone(&hooks);
    let t2 = std::thread::spawn(move || exiter_2.exit_daemon(hooks_2, 7));

    // Unblock destroyDatabaseConnection.
    {
        let (lock, cvar) = &*gate;
        *lock.lock().unwrap() = true;
        cvar.notify_all();
    }

    assert_eq!(t1.join().unwrap(), 0);
    assert_eq!(t2.join().unwrap(), 0);

    let calls = hooks.calls.lock().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.as_str() == "deleteDaemonInfoFile")
            .count(),
        1
    );
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.as_str() == "destroyDatabaseConnection")
            .count(),
        1
    );
    assert_eq!(*hooks.exit_codes.lock().unwrap(), vec![0]);
}

#[test]
fn still_exits_when_releasing_resources_fails() {
    let exiter = DaemonExiter::new();
    let mut mock = MockExitHooks::new();
    mock.fail_close_server = true;
    mock.fail_destroy_db = true;
    mock.fail_stop_embedded_pg = true;
    let hooks = Arc::new(mock);

    let code = exiter.exit_daemon(hooks.clone(), 0);
    assert_eq!(code, 0);

    let calls = hooks.calls.lock().unwrap();
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.as_str() == "stopEmbeddedPostgreSql")
            .count(),
        1
    );

    let errors = hooks.errors.lock().unwrap();
    assert!(errors
        .iter()
        .any(|e| e == "Error while closing the WebSocket server before exiting"));
    assert!(errors
        .iter()
        .any(|e| e == "Error while closing the database connection before exiting"));
    assert!(errors
        .iter()
        .any(|e| e == "Error while stopping the embedded database server before exiting"));
    assert_eq!(*hooks.exit_codes.lock().unwrap(), vec![0]);
}

#[test]
fn forces_exit_when_releasing_resources_exceeds_deadline() {
    let gate = Arc::new((Mutex::new(false), Condvar::new()));
    let mut mock = MockExitHooks::new();
    mock.block_destroy_db = Some(Arc::clone(&gate));
    let hooks = Arc::new(mock);

    let exiter = DaemonExiter::with_timeout_ms(50);
    let code = exiter.exit_daemon(hooks.clone(), 0);

    assert_eq!(code, 1);
    assert_eq!(*hooks.exit_codes.lock().unwrap(), vec![1]);

    let calls = hooks.calls.lock().unwrap().clone();
    assert!(calls.iter().any(|c| c == "destroyDatabaseConnection"));
    assert!(!calls.iter().any(|c| c == "stopEmbeddedPostgreSql"));

    let errors = hooks.errors.lock().unwrap().clone();
    assert!(errors
        .iter()
        .any(|e| e.starts_with("The daemon did not exit within 50ms")));

    // Release blocked thread cleanly so test worker exits.
    let (lock, cvar) = &*gate;
    *lock.lock().unwrap() = true;
    cvar.notify_all();
}
