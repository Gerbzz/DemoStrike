//! Port of `src/ui/settings/bans/` (5 source files).

use serde::{Deserialize, Serialize};

use super::analyze::current_ignore_ban_before_first_seen;
use super::types::{BanSettings, ErrorCode, IgnoredSteamAccount, Settings, SettingsToast, Status};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/use-ban-settings.ts
/// Selector returning `settings.ban` (falling back to default settings).
pub fn use_ban_settings(settings: &Settings) -> BanSettings {
    settings.ban.clone()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/use-ignored-steam-account.tsx
/// Maps ban-ignore IPC error codes to user-facing messages.
pub const fn get_ignore_steam_account_error_message(error: ErrorCode) -> &'static str {
    match error {
        ErrorCode::SteamAccountAlreadyIgnored => "This account is already ignored.",
        ErrorCode::SteamAccountNotFound => "Steam account not found.",
        ErrorCode::InvalidSteamCommunityUrl => "Invalid Steam community URL.",
        ErrorCode::SteamApiForbidden => "The Steam API returned a forbidden error.",
        ErrorCode::SteamApiTooManyRequests => "Too many requests sent to the Steam API.",
        ErrorCode::SteamApiError => "The Steam API returned an error.",
        _ => "An error occurred.",
    }
}

/// Removes an ignored Steam account from the list or produces an error toast on failure.
pub fn remove_ignored_steam_account(
    accounts: &mut Vec<IgnoredSteamAccount>,
    steam_id: &str,
    result: Result<(), ErrorCode>,
) -> Option<SettingsToast> {
    match result {
        Ok(()) => {
            accounts.retain(|account| account.steam_id != steam_id);
            None
        }
        Err(_) => Some(SettingsToast::error(None, "An error occurred")),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/add-ignored-steam-account-dialog.tsx
/// State machine for the Add Ignored Steam Account dialog.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddIgnoredSteamAccountDialogState {
    pub status: Status,
    pub error_message: String,
    pub steam_identifier: String,
    pub dialog_open: bool,
}

impl AddIgnoredSteamAccountDialogState {
    pub fn new() -> Self {
        Self {
            status: Status::Idle,
            error_message: String::new(),
            steam_identifier: String::new(),
            dialog_open: true,
        }
    }

    pub fn set_steam_identifier(&mut self, value: impl Into<String>) {
        self.steam_identifier = value.into();
    }

    pub fn is_submit_disabled(&self) -> bool {
        self.steam_identifier.is_empty() || self.status == Status::Loading
    }

    pub fn can_dismiss(&self) -> bool {
        self.status != Status::Loading
    }

    pub fn begin_submit(&mut self) {
        self.status = Status::Loading;
    }

    pub fn finish_submit(
        &mut self,
        result: Result<IgnoredSteamAccount, ErrorCode>,
        accounts: &mut Vec<IgnoredSteamAccount>,
    ) {
        match result {
            Ok(account) => {
                accounts.push(account);
                self.status = Status::Idle;
                self.error_message.clear();
                self.dialog_open = false;
            }
            Err(code) => {
                self.status = Status::Error;
                self.error_message = get_ignore_steam_account_error_message(code).to_string();
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/ignored-steam-accounts.tsx
/// Builds the Steam community profile URL for an ignored Steam account.
pub fn build_player_steam_profile_url(steam_id: &str) -> String {
    format!("https://steamcommunity.com/profiles/{steam_id}")
}

/// View model for the ignored Steam accounts list section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IgnoredSteamAccountsModel {
    pub accounts: Vec<IgnoredSteamAccount>,
    pub profile_urls: Vec<String>,
    pub is_empty: bool,
}

impl IgnoredSteamAccountsModel {
    pub fn from_accounts(accounts: Vec<IgnoredSteamAccount>) -> Self {
        let profile_urls = accounts
            .iter()
            .map(|a| build_player_steam_profile_url(&a.steam_id))
            .collect();
        let is_empty = accounts.is_empty();
        Self {
            accounts,
            profile_urls,
            is_empty,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/bans/ban-settings.tsx
/// View model for the Ban settings tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanSettingsModel {
    pub ignore_ban_before_first_seen: bool,
    pub ignored_accounts: IgnoredSteamAccountsModel,
}

impl BanSettingsModel {
    pub fn new(settings: &Settings, accounts: Vec<IgnoredSteamAccount>) -> Self {
        Self {
            ignore_ban_before_first_seen: current_ignore_ban_before_first_seen(settings),
            ignored_accounts: IgnoredSteamAccountsModel::from_accounts(accounts),
        }
    }
}
