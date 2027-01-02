//! Pure-Rust port of `src/ui/teams/` (directory reducer, selectors, columns, table model,
//! action bar, filter dropdown, context menu, and status bar descriptors).

use std::cmp::Ordering;
use std::collections::BTreeSet;

use chrono::DateTime;
use serde::{Deserialize, Serialize};

use super::types::{
    renderer_client_messages, round_number, route_path, ComponentDescriptor, Status, TableName,
    TeamsSettings,
};

/// Row type mirroring `csdm/common/types/team-table#TeamTable`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamTable {
    pub name: String,
    pub match_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub average_damage_per_round: f64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub last_match_date: String,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
}

impl TeamTable {
    pub fn kill_death_diff(&self) -> i64 {
        self.kill_count as i64 - self.death_count as i64
    }
}

/// Filter payload mirroring `csdm/node/database/teams/teams-table-filter#TeamsTableFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsTableFilter {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-actions.ts
/// Redux actions for the teams directory slice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum TeamsAction {
    #[serde(rename = "teams/fetchStart")]
    FetchTeamsStart { filter: TeamsTableFilter },
    #[serde(rename = "teams/fetchSuccess")]
    FetchTeamsSuccess { teams: Vec<TeamTable> },
    #[serde(rename = "teams/fetchError")]
    FetchTeamsError,
    #[serde(rename = "teams/selectionChanged")]
    SelectionChanged { names: Vec<String> },
    #[serde(rename = "teams/fuzzySearchTextChanged")]
    FuzzySearchTextChanged { text: String },
}

impl TeamsAction {
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::FetchTeamsStart { .. } => "teams/fetchStart",
            Self::FetchTeamsSuccess { .. } => "teams/fetchSuccess",
            Self::FetchTeamsError => "teams/fetchError",
            Self::SelectionChanged { .. } => "teams/selectionChanged",
            Self::FuzzySearchTextChanged { .. } => "teams/fuzzySearchTextChanged",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-reducer.ts
/// State managed by `teamsReducer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsState {
    pub status: Status,
    pub entities: Vec<TeamTable>,
    pub selected_team_names: Vec<String>,
    pub fuzzy_search_text: String,
}

impl Default for TeamsState {
    fn default() -> Self {
        Self {
            status: Status::Loading,
            entities: Vec::new(),
            selected_team_names: Vec::new(),
            fuzzy_search_text: String::new(),
        }
    }
}

/// Pure reducer matching upstream `teamsReducer`.
pub fn teams_reducer(mut state: TeamsState, action: TeamsAction) -> TeamsState {
    match action {
        TeamsAction::FetchTeamsStart { .. } => {
            state.status = Status::Loading;
            state.entities.clear();
        }
        TeamsAction::FetchTeamsSuccess { teams } => {
            state.status = Status::Success;
            state.entities = teams;
        }
        TeamsAction::FetchTeamsError => {
            state.status = Status::Error;
        }
        TeamsAction::SelectionChanged { names } => {
            state.selected_team_names = names;
        }
        TeamsAction::FuzzySearchTextChanged { text } => {
            state.fuzzy_search_text = text;
        }
    }
    state
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams-state.ts
pub fn use_teams_state(state: &TeamsState) -> &TeamsState {
    state
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams-status.ts
pub fn use_teams_status(state: &TeamsState) -> Status {
    use_teams_state(state).status
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-teams.ts
pub fn use_teams(state: &TeamsState) -> &[TeamTable] {
    &use_teams_state(state).entities
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-selected-team-names.ts
pub fn use_selected_team_names(state: &TeamsState) -> &[String] {
    &use_teams_state(state).selected_team_names
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-fuzzy-search-text.ts
pub fn use_fuzzy_search_text(state: &TeamsState) -> &str {
    &use_teams_state(state).fuzzy_search_text
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-active-teams-filters.ts
/// Active filter summary matching `useActiveTeamsFilters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveTeamsFilters {
    pub has_active_filter: bool,
}

/// Checks whether `startDate` or `endDate` differs from the default (`None`, matching upstream `defaultSettings.players`).
pub fn use_active_teams_filters(settings: &TeamsSettings) -> ActiveTeamsFilters {
    ActiveTeamsFilters {
        has_active_filter: settings.start_date.is_some() || settings.end_date.is_some(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/use-fetch-teams.ts
/// Patch semantics matching `'startDate' in options` from `useFetchTeams`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FetchTeamsOptions {
    pub start_date: Option<Option<String>>,
    pub end_date: Option<Option<String>>,
}

/// Resolves the outbound [`TeamsTableFilter`] preserving existing settings for omitted keys.
pub fn resolve_fetch_teams_filter(
    current: &TeamsSettings,
    options: Option<&FetchTeamsOptions>,
) -> TeamsTableFilter {
    match options {
        None => TeamsTableFilter {
            start_date: current.start_date.clone(),
            end_date: current.end_date.clone(),
        },
        Some(opts) => TeamsTableFilter {
            start_date: match &opts.start_date {
                Some(override_val) => override_val.clone(),
                None => current.start_date.clone(),
            },
            end_date: match &opts.end_date {
                Some(override_val) => override_val.clone(),
                None => current.end_date.clone(),
            },
        },
    }
}

/// Executes the `useFetchTeams` lifecycle against a transport closure.
pub fn execute_fetch_teams<F>(
    state: TeamsState,
    settings: &mut TeamsSettings,
    options: Option<&FetchTeamsOptions>,
    send: F,
) -> (TeamsState, Vec<TeamsAction>, String)
where
    F: FnOnce(&TeamsTableFilter) -> Result<Vec<TeamTable>, String>,
{
    let filter = resolve_fetch_teams_filter(settings, options);
    let start_action = TeamsAction::FetchTeamsStart {
        filter: filter.clone(),
    };
    let mut actions = vec![start_action.clone()];
    let mut next_state = teams_reducer(state, start_action);
    settings.start_date = filter.start_date.clone();
    settings.end_date = filter.end_date.clone();

    match send(&filter) {
        Ok(teams) => {
            let success_action = TeamsAction::FetchTeamsSuccess { teams };
            actions.push(success_action.clone());
            next_state = teams_reducer(next_state, success_action);
        }
        Err(_) => {
            let err_action = TeamsAction::FetchTeamsError;
            actions.push(err_action.clone());
            next_state = teams_reducer(next_state, err_action);
        }
    }

    (
        next_state,
        actions,
        renderer_client_messages::FETCH_TEAMS_TABLE.to_string(),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/use-teams-columns.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    #[default]
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TeamColumnSortKind {
    Default,
    KillDeathDiff,
    Date,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamColumnDescriptor {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    pub visibility_text: Option<String>,
    pub width: u16,
    pub max_width: u16,
    pub text_align: TextAlign,
    pub cell_component: Option<String>,
    pub sort_kind: TeamColumnSortKind,
    pub decimal_places: Option<u32>,
    pub format_as_utc_date: bool,
}

/// Returns all 17 exact column definitions matching `useTeamsColumns()`.
pub fn use_teams_columns() -> Vec<TeamColumnDescriptor> {
    vec![
        col("name", "name", "Name", "Name", None, 200, 500, TextAlign::Left, None, TeamColumnSortKind::Default, None, false),
        col("match-count", "matchCount", "Matches", "Number of matches played", None, 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("kill-count", "killCount", "K", "Kills", Some("Kills"), 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("assist-count", "assistCount", "A", "Assists", Some("Assists"), 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("death-count", "deathCount", "D", "Deaths", Some("Deaths"), 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("kill-death-diff", "killCount", "K/D diff", "Kill/Death difference", None, 50, 100, TextAlign::Right, Some("KillDeathDiffCell"), TeamColumnSortKind::KillDeathDiff, None, false),
        col("kill-death-ratio", "killDeathRatio", "K/D", "Kill-Death Ratio", None, 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(2), false),
        col("hltv-rating-2", "hltvRating2", "HLTV 2.0", "Estimated HLTV 2.0 rating", None, 60, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(2), false),
        col("hltv-rating", "hltvRating", "HLTV", "HLTV 1.0 rating", None, 60, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(2), false),
        col("headshot-count", "headshotCount", "HS", "Headshot", Some("Headshot"), 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("headshot-percent", "headshotPercentage", "HS%", "Headshot Percentage", Some("Headshot %"), 60, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(0), false),
        col("kast", "kast", "KAST", "Percentage of rounds in which the player either had a kill, assist, survived or was traded", None, 60, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(1), false),
        col("threeKill", "threeKillCount", "3K", "3-kill rounds", None, 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("fourKill", "fourKillCount", "4K", "4-kill rounds", None, 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("fiveKill", "fiveKillCount", "5K", "5-kill rounds", None, 50, 100, TextAlign::Right, None, TeamColumnSortKind::Default, None, false),
        col("adr", "averageDamagePerRound", "ADR", "Average Damage per Round", Some("Average Damage per Round"), 60, 100, TextAlign::Right, None, TeamColumnSortKind::Default, Some(1), false),
        col("last-match-date", "lastMatchDate", "Last match date", "Last match date", None, 200, 250, TextAlign::Left, None, TeamColumnSortKind::Date, None, true),
    ]
}

#[allow(clippy::too_many_arguments)]
fn col(
    id: &str,
    accessor: &str,
    header_text: &str,
    header_tooltip: &str,
    visibility_text: Option<&str>,
    width: u16,
    max_width: u16,
    text_align: TextAlign,
    cell_component: Option<&str>,
    sort_kind: TeamColumnSortKind,
    decimal_places: Option<u32>,
    format_as_utc_date: bool,
) -> TeamColumnDescriptor {
    TeamColumnDescriptor {
        id: id.to_string(),
        accessor: accessor.to_string(),
        header_text: header_text.to_string(),
        header_tooltip: header_tooltip.to_string(),
        visibility_text: visibility_text.map(str::to_string),
        width,
        max_width,
        text_align,
        cell_component: cell_component.map(str::to_string),
        sort_kind,
        decimal_places,
        format_as_utc_date,
    }
}

/// Formats a numeric team cell using upstream `roundNumber(value, places)`.
pub fn format_team_column_value(column_id: &str, value: f64) -> String {
    let places = match column_id {
        "kill-death-ratio" | "hltv-rating-2" | "hltv-rating" => Some(2),
        "headshot-percent" => Some(0),
        "kast" | "adr" => Some(1),
        _ => None,
    };
    let rounded = round_number(value, places);
    match places {
        Some(0) | None => format!("{}", rounded as i64),
        Some(p) => format!("{rounded:.prec$}", prec = p as usize),
    }
}

/// Formats an ISO-8601 date string in UTC (`YYYY-MM-DD`).
pub fn format_team_utc_date(raw: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return dt.to_utc().format("%Y-%m-%d").to_string();
    }
    raw.to_string()
}

/// Kill/Death diff sort comparator matching `killDeathDiffSortFunction`.
pub fn compare_kill_death_diff(a: &TeamTable, b: &TeamTable) -> Ordering {
    a.kill_death_diff().cmp(&b.kill_death_diff())
}

/// Date sort comparator matching `dateSortFunction<TeamTable>`.
pub fn compare_last_match_date(a: &TeamTable, b: &TeamTable) -> Ordering {
    let pa = DateTime::parse_from_rfc3339(&a.last_match_date)
        .map(|d| d.timestamp_millis())
        .ok();
    let pb = DateTime::parse_from_rfc3339(&b.last_match_date)
        .map(|d| d.timestamp_millis())
        .ok();
    match (pa, pb) {
        (Some(ta), Some(tb)) => ta.cmp(&tb),
        _ => a.last_match_date.cmp(&b.last_match_date),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-provider.tsx
/// Active sort specification for the teams table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortedColumn {
    pub id: String,
    pub direction: SortDirection,
}

impl Default for SortedColumn {
    fn default() -> Self {
        Self {
            id: "match-count".to_string(),
            direction: SortDirection::Desc,
        }
    }
}

/// Table instance model managed by `TeamsTableProvider` and stored in `TeamsTableContext`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsTableInstance {
    pub columns: Vec<TeamColumnDescriptor>,
    pub hidden_column_ids: BTreeSet<String>,
    pub data: Vec<TeamTable>,
    pub persist_state_key: TableName,
    pub persist_scroll_key: TableName,
    pub fuzzy_search_column_ids: Vec<String>,
    pub fuzzy_search_text: String,
    pub selected_row_ids: Vec<String>,
    pub sorted_column: SortedColumn,
    pub ready: bool,
}

impl TeamsTableInstance {
    pub fn from_state(state: &TeamsState) -> Self {
        Self {
            columns: use_teams_columns(),
            hidden_column_ids: BTreeSet::new(),
            data: state.entities.clone(),
            persist_state_key: TableName::Teams,
            persist_scroll_key: TableName::Teams,
            fuzzy_search_column_ids: vec!["name".to_string()],
            fuzzy_search_text: state.fuzzy_search_text.clone(),
            selected_row_ids: state.selected_team_names.clone(),
            sorted_column: SortedColumn::default(),
            ready: true,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn set_fuzzy_search_text(&mut self, text: impl Into<String>) {
        self.fuzzy_search_text = text.into();
    }

    pub fn get_selected_row_ids(&self) -> &[String] {
        &self.selected_row_ids
    }

    pub fn get_selected_row_count(&self) -> usize {
        self.selected_row_ids.len()
    }

    pub fn toggle_column_visibility(&mut self, column_id: &str) {
        if !self.hidden_column_ids.remove(column_id) {
            self.hidden_column_ids.insert(column_id.to_string());
        }
    }

    pub fn is_column_visible(&self, column_id: &str) -> bool {
        !self.hidden_column_ids.contains(column_id)
    }

    /// Returns rows filtered by case-insensitive substring fuzzy search on `name`, sorted by `sorted_column`.
    pub fn visible_rows(&self) -> Vec<&TeamTable> {
        let needle = self.fuzzy_search_text.trim().to_lowercase();
        let mut rows: Vec<&TeamTable> = self
            .data
            .iter()
            .filter(|row| needle.is_empty() || row.name.to_lowercase().contains(&needle))
            .collect();

        let dir = self.sorted_column.direction;
        let col_id = self.sorted_column.id.as_str();
        rows.sort_by(|a, b| {
            let ord = match col_id {
                "name" => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                "match-count" => a.match_count.cmp(&b.match_count),
                "kill-count" => a.kill_count.cmp(&b.kill_count),
                "assist-count" => a.assist_count.cmp(&b.assist_count),
                "death-count" => a.death_count.cmp(&b.death_count),
                "kill-death-diff" => compare_kill_death_diff(a, b),
                "kill-death-ratio" => a.kill_death_ratio.total_cmp(&b.kill_death_ratio),
                "hltv-rating-2" => a.hltv_rating2.total_cmp(&b.hltv_rating2),
                "hltv-rating" => a.hltv_rating.total_cmp(&b.hltv_rating),
                "headshot-count" => a.headshot_count.cmp(&b.headshot_count),
                "headshot-percent" => a.headshot_percentage.total_cmp(&b.headshot_percentage),
                "kast" => a.kast.total_cmp(&b.kast),
                "threeKill" => a.three_kill_count.cmp(&b.three_kill_count),
                "fourKill" => a.four_kill_count.cmp(&b.four_kill_count),
                "fiveKill" => a.five_kill_count.cmp(&b.five_kill_count),
                "adr" => a.average_damage_per_round.total_cmp(&b.average_damage_per_round),
                "last-match-date" => compare_last_match_date(a, b),
                _ => Ordering::Equal,
            };
            match dir {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            }
        });

        rows
    }

    pub fn get_row_count(&self) -> usize {
        self.visible_rows().len()
    }

    pub fn row_id(row: &TeamTable) -> &str {
        &row.name
    }

    pub fn on_selection_changed(&mut self, names: Vec<String>) -> TeamsAction {
        self.selected_row_ids = names.clone();
        TeamsAction::SelectionChanged { names }
    }

    pub fn on_row_navigate(row: &TeamTable) -> String {
        route_path::build_team_path(&row.name)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/use-teams-table.ts
/// Returns the active [`TeamsTableInstance`] from context or errors if rendered outside the provider.
pub fn use_teams_table(
    context: Option<&TeamsTableInstance>,
) -> Result<&TeamsTableInstance, super::types::RestPart4Error> {
    context.ok_or(super::types::RestPart4Error::MissingTeamsTableContext)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/fuzzy-search-text-input.tsx
/// Updates fuzzy search text on both Redux state and the table instance.
pub fn on_fuzzy_search_text_change(
    table: &mut TeamsTableInstance,
    text: impl Into<String>,
) -> TeamsAction {
    let text = text.into();
    table.set_fuzzy_search_text(text.clone());
    TeamsAction::FuzzySearchTextChanged { text }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/refresh-teams-button.tsx
pub fn describe_refresh_teams_button(status: Status) -> ComponentDescriptor {
    ComponentDescriptor::new("RefreshTeamsButton").with_props(serde_json::json!({
        "isDisabled": status == Status::Loading,
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/team-details-button.tsx
/// Returns the route navigated to by `<TeamDetailsButton>` (last selected team name).
pub fn team_details_target_route(table: &TeamsTableInstance) -> Option<String> {
    table
        .get_selected_row_ids()
        .last()
        .map(|name| route_path::build_team_path(name))
}

pub fn describe_team_details_button(status: Status, table: &TeamsTableInstance) -> ComponentDescriptor {
    let selected = table.get_selected_row_ids();
    ComponentDescriptor::new("TeamDetailsButton").with_props(serde_json::json!({
        "isDisabled": status == Status::Loading || selected.is_empty(),
        "targetRoute": team_details_target_route(table),
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/teams-columns-visibility.tsx
pub fn describe_teams_columns_visibility(status: Status, table: &TeamsTableInstance) -> ComponentDescriptor {
    ComponentDescriptor::new("TeamsColumnsVisibility").with_props(serde_json::json!({
        "isDisabled": status != Status::Success,
        "hiddenCount": table.hidden_column_ids.len(),
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/action-bar/teams-filter-dropdown.tsx
pub fn describe_teams_filter_dropdown(settings: &TeamsSettings) -> ComponentDescriptor {
    let active = use_active_teams_filters(settings);
    ComponentDescriptor::new("TeamsFilterDropdown").with_props(serde_json::json!({
        "hasActiveFilter": active.has_active_filter,
        "startDate": settings.start_date,
        "endDate": settings.end_date,
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/no-teams.tsx
/// Empty-state message matching `<NoTeams>`.
pub fn no_teams_message(fuzzy_search_text: &str, has_active_filter: bool) -> &'static str {
    if has_active_filter || !fuzzy_search_text.is_empty() {
        "No team found with current filters."
    } else {
        "No team found, you have to analyze demos to generate teams."
    }
}

pub fn describe_no_teams(state: &TeamsState, settings: &TeamsSettings) -> ComponentDescriptor {
    let active = use_active_teams_filters(settings);
    ComponentDescriptor::new("NoTeams").with_props(serde_json::json!({
        "message": no_teams_message(&state.fuzzy_search_text, active.has_active_filter),
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/team-count.tsx
/// Singular/plural label matching `<TeamCount>`.
pub fn format_team_count(count: usize) -> String {
    if count == 1 {
        "1 team".to_string()
    } else {
        format!("{count} teams")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/selected-team-count.tsx
/// Singular/plural label matching `<SelectedTeamCount>`.
pub fn format_selected_team_count(count: usize) -> String {
    if count == 1 {
        "1 team selected".to_string()
    } else {
        format!("{count} teams selected")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/team-context-menu.tsx
/// Descriptor for `<TeamContextMenu>` (returns `None` when `team_names` is empty).
pub fn describe_team_context_menu(team_names: &[String]) -> Option<ComponentDescriptor> {
    let selected_team_name = team_names.last()?;
    Some(
        ComponentDescriptor::new("ContextMenu").with_children(vec![
            ComponentDescriptor::new("NavigateToTeamItem").with_props(serde_json::json!({
                "teamName": selected_team_name,
            })),
            ComponentDescriptor::new("CopyNameItem").with_props(serde_json::json!({
                "names": team_names,
            })),
        ]),
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/table/teams-table-status-bar.tsx
pub fn describe_teams_table_status_bar(table: &TeamsTableInstance) -> ComponentDescriptor {
    ComponentDescriptor::new("TableStatusBar").with_children(vec![
        ComponentDescriptor::new("TeamCount").with_props(serde_json::json!({
            "text": format_team_count(table.get_row_count()),
        })),
        ComponentDescriptor::new("TableStatusBarSeparator"),
        ComponentDescriptor::new("SelectedTeamCount").with_props(serde_json::json!({
            "text": format_selected_team_count(table.get_selected_row_count()),
        })),
    ])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-action-bar.tsx
pub fn describe_teams_action_bar(
    state: &TeamsState,
    settings: &TeamsSettings,
    table: &TeamsTableInstance,
) -> ComponentDescriptor {
    ComponentDescriptor::new("ActionBar").with_props(serde_json::json!({
        "start": [describe_team_details_button(state.status, table)],
        "end": [
            describe_refresh_teams_button(state.status),
            describe_teams_filter_dropdown(settings),
            describe_teams_columns_visibility(state.status, table),
            ComponentDescriptor::new("FuzzySearchTextInput").with_props(serde_json::json!({
                "value": state.fuzzy_search_text,
            })),
        ],
    }))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams-table.tsx
pub fn describe_teams_table(
    state: &TeamsState,
    settings: &TeamsSettings,
    table: &TeamsTableInstance,
) -> ComponentDescriptor {
    if state.status == Status::Loading || !table.is_ready() {
        return ComponentDescriptor::new("Message")
            .with_props(serde_json::json!({ "message": "Loading teams…" }));
    }
    if state.status == Status::Error {
        return ComponentDescriptor::new("Message")
            .with_props(serde_json::json!({ "message": "An error occurred." }));
    }
    if table.get_row_count() == 0 {
        return describe_no_teams(state, settings);
    }

    ComponentDescriptor::new("TeamsTableView").with_children(vec![
        ComponentDescriptor::new("Table").with_props(serde_json::json!({
            "rowCount": table.get_row_count(),
            "columnCount": table.columns.len(),
            "persistStateKey": table.persist_state_key.as_str(),
        })),
        describe_teams_table_status_bar(table),
    ])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/teams/teams.tsx
pub fn describe_teams_page(
    state: &TeamsState,
    settings: &TeamsSettings,
    table: &TeamsTableInstance,
) -> ComponentDescriptor {
    ComponentDescriptor::new("TeamsTableProvider").with_children(vec![
        describe_teams_action_bar(state, settings, table),
        describe_teams_table(state, settings, table),
    ])
}
