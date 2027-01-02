// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/start-background-tasks.ts

use super::server::WebSocketServer;
use super::tasks::{
    download_last_matches_if_necessary, BannedAccountsChecker, CounterStrikeClosedMonitor,
    StartupDownloadBackend, SteamBanCheckBackend,
};
use super::types::ServerError;

/// Periodic interval for hourly background tasks (3,600,000 ms = 1 hour).
pub const SCHEDULED_TASKS_INTERVAL_MS: u64 = 3_600_000;

/// Coordinates daemon background tasks: CS-closed polling, startup match downloads,
/// and hourly Steam ban checks. Prevents duplicate starts when renderer windows reopen.
#[derive(Default)]
pub struct BackgroundTasksManager {
    started: bool,
    cs_closed_monitor: CounterStrikeClosedMonitor,
    banned_checker: BannedAccountsChecker,
    last_scheduled_run_ms: Option<u64>,
}

impl BackgroundTasksManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_started(&self) -> bool {
        self.started
    }

    pub fn cs_closed_monitor(&self) -> &CounterStrikeClosedMonitor {
        &self.cs_closed_monitor
    }

    pub fn cs_closed_monitor_mut(&mut self) -> &mut CounterStrikeClosedMonitor {
        &mut self.cs_closed_monitor
    }

    pub fn banned_checker(&self) -> &BannedAccountsChecker {
        &self.banned_checker
    }

    /// Starts background tasks once (idempotent until `stop_background_tasks` is called).
    pub fn start_background_tasks(
        &mut self,
        now_ms: u64,
        server: &WebSocketServer,
        startup_downloads: &dyn StartupDownloadBackend,
        ban_backend: &dyn SteamBanCheckBackend,
    ) -> Result<bool, ServerError> {
        if self.started {
            return Ok(false);
        }

        self.started = true;
        self.cs_closed_monitor.listen_for_counter_strike_closed();
        download_last_matches_if_necessary(startup_downloads)?;
        self.banned_checker
            .check_for_new_banned_steam_accounts(server, ban_backend);
        self.last_scheduled_run_ms = Some(now_ms);
        Ok(true)
    }

    /// Executes the hourly scheduled tasks if at least `SCHEDULED_TASKS_INTERVAL_MS` has elapsed.
    pub fn tick_scheduled_tasks(
        &mut self,
        now_ms: u64,
        server: &WebSocketServer,
        ban_backend: &dyn SteamBanCheckBackend,
    ) -> bool {
        if !self.started {
            return false;
        }
        let should_run = match self.last_scheduled_run_ms {
            Some(prev) => now_ms.saturating_sub(prev) >= SCHEDULED_TASKS_INTERVAL_MS,
            None => true,
        };
        if !should_run {
            return false;
        }
        self.banned_checker
            .check_for_new_banned_steam_accounts(server, ban_backend);
        self.last_scheduled_run_ms = Some(now_ms);
        true
    }

    /// Stops all scheduled background tasks and resets state so they can be started again later.
    pub fn stop_background_tasks(&mut self) {
        self.cs_closed_monitor
            .stop_listening_for_counter_strike_closed();
        self.started = false;
        self.last_scheduled_run_ms = None;
    }
}
