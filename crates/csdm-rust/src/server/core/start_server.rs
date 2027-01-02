// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/start-server.ts

use std::sync::Arc;

use super::exit_daemon::{DaemonExitHooks, DaemonExiter};
use super::install_global_overrides::install_global_overrides;
use super::server::{ListenOutcome, PortBindResult, WebSocketServer};
use super::server_setup::init_server_setup;
use super::types::{DaemonInfo, DaemonStatus, ServerError};

/// OS termination signals handled by the daemon process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaemonSignal {
    SigInt,
    SigTerm,
}

impl DaemonSignal {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SigInt => "SIGINT",
            Self::SigTerm => "SIGTERM",
        }
    }
}

/// Lifecycle callbacks supplied when starting the daemon entry point.
pub trait DaemonStartHooks: Send + Sync {
    fn version(&self) -> &str;
    fn pid(&self) -> u32 {
        std::process::id()
    }
    fn bind_port(&self, port: u16) -> PortBindResult;
    fn probe_daemon(&self, port: u16) -> Option<DaemonStatus>;
    fn write_daemon_info_file(&self, info: &DaemonInfo) -> Result<(), ServerError>;
    fn start_idle_monitor(&self);
    fn exit_process(&self, exit_code: i32);
    fn log_error(&self, message: &str);
}

/// Outcome of `start_server`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartServerOutcome {
    Started(DaemonInfo),
    DuplicateDaemonExited { port: u16 },
    FailedExited,
}

/// Runs the daemon startup sequence from `src/server/start-server.ts`:
/// 1. `init_server_setup()` (`PROCESS_NAME = "server"`)
/// 2. `install_global_overrides(server.is_dev())`
/// 3. `server.listen_with_hooks(...)`
/// 4. `write_daemon_info_file({ port, pid, version })`
/// 5. `start_idle_monitor()`
///
/// On failure, calls `exit_process(1)` so the daemon never lingers as a zombie holding a port
/// without a discovery file.
pub fn start_server(
    server: &WebSocketServer,
    hooks: &dyn DaemonStartHooks,
) -> StartServerOutcome {
    init_server_setup();
    install_global_overrides(server.is_dev());

    let listen_result = server.listen_with_hooks(
        |port| hooks.bind_port(port),
        |port| hooks.probe_daemon(port),
    );

    match listen_result {
        Ok(ListenOutcome::DuplicateDaemonRunning { port }) => {
            hooks.exit_process(0);
            StartServerOutcome::DuplicateDaemonExited { port }
        }
        Ok(ListenOutcome::Listening { port }) => {
            let info = DaemonInfo {
                port,
                pid: hooks.pid(),
                version: hooks.version().to_owned(),
            };
            if let Err(err) = hooks.write_daemon_info_file(&info) {
                hooks.log_error("Error while starting the daemon, exiting");
                hooks.log_error(&err.to_string());
                hooks.exit_process(1);
                return StartServerOutcome::FailedExited;
            }
            hooks.start_idle_monitor();
            StartServerOutcome::Started(info)
        }
        Err(err) => {
            hooks.log_error("Error while starting the daemon, exiting");
            hooks.log_error(&err.to_string());
            hooks.exit_process(1);
            StartServerOutcome::FailedExited
        }
    }
}

/// Handles `SIGINT`/`SIGTERM` matching `shutdown()` in `start-server.ts`:
/// - First signal starts graceful `exiter.exit_daemon(hooks, 0)`.
/// - A second signal while already exiting forces immediate `hooks.exit_process(1)`.
pub fn handle_shutdown_signal(
    signal: DaemonSignal,
    exiter: &DaemonExiter,
    hooks: Arc<dyn DaemonExitHooks>,
) -> i32 {
    if exiter.is_daemon_exiting() {
        hooks.log_error(&format!(
            "{} received while the daemon is already exiting, exiting immediately",
            signal.as_str()
        ));
        hooks.exit_process(1);
        return 1;
    }

    exiter.exit_daemon(hooks, 0)
}
