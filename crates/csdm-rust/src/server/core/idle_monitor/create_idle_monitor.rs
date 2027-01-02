// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/idle-monitor/create-idle-monitor.ts

/// Interval between consecutive idle checks (5 seconds).
pub const IDLE_CHECK_INTERVAL_MS: u64 = 5_000;

/// Number of consecutive idle checks before triggering `on_idle` (15 seconds grace period).
/// Also covers the startup window between daemon spawn and its first client connecting.
pub const MAX_CONSECUTIVE_IDLE_CHECKS: u32 = 3;

/// Deterministic idle monitor faithfully porting `createIdleMonitor` from `create-idle-monitor.ts`.
pub struct IdleMonitor {
    is_busy: Box<dyn FnMut() -> bool + Send>,
    on_idle: Box<dyn FnMut() + Send>,
    running: bool,
    consecutive_idle_checks: u32,
    elapsed_ms_since_last_check: u64,
}

impl IdleMonitor {
    pub fn start(&mut self) {
        if self.running {
            return;
        }
        self.running = true;
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.consecutive_idle_checks = 0;
        self.elapsed_ms_since_last_check = 0;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    pub fn consecutive_idle_checks(&self) -> u32 {
        self.consecutive_idle_checks
    }

    /// Executes a single check interval (equivalent to one `setInterval` callback firing).
    pub fn check_once(&mut self) {
        if !self.running {
            return;
        }

        if (self.is_busy)() {
            self.consecutive_idle_checks = 0;
            return;
        }

        self.consecutive_idle_checks += 1;
        if self.consecutive_idle_checks >= MAX_CONSECUTIVE_IDLE_CHECKS {
            (self.on_idle)();
        }
    }

    /// Advances virtual elapsed time by `delta_ms`, triggering one check per `IDLE_CHECK_INTERVAL_MS`.
    pub fn advance_time_ms(&mut self, delta_ms: u64) {
        if !self.running {
            return;
        }
        self.elapsed_ms_since_last_check =
            self.elapsed_ms_since_last_check.saturating_add(delta_ms);

        while self.running && self.elapsed_ms_since_last_check >= IDLE_CHECK_INTERVAL_MS {
            self.elapsed_ms_since_last_check -= IDLE_CHECK_INTERVAL_MS;
            self.check_once();
        }
    }
}

/// Creates a new stopped `IdleMonitor` configured with `is_busy` and `on_idle` callbacks.
pub fn create_idle_monitor<F, G>(is_busy: F, on_idle: G) -> IdleMonitor
where
    F: FnMut() -> bool + Send + 'static,
    G: FnMut() + Send + 'static,
{
    IdleMonitor {
        is_busy: Box::new(is_busy),
        on_idle: Box::new(on_idle),
        running: false,
        consecutive_idle_checks: 0,
        elapsed_ms_since_last_check: 0,
    }
}
