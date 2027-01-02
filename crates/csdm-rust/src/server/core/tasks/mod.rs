//! Ported background server tasks.

pub mod check_for_new_banned_steam_accounts;
pub mod download_last_matches_if_necessary;
pub mod download_last_valve_matches;
pub mod listen_for_counter_strike_closed;

pub use check_for_new_banned_steam_accounts::{
    BannedAccountsChecker, SteamBanCheckBackend,
};
pub use download_last_matches_if_necessary::{
    download_last_matches_if_necessary, StartupDownloadBackend,
};
pub use download_last_valve_matches::{download_last_valve_matches, ValveMatchesBackend};
pub use listen_for_counter_strike_closed::{
    CounterStrikeClosedBackend, CounterStrikeClosedMonitor, CS_CHECK_INTERVAL_MS,
    CS_CHECK_INTERVAL_WHILE_RUNNING_MS, CS_MINIMAL_RUNNING_TIME_MS,
};
