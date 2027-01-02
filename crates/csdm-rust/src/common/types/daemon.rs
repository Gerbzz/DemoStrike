// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/daemon.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Daemon {
    pub version: String,
    pub busy: bool,
    /// Number of connected clients (probe sockets excluded). An outdated daemon must not be replaced
    /// while clients are attached to it, even if it has no work in progress.
    pub client_count: u32,
    /// Whether the daemon is a dev build. Dev and production daemons use separate discovery files
    /// (`~/.csdm-dev` vs `~/.csdm`), so a daemon must never assume a daemon of the other flavor is
    /// discoverable by its own spawner.
    pub is_dev: bool,
}
