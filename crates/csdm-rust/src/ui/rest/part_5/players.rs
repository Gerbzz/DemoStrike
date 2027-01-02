//! Pure-Rust port of `ui/players/**` (34 upstream `.ts`/`.tsx` files).

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/ban-filter.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/columns-visibility.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/fuzzy-search-text-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/player-details-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/players-filter-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/action-bar/refresh-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/no-players.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/players-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/players-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/players-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/players-tags-dialogs.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/players.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/bans-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/bans-indicators.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/export-players-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/export-players-to-xlsx-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-comment-widget.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/player-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/players-table-status-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/selected-player-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/use-players-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/table/use-players-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-active-players-filters.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-fetch-players.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-fuzzy-search-text.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-players.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/players/use-selected-players-steamids.ts

use super::types::{
    BanFilter, ColumnDescriptor, DEFAULT_TABLE_ROW_HEIGHT, DateRange, ExportOutputType,
    ExportPlayersToXlsxPayload, MatchFilters, NavigationTarget, Part5Error, PlayerSheetName,
    PlayerTable, PlayersSettings, PlayersTableFilter, RendererClientMessage, SortDirection,
    SortedColumn, Status, TableName, TextAlign, ToastDescriptor, ToastType,
    are_arrays_values_the_same, compare_date_strings, compare_nullable_f64, format_date_utc,
    format_time_to_damage, last_array_item, matches_fuzzy_query, pluralize, round_number,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

/// Fuzzy search columns configured in `players-table-provider.tsx`.
pub const PLAYERS_FUZZY_SEARCH_COLUMN_IDS: &[&str] = &["name", "steamId"];

/// Actions handled by `playersReducer` (`players-actions.ts` plus cross-slice actions).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum PlayersAction {
    #[serde(rename = "players/fetchStart")]
    FetchPlayersStart { filter: PlayersTableFilter },
    #[serde(rename = "players/fetchSuccess")]
    FetchPlayersSuccess { players: Vec<PlayerTable> },
    #[serde(rename = "players/fetchError")]
    FetchPlayersError,
    #[serde(rename = "players/selectionChanged")]
    SelectionChanged { steam_ids: Vec<String> },
    #[serde(rename = "players/fuzzySearchTextChanged")]
    FuzzySearchTextChanged { text: String },
    #[serde(rename = "player/commentUpdated")]
    PlayerCommentUpdated { steam_id: String, comment: String },
    #[serde(rename = "tags/playersUpdated")]
    PlayersTagsUpdated {
        steam_ids: Vec<String>,
        tag_ids: Vec<String>,
    },
    #[serde(rename = "player/steamAccountNameUpdated")]
    SteamAccountNameUpdated { steam_id: String, name: String },
}

/// Redux slice state matching `PlayersState` (`ui/players/players-reducer.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersState {
    pub status: Status,
    pub entities: Vec<PlayerTable>,
    pub selected_player_steam_ids: Vec<String>,
    pub fuzzy_search_text: String,
}

impl Default for PlayersState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            entities: Vec::new(),
            selected_player_steam_ids: Vec::new(),
            fuzzy_search_text: String::new(),
        }
    }
}

/// Pure reducer port of `playersReducer` (`ui/players/players-reducer.ts`).
pub fn players_reducer(state: &PlayersState, action: PlayersAction) -> PlayersState {
    let mut next = state.clone();
    match action {
        PlayersAction::FetchPlayersStart { .. } => {
            next.status = Status::Loading;
            next.entities.clear();
        }
        PlayersAction::FetchPlayersSuccess { players } => {
            next.status = Status::Success;
            next.entities = players;
        }
        PlayersAction::FetchPlayersError => {
            next.status = Status::Error;
        }
        PlayersAction::SelectionChanged { steam_ids } => {
            next.selected_player_steam_ids = steam_ids;
        }
        PlayersAction::FuzzySearchTextChanged { text } => {
            next.fuzzy_search_text = text;
        }
        PlayersAction::PlayerCommentUpdated { steam_id, comment } => {
            if let Some(player) = next.entities.iter_mut().find(|p| p.steam_id == steam_id) {
                player.comment = comment;
            }
        }
        PlayersAction::PlayersTagsUpdated { steam_ids, tag_ids } => {
            for player in &mut next.entities {
                if steam_ids.contains(&player.steam_id) {
                    player.tag_ids = tag_ids.clone();
                }
            }
        }
        PlayersAction::SteamAccountNameUpdated { steam_id, name } => {
            if let Some(player) = next.entities.iter_mut().find(|p| p.steam_id == steam_id) {
                player.name = name;
            }
        }
    }
    next
}

/// Selector port of `usePlayersState`.
pub fn select_players_state(state: &PlayersState) -> &PlayersState {
    state
}

/// Selector port of `usePlayers`.
pub fn select_players(state: &PlayersState) -> &[PlayerTable] {
    &state.entities
}

/// Selector port of `usePlayersStatus`.
pub fn select_players_status(state: &PlayersState) -> Status {
    state.status
}

/// Selector port of `useFuzzySearchText`.
pub fn select_fuzzy_search_text(state: &PlayersState) -> &str {
    &state.fuzzy_search_text
}

/// Selector port of `useSelectedPlayerSteamIds`.
pub fn select_selected_player_steam_ids(state: &PlayersState) -> &[String] {
    &state.selected_player_steam_ids
}

/// Active filter flags matching `useActivePlayersFilters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivePlayersFilters {
    /// True when ban or period filters differ from defaults (exact upstream formula).
    pub has_active_filter: bool,
    pub has_active_ban_filters: bool,
    pub has_active_tags_filter: bool,
}

/// Computes active filter indicators against `defaultSettings.players` and `defaultSettings.demos.tagIds`.
pub fn compute_active_players_filters(settings: &PlayersSettings) -> ActivePlayersFilters {
    let default_bans: [BanFilter; 0] = [];
    let default_tag_ids: [String; 0] = [];
    let has_active_ban_filters = !are_arrays_values_the_same(&default_bans, &settings.bans);
    let has_active_tags_filter = !are_arrays_values_the_same(&default_tag_ids, &settings.tag_ids);
    let has_active_period_filter = settings.start_date.is_some() || settings.end_date.is_some();

    ActivePlayersFilters {
        has_active_filter: has_active_ban_filters || has_active_period_filter,
        has_active_ban_filters,
        has_active_tags_filter,
    }
}

/// Partial update options mirroring `Partial<PlayersTableFilter>` in `use-fetch-players.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchPlayersOptions {
    pub bans: Option<Vec<BanFilter>>,
    /// Outer `Option` represents key presence (`'startDate' in options`).
    pub start_date: Option<Option<String>>,
    /// Outer `Option` represents key presence (`'endDate' in options`).
    pub end_date: Option<Option<String>>,
    pub tag_ids: Option<Vec<String>>,
}

/// Builds the resolved `PlayersTableFilter` payload matching `useFetchPlayers`.
pub fn build_fetch_players_payload(
    settings: &PlayersSettings,
    options: Option<&FetchPlayersOptions>,
) -> PlayersTableFilter {
    match options {
        None => PlayersTableFilter {
            bans: settings.bans.clone(),
            start_date: settings.start_date.clone(),
            end_date: settings.end_date.clone(),
            tag_ids: settings.tag_ids.clone(),
        },
        Some(opts) => PlayersTableFilter {
            bans: opts.bans.clone().unwrap_or_else(|| settings.bans.clone()),
            start_date: match &opts.start_date {
                Some(override_start) => override_start.clone(),
                None => settings.start_date.clone(),
            },
            end_date: match &opts.end_date {
                Some(override_end) => override_end.clone(),
                None => settings.end_date.clone(),
            },
            tag_ids: opts
                .tag_ids
                .clone()
                .unwrap_or_else(|| settings.tag_ids.clone()),
        },
    }
}

/// Creates the IPC message and start action for `useFetchPlayers`.
pub fn prepare_fetch_players_request(
    settings: &PlayersSettings,
    options: Option<&FetchPlayersOptions>,
) -> (PlayersAction, RendererClientMessage) {
    let payload = build_fetch_players_payload(settings, options);
    (
        PlayersAction::FetchPlayersStart {
            filter: payload.clone(),
        },
        RendererClientMessage::FetchPlayersTable(payload),
    )
}

/// Single option descriptor in `BansFilter` (`action-bar/ban-filter.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanFilterOption {
    pub id: BanFilter,
    pub label: String,
}

/// Returns the 4 ban filter options matching `useBanOptions`.
pub fn ban_filter_options() -> Vec<BanFilterOption> {
    vec![
        BanFilterOption {
            id: BanFilter::None,
            label: "None".to_string(),
        },
        BanFilterOption {
            id: BanFilter::VacBanned,
            label: "VAC banned".to_string(),
        },
        BanFilterOption {
            id: BanFilter::GameBanned,
            label: "Game banned".to_string(),
        },
        BanFilterOption {
            id: BanFilter::CommunityBanned,
            label: "Community banned".to_string(),
        },
    ]
}

/// Stateful helper model matching `BansFilter` (`action-bar/ban-filter.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BansFilterModel {
    pub title: String,
    pub options: Vec<BanFilterOption>,
    pub selected_bans: Vec<BanFilter>,
    pub has_active_filter: bool,
}

impl BansFilterModel {
    pub fn new(selected_bans: Vec<BanFilter>, has_active_filter: bool) -> Self {
        Self {
            title: "Bans".to_string(),
            options: ban_filter_options(),
            selected_bans,
            has_active_filter,
        }
    }

    pub fn select_all(&self) -> Vec<BanFilter> {
        self.options.iter().map(|opt| opt.id).collect()
    }

    pub fn deselect_all(&self) -> Vec<BanFilter> {
        Vec::new()
    }

    pub fn toggle(&self, ban: BanFilter) -> Vec<BanFilter> {
        if self.selected_bans.contains(&ban) {
            self.selected_bans
                .iter()
                .copied()
                .filter(|&id| id != ban)
                .collect()
        } else {
            let mut next = self.selected_bans.clone();
            next.push(ban);
            next
        }
    }
}

/// Action bar filter dropdown model (`action-bar/players-filter-dropdown.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersFilterDropdownModel {
    pub active_filters: ActivePlayersFilters,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub bans_filter: BansFilterModel,
    pub selected_tag_ids: Vec<String>,
}

impl PlayersFilterDropdownModel {
    pub fn from_settings(settings: &PlayersSettings) -> Self {
        let active_filters = compute_active_players_filters(settings);
        Self {
            bans_filter: BansFilterModel::new(
                settings.bans.clone(),
                active_filters.has_active_ban_filters,
            ),
            active_filters,
            start_date: settings.start_date.clone(),
            end_date: settings.end_date.clone(),
            selected_tag_ids: settings.tag_ids.clone(),
        }
    }

    pub fn on_bans_change(&self, bans: Vec<BanFilter>) -> FetchPlayersOptions {
        FetchPlayersOptions {
            bans: Some(bans),
            ..Default::default()
        }
    }

    pub fn on_period_change(&self, range: Option<&DateRange>) -> FetchPlayersOptions {
        FetchPlayersOptions {
            start_date: Some(range.and_then(|r| r.from.clone())),
            end_date: Some(range.and_then(|r| r.to.clone())),
            ..Default::default()
        }
    }

    pub fn on_tags_change(&self, tag_ids: Vec<String>) -> FetchPlayersOptions {
        FetchPlayersOptions {
            tag_ids: Some(tag_ids),
            ..Default::default()
        }
    }
}

/// Button model matching `PlayersColumnsVisibility`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersColumnsVisibilityModel {
    pub is_disabled: bool,
}

impl PlayersColumnsVisibilityModel {
    pub fn from_status(status: Status) -> Self {
        Self {
            is_disabled: status != Status::Success,
        }
    }
}

/// Input model matching `FuzzySearchTextInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FuzzySearchInputModel {
    pub value: String,
}

impl FuzzySearchInputModel {
    pub fn from_state(state: &PlayersState) -> Self {
        Self {
            value: state.fuzzy_search_text.clone(),
        }
    }

    pub fn on_change(text: String) -> PlayersAction {
        PlayersAction::FuzzySearchTextChanged { text }
    }
}

/// Button model matching `PlayerDetailsButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDetailsButtonModel {
    pub is_disabled: bool,
    pub target_steam_id: Option<String>,
}

impl PlayerDetailsButtonModel {
    pub fn from_state(status: Status, selected_steam_ids: &[String]) -> Self {
        let is_disabled = status == Status::Loading || selected_steam_ids.is_empty();
        let target_steam_id = last_array_item(selected_steam_ids).ok().cloned();
        Self {
            is_disabled,
            target_steam_id,
        }
    }

    pub fn activate(&self) -> Option<NavigationTarget> {
        if self.is_disabled {
            return None;
        }
        self.target_steam_id
            .clone()
            .map(|steam_id| NavigationTarget::Player { steam_id })
    }
}

/// Button model matching `RefreshPlayersButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshPlayersButtonModel {
    pub is_disabled: bool,
}

impl RefreshPlayersButtonModel {
    pub fn from_status(status: Status) -> Self {
        Self {
            is_disabled: status == Status::Loading,
        }
    }
}

/// Action bar model matching `PlayersActionBar` (`ui/players/action-bar.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersActionBarViewModel {
    pub details_button: PlayerDetailsButtonModel,
    pub refresh_button: RefreshPlayersButtonModel,
    pub filter_dropdown: PlayersFilterDropdownModel,
    pub columns_visibility: PlayersColumnsVisibilityModel,
    pub fuzzy_search_input: FuzzySearchInputModel,
}

impl PlayersActionBarViewModel {
    pub fn build(
        state: &PlayersState,
        settings: &PlayersSettings,
        selected_row_ids: &[String],
    ) -> Self {
        Self {
            details_button: PlayerDetailsButtonModel::from_state(state.status, selected_row_ids),
            refresh_button: RefreshPlayersButtonModel::from_status(state.status),
            filter_dropdown: PlayersFilterDropdownModel::from_settings(settings),
            columns_visibility: PlayersColumnsVisibilityModel::from_status(state.status),
            fuzzy_search_input: FuzzySearchInputModel::from_state(state),
        }
    }
}

/// Empty state descriptor matching `NoPlayers` (`ui/players/no-players.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoPlayersViewModel {
    pub message: String,
    pub filtered: bool,
}

impl NoPlayersViewModel {
    pub fn build(state: &PlayersState, settings: &PlayersSettings) -> Self {
        let active = compute_active_players_filters(settings);
        let filtered = active.has_active_filter || !state.fuzzy_search_text.is_empty();
        let message = if filtered {
            "No player found with current filters.".to_string()
        } else {
            "No player found, you have to analyze demos to generate players.".to_string()
        };
        Self { message, filtered }
    }
}

/// Props/outcome model matching `PlayersTagsDialog` (`ui/players/players-tags-dialogs.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTagsDialogModel {
    pub steam_ids: Vec<String>,
    pub default_tag_ids: Vec<String>,
}

impl PlayersTagsDialogModel {
    pub fn new(steam_ids: Vec<String>, default_tag_ids: Vec<String>) -> Self {
        Self {
            steam_ids,
            default_tag_ids,
        }
    }

    pub fn build_update_command(
        &self,
        tag_ids: Vec<String>,
    ) -> (RendererClientMessage, PlayersAction) {
        let msg = RendererClientMessage::UpdatePlayersTags {
            steam_ids: self.steam_ids.clone(),
            tag_ids: tag_ids.clone(),
        };
        let action = PlayersAction::PlayersTagsUpdated {
            steam_ids: self.steam_ids.clone(),
            tag_ids,
        };
        (msg, action)
    }

    pub fn error_toast() -> ToastDescriptor {
        ToastDescriptor {
            id: "players-tags-update-error".to_string(),
            content: "An error occurred".to_string(),
            toast_type: ToastType::Error,
        }
    }
}

/// Cell model matching `BansCell` (`table/bans-cell.tsx`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BansCellViewModel {
    pub show_vac_banned: bool,
    pub show_game_banned: bool,
    pub show_community_banned: bool,
}

impl BansCellViewModel {
    pub fn from_player(player: &PlayerTable) -> Self {
        Self {
            show_vac_banned: player.is_vac_banned,
            show_game_banned: player.is_game_banned,
            show_community_banned: player.is_community_banned,
        }
    }
}

/// Status bar ban summary matching `BansIndicators` (`table/bans-indicators.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BansIndicatorsModel {
    pub vac_banned_player_count: usize,
    pub game_banned_player_count: usize,
    pub community_banned_player_count: usize,
    pub vac_label: String,
    pub game_label: String,
    pub community_label: String,
}

impl BansIndicatorsModel {
    pub fn from_rows(rows: &[PlayerTable]) -> Self {
        let mut vac_banned_player_count = 0;
        let mut game_banned_player_count = 0;
        let mut community_banned_player_count = 0;
        for player in rows {
            if player.is_vac_banned {
                vac_banned_player_count += 1;
            }
            if player.is_game_banned {
                game_banned_player_count += 1;
            }
            if player.is_community_banned {
                community_banned_player_count += 1;
            }
        }
        Self {
            vac_banned_player_count,
            game_banned_player_count,
            community_banned_player_count,
            vac_label: pluralize(vac_banned_player_count, "# VAC ban", "# VAC bans"),
            game_label: pluralize(game_banned_player_count, "# game ban", "# game bans"),
            community_label: pluralize(
                community_banned_player_count,
                "# community ban",
                "# community bans",
            ),
        }
    }
}

/// Cell model matching `PlayerAvatarCell` (`table/player-avatar-cell.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerAvatarCellModel {
    pub avatar_url: Option<String>,
    pub player_name: String,
}

impl PlayerAvatarCellModel {
    pub fn from_player(player: &PlayerTable) -> Self {
        Self {
            avatar_url: player.avatar.clone(),
            player_name: player.name.clone(),
        }
    }
}

/// Sub-menu model matching `ExportPlayersItem` (`table/export-players-item.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlayersItemModel {
    pub label: String,
    pub steam_ids: Vec<String>,
}

impl ExportPlayersItemModel {
    pub fn from_steam_ids(steam_ids: &[String]) -> Option<Self> {
        if steam_ids.is_empty() {
            return None;
        }
        Some(Self {
            label: "Export".to_string(),
            steam_ids: steam_ids.to_vec(),
        })
    }
}

/// Checkbox descriptor inside `ExportPlayersToXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSheetCheckbox {
    pub sheet: PlayerSheetName,
    pub field_name: String,
    pub label: String,
    pub default_checked: bool,
}

/// Dialog model matching `ExportPlayersToXlsxDialog` (`table/export-players-to-xlsx-dialog.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlayersToXlsxDialogModel {
    pub steam_ids: Vec<String>,
    pub filters: Option<MatchFilters>,
    pub export_payload: Option<ExportPlayersToXlsxPayload>,
}

impl ExportPlayersToXlsxDialogModel {
    pub fn new(steam_ids: Vec<String>, filters: Option<MatchFilters>) -> Self {
        Self {
            steam_ids,
            filters,
            export_payload: None,
        }
    }

    /// Returns checkboxes matching `renderCheckboxes(isExportIntoSingleFile)`.
    pub fn checkboxes(is_export_into_single_file: bool) -> Vec<ExportSheetCheckbox> {
        let sheets: &[PlayerSheetName] = if is_export_into_single_file {
            &[
                PlayerSheetName::General,
                PlayerSheetName::Maps,
                PlayerSheetName::Clutch,
                PlayerSheetName::Utility,
                PlayerSheetName::Economy,
            ]
        } else {
            &[
                PlayerSheetName::Players,
                PlayerSheetName::Maps,
                PlayerSheetName::Rounds,
                PlayerSheetName::Clutch,
                PlayerSheetName::Utility,
                PlayerSheetName::Economy,
            ]
        };

        sheets
            .iter()
            .map(|&sheet| ExportSheetCheckbox {
                sheet,
                field_name: sheet.form_field_name().to_string(),
                label: sheet.translation_label().to_string(),
                default_checked: true,
            })
            .collect()
    }

    /// Builds `ExportPlayersToXlsxPayload` matching `onOutputSelected(type, outputPath, formData)`.
    pub fn select_output(
        &mut self,
        output_type: ExportOutputType,
        output_path: String,
        form_fields: &BTreeSet<String>,
    ) -> RendererClientMessage {
        let all_sheets = [
            PlayerSheetName::General,
            PlayerSheetName::Players,
            PlayerSheetName::Maps,
            PlayerSheetName::Rounds,
            PlayerSheetName::Clutch,
            PlayerSheetName::Utility,
            PlayerSheetName::Economy,
        ];
        let mut sheets = BTreeMap::new();
        for sheet in all_sheets {
            sheets.insert(sheet, form_fields.contains(sheet.form_field_name()));
        }

        let payload = match output_type {
            ExportOutputType::File => ExportPlayersToXlsxPayload {
                steam_ids: self.steam_ids.clone(),
                sheets,
                export_each_player_to_single_file: false,
                output_file_path: Some(output_path),
                output_folder_path: None,
                filters: None,
            },
            ExportOutputType::Folder => ExportPlayersToXlsxPayload {
                steam_ids: self.steam_ids.clone(),
                sheets,
                export_each_player_to_single_file: true,
                output_file_path: None,
                output_folder_path: Some(output_path),
                filters: self.filters.clone(),
            },
        };

        self.export_payload = Some(payload.clone());
        RendererClientMessage::ExportPlayersToXlsx(payload)
    }
}

/// Widget model matching `PlayerCommentWidget` (`table/player-comment-widget.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCommentWidgetModel {
    pub steam_id: String,
    pub comment: String,
}

impl PlayerCommentWidgetModel {
    pub fn from_players(players: &[PlayerTable]) -> Option<Self> {
        let selected = players.first()?;
        Some(Self {
            steam_id: selected.steam_id.clone(),
            comment: selected.comment.clone(),
        })
    }

    /// Mirrors `onBlur`: skips dispatching if the comment text is unchanged.
    pub fn on_blur(&self, new_comment: &str) -> Option<PlayersAction> {
        if new_comment == self.comment {
            return None;
        }
        Some(PlayersAction::PlayerCommentUpdated {
            steam_id: self.steam_id.clone(),
            comment: new_comment.to_string(),
        })
    }
}

/// Update-name dialog launch props captured by `PlayerContextMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlayerNameDialogProps {
    pub steam_id: String,
    pub name: String,
}

/// Context menu model matching `PlayerContextMenu` (`table/player-context-menu.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerContextMenuModel {
    pub selected_player_steam_id: String,
    pub player_steam_ids: Vec<String>,
    pub is_multiple_selection: bool,
    pub show_comment_item: bool,
    pub show_update_name_item: bool,
    pub tags_dialog: PlayersTagsDialogModel,
    pub update_name_dialog: Option<UpdatePlayerNameDialogProps>,
    pub export_item: Option<ExportPlayersItemModel>,
}

impl PlayerContextMenuModel {
    pub fn from_players(players: &[PlayerTable]) -> Option<Self> {
        if players.is_empty() {
            return None;
        }
        let player_steam_ids: Vec<String> = players.iter().map(|p| p.steam_id.clone()).collect();
        let selected_player_steam_id = last_array_item(&player_steam_ids).ok()?.clone();
        let is_multiple_selection = player_steam_ids.len() > 1;
        let default_tag_ids: Vec<String> = players
            .iter()
            .flat_map(|p| p.tag_ids.iter().cloned())
            .collect();
        let update_name_dialog = if !is_multiple_selection {
            Some(UpdatePlayerNameDialogProps {
                steam_id: players[0].steam_id.clone(),
                name: players[0].name.clone(),
            })
        } else {
            None
        };
        let export_item = ExportPlayersItemModel::from_steam_ids(&player_steam_ids);

        Some(Self {
            selected_player_steam_id,
            tags_dialog: PlayersTagsDialogModel::new(player_steam_ids.clone(), default_tag_ids),
            player_steam_ids,
            is_multiple_selection,
            show_comment_item: !is_multiple_selection,
            show_update_name_item: !is_multiple_selection,
            update_name_dialog,
            export_item,
        })
    }
}

/// Player count label model matching `PlayerCount` (`table/player-count.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCountViewModel {
    pub count: usize,
    pub label: String,
}

impl PlayerCountViewModel {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            label: pluralize(count, "# player", "# players"),
        }
    }
}

/// Selected player count label model matching `SelectedPlayerCount`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedPlayerCountViewModel {
    pub count: usize,
    pub label: String,
}

impl SelectedPlayerCountViewModel {
    pub fn new(count: usize) -> Self {
        Self {
            count,
            label: pluralize(count, "# player selected", "# players selected"),
        }
    }
}

/// Status bar view model matching `PlayersTableStatusBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableStatusBarViewModel {
    pub player_count: PlayerCountViewModel,
    pub selected_player_count: SelectedPlayerCountViewModel,
    pub bans_indicators: BansIndicatorsModel,
}

impl PlayersTableStatusBarViewModel {
    pub fn from_table(table: &PlayersTableInstance) -> Self {
        Self {
            player_count: PlayerCountViewModel::new(table.row_count()),
            selected_player_count: SelectedPlayerCountViewModel::new(table.selected_row_count()),
            bans_indicators: BansIndicatorsModel::from_rows(&table.rows),
        }
    }
}

/// Returns all 27 column descriptors matching `use-players-columns.ts`.
pub fn players_columns() -> Vec<ColumnDescriptor> {
    vec![
        ColumnDescriptor {
            visibility_text: Some("Comment".to_string()),
            cell_kind: Some("comment".to_string()),
            allow_resize: false,
            allow_move: false,
            ..ColumnDescriptor::default_column("comment", "comment", "", "Comment", 20.0)
        },
        ColumnDescriptor {
            visibility_text: Some("Tags".to_string()),
            cell_kind: Some("tags".to_string()),
            allow_resize: false,
            allow_move: false,
            allow_sort: false,
            ..ColumnDescriptor::default_column("tags", "tagIds", "", "Tags", 20.0)
        },
        ColumnDescriptor {
            visibility_text: Some("Avatar".to_string()),
            cell_kind: Some("avatar".to_string()),
            allow_resize: false,
            allow_sort: false,
            allow_move: false,
            no_padding: true,
            ..ColumnDescriptor::default_column(
                "avatar",
                "avatar",
                "",
                "Avatar",
                DEFAULT_TABLE_ROW_HEIGHT,
            )
        },
        ColumnDescriptor {
            cell_kind: Some("rank".to_string()),
            no_padding: true,
            allow_resize: false,
            ..ColumnDescriptor::default_column("rank", "rank", "Rank", "Rank", 65.0)
        },
        ColumnDescriptor {
            visibility_text: Some("Bans".to_string()),
            cell_kind: Some("bans".to_string()),
            allow_resize: false,
            allow_move: false,
            allow_sort: false,
            ..ColumnDescriptor::default_column("bans", "isVacBanned", "", "Bans", 20.0)
        },
        ColumnDescriptor {
            max_width: Some(500.0),
            ..ColumnDescriptor::default_column("name", "name", "Name", "Name", 200.0)
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "match-count",
                "matchCount",
                "Matches",
                "Number of matches played",
                50.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Kills".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column("kill-count", "killCount", "K", "Kills", 50.0)
        },
        ColumnDescriptor {
            visibility_text: Some("Assists".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column("assist-count", "assistCount", "A", "Assists", 50.0)
        },
        ColumnDescriptor {
            visibility_text: Some("Deaths".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column("death-count", "deathCount", "D", "Deaths", 50.0)
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            cell_kind: Some("kill-death-diff".to_string()),
            ..ColumnDescriptor::default_column(
                "kill-death-diff",
                "killCount",
                "K/D diff",
                "Kill/Death difference",
                50.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "kill-death-ratio",
                "killDeathRatio",
                "K/D",
                "Kill-Death Ratio",
                50.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "hltv-rating-2",
                "hltvRating2",
                "HLTV 2.0",
                "Estimated HLTV 2.0 rating",
                60.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "hltv-rating",
                "hltvRating",
                "HLTV",
                "HLTV 1.0 rating",
                60.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Headshot".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "headshot-count",
                "headshotCount",
                "HS",
                "Headshot",
                50.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Headshot %".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "headshot-percent",
                "headshotPercentage",
                "HS%",
                "Headshot Percentage",
                60.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "kast",
                "kast",
                "KAST",
                "Percentage of rounds in which the player either had a kill, assist, survived or was traded",
                60.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "threeKill",
                "threeKillCount",
                "3K",
                "3-kill rounds",
                50.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "fourKill",
                "fourKillCount",
                "4K",
                "4-kill rounds",
                50.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "fiveKill",
                "fiveKillCount",
                "5K",
                "5-kill rounds",
                50.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Utility damage per round".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "udr",
                "utilityDamagePerRound",
                "UDR",
                "Utility damage per round",
                60.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Average time to damage".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "average-time-to-damage",
                "averageTimeToDamage",
                "TTD",
                "Average time in milliseconds between the moment the player saw an enemy and the moment they damaged them",
                50.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Average time to kill".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "average-time-to-kill",
                "averageTimeToKill",
                "TTK",
                "Average time in milliseconds between the moment the player saw an enemy and the moment they killed them",
                50.0,
            )
        },
        ColumnDescriptor {
            visibility_text: Some("Average Damage per Round".to_string()),
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "adr",
                "averageDamagePerRound",
                "ADR",
                "Average Damage per Round",
                60.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(100.0),
            text_align: Some(TextAlign::Right),
            ..ColumnDescriptor::default_column(
                "mvp",
                "mvpCount",
                "MVP",
                "Most Valuable Player",
                60.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(250.0),
            ..ColumnDescriptor::default_column(
                "last-match-ban",
                "lastMatchDate",
                "Last match date",
                "Last match date",
                200.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(250.0),
            ..ColumnDescriptor::default_column(
                "last-ban-date",
                "lastBanDate",
                "Last ban date",
                "Last ban date",
                200.0,
            )
        },
    ]
}

/// Formats a player cell value matching the `formatter` closures in `use-players-columns.ts`.
pub fn format_player_column_value(player: &PlayerTable, column_id: &str) -> Option<String> {
    match column_id {
        "comment" => Some(player.comment.clone()),
        "rank" => Some(player.rank.to_string()),
        "name" => Some(player.name.clone()),
        "match-count" => Some(player.match_count.to_string()),
        "kill-count" => Some(player.kill_count.to_string()),
        "assist-count" => Some(player.assist_count.to_string()),
        "death-count" => Some(player.death_count.to_string()),
        "kill-death-diff" => Some((player.kill_count - player.death_count).to_string()),
        "kill-death-ratio" => Some(round_number(player.kill_death_ratio, Some(2)).to_string()),
        "hltv-rating-2" => Some(round_number(player.hltv_rating2, Some(2)).to_string()),
        "hltv-rating" => Some(round_number(player.hltv_rating, Some(2)).to_string()),
        "headshot-count" => Some(player.headshot_count.to_string()),
        "headshot-percent" => Some(round_number(player.headshot_percentage, None).to_string()),
        "kast" => Some(round_number(player.kast, Some(1)).to_string()),
        "threeKill" => Some(player.three_kill_count.to_string()),
        "fourKill" => Some(player.four_kill_count.to_string()),
        "fiveKill" => Some(player.five_kill_count.to_string()),
        "udr" => Some(round_number(player.utility_damage_per_round, Some(1)).to_string()),
        "average-time-to-damage" => {
            Some(format_time_to_damage(player.average_time_to_damage, false))
        }
        "average-time-to-kill" => Some(format_time_to_damage(player.average_time_to_kill, false)),
        "adr" => Some(round_number(player.average_damage_per_round, Some(1)).to_string()),
        "mvp" => Some(player.mvp_count.to_string()),
        "last-match-ban" => Some(format_date_utc(&player.last_match_date)),
        "last-ban-date" => player.last_ban_date.as_deref().map(format_date_utc),
        _ => None,
    }
}

/// Sorts player rows matching the custom and default comparators in `use-players-columns.ts`.
pub fn sort_players(rows: &mut [PlayerTable], sorted: &SortedColumn) {
    let dir = sorted.direction;
    rows.sort_by(|a, b| match sorted.id.as_str() {
        "comment" => apply_dir(a.comment.cmp(&b.comment), dir),
        "rank" => apply_dir(a.rank.cmp(&b.rank), dir),
        "name" => apply_dir(a.name.to_lowercase().cmp(&b.name.to_lowercase()), dir),
        "match-count" => apply_dir(a.match_count.cmp(&b.match_count), dir),
        "kill-count" => apply_dir(a.kill_count.cmp(&b.kill_count), dir),
        "assist-count" => apply_dir(a.assist_count.cmp(&b.assist_count), dir),
        "death-count" => apply_dir(a.death_count.cmp(&b.death_count), dir),
        "kill-death-diff" => apply_dir(
            (a.kill_count - a.death_count).cmp(&(b.kill_count - b.death_count)),
            dir,
        ),
        "kill-death-ratio" => apply_f64_dir(a.kill_death_ratio, b.kill_death_ratio, dir),
        "hltv-rating-2" => apply_f64_dir(a.hltv_rating2, b.hltv_rating2, dir),
        "hltv-rating" => apply_f64_dir(a.hltv_rating, b.hltv_rating, dir),
        "headshot-count" => apply_dir(a.headshot_count.cmp(&b.headshot_count), dir),
        "headshot-percent" => apply_f64_dir(a.headshot_percentage, b.headshot_percentage, dir),
        "kast" => apply_f64_dir(a.kast, b.kast, dir),
        "threeKill" => apply_dir(a.three_kill_count.cmp(&b.three_kill_count), dir),
        "fourKill" => apply_dir(a.four_kill_count.cmp(&b.four_kill_count), dir),
        "fiveKill" => apply_dir(a.five_kill_count.cmp(&b.five_kill_count), dir),
        "udr" => apply_f64_dir(a.utility_damage_per_round, b.utility_damage_per_round, dir),
        "average-time-to-damage" => {
            compare_nullable_f64(a.average_time_to_damage, b.average_time_to_damage, dir)
        }
        "average-time-to-kill" => {
            compare_nullable_f64(a.average_time_to_kill, b.average_time_to_kill, dir)
        }
        "adr" => apply_f64_dir(a.average_damage_per_round, b.average_damage_per_round, dir),
        "mvp" => apply_dir(a.mvp_count.cmp(&b.mvp_count), dir),
        "last-match-ban" => {
            compare_date_strings(Some(&a.last_match_date), Some(&b.last_match_date), dir)
        }
        "last-ban-date" => {
            compare_date_strings(a.last_ban_date.as_deref(), b.last_ban_date.as_deref(), dir)
        }
        _ => Ordering::Equal,
    });
}

fn apply_dir(ord: Ordering, dir: SortDirection) -> Ordering {
    match dir {
        SortDirection::Asc => ord,
        SortDirection::Desc => ord.reverse(),
    }
}

fn apply_f64_dir(a: f64, b: f64, dir: SortDirection) -> Ordering {
    apply_dir(a.partial_cmp(&b).unwrap_or(Ordering::Equal), dir)
}

/// Row ID accessor matching `getRowId(row)` in `players-table-provider.tsx`.
pub fn player_row_id(row: &PlayerTable) -> &str {
    &row.steam_id
}

/// Pure-Rust representation of `TableInstance<PlayerTable>` provided by `PlayersTableProvider`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableInstance {
    pub persist_state_key: TableName,
    pub persist_scroll_key: TableName,
    pub row_selection: String,
    pub fuzzy_search_column_ids: Vec<String>,
    pub fuzzy_search_text: String,
    pub sorted_column: SortedColumn,
    pub columns: Vec<ColumnDescriptor>,
    pub hidden_column_ids: BTreeSet<String>,
    pub rows: Vec<PlayerTable>,
    pub selected_row_ids: Vec<String>,
    pub is_ready: bool,
    pub is_comment_widget_visible: bool,
}

impl PlayersTableInstance {
    /// Builds a table instance mirroring `PlayersTableProvider` defaults.
    pub fn from_state(state: &PlayersState) -> Self {
        let mut rows: Vec<PlayerTable> = state
            .entities
            .iter()
            .filter(|player| {
                matches_fuzzy_query(&player.name, &state.fuzzy_search_text)
                    || matches_fuzzy_query(&player.steam_id, &state.fuzzy_search_text)
            })
            .cloned()
            .collect();

        let sorted_column = SortedColumn {
            id: "match-count".to_string(),
            direction: SortDirection::Desc,
        };
        sort_players(&mut rows, &sorted_column);

        Self {
            persist_state_key: TableName::Players,
            persist_scroll_key: TableName::Players,
            row_selection: "multiple".to_string(),
            fuzzy_search_column_ids: PLAYERS_FUZZY_SEARCH_COLUMN_IDS
                .iter()
                .map(|s| (*s).to_string())
                .collect(),
            fuzzy_search_text: state.fuzzy_search_text.clone(),
            sorted_column,
            columns: players_columns(),
            hidden_column_ids: BTreeSet::new(),
            rows,
            selected_row_ids: state.selected_player_steam_ids.clone(),
            is_ready: true,
            is_comment_widget_visible: false,
        }
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn selected_row_count(&self) -> usize {
        self.selected_row_ids.len()
    }

    pub fn selected_rows(&self) -> Vec<PlayerTable> {
        self.rows
            .iter()
            .filter(|row| self.selected_row_ids.contains(&row.steam_id))
            .cloned()
            .collect()
    }

    pub fn set_sort(&mut self, sorted_column: SortedColumn) {
        sort_players(&mut self.rows, &sorted_column);
        self.sorted_column = sorted_column;
    }

    pub fn set_fuzzy_search_text(&mut self, all_entities: &[PlayerTable], text: String) {
        let mut filtered: Vec<PlayerTable> = all_entities
            .iter()
            .filter(|player| {
                matches_fuzzy_query(&player.name, &text)
                    || matches_fuzzy_query(&player.steam_id, &text)
            })
            .cloned()
            .collect();
        sort_players(&mut filtered, &self.sorted_column);
        self.fuzzy_search_text = text;
        self.rows = filtered;
    }

    pub fn toggle_column_visibility(&mut self, column_id: &str) {
        if !self.hidden_column_ids.remove(column_id) {
            self.hidden_column_ids.insert(column_id.to_string());
        }
    }

    pub fn show_comment_widget(&mut self) {
        self.is_comment_widget_visible = true;
    }

    pub fn hide_comment_widget(&mut self) {
        self.is_comment_widget_visible = false;
    }
}

/// Optional context container mirroring `PlayersTableContext` (`table/players-table-context.ts`).
#[derive(Debug, Clone, Default)]
pub struct PlayersTableContext {
    pub table: Option<PlayersTableInstance>,
}

/// Context guard mirroring `usePlayersTable` (`table/use-players-table.ts`).
pub fn require_players_table(
    context: &PlayersTableContext,
) -> Result<&PlayersTableInstance, Part5Error> {
    context
        .table
        .as_ref()
        .ok_or(Part5Error::MissingPlayersTableContext)
}

/// View model matching `PlayersTable` render branches (`ui/players/players-table.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlayersTableViewModel {
    Loading {
        message: String,
    },
    Error {
        message: String,
    },
    Empty(NoPlayersViewModel),
    Ready {
        table: PlayersTableInstance,
        status_bar: PlayersTableStatusBarViewModel,
        comment_widget: Option<PlayerCommentWidgetModel>,
    },
}

/// Top-level composite view model matching `Players` (`ui/players/players.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersViewModel {
    pub action_bar: PlayersActionBarViewModel,
    pub table_view: PlayersTableViewModel,
}

/// Builds the full `PlayersViewModel` from slice state, settings, and provider table instance.
pub fn build_players_view_model(
    state: &PlayersState,
    settings: &PlayersSettings,
    table: &PlayersTableInstance,
) -> PlayersViewModel {
    let action_bar = PlayersActionBarViewModel::build(state, settings, &table.selected_row_ids);
    let table_view = if state.status == Status::Loading || !table.is_ready {
        PlayersTableViewModel::Loading {
            message: "Loading players\u{2026}".to_string(),
        }
    } else if state.status == Status::Error {
        PlayersTableViewModel::Error {
            message: "An error occurred.".to_string(),
        }
    } else if table.row_count() == 0 {
        PlayersTableViewModel::Empty(NoPlayersViewModel::build(state, settings))
    } else {
        let comment_widget = if table.is_comment_widget_visible {
            PlayerCommentWidgetModel::from_players(&table.selected_rows())
        } else {
            None
        };
        PlayersTableViewModel::Ready {
            status_bar: PlayersTableStatusBarViewModel::from_table(table),
            table: table.clone(),
            comment_widget,
        }
    };

    PlayersViewModel {
        action_bar,
        table_view,
    }
}
