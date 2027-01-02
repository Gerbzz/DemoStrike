// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/create-daemon-connection.ts

use crate::cli::errors::CliError;
use crate::cli::output::Output;
use crate::cli::web_socket::{CliWebSocketClient, CliWebSocketTransport};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Mirrors `SpawnDaemonOptions` from `csdm/node/daemon/attach-or-spawn-daemon.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpawnDaemonOptions {
    pub server_bundle_path: PathBuf,
    pub exec_path: PathBuf,
    pub run_as_node: bool,
    pub enable_inspector: bool,
}

/// Builds the default `SpawnDaemonOptions` matching `createDaemonConnection()` in TypeScript:
/// `server.js` lives next to the executed CLI entry path (`process.argv[1]`).
pub fn build_spawn_daemon_options(
    cli_entry_path: &Path,
    exec_path: &Path,
    is_dev: bool,
) -> SpawnDaemonOptions {
    let parent = cli_entry_path.parent().unwrap_or_else(|| Path::new("."));
    SpawnDaemonOptions {
        server_bundle_path: parent.join("server.js"),
        exec_path: exec_path.to_path_buf(),
        run_as_node: true,
        enable_inspector: is_dev,
    }
}

/// Connects to the WebSocket server daemon, spawning it first if not running, and retrying
/// once if the daemon exits between the discovery probe and the WebSocket handshake.
pub fn create_daemon_connection<T, AttachFn, ConnectFn>(
    options: &SpawnDaemonOptions,
    output: &mut Output,
    mut attach_or_spawn_daemon: AttachFn,
    mut connect: ConnectFn,
) -> Result<CliWebSocketClient<T>, CliError>
where
    T: CliWebSocketTransport,
    AttachFn: FnMut(&SpawnDaemonOptions, &mut Output) -> Result<u16, CliError>,
    ConnectFn: FnMut(u16) -> Result<CliWebSocketClient<T>, CliError>,
{
    let port = attach_or_spawn_daemon(options, output)?;

    match connect(port) {
        Ok(client) => {
            output.debug(&format!("Connected to the daemon on port {port}"));
            Ok(client)
        }
        Err(_) => {
            output.debug(&format!(
                "Failed to connect to the daemon on port {port}, retrying"
            ));
            // The daemon may exit between the discovery probe and this connection (e.g., idle exit).
            // Retry once: the dead daemon is detected as stale and a fresh one is spawned.
            let new_port = attach_or_spawn_daemon(options, output)?;
            let client = connect(new_port)?;
            output.debug(&format!("Connected to the daemon on port {new_port}"));
            Ok(client)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::output::Verbosity;
    use crate::cli::web_socket::InMemoryTransport;

    #[test]
    fn builds_spawn_options_adjacent_to_cli_entry() {
        let opts = build_spawn_daemon_options(
            Path::new("/app/out/cli.js"),
            Path::new("/usr/bin/node"),
            true,
        );
        assert_eq!(opts.server_bundle_path, PathBuf::from("/app/out/server.js"));
        assert_eq!(opts.exec_path, PathBuf::from("/usr/bin/node"));
        assert!(opts.run_as_node);
        assert!(opts.enable_inspector);
    }

    #[test]
    fn retries_once_if_first_daemon_connection_fails() {
        let opts = build_spawn_daemon_options(
            Path::new("/app/out/cli.js"),
            Path::new("/usr/bin/node"),
            false,
        );
        let mut out = Output::buffered(false, 80);
        out.set_verbosity(Verbosity::Verbose);

        let mut spawn_attempts = 0u16;
        let mut connect_attempts = 0u16;

        let client = create_daemon_connection(
            &opts,
            &mut out,
            |_opts, o| {
                spawn_attempts += 1;
                o.debug("probing daemon");
                Ok(4570 + spawn_attempts)
            },
            |port| {
                connect_attempts += 1;
                if connect_attempts == 1 {
                    Err(CliError::command("ECONNREFUSED"))
                } else {
                    Ok(CliWebSocketClient::from_transport(InMemoryTransport::new(
                        port,
                    )))
                }
            },
        )
        .unwrap();

        assert_eq!(spawn_attempts, 2);
        assert_eq!(connect_attempts, 2);
        assert_eq!(client.url(), "ws://localhost:4572?process=cli");
        let stderr = out.stderr_buffer().unwrap();
        assert!(stderr.contains("Failed to connect to the daemon on port 4571, retrying"));
        assert!(stderr.contains("Connected to the daemon on port 4572"));
    }
}
