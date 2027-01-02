// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/daemon/attach-or-spawn-daemon.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/daemon/attach-or-spawn-daemon.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/daemon/daemon-info-file.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/daemon/daemon-info-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/daemon/probe-daemon.ts

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Port on which the WebSocket server (daemon) process inspector listens in development.
pub const SERVER_INSPECTOR_PORT: u16 = 9229;

/// Discovery file name stored under the application folder.
pub const DAEMON_INFO_FILE_NAME: &str = "daemon.json";

/// Probe timeout in milliseconds (`probe-daemon.ts`).
pub const PROBE_TIMEOUT_MS: u64 = 2_000;

/// Maximum wait time for an outdated daemon to exit after accepting shutdown (`attach-or-spawn-daemon.ts`).
pub const DAEMON_SHUTDOWN_TIMEOUT_MS: u64 = 40_000;

/// Default wait time for a newly spawned daemon to become discoverable and healthy.
pub const DAEMON_SPAWN_TIMEOUT_MS: u64 = 10_000;

/// Extended wait time when `CSDM_DAEMON_INSPECT_WAIT` is enabled.
pub const DAEMON_SPAWN_INSPECT_WAIT_TIMEOUT_MS: u64 = 60_000;

/// Polling interval while waiting for daemon shutdown or startup.
pub const DAEMON_POLL_INTERVAL_MS: u64 = 250;

/// Message names used by `probe-daemon.ts`.
pub const CLI_MSG_GET_DAEMON_STATUS: &str = "get-daemon-status";
pub const CLI_MSG_SHUTDOWN_DAEMON: &str = "shutdown-daemon";
pub const SERVER_MSG_REPLY: &str = "reply";

/// Discovery payload stored in `daemon.json` (`node/daemon/daemon-info-file.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonInfo {
    pub port: u16,
    pub pid: u32,
    pub version: String,
}

/// Live daemon status returned by `probeDaemon` (`common/types/daemon.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DaemonStatus {
    pub version: String,
    pub busy: bool,
    pub client_count: u32,
    pub is_dev: bool,
}

/// Options for spawning or attaching to the CSDM daemon (`node/daemon/attach-or-spawn-daemon.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnDaemonOptions {
    pub server_bundle_path: String,
    pub exec_path: String,
    pub run_as_node: bool,
    #[serde(default)]
    pub enable_inspector: bool,
    #[serde(default)]
    pub inspect_wait: bool,
}

impl SpawnDaemonOptions {
    /// Builds the exact child process arguments matching `spawnDetachedDaemon`.
    pub fn build_spawn_args(&self) -> Vec<String> {
        let mut args = vec![self.server_bundle_path.clone()];
        if self.enable_inspector {
            let inspect_flag = if self.inspect_wait {
                format!("--inspect-wait={SERVER_INSPECTOR_PORT}")
            } else {
                format!("--inspect={SERVER_INSPECTOR_PORT}")
            };
            args.insert(0, "--experimental-network-inspection".to_string());
            args.insert(0, inspect_flag);
        }
        args
    }

    /// Returns extra environment variables required when spawning the detached daemon.
    pub fn extra_env(&self) -> Vec<(&'static str, &'static str)> {
        if self.run_as_node {
            vec![("ELECTRON_RUN_AS_NODE", "1")]
        } else {
            Vec::new()
        }
    }

    /// Timeout in ms for `waitForDaemonReady`.
    pub const fn spawn_timeout_ms(&self) -> u64 {
        if self.inspect_wait {
            DAEMON_SPAWN_INSPECT_WAIT_TIMEOUT_MS
        } else {
            DAEMON_SPAWN_TIMEOUT_MS
        }
    }
}

/// Errors returned during daemon attach / spawn orchestration.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DaemonError {
    #[error(
        "The daemon running version {version} (pid {pid}) is still alive {timeout_secs}s after accepting to exit, see the log file {log_file_path} for details"
    )]
    OutdatedDaemonStillAlive {
        version: String,
        pid: u32,
        timeout_secs: u64,
        log_file_path: String,
    },

    #[error(
        "The daemon didn't start within {timeout_secs}s (no discovery file at {discovery_file_path}), see the log file {log_file_path} for details"
    )]
    StartTimeout {
        timeout_secs: u64,
        discovery_file_path: String,
        log_file_path: String,
    },
}

/// Returns `<appFolderPath>/daemon.json`.
pub fn get_daemon_info_file_path(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join(DAEMON_INFO_FILE_NAME)
}

/// Parses `daemon.json` strictly requiring numeric `port`, numeric `pid`, and string `version`
/// (`node/daemon/daemon-info-file.ts`).
pub fn parse_daemon_info(content: &str) -> Option<DaemonInfo> {
    let value: Value = serde_json::from_str(content).ok()?;
    let obj = value.as_object()?;
    let port_u64 = obj.get("port")?.as_u64()?;
    let pid_u64 = obj.get("pid")?.as_u64()?;
    let version = obj.get("version")?.as_str()?.to_string();
    let port = u16::try_from(port_u64).ok()?;
    let pid = u32::try_from(pid_u64).ok()?;
    Some(DaemonInfo { port, pid, version })
}

/// Atomically writes `daemon.json` via a `<file>.<pid>.tmp` temporary file + rename
/// so concurrent readers never observe partial writes.
pub fn write_daemon_info_file(app_folder_path: &Path, info: &DaemonInfo) -> io::Result<()> {
    fs::create_dir_all(app_folder_path)?;
    let file_path = get_daemon_info_file_path(app_folder_path);
    let temp_path = PathBuf::from(format!("{}.{}.tmp", file_path.display(), std::process::id()));
    let json = serde_json::to_string(info)
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    fs::write(&temp_path, json)?;
    fs::rename(&temp_path, &file_path)?;
    Ok(())
}

/// Reads and parses `daemon.json`, returning `None` if missing, unreadable, or malformed.
pub fn read_daemon_info_file(app_folder_path: &Path) -> Option<DaemonInfo> {
    let content = fs::read_to_string(get_daemon_info_file_path(app_folder_path)).ok()?;
    parse_daemon_info(&content)
}

/// Deletes `daemon.json` only if it does not belong to a different PID (`owner_pid`).
/// Silently succeeds when the file does not exist.
pub fn delete_daemon_info_file(app_folder_path: &Path, owner_pid: u32) -> io::Result<bool> {
    if let Some(info) = read_daemon_info_file(app_folder_path)
        && info.pid != owner_pid
    {
        return Ok(false);
    }

    let path = get_daemon_info_file_path(app_folder_path);
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err),
    }
}

/// Probe request envelope sent over WebSocket (`node/daemon/probe-daemon.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonProbeRequest {
    pub name: String,
    pub uuid: String,
}

/// Probe reply envelope returned by the daemon server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonProbeReply<T> {
    pub name: String,
    pub payload: T,
    pub uuid: String,
}

/// Builds the WebSocket URL for probing a CSDM daemon (`ws://localhost:<port>?process=probe`).
pub fn build_probe_ws_url(port: u16) -> String {
    format!("ws://localhost:{port}?process=probe")
}

/// Builds the JSON payload for `get-daemon-status` or `shutdown-daemon`.
pub fn build_probe_message(message_name: &str, uuid: impl Into<String>) -> DaemonProbeRequest {
    DaemonProbeRequest {
        name: message_name.to_string(),
        uuid: uuid.into(),
    }
}

/// Parses a WebSocket text frame and returns the payload when `uuid` matches and `name == "reply"`.
pub fn parse_probe_reply<T: for<'de> Deserialize<'de>>(raw: &str, expected_uuid: &str) -> Option<T> {
    let reply: DaemonProbeReply<T> = serde_json::from_str(raw).ok()?;
    if reply.uuid == expected_uuid && reply.name == SERVER_MSG_REPLY {
        Some(reply.payload)
    } else {
        None
    }
}

/// Abstract runtime interface allowing `attach_or_spawn_daemon` to run deterministically
/// in both production and unit tests without external sockets or spawned OS processes.
pub trait DaemonLifecycleRuntime {
    fn discovery_file_path(&self) -> String;
    fn log_file_path(&self) -> String;
    fn now_ms(&self) -> u64;
    fn sleep_ms(&mut self, duration_ms: u64);
    fn read_daemon_info(&mut self) -> Option<DaemonInfo>;
    fn delete_daemon_info(&mut self, owner_pid: u32);
    fn is_process_alive(&mut self, pid: u32) -> bool;
    fn probe_daemon(&mut self, port: u16) -> Option<DaemonStatus>;
    fn ask_daemon_to_shutdown(&mut self, port: u16) -> bool;
    fn spawn_detached_daemon(&mut self, options: &SpawnDaemonOptions);
    fn on_step(&mut self, _message: &str) {}
}

/// Ported from `tryAttachToRunningDaemon` in `node/daemon/attach-or-spawn-daemon.ts`.
fn try_attach_to_running_daemon<R: DaemonLifecycleRuntime>(
    app_version: &str,
    runtime: &mut R,
) -> Result<Option<u16>, DaemonError> {
    let Some(info) = runtime.read_daemon_info() else {
        let path = runtime.discovery_file_path();
        runtime.on_step(&format!(
            "No running daemon found, the discovery file {path} does not exist"
        ));
        return Ok(None);
    };

    if !runtime.is_process_alive(info.pid) {
        runtime.on_step(&format!(
            "The daemon process {} from the discovery file is not running anymore",
            info.pid
        ));
        runtime.delete_daemon_info(info.pid);
        return Ok(None);
    }

    let Some(status) = runtime.probe_daemon(info.port) else {
        runtime.on_step(&format!(
            "The daemon process {} did not answer on port {}",
            info.pid, info.port
        ));
        runtime.delete_daemon_info(info.pid);
        return Ok(None);
    };

    runtime.on_step(&format!(
        "Found the daemon process {} running version {} on port {} with {} connected clients",
        info.pid, status.version, info.port, status.client_count
    ));

    if status.version != app_version && !status.busy && status.client_count == 0 {
        runtime.on_step(&format!(
            "Asking the daemon running version {} to exit, this CLI runs version {}",
            status.version, app_version
        ));
        let is_exiting = runtime.ask_daemon_to_shutdown(info.port);
        if is_exiting {
            let start_time = runtime.now_ms();
            while runtime.is_process_alive(info.pid)
                && runtime.now_ms().saturating_sub(start_time) < DAEMON_SHUTDOWN_TIMEOUT_MS
            {
                runtime.sleep_ms(DAEMON_POLL_INTERVAL_MS);
            }
            if !runtime.is_process_alive(info.pid) {
                return Ok(None);
            }
            return Err(DaemonError::OutdatedDaemonStillAlive {
                version: status.version,
                pid: info.pid,
                timeout_secs: DAEMON_SHUTDOWN_TIMEOUT_MS / 1000,
                log_file_path: runtime.log_file_path(),
            });
        }
    }

    Ok(Some(info.port))
}

/// Ported from `waitForDaemonReady` in `node/daemon/attach-or-spawn-daemon.ts`.
fn wait_for_daemon_ready<R: DaemonLifecycleRuntime>(
    options: &SpawnDaemonOptions,
    runtime: &mut R,
) -> Result<u16, DaemonError> {
    let start_time = runtime.now_ms();
    let spawn_timeout_ms = options.spawn_timeout_ms();

    while runtime.now_ms().saturating_sub(start_time) < spawn_timeout_ms {
        if let Some(info) = runtime.read_daemon_info()
            && runtime.probe_daemon(info.port).is_some()
        {
            let elapsed = runtime.now_ms().saturating_sub(start_time);
            runtime.on_step(&format!(
                "The daemon process {} is ready on port {} after {}ms",
                info.pid, info.port, elapsed
            ));
            return Ok(info.port);
        }

        runtime.sleep_ms(DAEMON_POLL_INTERVAL_MS);
    }

    Err(DaemonError::StartTimeout {
        timeout_secs: spawn_timeout_ms / 1000,
        discovery_file_path: runtime.discovery_file_path(),
        log_file_path: runtime.log_file_path(),
    })
}

/// Ported from `attachOrSpawnDaemon` in `node/daemon/attach-or-spawn-daemon.ts`.
pub fn attach_or_spawn_daemon<R: DaemonLifecycleRuntime>(
    options: &SpawnDaemonOptions,
    app_version: &str,
    runtime: &mut R,
) -> Result<u16, DaemonError> {
    if let Some(port) = try_attach_to_running_daemon(app_version, runtime)? {
        return Ok(port);
    }

    runtime.on_step(&format!(
        "Spawning a daemon with {} {}",
        options.exec_path, options.server_bundle_path
    ));
    runtime.spawn_detached_daemon(options);

    wait_for_daemon_ready(options, runtime)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    const APP_VERSION: &str = "3.21.1";

    fn default_options() -> SpawnDaemonOptions {
        SpawnDaemonOptions {
            server_bundle_path: "/app/server.js".to_string(),
            exec_path: "/app/electron".to_string(),
            run_as_node: true,
            enable_inspector: false,
            inspect_wait: false,
        }
    }

    fn healthy_status() -> DaemonStatus {
        DaemonStatus {
            version: APP_VERSION.to_string(),
            busy: false,
            client_count: 0,
            is_dev: false,
        }
    }

    struct MockRuntime {
        now: u64,
        info_reads: VecDeque<Option<DaemonInfo>>,
        default_info: Option<DaemonInfo>,
        alive_checks: VecDeque<bool>,
        alive_until_ms: Option<u64>,
        default_alive: bool,
        alive_call_count: usize,
        probe_results: VecDeque<Option<DaemonStatus>>,
        default_probe: Option<DaemonStatus>,
        shutdown_reply: bool,
        shutdown_called_ports: Vec<u16>,
        deleted_pids: Vec<u32>,
        spawned: Vec<SpawnDaemonOptions>,
    }

    impl MockRuntime {
        fn new() -> Self {
            Self {
                now: 0,
                info_reads: VecDeque::new(),
                default_info: None,
                alive_checks: VecDeque::new(),
                alive_until_ms: None,
                default_alive: true,
                alive_call_count: 0,
                probe_results: VecDeque::new(),
                default_probe: None,
                shutdown_reply: false,
                shutdown_called_ports: Vec::new(),
                deleted_pids: Vec::new(),
                spawned: Vec::new(),
            }
        }
    }

    impl DaemonLifecycleRuntime for MockRuntime {
        fn discovery_file_path(&self) -> String {
            "/tmp/daemon.json".to_string()
        }

        fn log_file_path(&self) -> String {
            "/tmp/csdm.log".to_string()
        }

        fn now_ms(&self) -> u64 {
            self.now
        }

        fn sleep_ms(&mut self, duration_ms: u64) {
            self.now += duration_ms;
        }

        fn read_daemon_info(&mut self) -> Option<DaemonInfo> {
            self.info_reads
                .pop_front()
                .unwrap_or_else(|| self.default_info.clone())
        }

        fn delete_daemon_info(&mut self, owner_pid: u32) {
            self.deleted_pids.push(owner_pid);
        }

        fn is_process_alive(&mut self, _pid: u32) -> bool {
            self.alive_call_count += 1;
            if let Some(until) = self.alive_until_ms {
                return self.now < until;
            }
            self.alive_checks.pop_front().unwrap_or(self.default_alive)
        }

        fn probe_daemon(&mut self, _port: u16) -> Option<DaemonStatus> {
            self.probe_results
                .pop_front()
                .unwrap_or_else(|| self.default_probe.clone())
        }

        fn ask_daemon_to_shutdown(&mut self, port: u16) -> bool {
            self.shutdown_called_ports.push(port);
            self.shutdown_reply
        }

        fn spawn_detached_daemon(&mut self, options: &SpawnDaemonOptions) {
            self.spawned.push(options.clone());
        }
    }

    #[test]
    fn parse_daemon_info_valid_and_invalid_cases() {
        assert_eq!(
            parse_daemon_info(r#"{"port":4574,"pid":1234,"version":"1.0.0"}"#),
            Some(DaemonInfo {
                port: 4574,
                pid: 1234,
                version: "1.0.0".to_string()
            })
        );
        assert_eq!(parse_daemon_info("not json"), None);
        assert_eq!(parse_daemon_info(r#"{"port":"4574","pid":1234,"version":"1.0.0"}"#), None);
        assert_eq!(parse_daemon_info(r#"{"pid":1234,"version":"1.0.0"}"#), None);
        assert_eq!(parse_daemon_info(r#"{"port":4574,"pid":1234}"#), None);
        assert_eq!(parse_daemon_info("null"), None);
    }

    #[test]
    fn daemon_info_file_write_read_and_pid_guarded_delete() {
        let dir = std::env::temp_dir().join(format!("csdm-daemon-info-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let info1 = DaemonInfo {
            port: 4574,
            pid: 1234,
            version: "1.0.0".to_string(),
        };
        write_daemon_info_file(&dir, &info1).expect("write");
        assert_eq!(read_daemon_info_file(&dir), Some(info1));
        assert!(delete_daemon_info_file(&dir, 1234).expect("delete"));
        assert_eq!(read_daemon_info_file(&dir), None);

        let info2 = DaemonInfo {
            port: 4575,
            pid: 5678,
            version: "1.0.0".to_string(),
        };
        write_daemon_info_file(&dir, &info2).expect("write");
        assert!(!delete_daemon_info_file(&dir, 1234).expect("keep other owner"));
        assert_eq!(read_daemon_info_file(&dir), Some(info2));

        let _ = fs::remove_dir_all(&dir);
        assert!(!delete_daemon_info_file(&dir, 1234).expect("missing file ok"));
    }

    #[test]
    fn probe_url_and_reply_parsing() {
        assert_eq!(build_probe_ws_url(4574), "ws://localhost:4574?process=probe");
        let req = build_probe_message(CLI_MSG_GET_DAEMON_STATUS, "u-1");
        assert_eq!(req.name, "get-daemon-status");
        assert_eq!(req.uuid, "u-1");

        let reply_json = r#"{"name":"reply","uuid":"u-1","payload":{"version":"3.21.1","busy":false,"clientCount":2,"isDev":false}}"#;
        let parsed: Option<DaemonStatus> = parse_probe_reply(reply_json, "u-1");
        assert_eq!(
            parsed,
            Some(DaemonStatus {
                version: "3.21.1".to_string(),
                busy: false,
                client_count: 2,
                is_dev: false,
            })
        );
        assert_eq!(parse_probe_reply::<DaemonStatus>(reply_json, "wrong-uuid"), None);
    }

    #[test]
    fn attach_to_healthy_running_daemon_without_spawning() {
        let mut rt = MockRuntime::new();
        rt.default_info = Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        });
        rt.default_alive = true;
        rt.default_probe = Some(healthy_status());

        let port = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).expect("attach");
        assert_eq!(port, 4574);
        assert!(rt.spawned.is_empty());
    }

    #[test]
    fn delete_stale_file_and_spawn_when_pid_is_dead() {
        let mut rt = MockRuntime::new();
        rt.info_reads.push_back(Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        }));
        rt.default_info = Some(DaemonInfo {
            port: 4575,
            pid: 5678,
            version: APP_VERSION.to_string(),
        });
        rt.default_alive = false;
        rt.default_probe = Some(healthy_status());

        let port = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).expect("spawn");
        assert_eq!(rt.deleted_pids, vec![1234]);
        assert_eq!(rt.spawned.len(), 1);
        assert_eq!(port, 4575);
    }

    #[test]
    fn delete_stale_file_and_spawn_when_probe_fails() {
        let mut rt = MockRuntime::new();
        rt.info_reads.push_back(Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        }));
        rt.default_info = Some(DaemonInfo {
            port: 4576,
            pid: 5678,
            version: APP_VERSION.to_string(),
        });
        rt.default_alive = true;
        rt.probe_results.push_back(None);
        rt.default_probe = Some(healthy_status());

        let port = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).expect("spawn");
        assert_eq!(rt.deleted_pids, vec![1234]);
        assert_eq!(rt.spawned.len(), 1);
        assert_eq!(port, 4576);
    }

    #[test]
    fn replace_outdated_idle_daemon_waiting_for_exit() {
        let mut rt = MockRuntime::new();
        rt.info_reads.push_back(Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        }));
        rt.default_info = Some(DaemonInfo {
            port: 4579,
            pid: 5678,
            version: APP_VERSION.to_string(),
        });
        rt.alive_until_ms = Some(10_000);
        rt.probe_results.push_back(Some(DaemonStatus {
            version: "0.0.1".to_string(),
            busy: false,
            client_count: 0,
            is_dev: false,
        }));
        rt.default_probe = Some(healthy_status());
        rt.shutdown_reply = true;

        let port = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).expect("replace");
        assert_eq!(rt.shutdown_called_ports, vec![4574]);
        assert_eq!(rt.spawned.len(), 1);
        assert_eq!(port, 4579);
        assert_eq!(rt.now, 10_000);
    }

    #[test]
    fn fail_when_outdated_daemon_stays_alive_past_shutdown_timeout() {
        let mut rt = MockRuntime::new();
        rt.default_info = Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        });
        rt.default_alive = true;
        rt.default_probe = Some(DaemonStatus {
            version: "0.0.1".to_string(),
            busy: false,
            client_count: 0,
            is_dev: false,
        });
        rt.shutdown_reply = true;

        let err = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).unwrap_err();
        assert!(err.to_string().contains("is still alive 40s after accepting to exit"));
        assert!(rt.spawned.is_empty());
    }

    #[test]
    fn attach_when_outdated_daemon_refuses_is_busy_or_has_clients() {
        // Refuses shutdown
        let mut rt = MockRuntime::new();
        rt.default_info = Some(DaemonInfo {
            port: 4574,
            pid: 1234,
            version: APP_VERSION.to_string(),
        });
        rt.default_alive = true;
        rt.default_probe = Some(DaemonStatus {
            version: "0.0.1".to_string(),
            busy: false,
            client_count: 0,
            is_dev: false,
        });
        rt.shutdown_reply = false;
        let port = attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt).expect("attach");
        assert_eq!(port, 4574);
        assert_eq!(rt.shutdown_called_ports, vec![4574]);
        assert_eq!(rt.alive_call_count, 1);
        assert!(rt.spawned.is_empty());

        // Busy daemon
        let mut rt_busy = MockRuntime::new();
        rt_busy.default_info = rt.default_info.clone();
        rt_busy.default_alive = true;
        rt_busy.default_probe = Some(DaemonStatus {
            version: "0.0.1".to_string(),
            busy: true,
            client_count: 0,
            is_dev: false,
        });
        assert_eq!(
            attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt_busy).expect("busy"),
            4574
        );
        assert!(rt_busy.shutdown_called_ports.is_empty());

        // Connected client
        let mut rt_clients = MockRuntime::new();
        rt_clients.default_info = rt.default_info;
        rt_clients.default_alive = true;
        rt_clients.default_probe = Some(DaemonStatus {
            version: "0.0.1".to_string(),
            busy: false,
            client_count: 1,
            is_dev: false,
        });
        assert_eq!(
            attach_or_spawn_daemon(&default_options(), APP_VERSION, &mut rt_clients).expect("clients"),
            4574
        );
        assert!(rt_clients.shutdown_called_ports.is_empty());
    }
}
