//! Root settings overlay, category routing, tabs, actions, reducer, and selector hooks.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::types::{
    apply_settings_patch, DemosSettings, MatchesSettings, PlayerProfileSettings, PlayersSettings,
    Settings, SettingsError, TeamProfileSettings, TeamsSettings, UpdateSettingsOptions,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-category.ts
/// Settings category identifiers matching upstream `SettingsCategory`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SettingsCategory {
    #[default]
    Ui,
    Folders,
    Database,
    Analyze,
    Download,
    Playback,
    Video,
    Maps,
    Tags,
    Integrations,
    Ban,
    About,
    Cameras,
}

impl SettingsCategory {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Folders => "folders",
            Self::Database => "database",
            Self::Ui => "ui",
            Self::Analyze => "analyze",
            Self::Download => "download",
            Self::Playback => "playback",
            Self::Video => "video",
            Self::Maps => "maps",
            Self::Tags => "tags",
            Self::Integrations => "integrations",
            Self::Ban => "ban",
            Self::About => "about",
            Self::Cameras => "cameras",
        }
    }

    pub fn from_slug(slug: &str) -> Result<Self, SettingsError> {
        match slug {
            "folders" => Ok(Self::Folders),
            "database" => Ok(Self::Database),
            "ui" => Ok(Self::Ui),
            "analyze" => Ok(Self::Analyze),
            "download" => Ok(Self::Download),
            "playback" => Ok(Self::Playback),
            "video" => Ok(Self::Video),
            "maps" => Ok(Self::Maps),
            "tags" => Ok(Self::Tags),
            "integrations" => Ok(Self::Integrations),
            "ban" => Ok(Self::Ban),
            "about" => Ok(Self::About),
            "cameras" => Ok(Self::Cameras),
            other => Err(SettingsError::UnknownCategory(other.to_string())),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-tabs.tsx
/// Sidebar tab item descriptor matching upstream `SettingsTabs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsTabDescriptor {
    pub category: SettingsCategory,
    pub label: &'static str,
}

/// Returns settings tabs in the exact upstream display order.
pub const fn settings_tabs() -> &'static [SettingsTabDescriptor] {
    &[
        SettingsTabDescriptor { category: SettingsCategory::Ui, label: "UI" },
        SettingsTabDescriptor { category: SettingsCategory::Folders, label: "Folders" },
        SettingsTabDescriptor { category: SettingsCategory::Tags, label: "Tags" },
        SettingsTabDescriptor { category: SettingsCategory::Maps, label: "Maps" },
        SettingsTabDescriptor { category: SettingsCategory::Download, label: "Download" },
        SettingsTabDescriptor { category: SettingsCategory::Playback, label: "Playback" },
        SettingsTabDescriptor { category: SettingsCategory::Analyze, label: "Analyze" },
        SettingsTabDescriptor { category: SettingsCategory::Video, label: "Video" },
        SettingsTabDescriptor { category: SettingsCategory::Cameras, label: "Cameras" },
        SettingsTabDescriptor { category: SettingsCategory::Ban, label: "Ban" },
        SettingsTabDescriptor { category: SettingsCategory::Integrations, label: "Integrations" },
        SettingsTabDescriptor { category: SettingsCategory::Database, label: "Database" },
        SettingsTabDescriptor { category: SettingsCategory::About, label: "About" },
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-category-button.tsx
/// View model for a settings category button.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsCategoryButtonModel {
    pub category: SettingsCategory,
    pub label: String,
    pub is_active: bool,
}

impl SettingsCategoryButtonModel {
    pub fn new(category: SettingsCategory, label: impl Into<String>, current: SettingsCategory) -> Self {
        Self {
            category,
            label: label.into(),
            is_active: current == category,
        }
    }

    pub fn click(&self, overlay: &mut SettingsOverlayState) {
        overlay.show_category(self.category);
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/close-settings-button.tsx
/// View model for the close button in the settings sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseSettingsButtonModel {
    pub role: &'static str,
    pub aria_pressed: bool,
}

impl Default for CloseSettingsButtonModel {
    fn default() -> Self {
        Self {
            role: "button",
            aria_pressed: false,
        }
    }
}

impl CloseSettingsButtonModel {
    pub fn click(&self, overlay: &mut SettingsOverlayState) {
        overlay.close_settings();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-entry.tsx
/// Descriptor for a single titled settings row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsEntryModel {
    pub title: String,
    pub description: Option<String>,
}

impl SettingsEntryModel {
    pub fn new(title: impl Into<String>, description: Option<impl Into<String>>) -> Self {
        Self {
            title: title.into(),
            description: description.map(Into::into),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-overlay-provider.tsx
/// State of the settings overlay provider matching upstream `SettingsOverlayProvider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsOverlayState {
    pub are_settings_visible: bool,
    pub category: SettingsCategory,
    pub app_element_inert: bool,
    pub last_active_element_saved: bool,
    pub focus_restored: bool,
}

impl Default for SettingsOverlayState {
    fn default() -> Self {
        Self {
            are_settings_visible: false,
            category: SettingsCategory::Ui,
            app_element_inert: false,
            last_active_element_saved: false,
            focus_restored: false,
        }
    }
}

impl SettingsOverlayState {
    /// Context default value before provider initialization (`Folders`).
    pub fn context_default_category() -> SettingsCategory {
        SettingsCategory::Folders
    }

    pub fn show_category(&mut self, category: SettingsCategory) {
        self.category = category;
    }

    pub fn open_settings(&mut self, category: Option<SettingsCategory>) {
        if let Some(cat) = category {
            self.show_category(cat);
        }
        self.last_active_element_saved = true;
        self.focus_restored = false;
        self.app_element_inert = true;
        self.are_settings_visible = true;
    }

    pub fn close_settings(&mut self) {
        self.app_element_inert = false;
        self.focus_restored = true;
        self.are_settings_visible = false;
    }

    pub fn toggle_settings_visibility(&mut self) {
        if self.are_settings_visible {
            self.close_settings();
        } else {
            self.open_settings(None);
        }
    }

    pub fn show_about(&mut self) {
        self.open_settings(Some(SettingsCategory::About));
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-settings-overlay.ts
/// Accessor returning the current settings overlay state reference.
pub fn use_settings_overlay(overlay: &SettingsOverlayState) -> &SettingsOverlayState {
    overlay
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-overlay.tsx
/// Overlay keyboard & navigation-block behavior matching upstream `SettingsOverlay`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsOverlayBehavior {
    pub navigation_blocked: bool,
    pub element_id: &'static str,
}

impl Default for SettingsOverlayBehavior {
    fn default() -> Self {
        Self {
            navigation_blocked: true,
            element_id: "settings",
        }
    }
}

impl SettingsOverlayBehavior {
    /// Handles a keydown event; returns `true` when Escape closed the overlay.
    pub fn handle_key_down(&self, key: &str, overlay: &mut SettingsOverlayState) -> bool {
        if key == "Escape" {
            overlay.close_settings();
            true
        } else {
            false
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-view.tsx
/// View layout state tracking scroll reset and focus whenever category changes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsViewState {
    pub last_rendered_category: SettingsCategory,
    pub scroll_top: u32,
    pub content_focused: bool,
    pub max_content_width_px: u32,
}

impl Default for SettingsViewState {
    fn default() -> Self {
        Self {
            last_rendered_category: SettingsCategory::Ui,
            scroll_top: 0,
            content_focused: true,
            max_content_width_px: 900,
        }
    }
}

impl SettingsViewState {
    pub fn on_category_change(&mut self, category: SettingsCategory) {
        if self.last_rendered_category != category {
            self.last_rendered_category = category;
            self.scroll_top = 0;
            self.content_focused = true;
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings.tsx
/// Active settings panel identifier matching the exhaustive switch in `Settings`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SettingsPanel {
    FoldersSettings,
    DatabaseSettings,
    UiSettings,
    AnalyzeSettings,
    DownloadSettings,
    PlaybackSettings,
    VideoSettings,
    MapsSettings,
    TagsSettings,
    BanSettings,
    IntegrationsSettings,
    About,
    CamerasSettings,
}

/// Resolves a `SettingsCategory` exhaustively to its settings panel component model.
pub const fn resolve_settings_panel(category: SettingsCategory) -> SettingsPanel {
    match category {
        SettingsCategory::Folders => SettingsPanel::FoldersSettings,
        SettingsCategory::Database => SettingsPanel::DatabaseSettings,
        SettingsCategory::Ui => SettingsPanel::UiSettings,
        SettingsCategory::Analyze => SettingsPanel::AnalyzeSettings,
        SettingsCategory::Download => SettingsPanel::DownloadSettings,
        SettingsCategory::Playback => SettingsPanel::PlaybackSettings,
        SettingsCategory::Video => SettingsPanel::VideoSettings,
        SettingsCategory::Maps => SettingsPanel::MapsSettings,
        SettingsCategory::Tags => SettingsPanel::TagsSettings,
        SettingsCategory::Ban => SettingsPanel::BanSettings,
        SettingsCategory::Integrations => SettingsPanel::IntegrationsSettings,
        SettingsCategory::About => SettingsPanel::About,
        SettingsCategory::Cameras => SettingsPanel::CamerasSettings,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-actions.ts
/// Action constants matching upstream Redux Toolkit action creators.
pub const ACTION_SETTINGS_UPDATED: &str = "settings/updated";
pub const ACTION_DOWNLOAD_FOLDER_CHANGED: &str = "settings/download/folderChanged";
pub const ACTION_FFMPEG_VERSION_CHANGED: &str = "settings/video/ffmpegVersionChanged";
pub const ACTION_HLAE_VERSION_CHANGED: &str = "settings/video/hlaeVersionChanged";

/// Version-change payload emitted for FFmpeg and HLAE checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolVersionChangedPayload {
    pub version: Option<String>,
    pub is_update_available: bool,
}

/// Settings Redux action union.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum SettingsAction {
    #[serde(rename = "settings/updated")]
    SettingsUpdated { settings: Box<Settings> },
    #[serde(rename = "settings/download/folderChanged")]
    DownloadFolderChanged,
    #[serde(rename = "settings/video/ffmpegVersionChanged")]
    FfmpegVersionChanged(ToolVersionChangedPayload),
    #[serde(rename = "settings/video/hlaeVersionChanged")]
    HlaeVersionChanged(ToolVersionChangedPayload),
    #[serde(rename = "bootstrap/initializeAppSuccess")]
    InitializeAppSuccess { settings: Box<Settings> },
    #[serde(rename = "match/video/initializeVideoSuccess")]
    InitializeVideoSuccess { output_folder_path: String },
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/settings-reducer.ts
/// Pure reducer mirroring upstream `settingsReducer`.
pub fn settings_reducer(state: &Settings, action: SettingsAction) -> Settings {
    match action {
        SettingsAction::SettingsUpdated { settings } => *settings,
        SettingsAction::InitializeAppSuccess { settings } => *settings,
        SettingsAction::InitializeVideoSuccess { output_folder_path } => {
            let mut next = state.clone();
            next.video.output_folder_path = output_folder_path;
            next
        }
        SettingsAction::DownloadFolderChanged
        | SettingsAction::FfmpegVersionChanged(_)
        | SettingsAction::HlaeVersionChanged(_) => state.clone(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-settings.ts
/// Selector returning the root settings state.
pub fn use_settings(settings: &Settings) -> &Settings {
    settings
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-update-settings.ts
/// Applies a partial settings update and returns the resulting `settingsUpdated` action.
pub fn use_update_settings(
    settings: &Settings,
    partial: &serde_json::Value,
    options: Option<UpdateSettingsOptions>,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let updated = apply_settings_patch(settings, partial, options.unwrap_or_default())?;
    let action = SettingsAction::SettingsUpdated {
        settings: Box::new(updated.clone()),
    };
    Ok((updated, action))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-demos-settings.ts
/// Selector and updater for demos table settings (uses `preserveSourceArray: true`).
pub fn use_demos_settings(settings: &Settings) -> &DemosSettings {
    &settings.demos
}

pub fn update_demos_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "demos": partial }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-matches-settings.ts
/// Selector and updater for matches table settings (uses `preserveSourceArray: true`).
pub fn use_matches_settings(settings: &Settings) -> &MatchesSettings {
    &settings.matches
}

pub fn update_matches_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "matches": partial }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-pinned-player-steamid.ts
/// Selector returning the pinned player SteamID64 string.
pub fn use_pinned_player_steam_id(settings: &Settings) -> &str {
    &settings.pinned_player_steam_id
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-player-profile-settings.ts
/// Selector and updater for player profile filter settings (uses `preserveSourceArray: true`).
pub fn use_player_profile_settings(settings: &Settings) -> &PlayerProfileSettings {
    &settings.player_profile
}

pub fn update_player_profile_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "playerProfile": partial }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-players-settings.ts
/// Selector and updater for players table filter settings (uses `preserveSourceArray: true`).
pub fn use_players_settings(settings: &Settings) -> &PlayersSettings {
    &settings.players
}

pub fn update_players_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "players": partial }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-team-profile-settings.ts
/// Selector and updater for team profile filter settings (uses `preserveSourceArray: true`).
pub fn use_team_profile_settings(settings: &Settings) -> &TeamProfileSettings {
    &settings.team_profile
}

pub fn update_team_profile_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "teamProfile": partial }),
        Some(UpdateSettingsOptions { preserve_source_array: true }),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/use-teams-settings.ts
/// Selector and updater for teams table filter settings.
pub fn use_teams_settings(settings: &Settings) -> &TeamsSettings {
    &settings.teams
}

pub fn update_teams_settings(
    settings: &Settings,
    partial: &serde_json::Value,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "teams": partial }), None)
}
