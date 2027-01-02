// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/auto-updater.ts

//! Desktop auto-updater state machine, metadata, notification emission, and IPC handlers.

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::electron_main::window_manager::WindowManager;
use crate::desktop::types::{
    DesktopNotification, I18nCatalog, IpcChannel, NotificationClickAction,
};

/// Default background update check interval: 12 hours in milliseconds (`1000 * 60 * 60 * 12`).
pub const AUTO_UPDATE_CHECK_INTERVAL_MS: u64 = 1000 * 60 * 60 * 12;

/// Static updater configuration matching `auto-updater.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoUpdaterConfig {
    pub disable_web_installer: bool,
    pub auto_download: bool,
    pub check_interval_ms: u64,
}

impl Default for AutoUpdaterConfig {
    fn default() -> Self {
        Self {
            disable_web_installer: true,
            auto_download: false,
            check_interval_ms: AUTO_UPDATE_CHECK_INTERVAL_MS,
        }
    }
}

/// Release metadata received from `update-available` / `update-downloaded` events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetadata {
    pub version: String,
    pub release_name: Option<String>,
    pub release_notes: Option<String>,
    pub release_date: Option<String>,
    pub sha512: Option<String>,
}

/// Side effect produced by the auto-updater state machine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum AutoUpdaterAction {
    SkippedAlreadyDownloaded { version: String },
    StartedDownload { version: String },
    ShowNotification(DesktopNotification),
    NotifiedRendererUpdateDownloaded { version: String },
    QuitAndInstall { version: Option<String> },
}

/// Stateful auto-updater controller ported from `auto-updater.ts`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoUpdaterController {
    pub config: AutoUpdaterConfig,
    pub last_downloaded_version: Option<String>,
    pub available_version: Option<UpdateMetadata>,
    pub is_downloading: bool,
    pub should_download_updates_automatically: bool,
    pub last_checked_at: Option<DateTime<Utc>>,
    pub check_count: u64,
    pub quit_and_install_requested: bool,
}

impl AutoUpdaterController {
    /// Port of `initialize(autoDownloadUpdates: boolean)`.
    pub fn initialize(auto_download_updates: bool) -> Self {
        Self {
            config: AutoUpdaterConfig::default(),
            last_downloaded_version: None,
            available_version: None,
            is_downloading: false,
            should_download_updates_automatically: auto_download_updates,
            last_checked_at: Some(Utc::now()),
            check_count: 1,
            quit_and_install_requested: false,
        }
    }

    /// Port of `autoUpdater.on('update-available', ...)`.
    pub fn on_update_available(
        &mut self,
        event: UpdateMetadata,
        catalog: &I18nCatalog,
    ) -> AutoUpdaterAction {
        if self
            .last_downloaded_version
            .as_deref()
            .is_some_and(|v| v == event.version)
        {
            return AutoUpdaterAction::SkippedAlreadyDownloaded {
                version: event.version,
            };
        }

        let version = event.version.clone();
        self.available_version = Some(event);

        if self.should_download_updates_automatically {
            self.is_downloading = true;
            return AutoUpdaterAction::StartedDownload { version };
        }

        let notification = DesktopNotification {
            title: catalog.t(
                "notification.downloadAvailable.title",
                "A new update is available!",
            ),
            body: catalog.t(
                "notification.downloadAvailable.body",
                "Click here to download it.",
            ),
            click_action: Some(NotificationClickAction::DownloadUpdate),
            created_at: Utc::now(),
        };
        AutoUpdaterAction::ShowNotification(notification)
    }

    /// Port of clicking the "update available" OS notification to start downloading.
    pub fn trigger_manual_download(&mut self) -> Option<AutoUpdaterAction> {
        let version = self.available_version.as_ref()?.version.clone();
        self.is_downloading = true;
        Some(AutoUpdaterAction::StartedDownload { version })
    }

    /// Port of `autoUpdater.on('update-downloaded', ...)`.
    pub fn on_update_downloaded(
        &mut self,
        event: UpdateMetadata,
        window_manager: &mut WindowManager,
    ) -> AutoUpdaterAction {
        if let Some(main_window) = window_manager.get_main_window_mut() {
            if !main_window.is_destroyed() {
                main_window.send_ipc(IpcChannel::UpdateDownloaded, Value::Null);
            }
        }

        let version = event.version;
        self.last_downloaded_version = Some(version.clone());
        self.is_downloading = false;

        AutoUpdaterAction::NotifiedRendererUpdateDownloaded { version }
    }

    /// Port of `IPCChannel.InstallUpdate`.
    pub fn quit_and_install(&mut self) -> AutoUpdaterAction {
        self.quit_and_install_requested = true;
        AutoUpdaterAction::QuitAndInstall {
            version: self.last_downloaded_version.clone(),
        }
    }

    /// Port of `IPCChannel.HasUpdateReadyToInstall`.
    pub fn has_update_ready_to_install(&self) -> bool {
        self.last_downloaded_version.is_some()
    }

    /// Port of `IPCChannel.ToggleAutoUpdate`.
    pub fn toggle_auto_update(&mut self, is_enabled: bool) {
        self.should_download_updates_automatically = is_enabled;
    }

    /// Returns whether the 12-hour background update check should fire at `now`.
    pub fn should_check_for_updates(&self, now: DateTime<Utc>) -> bool {
        if self.is_downloading {
            return false;
        }
        match self.last_checked_at {
            None => true,
            Some(prev) => {
                now.signed_duration_since(prev)
                    >= Duration::milliseconds(self.config.check_interval_ms as i64)
            }
        }
    }

    /// Record a periodic update check if not currently downloading.
    pub fn perform_scheduled_check(&mut self, now: DateTime<Utc>) -> bool {
        if !self.should_check_for_updates(now) {
            return false;
        }
        self.last_checked_at = Some(now);
        self.check_count += 1;
        true
    }
}
