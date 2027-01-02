// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/tasks/check-for-new-banned-steam-accounts.ts

use super::super::get_error_code_from_error::get_error_code_from_error;
use super::super::messages::{Message, SharedServerMessageName};
use super::super::server::WebSocketServer;
use super::super::types::{ServerError, TimestampName};

/// Backend operations needed to check Steam for newly VAC/game-banned accounts.
pub trait SteamBanCheckBackend: Send + Sync {
    fn is_timestamp_expired(&self, name: TimestampName) -> Result<bool, ServerError>;
    fn sync_steam_accounts_with_players(&self) -> Result<Vec<String>, ServerError>;
    fn update_steam_accounts_from_steam(
        &self,
        steam_ids: &[String],
    ) -> Result<Vec<String>, ServerError>;
    fn update_timestamp(&self, name: TimestampName) -> Result<(), ServerError>;
}

/// Stateful runner for `checkForNewBannedSteamAccounts`, deduplicating repeated error broadcasts.
#[derive(Default)]
pub struct BannedAccountsChecker {
    error_has_been_notified: bool,
}

impl BannedAccountsChecker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error_has_been_notified(&self) -> bool {
        self.error_has_been_notified
    }

    /// Runs a Steam ban check if `TimestampName::SyncWithSteam` is expired.
    /// Always updates `TimestampName::SyncWithSteam` in the finalizer (matching JS `finally`).
    pub fn check_for_new_banned_steam_accounts(
        &mut self,
        server: &WebSocketServer,
        backend: &dyn SteamBanCheckBackend,
    ) -> Vec<String> {
        let result = (|| -> Result<Vec<String>, ServerError> {
            let should_check = backend.is_timestamp_expired(TimestampName::SyncWithSteam)?;
            if !should_check {
                return Ok(Vec::new());
            }

            let synced_steam_ids = backend.sync_steam_accounts_with_players()?;
            let new_banned_steam_ids =
                backend.update_steam_accounts_from_steam(&synced_steam_ids)?;

            if !new_banned_steam_ids.is_empty()
                && let Ok(msg) = Message::from_typed(
                    SharedServerMessageName::NewBannedAccounts,
                    &new_banned_steam_ids,
                )
            {
                server.broadcast(&msg);
            }
            self.error_has_been_notified = false;
            Ok(new_banned_steam_ids)
        })();

        let banned = match result {
            Ok(ids) => ids,
            Err(error) => {
                if !self.error_has_been_notified && !error.is_network() {
                    let error_code = get_error_code_from_error(&error);
                    if let Ok(msg) = Message::from_typed(
                        SharedServerMessageName::NewBannedAccountsError,
                        &error_code,
                    ) {
                        server.broadcast(&msg);
                    }
                    self.error_has_been_notified = true;
                }
                Vec::new()
            }
        };

        let _ = backend.update_timestamp(TimestampName::SyncWithSteam);
        banned
    }
}
