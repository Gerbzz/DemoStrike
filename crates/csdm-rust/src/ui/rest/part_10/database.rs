//! Port of `src/ui/settings/database/` (10 source files).

use serde::{Deserialize, Serialize};

use super::types::{
    DatabaseMode, DatabaseSettings, ErrorCode, Folder, ImportV2BackupResult,
    OptimizeDatabasePayload, Settings,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/use-database-settings.ts
/// Selector returning `settings.database`.
pub fn use_database_settings(settings: &Settings) -> &DatabaseSettings {
    &settings.database
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-mode-option-cards.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseModeOptionCard {
    pub value: DatabaseMode,
    pub title: &'static str,
    pub description: &'static str,
}

pub const fn database_mode_option_cards() -> &'static [DatabaseModeOptionCard] {
    &[
        DatabaseModeOptionCard {
            value: DatabaseMode::Embedded,
            title: "Embedded (recommended)",
            description: "Managed by CS Demo Manager, nothing to install.",
        },
        DatabaseModeOptionCard {
            value: DatabaseMode::External,
            title: "External server",
            description: "Use your own PostgreSQL server, local or remote.",
        },
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalServerDetails {
    pub hostname: String,
    pub port: u16,
    pub database: String,
    pub username: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseConnectionModel {
    pub is_embedded: bool,
    pub description: String,
    pub external_details: Option<ExternalServerDetails>,
}

impl DatabaseConnectionModel {
    pub fn from_settings(settings: &Settings) -> Self {
        let db = use_database_settings(settings);
        let is_embedded = db.mode == DatabaseMode::Embedded;
        Self {
            is_embedded,
            description: if is_embedded {
                "Connected to the embedded PostgreSQL server.".to_string()
            } else {
                "Connected to an external PostgreSQL server.".to_string()
            },
            external_details: if is_embedded {
                None
            } else {
                Some(ExternalServerDetails {
                    hostname: db.hostname.clone(),
                    port: db.port,
                    database: db.database.clone(),
                    username: db.username.clone(),
                })
            },
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-size.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DatabaseSizeState {
    pub size: String,
    pub has_error: bool,
}

impl DatabaseSizeState {
    pub fn apply_result(&mut self, result: Result<String, ()>) {
        match result {
            Ok(size) => {
                self.size = size;
                self.has_error = false;
            }
            Err(()) => {
                self.has_error = true;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/database-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseSettingsModel {
    pub connection: DatabaseConnectionModel,
    pub size_state: DatabaseSizeState,
}

impl DatabaseSettingsModel {
    pub fn new(settings: &Settings, size_state: DatabaseSizeState) -> Self {
        Self {
            connection: DatabaseConnectionModel::from_settings(settings),
            size_state,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/delete-embedded-database-data-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeleteEmbeddedDatabaseDataDialogState {
    pub is_busy: bool,
    pub error: Option<String>,
    pub dialog_open: bool,
    pub deleted: bool,
}

impl DeleteEmbeddedDatabaseDataDialogState {
    pub fn new() -> Self {
        Self {
            is_busy: false,
            error: None,
            dialog_open: true,
            deleted: false,
        }
    }

    pub fn confirm_with_result(&mut self, result: Result<(), String>) {
        self.is_busy = true;
        match result {
            Ok(()) => {
                self.dialog_open = false;
                self.deleted = true;
                self.error = None;
                self.is_busy = false;
            }
            Err(err) => {
                self.error = Some(err);
                self.is_busy = false;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/disconnect-database-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DisconnectDatabaseDialogState {
    pub error: Option<String>,
    pub dialog_open: bool,
    pub disconnected: bool,
    pub app_inert_reset: bool,
}

impl DisconnectDatabaseDialogState {
    pub fn new() -> Self {
        Self {
            error: None,
            dialog_open: true,
            disconnected: false,
            app_inert_reset: false,
        }
    }

    pub fn confirm_with_result(&mut self, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.error = None;
                self.dialog_open = false;
                self.disconnected = true;
                self.app_inert_reset = true;
            }
            Err(err) => {
                self.error = Some(err);
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/optimize-database-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OptimizeDatabaseDialogState {
    pub is_busy: bool,
    pub error: Option<String>,
    pub payload: OptimizeDatabasePayload,
    pub dialog_open: bool,
}

impl OptimizeDatabaseDialogState {
    pub fn new() -> Self {
        Self {
            is_busy: false,
            error: None,
            payload: OptimizeDatabasePayload::default(),
            dialog_open: true,
        }
    }

    pub fn is_confirm_disabled(&self) -> bool {
        let any_selected = self.payload.clear_positions
            || self.payload.clear_orphan_demos
            || self.payload.clear_demos;
        !any_selected || self.is_busy
    }

    pub fn confirm_with_result(&mut self, result: Result<(), String>) {
        self.is_busy = true;
        match result {
            Ok(()) => {
                self.error = None;
                self.is_busy = false;
                self.dialog_open = false;
            }
            Err(err) => {
                self.is_busy = false;
                self.error = Some(err);
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/reset-database-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResetDatabaseDialogState {
    pub is_busy: bool,
    pub error: Option<String>,
    pub reload_requested: bool,
}

impl ResetDatabaseDialogState {
    pub fn confirm_with_result(&mut self, result: Result<(), String>) {
        self.is_busy = true;
        match result {
            Ok(()) => {
                self.error = None;
                self.reload_requested = true;
                self.is_busy = false;
            }
            Err(err) => {
                self.error = Some(err);
                self.reload_requested = false;
                self.is_busy = false;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/database/import-v2-data-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportV2DataDialogState {
    pub error: Option<String>,
    pub backup_file_path: String,
    pub is_busy: bool,
    pub import_comments: bool,
    pub import_statuses: bool,
    pub result: Option<ImportV2BackupResult>,
}

impl Default for ImportV2DataDialogState {
    fn default() -> Self {
        Self {
            error: None,
            backup_file_path: String::new(),
            is_busy: false,
            import_comments: true,
            import_statuses: true,
            result: None,
        }
    }
}

impl ImportV2DataDialogState {
    /// Validates dialog state before invoking `ImportDataFromV2Backup`.
    pub fn validate(&mut self, folders: &[Folder]) -> bool {
        if self.is_busy {
            return false;
        }
        if !self.import_comments && !self.import_statuses {
            self.error = Some("You must select at least one data to import.".to_string());
            return false;
        }
        if self.backup_file_path.is_empty() {
            self.error = Some("You must select a CS:DM V2 backup file.".to_string());
            return false;
        }
        if folders.is_empty() {
            self.error = Some("You need at least one folder.".to_string());
            return false;
        }
        self.error = None;
        true
    }

    pub fn map_error_code(code: ErrorCode) -> &'static str {
        match code {
            ErrorCode::InvalidBackupFile => "The backup file is invalid.",
            ErrorCode::TagNotFound => "A required tag has not been found.",
            _ => "An error occurred.",
        }
    }

    pub fn finish_import(&mut self, result: Result<ImportV2BackupResult, ErrorCode>) {
        match result {
            Ok(res) => {
                self.result = Some(res);
                self.error = None;
            }
            Err(code) => {
                self.error = Some(Self::map_error_code(code).to_string());
            }
        }
        self.is_busy = false;
    }

    pub fn format_result_summary(result: &ImportV2BackupResult) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(if result.demo_to_import_count == 1 {
            "1 demo to import found in the backup file.".to_string()
        } else {
            format!("{} demos to import found in the backup file.", result.demo_to_import_count)
        });
        lines.push(if result.demo_to_import_count == 1 {
            format!("{} demo found in folders.", result.demo_found_count)
        } else {
            format!("{} demos found in folders.", result.demo_found_count)
        });
        let updated_count = result.updated_demo_paths.len();
        if updated_count > 0 {
            lines.push(if result.demo_to_import_count == 1 {
                format!("{updated_count} demo updated:")
            } else {
                format!("{updated_count} demos updated:")
            });
        }
        lines
    }
}
