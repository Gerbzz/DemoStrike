// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/cli-client-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Message names sent from the CLI process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CliClientMessageName {
    #[serde(rename = "get-daemon-status")]
    GetDaemonStatus,
    #[serde(rename = "shutdown-daemon")]
    ShutdownDaemon,
    #[serde(rename = "cli-get-database-connection-settings")]
    GetDatabaseConnectionSettings,
    #[serde(rename = "cli-ensure-database-connection")]
    EnsureDatabaseConnection,
    #[serde(rename = "cli-add-demo-paths-to-analyses")]
    AddDemoPathsToAnalyses,
    #[serde(rename = "cli-add-video-to-queue")]
    AddVideoToQueue,
    #[serde(rename = "cli-pause-video-queue")]
    PauseVideoQueue,
    #[serde(rename = "cli-resume-video-queue")]
    ResumeVideoQueue,
    #[serde(rename = "cli-get-video-queue")]
    GetVideoQueue,
    #[serde(rename = "cli-install-hlae")]
    InstallHlae,
    #[serde(rename = "cli-install-virtual-dub")]
    InstallVirtualDub,
    #[serde(rename = "cli-install-ffmpeg")]
    InstallFfmpeg,
    #[serde(rename = "cli-watch-demo")]
    WatchDemo,
}

impl CliClientMessageName {
    pub const ALL: [CliClientMessageName; 13] = [
        Self::GetDaemonStatus,
        Self::ShutdownDaemon,
        Self::GetDatabaseConnectionSettings,
        Self::EnsureDatabaseConnection,
        Self::AddDemoPathsToAnalyses,
        Self::AddVideoToQueue,
        Self::PauseVideoQueue,
        Self::ResumeVideoQueue,
        Self::GetVideoQueue,
        Self::InstallHlae,
        Self::InstallVirtualDub,
        Self::InstallFfmpeg,
        Self::WatchDemo,
    ];

    /// Subset of CLI messages accepted on short-lived `probe` sockets.
    pub const PROBE_ALLOWED: [CliClientMessageName; 2] = [
        Self::GetDaemonStatus,
        Self::ShutdownDaemon,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetDaemonStatus => "get-daemon-status",
            Self::ShutdownDaemon => "shutdown-daemon",
            Self::GetDatabaseConnectionSettings => "cli-get-database-connection-settings",
            Self::EnsureDatabaseConnection => "cli-ensure-database-connection",
            Self::AddDemoPathsToAnalyses => "cli-add-demo-paths-to-analyses",
            Self::AddVideoToQueue => "cli-add-video-to-queue",
            Self::PauseVideoQueue => "cli-pause-video-queue",
            Self::ResumeVideoQueue => "cli-resume-video-queue",
            Self::GetVideoQueue => "cli-get-video-queue",
            Self::InstallHlae => "cli-install-hlae",
            Self::InstallVirtualDub => "cli-install-virtual-dub",
            Self::InstallFfmpeg => "cli-install-ffmpeg",
            Self::WatchDemo => "cli-watch-demo",
        }
    }
}

impl fmt::Display for CliClientMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for CliClientMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown CliClientMessageName: {s}"))
    }
}
