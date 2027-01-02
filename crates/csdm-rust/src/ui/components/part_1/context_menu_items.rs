//! Context menu action items (all 43 files under `ui/components/context-menu/items/`).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::context_menu::ContextMenuItemProps;
use super::types::{
    build_player_matches_path, build_player_steam_profile_url, ComponentError, DemoType,
    ExportVoiceMode, Game, IgnoredSteamAccount, Perspective, Platform, PlayerCameraDraft,
    ToastKind, ToastPayload, UiDemo, UiErrorCode, UiMatchTable, UiMatchTablePlayer,
    VideoSequenceDraft, VideoSettingsSnapshot, WatchType, SHOW_COMMENT_KEY,
};

/// Shared resolution for watch menu items that check whether CS must be killed first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchMenuResolution {
    ShowCounterStrikeRunningDialog { close_on_confirm: bool },
    ProceedImmediately,
}

pub const fn resolve_watch_menu_action(
    should_kill_cs: bool,
    close_on_confirm: bool,
) -> WatchMenuResolution {
    if should_kill_cs {
        WatchMenuResolution::ShowCounterStrikeRunningDialog { close_on_confirm }
    } else {
        WatchMenuResolution::ProceedImmediately
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/add-to-video-sequences-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddToVideoSequencesItemProps {
    pub start_tick: i64,
    pub end_tick: i64,
    pub player_focus_steam_id: String,
    pub player_focus_name: String,
}

impl AddToVideoSequencesItemProps {
    pub fn is_visible(&self, game: Game, is_mac: bool) -> bool {
        game.is_video_generation_available(is_mac)
    }

    pub fn to_menu_item(&self, game: Game, is_mac: bool) -> Option<ContextMenuItemProps> {
        self.is_visible(game, is_mac)
            .then(|| ContextMenuItemProps::new("Add to video sequences"))
    }

    pub fn build_sequence_draft(
        &self,
        demo_file_path: &str,
        existing_sequence_count: usize,
        settings: &VideoSettingsSnapshot,
    ) -> VideoSequenceDraft {
        VideoSequenceDraft {
            demo_file_path: demo_file_path.to_string(),
            start_tick: self.start_tick,
            end_tick: self.end_tick,
            number: existing_sequence_count + 1,
            show_only_death_notices: settings.show_only_death_notices,
            death_notices_duration: settings.death_notices_duration,
            player_cameras: vec![PlayerCameraDraft {
                tick: self.start_tick,
                player_steam_id: self.player_focus_steam_id.clone(),
                player_name: self.player_focus_name.clone(),
            }],
            show_x_ray: false,
            show_assists: true,
            record_audio: settings.record_audio,
            player_voices_enabled: false,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/analyze-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeItemProps {
    pub demos: Vec<UiDemo>,
}

impl AnalyzeItemProps {
    pub fn to_menu_item(&self) -> ContextMenuItemProps {
        ContextMenuItemProps::new("Analyze").with_disabled(self.demos.is_empty())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/change-matches-type-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeMatchesTypeItemProps {
    pub checksums: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateMatchesTypePayload {
    pub checksums: Vec<String>,
    pub demo_type: DemoType,
}

impl ChangeMatchesTypeItemProps {
    pub fn submenu_label() -> &'static str {
        "Change type"
    }

    pub fn build_payload(&self, demo_type: DemoType) -> UpdateMatchesTypePayload {
        UpdateMatchesTypePayload {
            checksums: self.checksums.clone(),
            demo_type,
        }
    }

    pub fn error_toast() -> ToastPayload {
        ToastPayload {
            id: Some("update-matches-type-error".to_string()),
            content: "An error occurred".to_string(),
            kind: ToastKind::Error,
            on_click_browse_folder: None,
        }
    }

    pub fn items() -> [ContextMenuItemProps; 2] {
        [
            ContextMenuItemProps::new("GOTV"),
            ContextMenuItemProps::new("POV"),
        ]
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/change-source-item.tsx
pub fn change_source_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Change source")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/comment-item.tsx
pub fn comment_item(is_disabled: bool) -> ContextMenuItemProps {
    ContextMenuItemProps::new("Comment")
        .with_shortcut(SHOW_COMMENT_KEY)
        .with_disabled(is_disabled)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-checksums-item.tsx
pub fn copy_checksums_text(checksums: &[String]) -> String {
    checksums.join(",")
}

pub fn copy_checksums_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Checksum")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-filepath-item.tsx
pub fn copy_filepaths_text(filepaths: &[String]) -> String {
    filepaths.join("\n")
}

pub fn copy_filepath_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("File path")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-item.tsx
pub const COPY_SUBMENU_LABEL: &str = "Copy";

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-name-item.tsx
pub fn copy_names_text(names: &[String]) -> String {
    names.join(",")
}

pub fn copy_name_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Copy name")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-sharecode-item.tsx
pub fn copy_sharecodes_text(share_codes: &[String]) -> String {
    share_codes.join("\n")
}

pub fn copy_sharecode_item(share_codes: &[String]) -> ContextMenuItemProps {
    let is_disabled = share_codes.iter().any(String::is_empty);
    ContextMenuItemProps::new("Share code").with_disabled(is_disabled)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/copy-steamid-item.tsx
pub fn copy_steam_ids_text(steam_ids: &[String]) -> String {
    steam_ids.join(",")
}

pub fn copy_steamid_item(custom_label: Option<&str>) -> ContextMenuItemProps {
    ContextMenuItemProps::new(custom_label.unwrap_or("Copy Steam ID"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/delete-item.tsx
pub fn delete_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Delete").with_shortcut("⟵")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/details-item.tsx
pub fn details_item(platform: Platform) -> ContextMenuItemProps {
    let shortcut = if platform.is_mac() { "⌘+↓" } else { "Enter" };
    ContextMenuItemProps::new("Details").with_shortcut(shortcut)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-chat-messages-item.tsx
/// State for the nested player selection dialog in `ExportChatMessagesItem`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectPlayersDialogState {
    pub players: Vec<UiMatchTablePlayer>,
    pub selected_steam_ids: Vec<String>,
}

impl SelectPlayersDialogState {
    pub fn new(players: Vec<UiMatchTablePlayer>) -> Self {
        let selected_steam_ids = players.iter().map(|p| p.steam_id.clone()).collect();
        Self {
            players,
            selected_steam_ids,
        }
    }

    pub fn is_confirm_disabled(&self) -> bool {
        self.selected_steam_ids.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportChatMessagesItemProps {
    pub checksums: Vec<String>,
    pub players: Option<Vec<UiMatchTablePlayer>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportChatMessagesRoute {
    SelectPlayersDialog,
    SingleMatch { checksum: String, steam_ids: Vec<String> },
    MultipleMatchesPickFolder { checksums: Vec<String>, steam_ids: Vec<String> },
}

impl ExportChatMessagesItemProps {
    pub fn to_menu_item(&self) -> ContextMenuItemProps {
        ContextMenuItemProps::new("Chat messages").with_disabled(self.checksums.is_empty())
    }

    pub fn initial_route(&self) -> ExportChatMessagesRoute {
        if self.players.as_ref().is_some_and(|p| !p.is_empty()) {
            ExportChatMessagesRoute::SelectPlayersDialog
        } else {
            self.route_with_steam_ids(Vec::new())
        }
    }

    pub fn route_with_steam_ids(&self, steam_ids: Vec<String>) -> ExportChatMessagesRoute {
        if self.checksums.len() == 1 {
            ExportChatMessagesRoute::SingleMatch {
                checksum: self.checksums[0].clone(),
                steam_ids,
            }
        } else {
            ExportChatMessagesRoute::MultipleMatchesPickFolder {
                checksums: self.checksums.clone(),
                steam_ids,
            }
        }
    }

    pub fn result_toast(result: Result<bool, ()>, output_folder_path: &str) -> ToastPayload {
        match result {
            Ok(true) => ToastPayload {
                id: None,
                content: "Chat messages exported, click here to reveal the folder".to_string(),
                kind: ToastKind::Success,
                on_click_browse_folder: Some(output_folder_path.to_string()),
            },
            Ok(false) => ToastPayload {
                id: None,
                content: "No chat messages to export".to_string(),
                kind: ToastKind::Warning,
                on_click_browse_folder: None,
            },
            Err(()) => ToastPayload {
                id: None,
                content: "An error occurred".to_string(),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            },
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-matches-item.tsx
/// Deduplicated export summary derived from selected matches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesSummary {
    pub checksums: Vec<String>,
    pub share_codes: Vec<String>,
    pub filepaths: Vec<String>,
    pub unique_players: Vec<UiMatchTablePlayer>,
}

pub fn build_export_matches_summary(matches: &[UiMatchTable]) -> Option<ExportMatchesSummary> {
    if matches.is_empty() {
        return None;
    }

    let mut checksums = Vec::with_capacity(matches.len());
    let mut share_codes = Vec::with_capacity(matches.len());
    let mut filepaths = Vec::with_capacity(matches.len());
    let mut seen_steam_ids = HashSet::new();
    let mut unique_players = Vec::new();

    for m in matches {
        checksums.push(m.checksum.clone());
        share_codes.push(m.share_code.clone());
        filepaths.push(m.demo_file_path.clone());
        for player in &m.players {
            if seen_steam_ids.insert(player.steam_id.clone()) {
                unique_players.push(player.clone());
            }
        }
    }

    Some(ExportMatchesSummary {
        checksums,
        share_codes,
        filepaths,
        unique_players,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-matches-to-json-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesToJsonItemProps {
    pub checksums: Vec<String>,
}

impl ExportMatchesToJsonItemProps {
    pub fn to_menu_item(&self) -> ContextMenuItemProps {
        ContextMenuItemProps::new("JSON")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-players-voice-item.tsx
pub const ROSETTA_SUPPORT_URL: &str = "https://support.apple.com/en-us/HT211861";

/// State machine for `SelectExportModeDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectExportModeDialogState {
    pub mode: ExportVoiceMode,
    pub players: Vec<UiMatchTablePlayer>,
    pub selected_steam_ids: Vec<String>,
}

impl SelectExportModeDialogState {
    pub fn new(players: Option<Vec<UiMatchTablePlayer>>) -> Self {
        let players = players.unwrap_or_default();
        let selected_steam_ids = players.iter().map(|p| p.steam_id.clone()).collect();
        Self {
            mode: ExportVoiceMode::SingleFull,
            players,
            selected_steam_ids,
        }
    }

    pub fn is_confirm_disabled(&self) -> bool {
        !self.players.is_empty() && self.selected_steam_ids.is_empty()
    }

    pub fn mode_options() -> Vec<(ExportVoiceMode, &'static str)> {
        ExportVoiceMode::ALL
            .iter()
            .copied()
            .map(|m| (m, m.label()))
            .collect()
    }
}

/// Progress/warning/fatal-error state machine for `ExportPlayersVoiceDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPlayersVoiceDialogState {
    pub output_folder_path: String,
    pub warnings: Vec<String>,
    pub message: String,
    pub error: Option<String>,
    pub is_exporting: bool,
}

impl ExportPlayersVoiceDialogState {
    pub fn new(output_folder_path: impl Into<String>) -> Self {
        Self {
            output_folder_path: output_folder_path.into(),
            warnings: Vec::new(),
            message: "Export in progress…".to_string(),
            error: None,
            is_exporting: true,
        }
    }

    pub fn can_dismiss(&self) -> bool {
        !self.is_exporting
    }

    pub fn on_progress(&mut self, demo_number: usize, total_demo_count: usize) {
        self.message = format!("Exporting demo {demo_number} of {total_demo_count}...");
    }

    pub fn on_done(&mut self) {
        self.is_exporting = false;
        self.message = "Export done.".to_string();
    }

    /// Maps every voice extractor error code identically to upstream switch cases.
    pub fn on_error(&mut self, demo_path: &str, error_code: UiErrorCode) {
        match error_code {
            UiErrorCode::DemoNotFound => {
                self.warnings.push(format!("Demo not found: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorDecodingError => {
                self.warnings.push(format!("Decoding error: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorNoVoiceDataFound => {
                self.warnings
                    .push(format!("No voice data found for demo: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorParsingError => {
                self.warnings
                    .push(format!("Failed to parse demo: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorUnsupportedAudioCodec => {
                self.warnings
                    .push(format!("Unsupported audio codec: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorCreateAudioFileError => {
                self.warnings
                    .push(format!("Failed to create audio file: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorInvalidArgs => {
                self.warnings
                    .push(format!("Invalid arguments for demo: {demo_path}"));
            }
            UiErrorCode::CsVoiceExtractorLoadCsgoLibError => {
                self.error =
                    Some("Failed to load the Counter-Strike audio library.".to_string());
            }
            UiErrorCode::CsVoiceExtractorOpenDemoError => {
                self.warnings
                    .push("Failed to open the demo file.".to_string());
            }
            UiErrorCode::CsVoiceExtractorMissingLibraryFiles => {
                self.error = Some("Some required library files are missing.".to_string());
            }
            UiErrorCode::CsVoiceExtractorUnsupportedDemoFormat => {
                self.warnings
                    .push("This demo format is not supported.".to_string());
            }
            UiErrorCode::BadCpuType => {
                self.error = Some(format!(
                    "You need to install Rosetta ({ROSETTA_SUPPORT_URL})."
                ));
            }
            UiErrorCode::UnknownError | UiErrorCode::ChecksumsMismatch => {
                self.error = Some("An error occurred.".to_string());
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPlayersVoiceItemProps {
    pub demo_paths: Vec<String>,
    pub players: Option<Vec<UiMatchTablePlayer>>,
}

impl ExportPlayersVoiceItemProps {
    pub fn to_menu_item(&self) -> ContextMenuItemProps {
        ContextMenuItemProps::new("Players voice").with_disabled(self.demo_paths.is_empty())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/export-to-xlsx-item.tsx
pub fn export_to_xlsx_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("XLSX")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/ignore-steam-account-ban-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IgnoreBanAction {
    RemoveIgnored { steam_id: String },
    AddIgnored { steam_id: String, toast: ToastPayload },
}

pub fn resolve_ignore_steam_account_ban_item(
    steam_id: &str,
    ignored_accounts: &[IgnoredSteamAccount],
) -> (ContextMenuItemProps, IgnoreBanAction) {
    let is_ignored = ignored_accounts.iter().any(|a| a.steam_id == steam_id);
    if is_ignored {
        (
            ContextMenuItemProps::new("Stop ignoring player's bans"),
            IgnoreBanAction::RemoveIgnored {
                steam_id: steam_id.to_string(),
            },
        )
    } else {
        (
            ContextMenuItemProps::new("Ignore player's bans"),
            IgnoreBanAction::AddIgnored {
                steam_id: steam_id.to_string(),
                toast: ToastPayload {
                    id: None,
                    content: "Steam account added to ignored list".to_string(),
                    kind: ToastKind::Info,
                    on_click_browse_folder: None,
                },
            },
        )
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-demo-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigateToDemoTarget {
    pub demo_path: String,
    pub sibling_demo_paths: Vec<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-match-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigateToMatchTarget {
    pub checksum: String,
    pub sibling_checksums: Vec<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-matches-demo-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigateToMatchesDemoTarget {
    pub demo_file_path: String,
    pub sibling_demo_paths: Vec<String>,
    pub checksum: String,
}

pub fn navigate_to_matches_demo_item(
    matches: &[UiMatchTable],
) -> (ContextMenuItemProps, Option<NavigateToMatchesDemoTarget>) {
    let is_disabled = matches.len() != 1;
    let target = if is_disabled {
        None
    } else {
        let m = &matches[0];
        Some(NavigateToMatchesDemoTarget {
            demo_file_path: m.demo_file_path.clone(),
            sibling_demo_paths: matches.iter().map(|x| x.demo_file_path.clone()).collect(),
            checksum: m.checksum.clone(),
        })
    };
    (
        ContextMenuItemProps::new("See demo").with_disabled(is_disabled),
        target,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-player-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigateToPlayerTarget {
    pub steam_id: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/navigate-to-team-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigateToTeamTarget {
    pub team_name: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-faceit-profile-item.tsx
pub fn build_faceit_profile_url(nickname: &str) -> String {
    format!("https://www.faceit.com/en/players/{nickname}")
}

pub fn open_faceit_profile_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Open FACEIT profile")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-leetify-profile-item.tsx
pub fn build_leetify_profile_url(steam_id: &str) -> String {
    format!("https://leetify.com/app/profile/{steam_id}")
}

pub fn open_leetify_profile_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Open Leetify profile")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-renown-profile-item.tsx
pub fn build_renown_profile_url(steam_id: &str) -> String {
    format!("https://renown.gg/profile/{steam_id}")
}

pub fn open_renown_profile_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Open Renown profile")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/open-steam-profile-item.tsx
pub const MAX_STEAM_PROFILES_OPEN: usize = 10;

pub fn build_steam_profile_urls(steam_ids: &[String]) -> Vec<String> {
    steam_ids
        .iter()
        .take(MAX_STEAM_PROFILES_OPEN)
        .map(|id| build_player_steam_profile_url(id))
        .collect()
}

pub fn open_steam_profile_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Open Steam community profile")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/pin-player-item.tsx
pub fn resolve_pin_player_item(
    steam_id: &str,
    pinned_player_steam_id: &str,
) -> (ContextMenuItemProps, String) {
    let is_pinned = pinned_player_steam_id == steam_id;
    let label = if is_pinned {
        "Unpin this player"
    } else {
        "Pin this player"
    };
    let next_pinned = if is_pinned { "" } else { steam_id };
    (ContextMenuItemProps::new(label), next_pinned.to_string())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/rename-item.tsx
pub fn rename_item(platform: Platform) -> ContextMenuItemProps {
    let shortcut = if platform.is_mac() { "Enter" } else { "F2" };
    ContextMenuItemProps::new("Rename").with_shortcut(shortcut)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/reveal-file-in-explorer-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealMenuItemOutcome {
    BrowseToFile { file_path: String },
    FileNotFound { file_path: String },
}

pub fn reveal_file_in_explorer_item(platform: Platform) -> ContextMenuItemProps {
    ContextMenuItemProps::new(platform.reveal_in_explorer_label())
}

pub fn resolve_reveal_file_item(file_path: &str, file_exists: bool) -> RevealMenuItemOutcome {
    if file_exists {
        RevealMenuItemOutcome::BrowseToFile {
            file_path: file_path.to_string(),
        }
    } else {
        RevealMenuItemOutcome::FileNotFound {
            file_path: file_path.to_string(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/reveal-demo-in-explorer-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealDemoMenuItemOutcome {
    BrowseToFile { demo_path: String },
    DemoNotFound { demo_path: String, checksum: String },
}

pub fn resolve_reveal_demo_item(
    demo_path: &str,
    checksum: &str,
    file_exists: bool,
) -> RevealDemoMenuItemOutcome {
    if file_exists {
        RevealDemoMenuItemOutcome::BrowseToFile {
            demo_path: demo_path.to_string(),
        }
    } else {
        RevealDemoMenuItemOutcome::DemoNotFound {
            demo_path: demo_path.to_string(),
            checksum: checksum.to_string(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/see-player-profile-item.tsx
pub fn see_player_profile_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("See profile")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/show-player-matches-item.tsx
pub fn show_player_matches_item(steam_ids: &[String]) -> (ContextMenuItemProps, Option<String>) {
    let url = steam_ids.first().map(|id| build_player_matches_path(id));
    (
        ContextMenuItemProps::new("Show matches").with_disabled(steam_ids.is_empty()),
        url,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/tags-item.tsx
pub fn tags_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Tags").with_shortcut("T")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/update-match-demo-location-item.tsx
pub fn update_match_demo_location_item(matches: &[UiMatchTable]) -> ContextMenuItemProps {
    ContextMenuItemProps::new("Update demo location").with_disabled(matches.len() != 1)
}

pub fn update_match_demo_location_error_toast(error_code: UiErrorCode) -> ToastPayload {
    let err = if error_code == UiErrorCode::ChecksumsMismatch {
        ComponentError::ChecksumsMismatch
    } else {
        ComponentError::GenericError
    };
    ToastPayload {
        id: None,
        content: err.to_string(),
        kind: ToastKind::Error,
        on_click_browse_folder: None,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/update-name-item.tsx
pub fn update_name_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Update name")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-item.tsx
pub fn watch_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Watch")
}

pub fn resolve_watch_item(should_kill_cs: bool) -> WatchMenuResolution {
    resolve_watch_menu_action(should_kill_cs, true)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-as-suspect-item.tsx
pub fn watch_player_as_suspect_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("As a suspect")
}

pub fn resolve_watch_player_as_suspect(should_kill_cs: bool) -> WatchMenuResolution {
    resolve_watch_menu_action(should_kill_cs, true)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-highlights-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchPlayerActionsOutcome {
    OpenSelectActionsPovDialog {
        demo_path: String,
        player_steam_id: String,
        watch_type: WatchType,
    },
    DirectPlayback {
        demo_path: String,
        steam_id: String,
        perspective: Perspective,
        watch_type: WatchType,
    },
}

pub fn watch_player_highlights_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Highlights")
}

pub fn resolve_watch_player_highlights_start(
    demo_path: &str,
    steam_id: &str,
    game: Game,
    use_custom_highlights: bool,
) -> WatchPlayerActionsOutcome {
    if use_custom_highlights || game != Game::Csgo {
        WatchPlayerActionsOutcome::OpenSelectActionsPovDialog {
            demo_path: demo_path.to_string(),
            player_steam_id: steam_id.to_string(),
            watch_type: WatchType::Highlights,
        }
    } else {
        WatchPlayerActionsOutcome::DirectPlayback {
            demo_path: demo_path.to_string(),
            steam_id: steam_id.to_string(),
            perspective: Perspective::Player,
            watch_type: WatchType::Highlights,
        }
    }
}

pub fn resolve_watch_player_highlights_click(should_kill_cs: bool) -> WatchMenuResolution {
    resolve_watch_menu_action(should_kill_cs, false)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-lowlights-item.tsx
pub fn watch_player_lowlights_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Lowlights")
}

pub fn resolve_watch_player_lowlights_start(
    demo_path: &str,
    steam_id: &str,
    game: Game,
    use_custom_lowlights: bool,
) -> WatchPlayerActionsOutcome {
    if use_custom_lowlights || game != Game::Csgo {
        WatchPlayerActionsOutcome::OpenSelectActionsPovDialog {
            demo_path: demo_path.to_string(),
            player_steam_id: steam_id.to_string(),
            watch_type: WatchType::Lowlights,
        }
    } else {
        WatchPlayerActionsOutcome::DirectPlayback {
            demo_path: demo_path.to_string(),
            steam_id: steam_id.to_string(),
            perspective: Perspective::Player,
            watch_type: WatchType::Lowlights,
        }
    }
}

pub fn resolve_watch_player_lowlights_click(should_kill_cs: bool) -> WatchMenuResolution {
    resolve_watch_menu_action(should_kill_cs, false)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-rounds-item.tsx
pub fn watch_player_rounds_item() -> ContextMenuItemProps {
    ContextMenuItemProps::new("Rounds")
}

pub fn resolve_watch_player_rounds_click(should_kill_cs: bool) -> WatchMenuResolution {
    resolve_watch_menu_action(should_kill_cs, true)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/items/watch-player-item.tsx
/// Builds the submenu entries for `WatchPlayerItem`. `As a suspect` is CS:GO-only.
pub fn build_watch_player_submenu(game: Game) -> Vec<ContextMenuItemProps> {
    let mut items = vec![
        watch_player_rounds_item(),
        watch_player_highlights_item(),
        watch_player_lowlights_item(),
    ];
    if game == Game::Csgo {
        items.push(watch_player_as_suspect_item());
    }
    items
}
