// Ported from: rust-candidate/ported/settings-tabs.tsx
// Ported from: rust-candidate/ported/ui-settings.tsx
// Ported from: rust-candidate/ported/folders-settings.tsx
// Ported from: rust-candidate/ported/database-settings.tsx
// Ported from: rust-candidate/ported/capture-settings.tsx
// Ported from: rust-candidate/ported/reset-settings-button.tsx
// Ported from: rust-candidate/ported/online-not-available.tsx

use serde::{Deserialize, Serialize};

use super::dcn_capture::{LocatedFilmStrike, PreflightSnapshot};
use super::theme::ThemeMode;

// ---------------------------------------------------------------------------
// Settings Tabs (`settings-tabs.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SettingsCategory {
    #[default]
    Ui,
    Folders,
    Video,
    Database,
    About,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsTabDescriptor {
    pub category: SettingsCategory,
    pub label: &'static str,
}

pub const SETTINGS_TABS: &[SettingsTabDescriptor] = &[
    SettingsTabDescriptor { category: SettingsCategory::Ui, label: "Appearance & UI" },
    SettingsTabDescriptor { category: SettingsCategory::Folders, label: "Demo Folders" },
    SettingsTabDescriptor { category: SettingsCategory::Video, label: "Capture & Tools" },
    SettingsTabDescriptor { category: SettingsCategory::Database, label: "Library & Storage" },
    SettingsTabDescriptor { category: SettingsCategory::About, label: "About" },
];

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SettingsOverlayState {
    pub is_open: bool,
    pub active_category: SettingsCategory,
}

impl SettingsOverlayState {
    pub fn open(&mut self, category: Option<SettingsCategory>) {
        self.is_open = true;
        if let Some(cat) = category {
            self.active_category = cat;
        }
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    pub fn show_category(&mut self, category: SettingsCategory) {
        self.active_category = category;
    }
}

// ---------------------------------------------------------------------------
// UI Settings (`ui-settings.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum InitialPage {
    #[default]
    Matches,
    Demos,
    Players,
    Teams,
}

pub const VALID_INITIAL_PAGES: &[(InitialPage, &str)] = &[
    (InitialPage::Matches, "Matches"),
    (InitialPage::Demos, "Demo folders"),
    (InitialPage::Players, "Players"),
    (InitialPage::Teams, "Teams"),
];

pub fn sanitize_initial_page(raw: &str) -> InitialPage {
    match raw.trim().to_ascii_lowercase().as_str() {
        "demos" => InitialPage::Demos,
        "players" => InitialPage::Players,
        "teams" => InitialPage::Teams,
        _ => InitialPage::Matches,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ResetTablesStatus {
    #[default]
    Idle,
    Busy,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSettingsState {
    pub theme: ThemeMode,
    pub locale: String,
    pub date_format: String,
    pub date_timezone: String,
    pub initial_page: InitialPage,
    pub reset_tables_status: ResetTablesStatus,
}

impl Default for UiSettingsState {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            locale: "en".to_string(),
            date_format: "PPpp".to_string(),
            date_timezone: "UTC".to_string(),
            initial_page: InitialPage::Matches,
            reset_tables_status: ResetTablesStatus::Idle,
        }
    }
}

// ---------------------------------------------------------------------------
// Folders Settings (`folders-settings.tsx`)
// ---------------------------------------------------------------------------

pub const DEMO_FOLDER_STORAGE_KEY: &str = "csdm-port-demo-folder";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFolderEntry {
    pub path: String,
    pub include_sub_folders: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldersSettingsState {
    pub folders: Vec<DemoFolderEntry>,
    pub current_folder_path: Option<String>,
    pub busy: bool,
    pub error: String,
}

impl FoldersSettingsState {
    pub fn add_folder(&mut self, selected: &str) -> Result<(), &'static str> {
        let trimmed = selected.trim();
        if trimmed.is_empty() {
            return Ok(());
        }
        if self
            .folders
            .iter()
            .any(|f| f.path.eq_ignore_ascii_case(trimmed))
        {
            let msg = "That folder is already saved in your demo folders list.";
            self.error = msg.to_string();
            return Err(msg);
        }
        self.error.clear();
        self.folders.push(DemoFolderEntry {
            path: trimmed.to_string(),
            include_sub_folders: false,
        });
        self.current_folder_path = Some(trimmed.to_string());
        Ok(())
    }

    pub fn remove_folder(&mut self, folder_path: &str) {
        self.folders.retain(|f| f.path != folder_path);
        if self.current_folder_path.as_deref() == Some(folder_path) {
            self.current_folder_path = self.folders.first().map(|f| f.path.clone());
        }
    }
}

// ---------------------------------------------------------------------------
// Database / Library Settings (`database-settings.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub path: String,
    pub exists: bool,
    pub writable: bool,
    pub size_bytes: u64,
    pub journal_mode: String,
    pub match_count: usize,
    pub utility_event_count: usize,
    pub capture_job_count: usize,
}

impl LibraryInfo {
    pub fn access_badge_label(&self) -> &'static str {
        if self.writable {
            "Managed (Read / Write)"
        } else {
            "External (Read Only)"
        }
    }

    pub fn formatted_size(&self) -> String {
        format_bytes(self.size_bytes)
    }
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", (bytes as f64) / 1024.0)
    } else {
        format!("{:.2} MB", (bytes as f64) / (1024.0 * 1024.0))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseSettingsState {
    pub selected_library_path: Option<String>,
    pub info: Option<LibraryInfo>,
    pub loading: bool,
    pub error: String,
    pub copied: bool,
}

impl DatabaseSettingsState {
    pub fn use_managed_library(&mut self) {
        self.selected_library_path = None;
    }

    pub fn select_external_library(&mut self, path: impl Into<String>) {
        self.selected_library_path = Some(path.into());
    }
}

// ---------------------------------------------------------------------------
// Capture & External Tools Settings (`capture-settings.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyUpgradeRequest {
    pub input_demo: String,
    pub tool_exe: String,
    pub user_consented: bool,
    pub overwrite_existing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyUpgradeToolOutput {
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyUpgradeManifest {
    pub derived_demo_path: Option<String>,
    pub tool_output: Option<LegacyUpgradeToolOutput>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyUpgradeResult {
    pub manifest_path: String,
    pub manifest: LegacyUpgradeManifest,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureSettingsState {
    pub preflight: PreflightSnapshot,
    pub film_strike: Option<LocatedFilmStrike>,
    pub film_strike_error: String,
    pub locating: bool,
    pub legacy_demo_path: String,
    pub upgrade_tool_path: String,
    pub user_consented: bool,
    pub upgrading: bool,
    pub upgrade_error: String,
    pub upgrade_result: Option<LegacyUpgradeResult>,
    pub action_error: String,
}

impl CaptureSettingsState {
    pub fn can_run_upgrade(&self, has_tauri_host: bool) -> bool {
        !self.legacy_demo_path.trim().is_empty()
            && !self.upgrade_tool_path.trim().is_empty()
            && self.user_consented
            && !self.upgrading
            && has_tauri_host
    }

    pub fn build_upgrade_request(&self) -> Option<LegacyUpgradeRequest> {
        if !self.can_run_upgrade(true) {
            return None;
        }
        Some(LegacyUpgradeRequest {
            input_demo: self.legacy_demo_path.trim().to_string(),
            tool_exe: self.upgrade_tool_path.trim().to_string(),
            user_consented: true,
            overwrite_existing: false,
        })
    }
}

// ---------------------------------------------------------------------------
// Reset Settings Button (`reset-settings-button.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetSettingsDialogState {
    pub is_open: bool,
    pub is_busy: bool,
    pub error: Option<String>,
}

impl ResetSettingsDialogState {
    pub const CONFIRM_MESSAGE: &'static str = "This will reset all DemoStrike preferences to their defaults. Your local SQLite match library will not be affected.";
}

// ---------------------------------------------------------------------------
// Offline Scope Cards (`online-not-available.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OfflineRouteKind {
    Downloads,
    LastMatchesLoader,
    LastMatches,
    FiveEPlayLastMatches,
    PendingDownloads,
    BanStats,
    DownloadSettings,
    BanSettings,
    IntegrationsSettings,
    Search,
    PlayerRank,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OfflineScopeCard {
    pub title: &'static str,
    pub detail: &'static str,
    pub recovery_links: &'static [(&'static str, &'static str)],
}

const OFFLINE_RECOVERY_LINKS: &[(&str, &str)] = &[
    ("/matches", "Go to Matches"),
    ("/demos", "Browse Demo Folders"),
    ("/players", "Players"),
    ("/teams", "Teams"),
];

pub fn offline_scope_card(route: OfflineRouteKind) -> OfflineScopeCard {
    match route {
        OfflineRouteKind::Search => OfflineScopeCard {
            title: "Use per-match and directory filters",
            detail: "Filter matches, players, teams, and grenade throws directly from Matches, Players, Teams, or per-match Grenade Finder.",
            recovery_links: OFFLINE_RECOVERY_LINKS,
        },
        OfflineRouteKind::PlayerRank => OfflineScopeCard {
            title: "Local player analytics",
            detail: "Online matchmaking rank history is not polled in offline DemoStrike. Combat stats, graphs, maps, heatmaps, and match history are available on the other player tabs.",
            recovery_links: OFFLINE_RECOVERY_LINKS,
        },
        _ => OfflineScopeCard {
            title: "Offline-only workspace",
            detail: "DemoStrike works 100% locally against your SQLite demo library without third-party match downloaders or online ban polling. Import local .dem files from Matches or Demo folders.",
            recovery_links: OFFLINE_RECOVERY_LINKS,
        },
    }
}
