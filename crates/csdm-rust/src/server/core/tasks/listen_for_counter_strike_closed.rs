// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/tasks/listen-for-counter-strike-closed.ts

use super::super::messages::{MainServerMessageName, Message};
use super::super::server::WebSocketServer;
use super::super::types::{Download, ServerError, ServerSettings};

/// Polling interval while Counter-Strike is not running (30 seconds).
pub const CS_CHECK_INTERVAL_MS: u64 = 30_000;

/// Polling interval while Counter-Strike is actively running (5 seconds).
pub const CS_CHECK_INTERVAL_WHILE_RUNNING_MS: u64 = 5_000;

/// Minimum game session duration required before triggering post-match auto-downloads (20 minutes).
pub const CS_MINIMAL_RUNNING_TIME_MS: u64 = 1_200_000;

/// Backend adapter for `CounterStrikeClosedMonitor`.
pub trait CounterStrikeClosedBackend: Send + Sync {
    fn is_counter_strike_running(&self) -> Result<bool, ServerError>;
    fn get_settings(&self) -> Result<ServerSettings, ServerError>;
    fn download_last_valve_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_faceit_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_5eplay_matches(&self) -> Result<Vec<Download>, ServerError>;
    fn download_last_renown_matches(&self) -> Result<Vec<Download>, ServerError>;
}

/// Watches Counter-Strike process transitions and triggers configured background match
/// downloads when the game exits after running longer than `CS_MINIMAL_RUNNING_TIME_MS`.
pub struct CounterStrikeClosedMonitor {
    was_running: bool,
    is_processing_download: bool,
    started_timestamp_ms: u64,
    active: bool,
    current_interval_ms: u64,
}

impl Default for CounterStrikeClosedMonitor {
    fn default() -> Self {
        Self::new()
    }
}

impl CounterStrikeClosedMonitor {
    pub fn new() -> Self {
        Self {
            was_running: false,
            is_processing_download: false,
            started_timestamp_ms: 0,
            active: false,
            current_interval_ms: CS_CHECK_INTERVAL_MS,
        }
    }

    pub fn listen_for_counter_strike_closed(&mut self) {
        self.stop_listening_for_counter_strike_closed();
        self.active = true;
        self.current_interval_ms = CS_CHECK_INTERVAL_MS;
    }

    pub fn stop_listening_for_counter_strike_closed(&mut self) {
        self.active = false;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn current_interval_ms(&self) -> u64 {
        self.current_interval_ms
    }

    /// Executes one polling tick at timestamp `now_ms`.
    pub fn check_if_counter_strike_has_been_closed(
        &mut self,
        now_ms: u64,
        server: &WebSocketServer,
        backend: &dyn CounterStrikeClosedBackend,
    ) -> Result<(), ServerError> {
        if self.is_processing_download {
            return Ok(());
        }

        let is_running = backend.is_counter_strike_running()?;
        let has_been_closed = !is_running && self.was_running;

        if has_been_closed {
            let has_been_running_long_enough =
                now_ms.saturating_sub(self.started_timestamp_ms) > CS_MINIMAL_RUNNING_TIME_MS;

            if has_been_running_long_enough {
                self.is_processing_download = true;
                let settings = backend.get_settings()?;

                if settings.download.download_valve_demos_in_background {
                    let added = backend.download_last_valve_matches()?;
                    if !added.is_empty()
                        && let Ok(msg) = Message::from_typed(
                            MainServerMessageName::DownloadValveDemoStarted,
                            &added.len(),
                        )
                    {
                        server.send_message_to_main_process(&msg);
                    }
                }

                if settings.download.download_faceit_demos_in_background {
                    let added = backend.download_last_faceit_matches()?;
                    if !added.is_empty()
                        && let Ok(msg) = Message::from_typed(
                            MainServerMessageName::DownloadFaceitDemoStarted,
                            &added.len(),
                        )
                    {
                        server.send_message_to_main_process(&msg);
                    }
                }

                if settings.download.download_5eplay_demos_in_background {
                    let added = backend.download_last_5eplay_matches()?;
                    if !added.is_empty()
                        && let Ok(msg) = Message::from_typed(
                            MainServerMessageName::Download5EPlayDemoStarted,
                            &added.len(),
                        )
                    {
                        server.send_message_to_main_process(&msg);
                    }
                }

                if settings.download.download_renown_demos_in_background {
                    let added = backend.download_last_renown_matches()?;
                    if !added.is_empty()
                        && let Ok(msg) = Message::from_typed(
                            MainServerMessageName::DownloadRenownDemosStarted,
                            &added.len(),
                        )
                    {
                        server.send_message_to_main_process(&msg);
                    }
                }
            }
            self.started_timestamp_ms = 0;
        }

        if is_running && self.started_timestamp_ms == 0 {
            self.started_timestamp_ms = now_ms;
        }

        self.was_running = is_running;
        self.is_processing_download = false;
        self.current_interval_ms = if is_running {
            CS_CHECK_INTERVAL_WHILE_RUNNING_MS
        } else {
            CS_CHECK_INTERVAL_MS
        };

        Ok(())
    }
}
