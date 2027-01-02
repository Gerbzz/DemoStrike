//! Ported daemon idle monitor module.

pub mod create_idle_monitor;
#[allow(clippy::module_inception)]
pub mod idle_monitor;

#[cfg(test)]
mod create_idle_monitor_test;

pub use create_idle_monitor::{
    create_idle_monitor, IdleMonitor, IDLE_CHECK_INTERVAL_MS, MAX_CONSECUTIVE_IDLE_CHECKS,
};
pub use idle_monitor::{has_daemon_work_in_progress, has_work_in_progress, start_idle_monitor};
