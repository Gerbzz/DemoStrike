//! Port of `src/ui/settings/about/` (5 source files).

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction};
use super::database::use_database_settings;
use super::types::{
    reset_settings_preserving_database, AppInformation, DatabaseMode, ErrorCode, Game, Migration,
    Settings, SettingsError, SettingsToast,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/about.tsx
/// Open-source credit entry rendered in the About screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreditEntry {
    pub handle: &'static str,
    pub profile_url: &'static str,
    pub project: &'static str,
}

/// Complete About view model matching upstream `About`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AboutViewModel {
    pub auto_download_updates: bool,
    pub is_embedded_database: bool,
    pub info_lines: Vec<String>,
    pub clipboard_text: String,
    pub show_postgresql_log_button: bool,
    pub embedded_database_log_file_path: Option<String>,
    pub log_file_path: String,
}

/// Builds the diagnostic lines displayed and copied from the About view.
pub fn build_about_info_lines(
    info: &AppInformation,
    settings: &Settings,
    postgresql_version: Option<&str>,
    migrations: &[Migration],
) -> Vec<String> {
    let database_settings = use_database_settings(settings);
    let is_embedded = database_settings.mode == DatabaseMode::Embedded;
    let mut lines = vec![
        format!("Version: {}", info.app_version),
        format!("OS: {} {} {}", info.platform, info.arch, info.os_version),
        format!("Electron: {}", info.electron_version),
        format!("Chrome: {}", info.chrome_version),
        if is_embedded {
            "Database: embedded".to_string()
        } else {
            format!(
                "Database: external ({}:{})",
                database_settings.hostname, database_settings.port
            )
        },
        format!("PostgreSQL: {}", postgresql_version.unwrap_or("unknown")),
        "Last database migrations:".to_string(),
    ];
    for migration in migrations {
        lines.push(format!("v{} - {}", migration.version, migration.date));
    }
    lines
}

/// Builds the About screen model from current settings and runtime metadata.
pub fn build_about_view_model(
    info: &AppInformation,
    settings: &Settings,
    postgresql_version: Option<&str>,
    migrations: &[Migration],
    log_file_path: impl Into<String>,
    embedded_database_log_file_path: Option<String>,
) -> AboutViewModel {
    let database_settings = use_database_settings(settings);
    let is_embedded_database = database_settings.mode == DatabaseMode::Embedded;
    let info_lines = build_about_info_lines(info, settings, postgresql_version, migrations);
    let clipboard_text = info_lines.join("\n");
    AboutViewModel {
        auto_download_updates: settings.auto_download_updates,
        is_embedded_database,
        info_lines,
        clipboard_text,
        show_postgresql_log_button: is_embedded_database,
        embedded_database_log_file_path: if is_embedded_database {
            embedded_database_log_file_path
        } else {
            None
        },
        log_file_path: log_file_path.into(),
    }
}

/// Returns the open-source developer credits displayed in the About view.
pub const fn about_credits() -> &'static [CreditEntry] {
    &[
        CreditEntry {
            handle: "@DandrewsDev",
            profile_url: "https://github.com/DandrewsDev",
            project: "CS2VoiceData",
        },
        CreditEntry {
            handle: "@dtugend",
            profile_url: "https://github.com/dtugend",
            project: "HLAE",
        },
        CreditEntry {
            handle: "@GAMMACASE",
            profile_url: "https://github.com/GAMMACASE",
            project: "s2sdk",
        },
        CreditEntry {
            handle: "@LaihoE",
            profile_url: "https://github.com/LaihoE",
            project: "demoparser",
        },
        CreditEntry {
            handle: "@main--",
            profile_url: "https://github.com/main--",
            project: "DemoInfo",
        },
        CreditEntry {
            handle: "@moritzuehling",
            profile_url: "https://github.com/moritzuehling",
            project: "DemoInfo",
        },
        CreditEntry {
            handle: "@markus-wa",
            profile_url: "https://github.com/markus-wa",
            project: "demoinfocs-golang",
        },
        CreditEntry {
            handle: "@saul",
            profile_url: "https://github.com/saul",
            project: "demofile / demofile-net",
        },
    ]
}

/// Toggles the `autoDownloadUpdates` flag from the About screen.
pub fn toggle_auto_download_updates(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "autoDownloadUpdates": is_checked }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/clear-logs-button.tsx
/// Produces the toast notification after attempting to clear the log file.
pub fn clear_logs_toast(result: Result<(), &str>) -> SettingsToast {
    match result {
        Ok(()) => SettingsToast::success(Some("clear-log-file"), "Log file cleared"),
        Err(_) => SettingsToast::error(Some("clear-log-file"), "An error occurred"),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/reset-settings-button.tsx
/// Dialog state for resetting settings (preserving database configuration).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResetSettingsDialogState {
    pub is_busy: bool,
    pub error: Option<String>,
    pub reload_requested: bool,
}

impl ResetSettingsDialogState {
    pub const WARNING_TEXT: &'static str =
        "It will reset settings excepted database information!";

    /// Applies a settings reset result and updates dialog state.
    pub fn confirm_with_result(
        &mut self,
        current: &Settings,
        result: Result<(), String>,
    ) -> Option<Settings> {
        self.is_busy = true;
        match result {
            Ok(()) => {
                self.error = None;
                self.reload_requested = true;
                self.is_busy = false;
                Some(reset_settings_preserving_database(current))
            }
            Err(err) => {
                self.error = Some(err);
                self.reload_requested = false;
                self.is_busy = false;
                None
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/reveal-counter-strike-log-file-button.tsx
/// Outcome of clicking the Reveal CS2/CSGO log file button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealCsLogOutcome {
    BrowseToFile(String),
    Toast(SettingsToast),
}

/// Returns the button label for revealing a Counter-Strike log file.
pub fn reveal_cs_log_button_label(game: Game) -> String {
    format!("Reveal {} log file", game.short_log_name())
}

/// Maps the IPC result of locating a CS2/CSGO log file to a browse action or error toast.
pub fn handle_reveal_cs_log_result(result: Result<String, ErrorCode>) -> RevealCsLogOutcome {
    match result {
        Ok(path) => RevealCsLogOutcome::BrowseToFile(path),
        Err(ErrorCode::FileNotFound) => {
            RevealCsLogOutcome::Toast(SettingsToast::error(None, "The log file does not exist"))
        }
        Err(_) => RevealCsLogOutcome::Toast(SettingsToast::error(None, "An error occurred")),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/about/see-changelog-button.tsx
/// Model for the See Changelog button opening `ChangelogDialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SeeChangelogButtonModel {
    pub dialog_name: &'static str,
}

impl SeeChangelogButtonModel {
    pub const fn new() -> Self {
        Self {
            dialog_name: "ChangelogDialog",
        }
    }

    pub const fn label(&self) -> &'static str {
        "See Changelog"
    }
}
