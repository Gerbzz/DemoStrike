//! Pure-Rust port of `src/ui/matches/actionbar/*` and `src/ui/matches/dialogs/*`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/fuzzy-search-text-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/match-details-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/matches-columns-visibility.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/matches-filter-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/reveal-matches-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/actionbar/watch-match-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/rename-match-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/tags-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/dialogs/update-team-names-dialog.tsx

use serde::{Deserialize, Serialize};

use super::matches_state::{
    ActiveMatchesFilters, FetchMatchesOptions, MatchesAction, MatchesState,
    compute_active_matches_filters, select_matches_loaded, select_selected_matches,
};
use super::matches_table::MatchesTableInstance;
use super::types::{
    DateRange, DemoSource, DemoType, ErrorCode, Game, GameMode, MSG_ABORT_CURRENT_TASK,
    MSG_UPDATE_MATCHES_TEAM_NAMES, MatchTable, MatchesSettings, RankingFilter, Status,
    TeamNamesPerChecksum, format_date_range_endpoint, unique_array,
};

// --- Action bar controls ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailsButtonViewModel {
    pub target_checksum: String,
    pub disabled: bool,
}

pub fn build_match_details_button(
    table: &MatchesTableInstance,
    matches_loaded: bool,
) -> Option<MatchDetailsButtonViewModel> {
    let checksum = table.get_selected_row_ids().last()?;
    Some(MatchDetailsButtonViewModel {
        target_checksum: checksum.clone(),
        disabled: !matches_loaded,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchMatchButtonViewModel {
    pub demo_path: String,
    pub game: Game,
    pub disabled: bool,
}

pub fn build_watch_match_button(
    table: &MatchesTableInstance,
    matches_loaded: bool,
) -> Option<WatchMatchButtonViewModel> {
    let selected = table.get_selected_rows();
    let match_row = *selected.last()?;
    Some(WatchMatchButtonViewModel {
        demo_path: match_row.demo_file_path.clone(),
        game: match_row.game,
        disabled: !matches_loaded,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealMatchesInExplorerButtonViewModel {
    pub demo_path: String,
    pub disabled: bool,
}

pub fn build_reveal_matches_in_explorer_button(
    state: &MatchesState,
) -> Option<RevealMatchesInExplorerButtonViewModel> {
    let selected = select_selected_matches(state);
    let match_row = *selected.last()?;
    Some(RevealMatchesInExplorerButtonViewModel {
        demo_path: match_row.demo_file_path.clone(),
        disabled: !select_matches_loaded(state),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesColumnsVisibilityViewModel {
    pub hideable_column_ids: Vec<String>,
    pub disabled: bool,
}

pub fn build_matches_columns_visibility(
    table: &MatchesTableInstance,
    matches_loaded: bool,
) -> MatchesColumnsVisibilityViewModel {
    MatchesColumnsVisibilityViewModel {
        hideable_column_ids: table
            .get_hideable_columns()
            .into_iter()
            .map(|c| c.id.clone())
            .collect(),
        disabled: !matches_loaded,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FuzzySearchTextInputViewModel {
    pub value: String,
    pub disabled: bool,
}

pub fn build_fuzzy_search_text_input(state: &MatchesState) -> FuzzySearchTextInputViewModel {
    FuzzySearchTextInputViewModel {
        value: state.fuzzy_search_text.clone(),
        disabled: !select_matches_loaded(state),
    }
}

/// Applies the paired dispatch + table update from `fuzzy-search-text-input.tsx`.
pub fn on_fuzzy_search_text_change(
    table: &mut MatchesTableInstance,
    text: impl Into<String>,
) -> MatchesAction {
    let text = text.into();
    table.set_fuzzy_search_text(text.clone());
    MatchesAction::FuzzySearchTextChanged { text }
}

/// Filter change events exposed by `MatchesFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum MatchesFilterChange {
    Sources(Vec<DemoSource>),
    Games(Vec<Game>),
    GameModes(Vec<GameMode>),
    Tags(Vec<String>),
    Ranking(RankingFilter),
    MatchLength(Vec<u32>),
    DemoTypes(Vec<DemoType>),
    Period(Option<DateRange>),
}

/// Translates a dropdown change event into `FetchMatchesOptions`.
pub fn matches_filter_change_to_options(change: MatchesFilterChange) -> FetchMatchesOptions {
    match change {
        MatchesFilterChange::Sources(demo_sources) => FetchMatchesOptions {
            demo_sources: Some(demo_sources),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::Games(games) => FetchMatchesOptions {
            games: Some(games),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::GameModes(game_modes) => FetchMatchesOptions {
            game_modes: Some(game_modes),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::Tags(tag_ids) => FetchMatchesOptions {
            tag_ids: Some(tag_ids),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::Ranking(ranking) => FetchMatchesOptions {
            ranking: Some(ranking),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::MatchLength(max_rounds) => FetchMatchesOptions {
            max_rounds: Some(max_rounds),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::DemoTypes(demo_types) => FetchMatchesOptions {
            demo_types: Some(demo_types),
            ..FetchMatchesOptions::default()
        },
        MatchesFilterChange::Period(range) => {
            let start_date = format_date_range_endpoint(range.and_then(|r| r.from));
            let end_date = format_date_range_endpoint(range.and_then(|r| r.to));
            FetchMatchesOptions {
                start_date: Some(start_date),
                end_date: Some(end_date),
                ..FetchMatchesOptions::default()
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesFilterDropdownViewModel {
    pub disabled: bool,
    pub active_filters: ActiveMatchesFilters,
    pub selected_sources: Vec<DemoSource>,
    pub selected_game_modes: Vec<GameMode>,
    pub selected_games: Vec<Game>,
    pub selected_ranking: RankingFilter,
    pub selected_tag_ids: Vec<String>,
    pub selected_max_rounds: Vec<u32>,
    pub selected_demo_types: Vec<DemoType>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

pub fn build_matches_filter_dropdown(
    matches_loaded: bool,
    settings: &MatchesSettings,
) -> MatchesFilterDropdownViewModel {
    MatchesFilterDropdownViewModel {
        disabled: !matches_loaded,
        active_filters: compute_active_matches_filters(settings),
        selected_sources: settings.demo_sources.clone(),
        selected_game_modes: settings.game_modes.clone(),
        selected_games: settings.games.clone(),
        selected_ranking: settings.ranking,
        selected_tag_ids: settings.tag_ids.clone(),
        selected_max_rounds: settings.max_rounds.clone(),
        selected_demo_types: settings.demo_types.clone(),
        start_date: settings.start_date.clone(),
        end_date: settings.end_date.clone(),
    }
}

/// Composition view model for `src/ui/matches/actionbar/action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesActionBarViewModel {
    pub details_button: Option<MatchDetailsButtonViewModel>,
    pub watch_button: Option<WatchMatchButtonViewModel>,
    pub reveal_button: Option<RevealMatchesInExplorerButtonViewModel>,
    pub columns_visibility: MatchesColumnsVisibilityViewModel,
    pub filter_dropdown: MatchesFilterDropdownViewModel,
    pub fuzzy_search_input: FuzzySearchTextInputViewModel,
}

pub fn build_matches_action_bar(
    state: &MatchesState,
    table: &MatchesTableInstance,
    settings: &MatchesSettings,
) -> MatchesActionBarViewModel {
    let loaded = select_matches_loaded(state);
    MatchesActionBarViewModel {
        details_button: build_match_details_button(table, loaded),
        watch_button: build_watch_match_button(table, loaded),
        reveal_button: build_reveal_matches_in_explorer_button(state),
        columns_visibility: build_matches_columns_visibility(table, loaded),
        filter_dropdown: build_matches_filter_dropdown(loaded, settings),
        fuzzy_search_input: build_fuzzy_search_text_input(state),
    }
}

// --- Match dialogs ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameMatchDialogViewModel {
    pub checksum: String,
    pub current_name: String,
}

pub fn build_rename_match_dialog(matches: &[MatchTable]) -> Option<RenameMatchDialogViewModel> {
    let first = matches.first()?;
    Some(RenameMatchDialogViewModel {
        checksum: first.checksum.clone(),
        current_name: first.name.clone(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesTagsDialogViewModel {
    pub checksums: Vec<String>,
    pub default_tag_ids: Vec<String>,
}

/// Mirrors `MatchesTagsDialog`: collects all match checksums and flattens `tagIds`.
pub fn build_matches_tags_dialog(matches: &[MatchTable]) -> MatchesTagsDialogViewModel {
    let mut checksums = Vec::with_capacity(matches.len());
    let mut default_tag_ids = Vec::new();
    for m in matches {
        checksums.push(m.checksum.clone());
        default_tag_ids.extend(m.tag_ids.iter().cloned());
    }
    MatchesTagsDialogViewModel {
        checksums,
        default_tag_ids,
    }
}

/// Mirrors `getInitialTeamName(matches, prop)` in `update-team-names-dialog.tsx`.
pub fn get_initial_team_name(matches: &[MatchTable], is_team_a: bool) -> String {
    let names: Vec<String> = matches
        .iter()
        .map(|m| {
            if is_team_a {
                m.team_a_name.clone()
            } else {
                m.team_b_name.clone()
            }
        })
        .collect();
    let unique = unique_array(&names);
    if unique.len() == 1 {
        unique[0].clone()
    } else {
        String::new()
    }
}

/// Mirrors error-code switch in `UpdateTeamNamesDialog`.
pub fn team_names_update_error_message(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::DuplicateTeamName => "The team names must be different.",
        ErrorCode::TeamsNotFound => "The teams have not been found.",
        _ => "An error occurred.",
    }
}

/// Mirrors plural success toast in `UpdateTeamNamesDialog`.
pub fn format_team_names_updated_toast(update_count: usize) -> String {
    if update_count == 1 {
        "The match has been updated".to_string()
    } else {
        format!("{update_count} matches have been updated")
    }
}

/// Outgoing payload for `UpdateMatchesTeamNames`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMatchesTeamNamesRequest {
    pub message_name: String,
    pub checksums: Vec<String>,
    pub team_name_a: String,
    pub team_name_b: String,
}

/// State machine for `src/ui/matches/dialogs/update-team-names-dialog.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTeamNamesDialogState {
    pub checksums: Vec<String>,
    pub team_name_a: String,
    pub team_name_b: String,
    pub status: Status,
    pub error: String,
    pub updated_count: usize,
    pub match_count: usize,
}

impl UpdateTeamNamesDialogState {
    pub fn new(matches: &[MatchTable]) -> Self {
        Self {
            checksums: matches.iter().map(|m| m.checksum.clone()).collect(),
            team_name_a: get_initial_team_name(matches, true),
            team_name_b: get_initial_team_name(matches, false),
            status: Status::Idle,
            error: String::new(),
            updated_count: 0,
            match_count: matches.len(),
        }
    }

    pub fn is_updating(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn block_navigation(&self) -> bool {
        self.is_updating()
    }

    pub fn close_on_background_clicked(&self) -> bool {
        !self.is_updating()
    }

    pub fn close_on_esc_pressed(&self) -> bool {
        !self.is_updating()
    }

    pub fn progress_message(&self) -> Option<String> {
        if self.is_updating() {
            Some(format!(
                "Updating team names of match {} out of {}.",
                self.updated_count, self.match_count
            ))
        } else {
            None
        }
    }

    pub fn start_submit(&mut self) -> Option<UpdateMatchesTeamNamesRequest> {
        if self.is_updating() {
            return None;
        }
        self.status = Status::Loading;
        self.error.clear();
        Some(UpdateMatchesTeamNamesRequest {
            message_name: MSG_UPDATE_MATCHES_TEAM_NAMES.to_string(),
            checksums: self.checksums.clone(),
            team_name_a: self.team_name_a.clone(),
            team_name_b: self.team_name_b.clone(),
        })
    }

    pub fn on_progress(&mut self, updated_count: usize) {
        self.updated_count = updated_count;
    }

    /// Completes submission and returns optional toast message + dispatch action.
    pub fn on_success(
        &mut self,
        updates: TeamNamesPerChecksum,
    ) -> (Option<String>, Option<MatchesAction>) {
        self.status = Status::Idle;
        let count = updates.len();
        if count > 0 {
            (
                Some(format_team_names_updated_toast(count)),
                Some(MatchesAction::TeamNamesUpdated(updates)),
            )
        } else {
            (None, None)
        }
    }

    pub fn on_error(&mut self, error_code: ErrorCode) {
        self.error = team_names_update_error_message(error_code).to_string();
        self.status = Status::Error;
    }

    pub fn cancel(&mut self) -> &'static str {
        self.status = Status::Idle;
        MSG_ABORT_CURRENT_TASK
    }
}
