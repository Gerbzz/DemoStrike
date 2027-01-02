//! Port of `src/ui/settings/downloads/` (19 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction};
use super::types::{
    DownloadSettings, ErrorCode, FaceitAccount, FiveEPlayAccount, RenownAccount, Settings,
    SettingsError, SettingsToast, ThirdPartyAccount,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-download-folder-path.ts
pub fn use_download_folder_path(settings: &Settings) -> Option<&str> {
    settings.download.folder_path.as_deref()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-download-folder-path-or-throw-error.ts
pub fn use_download_folder_path_or_err(settings: &Settings) -> Result<&str, SettingsError> {
    use_download_folder_path(settings).ok_or(SettingsError::DownloadFolderNotSetup)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-show-download-folder-dialog.ts
/// Updates `download.folderPath` and returns both `SettingsUpdated` and `DownloadFolderChanged`.
pub fn set_download_folder_path(
    settings: &Settings,
    folder: &str,
) -> Result<(Settings, Vec<SettingsAction>), SettingsError> {
    let (updated, update_action) = use_update_settings(
        settings,
        &json!({ "download": { "folderPath": folder } }),
        None,
    )?;
    Ok((
        updated,
        vec![update_action, SettingsAction::DownloadFolderChanged],
    ))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/download-folder-path.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadFolderPathModel {
    pub folder_path: Option<String>,
    pub show_reveal_button: bool,
}

impl DownloadFolderPathModel {
    pub fn from_settings(settings: &Settings) -> Self {
        let folder_path = use_download_folder_path(settings).map(str::to_string);
        let show_reveal_button = folder_path.is_some();
        Self {
            folder_path,
            show_reveal_button,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/analyze-downloaded-demos.tsx
pub fn toggle_analyze_downloaded_demos(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "download": { "analyzeDownloadedDemos": is_checked } }),
        None,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/account-avatar.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountAvatarModel {
    pub src: String,
    pub player_name: String,
}

impl AccountAvatarModel {
    pub fn new(url: Option<&str>, player_name: impl Into<String>, default_avatar: &str) -> Self {
        let src = match url {
            Some(u) if !u.is_empty() => u.to_string(),
            _ => default_avatar.to_string(),
        };
        Self {
            src,
            player_name: player_name.into(),
        }
    }

    pub fn on_error(&mut self, default_avatar: &str) {
        self.src = default_avatar.to_string();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/third-party-accounts.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThirdPartyAccountEntry {
    pub account: ThirdPartyAccount,
    pub profile_url: String,
    pub set_current_disabled: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/auto-download-third-party-demos.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/auto-download-third-party-demos-background.tsx
/// Keys inside `DownloadSettings` controlled by third-party demo download switches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThirdPartyDownloadProvider {
    Valve,
    Faceit,
    Renown,
    FiveEPlay,
}

impl ThirdPartyDownloadProvider {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Valve => "Valve",
            Self::Faceit => "FACEIT",
            Self::Renown => "Renown",
            Self::FiveEPlay => "5EPlay",
        }
    }

    pub const fn startup_settings_key(self) -> &'static str {
        match self {
            Self::Valve => "downloadValveDemosAtStartup",
            Self::Faceit => "downloadFaceitDemosAtStartup",
            Self::Renown => "downloadRenownDemosAtStartup",
            Self::FiveEPlay => "download5EPlayDemosAtStartup",
        }
    }

    pub const fn background_settings_key(self) -> &'static str {
        match self {
            Self::Valve => "downloadValveDemosInBackground",
            Self::Faceit => "downloadFaceitDemosInBackground",
            Self::Renown => "downloadRenownDemosInBackground",
            Self::FiveEPlay => "download5EPlayDemosInBackground",
        }
    }

    pub fn is_startup_enabled(self, download: &DownloadSettings) -> bool {
        match self {
            Self::Valve => download.download_valve_demos_at_startup,
            Self::Faceit => download.download_faceit_demos_at_startup,
            Self::Renown => download.download_renown_demos_at_startup,
            Self::FiveEPlay => download.download_5eplay_demos_at_startup,
        }
    }

    pub fn is_background_enabled(self, download: &DownloadSettings) -> bool {
        match self {
            Self::Valve => download.download_valve_demos_in_background,
            Self::Faceit => download.download_faceit_demos_in_background,
            Self::Renown => download.download_renown_demos_in_background,
            Self::FiveEPlay => download.download_5eplay_demos_in_background,
        }
    }
}

pub fn toggle_third_party_startup_download(
    settings: &Settings,
    provider: ThirdPartyDownloadProvider,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let key = provider.startup_settings_key();
    let patch = json!({ "download": { key: is_checked } });
    use_update_settings(settings, &patch, None)
}

pub fn toggle_third_party_background_download(
    settings: &Settings,
    provider: ThirdPartyDownloadProvider,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let key = provider.background_settings_key();
    let patch = json!({ "download": { key: is_checked } });
    use_update_settings(settings, &patch, None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/third-party-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThirdPartySettingsModel {
    pub provider: ThirdPartyDownloadProvider,
    pub name: String,
    pub download_at_startup: bool,
    pub download_in_background: bool,
    pub warning: Option<String>,
}

impl ThirdPartySettingsModel {
    pub fn from_settings(
        settings: &Settings,
        provider: ThirdPartyDownloadProvider,
        warning: Option<&str>,
    ) -> Self {
        Self {
            provider,
            name: provider.display_name().to_string(),
            download_at_startup: provider.is_startup_enabled(&settings.download),
            download_in_background: provider.is_background_enabled(&settings.download),
            warning: warning.map(str::to_string),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/valve-settings.tsx
pub fn valve_settings_model(settings: &Settings) -> ThirdPartySettingsModel {
    ThirdPartySettingsModel::from_settings(settings, ThirdPartyDownloadProvider::Valve, None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/faceit-downloads-warning.tsx
pub const FACEIT_DOWNLOADS_API_DOCS_URL: &str =
    "https://docs.faceit.com/getting-started/Guides/download-api";
pub const FACEIT_DOWNLOADS_WARNING: &str =
    "FACEIT restricted demo downloads through a private API and recently gave us a server-side API key with the maximum rate limit.";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-faceit-account.tsx
pub const fn map_add_faceit_account_error(error: ErrorCode) -> &'static str {
    match error {
        ErrorCode::FaceItApiResourceNotFound => "Player not found.",
        ErrorCode::FaceItApiError => "The API returned an error, please re-try later.",
        ErrorCode::FaceItApiForbidden => {
            "The API returned a forbidden error, please check your API key."
        }
        ErrorCode::FaceItApiInvalidRequest => "Invalid API request.",
        ErrorCode::FaceItApiUnauthorized => {
            "The API returned a 401 code, please check you API key."
        }
        _ => "An error occurred.",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddFaceitAccountState {
    pub nickname: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
}

impl AddFaceitAccountState {
    pub fn submit(
        &mut self,
        result: Result<FaceitAccount, ErrorCode>,
        accounts: &mut Vec<FaceitAccount>,
    ) -> bool {
        if self.nickname.is_empty() {
            return false;
        }
        self.is_busy = true;
        match result {
            Ok(account) => {
                accounts.push(account);
                self.error_message = None;
                self.is_busy = false;
                true
            }
            Err(code) => {
                self.error_message = Some(map_add_faceit_account_error(code).to_string());
                self.is_busy = false;
                false
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/faceit-settings.tsx
pub fn faceit_account_url(nickname: &str) -> String {
    format!("https://www.faceit.com/en/players/{nickname}")
}

pub fn faceit_settings_model(settings: &Settings) -> ThirdPartySettingsModel {
    ThirdPartySettingsModel::from_settings(
        settings,
        ThirdPartyDownloadProvider::Faceit,
        Some(FACEIT_DOWNLOADS_WARNING),
    )
}

pub fn delete_faceit_account_toast(result: Result<(), ()>) -> Option<SettingsToast> {
    result.err().map(|_| SettingsToast::error(Some("delete-faceit-account-error"), "An error occurred"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-renown-account.tsx
pub const fn map_add_renown_account_error(error: ErrorCode) -> &'static str {
    match error {
        ErrorCode::RenownApiResourceNotFound => "Player not found.",
        ErrorCode::RenownApiError => "The API returned an error, please re-try later.",
        _ => "An error occurred.",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddRenownAccountState {
    pub steam_id: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
}

impl AddRenownAccountState {
    pub fn submit(
        &mut self,
        result: Result<RenownAccount, ErrorCode>,
        accounts: &mut Vec<RenownAccount>,
    ) -> bool {
        if self.steam_id.is_empty() {
            return false;
        }
        self.is_busy = true;
        match result {
            Ok(account) => {
                accounts.push(account);
                self.error_message = None;
                self.is_busy = false;
                true
            }
            Err(code) => {
                self.error_message = Some(map_add_renown_account_error(code).to_string());
                self.is_busy = false;
                false
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/renown-settings.tsx
pub fn renown_account_url(account_id: &str) -> String {
    format!("https://renown.gg/profile/{account_id}")
}

pub fn renown_settings_model(settings: &Settings) -> ThirdPartySettingsModel {
    ThirdPartySettingsModel::from_settings(settings, ThirdPartyDownloadProvider::Renown, None)
}

pub fn delete_renown_account_toast(result: Result<(), ()>) -> Option<SettingsToast> {
    result.err().map(|_| SettingsToast::error(Some("delete-renown-account-error"), "An error occurred"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/use-add-5eplay-account.tsx
pub const fn map_add_5eplay_account_error(error: ErrorCode) -> &'static str {
    match error {
        ErrorCode::FiveEPlayApiResourceNotFound => "Player not found.",
        ErrorCode::FiveEPlayApiInvalidRequest => "Invalid API request.",
        _ => "An error occurred.",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddFiveEPlayAccountState {
    pub domain_id: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
}

impl AddFiveEPlayAccountState {
    pub fn submit(
        &mut self,
        result: Result<FiveEPlayAccount, ErrorCode>,
        accounts: &mut Vec<FiveEPlayAccount>,
    ) -> bool {
        if self.domain_id.is_empty() {
            return false;
        }
        self.is_busy = true;
        match result {
            Ok(account) => {
                accounts.push(account);
                self.error_message = None;
                self.is_busy = false;
                true
            }
            Err(code) => {
                self.error_message = Some(map_add_5eplay_account_error(code).to_string());
                self.is_busy = false;
                false
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/5eplay-settings.tsx
pub fn five_eplay_account_url(domain_id: &str) -> String {
    format!("https://arena.5eplay.com/data/player/{domain_id}")
}

pub fn five_eplay_settings_model(settings: &Settings) -> ThirdPartySettingsModel {
    ThirdPartySettingsModel::from_settings(settings, ThirdPartyDownloadProvider::FiveEPlay, None)
}

pub fn delete_5eplay_account_toast(result: Result<(), ()>) -> Option<SettingsToast> {
    result.err().map(|_| SettingsToast::error(Some("delete-5eplay-account-error"), "An error occurred"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/downloads/download-view.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadSettingsViewModel {
    pub folder: DownloadFolderPathModel,
    pub analyze_downloaded_demos: bool,
    pub valve: ThirdPartySettingsModel,
    pub faceit: ThirdPartySettingsModel,
    pub renown: ThirdPartySettingsModel,
    pub five_eplay: ThirdPartySettingsModel,
}

impl DownloadSettingsViewModel {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            folder: DownloadFolderPathModel::from_settings(settings),
            analyze_downloaded_demos: settings.download.analyze_downloaded_demos,
            valve: valve_settings_model(settings),
            faceit: faceit_settings_model(settings),
            renown: renown_settings_model(settings),
            five_eplay: five_eplay_settings_model(settings),
        }
    }
}
