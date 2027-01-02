// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/database-mode.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DatabaseMode {
    /// PostgreSQL server bundled with the app, started and stopped by the daemon.
    #[serde(rename = "embedded")]
    Embedded,
    /// PostgreSQL server installed and managed by the user, possibly on a remote machine.
    #[serde(rename = "external")]
    External,
}
