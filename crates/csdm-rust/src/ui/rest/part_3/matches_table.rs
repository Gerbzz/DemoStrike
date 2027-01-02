//! Pure-Rust port of `src/ui/matches/table/*`, `matches-table-provider.tsx`, and `matches.tsx`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-table-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/match-with-cheater-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-status-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-table-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/matches-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/no-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/selected-match-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/table/use-matches-table.ts

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use super::keyboard::KeyboardEventData;
use super::matches_state::{ActiveMatchesFilters, MatchesState};
use super::types::{
    Game, MatchTable, Part3Error, Status, TableName, is_counter_strike_startable,
};

/// Fuzzy-searchable columns from `matches-table-provider.tsx`.
pub const FUZZY_SEARCH_COLUMN_IDS: &[&str] = &[
    "checksum",
    "name",
    "mapName",
    "teamAName",
    "teamBName",
    "serverName",
    "clientName",
];

pub const MATCHES_TABLE_PERSIST_KEY: TableName = TableName::Matches;

/// Sort direction matching `table-types.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Active sort column descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SortedColumn {
    pub id: String,
    pub direction: Option<SortDirection>,
}

pub fn default_matches_sorted_column() -> SortedColumn {
    SortedColumn {
        id: "analyzeDate".to_string(),
        direction: Some(SortDirection::Desc),
    }
}

/// Row selection mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowSelection {
    None,
    Single,
    Multiple,
}

/// Matches focus context passed into `useMatchesColumns(focus)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum MatchesFocus {
    PinnedPlayer {
        #[serde(rename = "steamId")]
        steam_id: String,
    },
}

/// Lightweight column descriptor for the matches table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchColumnDef {
    pub id: String,
    pub header_text: String,
    pub width: u32,
    pub visible: bool,
    pub allow_hiding: bool,
    pub allow_sort: bool,
}

/// Pure-Rust port of `TableInstance<MatchTable>` managed via `MatchesTableContext`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesTableInstance {
    ready: bool,
    data: Vec<MatchTable>,
    selected_row_ids: Vec<String>,
    fuzzy_search_text: String,
    row_selection: RowSelection,
    columns: Vec<MatchColumnDef>,
    hidden_column_ids: BTreeSet<String>,
    sorted_column: SortedColumn,
    persist_state_key: TableName,
    persist_scroll_key: TableName,
}

impl MatchesTableInstance {
    pub fn new(
        data: Vec<MatchTable>,
        selected_row_ids: Vec<String>,
        fuzzy_search_text: impl Into<String>,
        columns: Vec<MatchColumnDef>,
    ) -> Self {
        let mut hidden_column_ids = BTreeSet::new();
        for col in &columns {
            if !col.visible {
                hidden_column_ids.insert(col.id.clone());
            }
        }

        Self {
            ready: true,
            data,
            selected_row_ids,
            fuzzy_search_text: fuzzy_search_text.into(),
            row_selection: RowSelection::Multiple,
            columns,
            hidden_column_ids,
            sorted_column: default_matches_sorted_column(),
            persist_state_key: MATCHES_TABLE_PERSIST_KEY,
            persist_scroll_key: MATCHES_TABLE_PERSIST_KEY,
        }
    }

    pub fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
    }

    pub const fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn get_row_id(match_row: &MatchTable) -> &str {
        &match_row.checksum
    }

    pub fn get_data(&self) -> &[MatchTable] {
        &self.data
    }

    pub fn get_fuzzy_search_text(&self) -> &str {
        &self.fuzzy_search_text
    }

    pub fn set_fuzzy_search_text(&mut self, text: impl Into<String>) {
        self.fuzzy_search_text = text.into();
    }

    pub fn get_sorted_column(&self) -> &SortedColumn {
        &self.sorted_column
    }

    pub fn set_sorted_column(&mut self, column: SortedColumn) {
        self.sorted_column = column;
    }

    pub const fn persist_state_key(&self) -> TableName {
        self.persist_state_key
    }

    pub const fn persist_scroll_key(&self) -> TableName {
        self.persist_scroll_key
    }

    pub const fn row_selection(&self) -> RowSelection {
        self.row_selection
    }

    /// Filters rows across `FUZZY_SEARCH_COLUMN_IDS` and sorts by `sorted_column`.
    pub fn get_rows(&self) -> Vec<&MatchTable> {
        let query = self.fuzzy_search_text.trim().to_lowercase();
        let mut rows: Vec<&MatchTable> = self
            .data
            .iter()
            .filter(|m| {
                if query.is_empty() {
                    return true;
                }
                FUZZY_SEARCH_COLUMN_IDS.iter().any(|col_id| {
                    let field = match *col_id {
                        "checksum" => &m.checksum,
                        "name" => &m.name,
                        "mapName" => &m.map_name,
                        "teamAName" => &m.team_a_name,
                        "teamBName" => &m.team_b_name,
                        "serverName" => &m.server_name,
                        "clientName" => &m.client_name,
                        _ => return false,
                    };
                    field.to_lowercase().contains(&query)
                })
            })
            .collect();

        if let Some(dir) = self.sorted_column.direction {
            let col_id = self.sorted_column.id.as_str();
            rows.sort_by(|a, b| {
                let ord = match col_id {
                    "analyzeDate" => a.analyze_date.cmp(&b.analyze_date),
                    "date" => a.date.cmp(&b.date),
                    "name" => a.name.cmp(&b.name),
                    "mapName" => a.map_name.cmp(&b.map_name),
                    "teamAName" => a.team_a_name.cmp(&b.team_a_name),
                    "teamBName" => a.team_b_name.cmp(&b.team_b_name),
                    "killCount" => a.kill_count.cmp(&b.kill_count),
                    "deathCount" => a.death_count.cmp(&b.death_count),
                    "bannedPlayerCount" => a.banned_player_count.cmp(&b.banned_player_count),
                    _ => a.checksum.cmp(&b.checksum),
                };
                match dir {
                    SortDirection::Asc => ord,
                    SortDirection::Desc => ord.reverse(),
                }
            });
        }

        rows
    }

    pub fn get_row_ids(&self) -> Vec<String> {
        self.get_rows()
            .into_iter()
            .map(|m| m.checksum.clone())
            .collect()
    }

    pub fn get_row_count(&self) -> usize {
        self.get_rows().len()
    }

    pub fn get_selected_rows(&self) -> Vec<&MatchTable> {
        self.get_rows()
            .into_iter()
            .filter(|m| self.selected_row_ids.contains(&m.checksum))
            .collect()
    }

    pub fn get_selected_row_ids(&self) -> &[String] {
        &self.selected_row_ids
    }

    pub fn get_selected_row_count(&self) -> usize {
        self.selected_row_ids.len()
    }

    pub fn is_row_selected(&self, row_id: &str) -> bool {
        self.selected_row_ids.iter().any(|id| id == row_id)
    }

    pub fn select_row(&mut self, row_id: impl Into<String>) {
        let id = row_id.into();
        if !self.selected_row_ids.contains(&id) {
            self.selected_row_ids.push(id);
        }
    }

    pub fn deselect_all(&mut self) {
        self.selected_row_ids.clear();
    }

    pub fn is_column_visible(&self, column_id: &str) -> bool {
        !self.hidden_column_ids.contains(column_id)
    }

    pub fn show_column(&mut self, column_id: &str) {
        self.hidden_column_ids.remove(column_id);
    }

    pub fn hide_column(&mut self, column_id: &str) {
        self.hidden_column_ids.insert(column_id.to_string());
    }

    pub fn get_hideable_columns(&self) -> Vec<&MatchColumnDef> {
        self.columns.iter().filter(|c| c.allow_hiding).collect()
    }

    pub fn get_ordered_columns(&self) -> Vec<&MatchColumnDef> {
        self.columns
            .iter()
            .filter(|c| self.is_column_visible(&c.id))
            .collect()
    }
}

/// Port of `MatchesTableContext` holding an optional `MatchesTableInstance`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MatchesTableContext {
    pub instance: Option<MatchesTableInstance>,
}

/// Port of `useMatchesTable()` — returns an error if context is missing.
pub fn require_matches_table(ctx: &MatchesTableContext) -> Result<&MatchesTableInstance, Part3Error> {
    ctx.instance
        .as_ref()
        .ok_or(Part3Error::MissingMatchesTableContext)
}

/// Navigation payload created when double-clicking or opening a match row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchNavigationState {
    pub checksum: String,
    pub sibling_checksums: Vec<String>,
}

pub fn build_match_navigation_state(
    table: &MatchesTableInstance,
    match_row: &MatchTable,
) -> MatchNavigationState {
    MatchNavigationState {
        checksum: match_row.checksum.clone(),
        sibling_checksums: table.get_row_ids(),
    }
}

/// Action dispatched by `onKeyDown` inside `MatchesTableProvider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case")]
pub enum MatchesTableKeyAction {
    OpenDeleteDialog { checksums: Vec<String> },
    OpenRenameDialog { checksums: Vec<String> },
    OpenTagsDialog { checksums: Vec<String> },
    DelegateToCommentWidget,
}

/// Mirrors `onKeyDown` from `matches-table-provider.tsx`.
pub fn handle_matches_table_keydown(
    event: &KeyboardEventData,
    table: &MatchesTableInstance,
    is_mac: bool,
) -> MatchesTableKeyAction {
    let selected = table.get_selected_rows();
    let checksums: Vec<String> = selected.iter().map(|m| m.checksum.clone()).collect();
    let rename_key = if is_mac { "Enter" } else { "F2" };

    if event.key == "Backspace" {
        MatchesTableKeyAction::OpenDeleteDialog { checksums }
    } else if event.key == rename_key {
        MatchesTableKeyAction::OpenRenameDialog { checksums }
    } else if event.key == "t" {
        MatchesTableKeyAction::OpenTagsDialog { checksums }
    } else {
        MatchesTableKeyAction::DelegateToCommentWidget
    }
}

/// View model for `MatchesTableProvider`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesTableProviderViewModel {
    pub focus: MatchesFocus,
    pub table: MatchesTableInstance,
    pub is_comment_widget_visible: bool,
    pub comment_widget_checksums: Vec<String>,
}

pub fn build_matches_table_provider_view_model(
    pinned_player_steam_id: impl Into<String>,
    state: &MatchesState,
    columns: Vec<MatchColumnDef>,
    is_comment_widget_visible: bool,
) -> MatchesTableProviderViewModel {
    let focus = MatchesFocus::PinnedPlayer {
        steam_id: pinned_player_steam_id.into(),
    };
    let table = MatchesTableInstance::new(
        state.entities.clone(),
        state.selected_checksums.clone(),
        state.fuzzy_search_text.clone(),
        columns,
    );
    let comment_widget_checksums = table
        .get_selected_rows()
        .into_iter()
        .map(|m| m.checksum.clone())
        .collect();

    MatchesTableProviderViewModel {
        focus,
        table,
        is_comment_widget_visible,
        comment_widget_checksums,
    }
}

/// View model for `src/ui/matches/table/no-matches.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoMatchesViewModel {
    pub message: String,
    pub filtered: bool,
}

pub fn build_no_matches_view_model(
    filters: &ActiveMatchesFilters,
    fuzzy_search_text: &str,
) -> NoMatchesViewModel {
    let filtered = filters.has_active_filter || !fuzzy_search_text.is_empty();
    let message = if filtered {
        "No match found with active filters."
    } else {
        "No match found yet, you have to analyze demos to generate matches."
    };

    NoMatchesViewModel {
        message: message.to_string(),
        filtered,
    }
}

/// View model for `src/ui/matches/table/matches-table.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MatchesTableViewModel {
    Loading { message: String },
    Error { message: String },
    Empty(NoMatchesViewModel),
    Ready { row_count: usize },
}

pub fn build_matches_table_view_model(
    table: &MatchesTableInstance,
    status: Status,
    filters: &ActiveMatchesFilters,
    fuzzy_search_text: &str,
) -> MatchesTableViewModel {
    let is_loading = matches!(status, Status::Idle | Status::Loading) || !table.is_ready();
    if is_loading {
        return MatchesTableViewModel::Loading {
            message: "Loading matches…".to_string(),
        };
    }

    if status == Status::Error {
        return MatchesTableViewModel::Error {
            message: "An error occurred.".to_string(),
        };
    }

    let row_count = table.get_row_count();
    if row_count == 0 {
        return MatchesTableViewModel::Empty(build_no_matches_view_model(
            filters,
            fuzzy_search_text,
        ));
    }

    MatchesTableViewModel::Ready { row_count }
}

/// Plural formatting mirroring `match-count.tsx`.
pub fn format_match_count(count: usize) -> String {
    if count == 1 {
        "1 match".to_string()
    } else {
        format!("{count} matches")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchCountViewModel {
    pub count: usize,
    pub text: String,
}

pub fn build_match_count_view_model(table: &MatchesTableInstance) -> MatchCountViewModel {
    let count = table.get_row_count();
    MatchCountViewModel {
        count,
        text: format_match_count(count),
    }
}

/// Plural formatting mirroring `selected-match-count.tsx`.
pub fn format_selected_match_count(count: usize) -> String {
    if count == 1 {
        "1 match selected".to_string()
    } else {
        format!("{count} matches selected")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedMatchCountViewModel {
    pub count: usize,
    pub text: String,
}

pub fn build_selected_match_count_view_model(
    table: &MatchesTableInstance,
) -> SelectedMatchCountViewModel {
    let count = table.get_selected_row_count();
    SelectedMatchCountViewModel {
        count,
        text: format_selected_match_count(count),
    }
}

/// Plural formatting mirroring `match-with-cheater-indicator.tsx`.
pub fn format_cheater_match_count(count: usize) -> String {
    if count == 1 {
        "1 match with a cheater".to_string()
    } else {
        format!("{count} matches with a cheater")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchWithCheaterIndicatorViewModel {
    pub count: usize,
    pub text: String,
    pub color_class: String,
}

pub fn build_match_with_cheater_indicator_view_model(
    table: &MatchesTableInstance,
) -> MatchWithCheaterIndicatorViewModel {
    let count = table
        .get_rows()
        .into_iter()
        .filter(|m| m.banned_player_count > 0)
        .count();
    MatchWithCheaterIndicatorViewModel {
        count,
        text: format_cheater_match_count(count),
        color_class: "bg-vac-ban".to_string(),
    }
}

/// View model for `src/ui/matches/table/matches-status-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesTableStatusBarViewModel {
    pub match_count: MatchCountViewModel,
    pub selected_match_count: SelectedMatchCountViewModel,
    pub cheater_indicator: MatchWithCheaterIndicatorViewModel,
}

pub fn build_matches_table_status_bar_view_model(
    table: &MatchesTableInstance,
) -> MatchesTableStatusBarViewModel {
    MatchesTableStatusBarViewModel {
        match_count: build_match_count_view_model(table),
        selected_match_count: build_selected_match_count_view_model(table),
        cheater_indicator: build_match_with_cheater_indicator_view_model(table),
    }
}

/// Context menu entry mirroring `src/ui/matches/table/match-context-menu.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MatchContextMenuItem {
    NavigateToMatch {
        checksum: String,
        sibling_checksums: Vec<String>,
    },
    RevealDemoInExplorer {
        demo_path: String,
        checksum: String,
    },
    Watch {
        demo_path: String,
        game: Game,
    },
    Comment {
        disabled: bool,
    },
    Tags {
        checksums: Vec<String>,
    },
    ChangeMatchesType {
        checksums: Vec<String>,
    },
    UpdateTeamNames {
        label: String,
        checksums: Vec<String>,
    },
    Separator,
    ExportMatches {
        checksums: Vec<String>,
    },
    CopySubmenu {
        share_codes: Vec<String>,
        checksums: Vec<String>,
        filepaths: Vec<String>,
    },
    NavigateToMatchesDemo {
        checksums: Vec<String>,
    },
    UpdateMatchDemoLocation {
        checksums: Vec<String>,
    },
    Rename {
        checksums: Vec<String>,
    },
    Delete {
        checksums: Vec<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchContextMenuViewModel {
    pub items: Vec<MatchContextMenuItem>,
}

/// Builds the match context menu descriptor (returns `None` when `selected_matches` is empty).
pub fn build_match_context_menu_view_model(
    selected_matches: &[&MatchTable],
    match_checksums: &[String],
    is_mac: bool,
) -> Option<MatchContextMenuViewModel> {
    let selected_match = *selected_matches.last()?;
    let checksums: Vec<String> = selected_matches.iter().map(|m| m.checksum.clone()).collect();
    let share_codes: Vec<String> = selected_matches
        .iter()
        .map(|m| m.share_code.clone())
        .collect();
    let filepaths: Vec<String> = selected_matches
        .iter()
        .map(|m| m.demo_file_path.clone())
        .collect();

    let mut items = vec![
        MatchContextMenuItem::NavigateToMatch {
            checksum: selected_match.checksum.clone(),
            sibling_checksums: match_checksums.to_vec(),
        },
        MatchContextMenuItem::RevealDemoInExplorer {
            demo_path: selected_match.demo_file_path.clone(),
            checksum: selected_match.checksum.clone(),
        },
    ];

    if is_counter_strike_startable(selected_match.game, is_mac) {
        items.push(MatchContextMenuItem::Watch {
            demo_path: selected_match.demo_file_path.clone(),
            game: selected_match.game,
        });
    }

    items.extend([
        MatchContextMenuItem::Comment {
            disabled: selected_matches.len() != 1,
        },
        MatchContextMenuItem::Tags {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::ChangeMatchesType {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::UpdateTeamNames {
            label: "Update team names".to_string(),
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::Separator,
        MatchContextMenuItem::ExportMatches {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::Separator,
        MatchContextMenuItem::CopySubmenu {
            share_codes,
            checksums: checksums.clone(),
            filepaths,
        },
        MatchContextMenuItem::Separator,
        MatchContextMenuItem::NavigateToMatchesDemo {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::UpdateMatchDemoLocation {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::Separator,
        MatchContextMenuItem::Rename {
            checksums: checksums.clone(),
        },
        MatchContextMenuItem::Delete { checksums },
    ]);

    Some(MatchContextMenuViewModel { items })
}

/// Mirrors `useEffect` in `src/ui/matches/matches.tsx`.
pub fn should_fetch_matches_on_mount(status: Status) -> bool {
    status == Status::Idle
}

/// Page composition descriptor for `src/ui/matches/matches.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesPageViewModel {
    pub should_fetch_on_mount: bool,
    pub table: MatchesTableViewModel,
    pub status_bar: MatchesTableStatusBarViewModel,
}

pub fn build_matches_page_view_model(
    table: &MatchesTableInstance,
    status: Status,
    filters: &ActiveMatchesFilters,
    fuzzy_search_text: &str,
) -> MatchesPageViewModel {
    MatchesPageViewModel {
        should_fetch_on_mount: should_fetch_matches_on_mount(status),
        table: build_matches_table_view_model(table, status, filters, fuzzy_search_text),
        status_bar: build_matches_table_status_bar_view_model(table),
    }
}
