//! Pure-Rust port of `src/ui/matches/` actions, reducer, selectors, and fetch helpers.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/matches-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-active-matches-filters.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-fetch-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-fuzzy-search-text.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-loaded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-selected-match-checksums.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/matches/use-selected-matches.ts

use serde::{Deserialize, Serialize};

use super::types::{
    AnalysisRef, DemoSource, DemoType, FetchMatchesTablePayload, Game, GameMode,
    MSG_FETCH_MATCHES_TABLE, MatchTable, MatchesSettings, RankingFilter, Status,
    TeamNamesPerChecksum, are_arrays_values_the_same, default_matches_settings,
};

/// Action type name constants mirroring `matches-actions.ts`.
pub mod matches_action_type {
    pub const FETCH_START: &str = "matches/fetchStart";
    pub const FETCH_SUCCESS: &str = "matches/fetchSuccess";
    pub const FETCH_ERROR: &str = "matches/fetchError";
    pub const SELECTION_CHANGED: &str = "matches/selectionChanged";
    pub const DELETE_SUCCESS: &str = "matches/deleteSuccess";
    pub const FUZZY_SEARCH_TEXT_CHANGED: &str = "matches/fuzzySearchTextChanged";
    pub const TYPE_UPDATED: &str = "matches/typeUpdated";
    pub const TEAM_NAMES_UPDATED: &str = "matches/teamNamesUpdated";
}

/// Actions handled by `matches_reducer`, including cross-slice actions referenced in `matches-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum MatchesAction {
    #[serde(rename = "matches/fetchStart")]
    FetchMatchesStart,
    #[serde(rename = "matches/fetchSuccess")]
    FetchMatchesSuccess { matches: Vec<MatchTable> },
    #[serde(rename = "matches/fetchError")]
    FetchMatchesError,
    #[serde(rename = "matches/selectionChanged")]
    SelectedMatchesChanged { selected_checksums: Vec<String> },
    #[serde(rename = "matches/deleteSuccess")]
    DeleteMatchesSuccess { deleted_checksums: Vec<String> },
    #[serde(rename = "matches/fuzzySearchTextChanged")]
    FuzzySearchTextChanged { text: String },
    #[serde(rename = "matches/typeUpdated")]
    MatchesTypeUpdated {
        checksums: Vec<String>,
        demo_type: DemoType,
    },
    #[serde(rename = "matches/teamNamesUpdated")]
    TeamNamesUpdated(TeamNamesPerChecksum),
    // Cross-slice actions listened to by `matchesReducer`:
    UpdateMatchDemoLocationSuccess {
        checksum: String,
        demo_file_path: String,
    },
    CommentUpdated {
        checksum: String,
        comment: String,
    },
    DemoRenamed {
        checksum: String,
        name: String,
    },
    DemosAddedToAnalyses(Vec<AnalysisRef>),
    ChecksumsTagsUpdated {
        checksums: Vec<String>,
        tag_ids: Vec<String>,
    },
    DemosTypeUpdated {
        checksums: Vec<String>,
        demo_type: DemoType,
    },
    DemosSourceUpdated {
        checksums: Vec<String>,
        source: DemoSource,
    },
    InsertMatchSuccess(Box<MatchTable>),
    AddIgnoredSteamAccountSuccess,
    DeleteIgnoredSteamAccountSuccess,
    InitializeAppSuccess,
    TagDeleted,
}

/// Port of `MatchesState` from `src/ui/matches/matches-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesState {
    pub status: Status,
    pub entities: Vec<MatchTable>,
    pub selected_checksums: Vec<String>,
    pub fuzzy_search_text: String,
}

impl Default for MatchesState {
    fn default() -> Self {
        Self::initial()
    }
}

impl MatchesState {
    pub fn initial() -> Self {
        Self {
            status: Status::Idle,
            entities: Vec::new(),
            selected_checksums: Vec::new(),
            fuzzy_search_text: String::new(),
        }
    }
}

/// Pure reducer port of `matchesReducer`.
pub fn matches_reducer(mut state: MatchesState, action: &MatchesAction) -> MatchesState {
    match action {
        MatchesAction::FetchMatchesStart => {
            state.entities.clear();
            state.status = Status::Loading;
            state
        }
        MatchesAction::FetchMatchesSuccess { matches } => {
            state.entities = matches.clone();
            state.status = Status::Success;
            state
        }
        MatchesAction::FetchMatchesError => {
            state.status = Status::Error;
            state
        }
        MatchesAction::SelectedMatchesChanged { selected_checksums } => {
            state.selected_checksums = selected_checksums.clone();
            state
        }
        MatchesAction::DeleteMatchesSuccess { deleted_checksums } => {
            state
                .entities
                .retain(|m| !deleted_checksums.contains(&m.checksum));
            state
                .selected_checksums
                .retain(|checksum| !deleted_checksums.contains(checksum));
            state
        }
        MatchesAction::FuzzySearchTextChanged { text } => {
            state.fuzzy_search_text = text.clone();
            state
        }
        MatchesAction::UpdateMatchDemoLocationSuccess {
            checksum,
            demo_file_path,
        } => {
            if let Some(m) = state.entities.iter_mut().find(|m| m.checksum == *checksum) {
                m.demo_file_path = demo_file_path.clone();
            }
            state
        }
        MatchesAction::CommentUpdated { checksum, comment } => {
            if let Some(m) = state.entities.iter_mut().find(|m| m.checksum == *checksum) {
                m.comment = comment.clone();
            }
            state
        }
        MatchesAction::DemoRenamed { checksum, name } => {
            if let Some(m) = state.entities.iter_mut().find(|m| m.checksum == *checksum) {
                m.name = name.clone();
            }
            state
        }
        MatchesAction::DemosAddedToAnalyses(analyses) => {
            // Mirrors upstream line 81 verbatim:
            // `action.payload.some((analysis) => analysis.demoChecksum !== match.checksum)`
            state.entities.retain(|m| {
                analyses
                    .iter()
                    .any(|analysis| analysis.demo_checksum != m.checksum)
            });
            state
        }
        MatchesAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
            for m in state
                .entities
                .iter_mut()
                .filter(|m| checksums.contains(&m.checksum))
            {
                m.tag_ids = tag_ids.clone();
            }
            state
        }
        MatchesAction::TeamNamesUpdated(updates) => {
            for (checksum, names) in updates {
                if let Some(m) = state.entities.iter_mut().find(|m| m.checksum == *checksum) {
                    m.team_a_name = names.team_name_a.clone();
                    m.team_b_name = names.team_name_b.clone();
                }
            }
            state
        }
        MatchesAction::MatchesTypeUpdated {
            checksums,
            demo_type,
        }
        | MatchesAction::DemosTypeUpdated {
            checksums,
            demo_type,
        } => {
            for m in state
                .entities
                .iter_mut()
                .filter(|m| checksums.contains(&m.checksum))
            {
                m.demo_type = *demo_type;
            }
            state
        }
        MatchesAction::DemosSourceUpdated { checksums, source } => {
            for m in state
                .entities
                .iter_mut()
                .filter(|m| checksums.contains(&m.checksum))
            {
                m.source = *source;
            }
            state
        }
        MatchesAction::InsertMatchSuccess(match_row) => {
            if let Some(existing) = state
                .entities
                .iter_mut()
                .find(|m| m.checksum == match_row.checksum)
            {
                *existing = (**match_row).clone();
            } else {
                state.entities.push((**match_row).clone());
            }
            state
        }
        MatchesAction::AddIgnoredSteamAccountSuccess
        | MatchesAction::DeleteIgnoredSteamAccountSuccess
        | MatchesAction::InitializeAppSuccess
        | MatchesAction::TagDeleted => MatchesState::initial(),
    }
}

// --- Selectors mirroring `use-*.ts` hooks ---

pub fn select_matches_state(state: &MatchesState) -> &MatchesState {
    state
}

pub fn select_matches(state: &MatchesState) -> &[MatchTable] {
    &state.entities
}

pub const fn select_matches_status(state: &MatchesState) -> Status {
    state.status
}

pub fn select_matches_loaded(state: &MatchesState) -> bool {
    select_matches_status(state) == Status::Success
}

pub fn select_fuzzy_search_text(state: &MatchesState) -> &str {
    &state.fuzzy_search_text
}

pub fn select_selected_match_checksums(state: &MatchesState) -> &[String] {
    &state.selected_checksums
}

pub fn select_selected_matches(state: &MatchesState) -> Vec<&MatchTable> {
    state
        .entities
        .iter()
        .filter(|m| state.selected_checksums.contains(&m.checksum))
        .collect()
}

/// Port of return object from `useActiveMatchesFilters()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ActiveMatchesFilters {
    pub has_active_filter: bool,
    pub has_active_games_filter: bool,
    pub has_active_sources_filter: bool,
    pub has_active_game_modes_filter: bool,
    pub has_active_demo_types_filter: bool,
    pub has_active_tags_filter: bool,
    pub has_active_game_length_filter: bool,
}

/// Computes active match filters against `default_matches_settings()`.
pub fn compute_active_matches_filters(settings: &MatchesSettings) -> ActiveMatchesFilters {
    let defaults = default_matches_settings();
    let has_active_sources_filter =
        !are_arrays_values_the_same(&defaults.demo_sources, &settings.demo_sources);
    let has_active_game_modes_filter =
        !are_arrays_values_the_same(&defaults.game_modes, &settings.game_modes);
    let has_active_demo_types_filter =
        !are_arrays_values_the_same(&defaults.demo_types, &settings.demo_types);
    let has_active_games_filter = !are_arrays_values_the_same(&defaults.games, &settings.games);
    let has_active_tags_filter = !are_arrays_values_the_same(&defaults.tag_ids, &settings.tag_ids);
    let has_active_game_length_filter =
        !are_arrays_values_the_same(&defaults.max_rounds, &settings.max_rounds);
    let has_active_ranking_filter = defaults.ranking != settings.ranking;
    let has_active_period_filter =
        defaults.start_date != settings.start_date || defaults.end_date != settings.end_date;

    let has_active_filter = has_active_games_filter
        || has_active_sources_filter
        || has_active_game_modes_filter
        || has_active_demo_types_filter
        || has_active_tags_filter
        || has_active_game_length_filter
        || has_active_ranking_filter
        || has_active_period_filter;

    ActiveMatchesFilters {
        has_active_filter,
        has_active_games_filter,
        has_active_sources_filter,
        has_active_game_modes_filter,
        has_active_demo_types_filter,
        has_active_tags_filter,
        has_active_game_length_filter,
    }
}

/// Partial options for `useFetchMatches`, distinguishing omitted vs explicitly cleared dates.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchMatchesOptions {
    pub demo_sources: Option<Vec<DemoSource>>,
    pub games: Option<Vec<Game>>,
    pub game_modes: Option<Vec<GameMode>>,
    pub demo_types: Option<Vec<DemoType>>,
    pub ranking: Option<RankingFilter>,
    pub tag_ids: Option<Vec<String>>,
    pub max_rounds: Option<Vec<u32>>,
    /// `None` = keep current setting; `Some(None)` = clear start date; `Some(Some(d))` = set date.
    pub start_date: Option<Option<String>>,
    /// `None` = keep current setting; `Some(None)` = clear end date; `Some(Some(d))` = set date.
    pub end_date: Option<Option<String>>,
}

/// Port of payload construction inside `useFetchMatches()`.
pub fn build_fetch_matches_payload(
    current: &MatchesSettings,
    options: Option<&FetchMatchesOptions>,
) -> FetchMatchesTablePayload {
    match options {
        None => FetchMatchesTablePayload {
            demo_sources: current.demo_sources.clone(),
            games: current.games.clone(),
            game_modes: current.game_modes.clone(),
            demo_types: current.demo_types.clone(),
            ranking: current.ranking,
            tag_ids: current.tag_ids.clone(),
            max_rounds: current.max_rounds.clone(),
            start_date: current.start_date.clone(),
            end_date: current.end_date.clone(),
        },
        Some(opts) => FetchMatchesTablePayload {
            demo_sources: opts
                .demo_sources
                .clone()
                .unwrap_or_else(|| current.demo_sources.clone()),
            games: opts.games.clone().unwrap_or_else(|| current.games.clone()),
            game_modes: opts
                .game_modes
                .clone()
                .unwrap_or_else(|| current.game_modes.clone()),
            demo_types: opts
                .demo_types
                .clone()
                .unwrap_or_else(|| current.demo_types.clone()),
            ranking: opts.ranking.unwrap_or(current.ranking),
            tag_ids: opts
                .tag_ids
                .clone()
                .unwrap_or_else(|| current.tag_ids.clone()),
            max_rounds: opts
                .max_rounds
                .clone()
                .unwrap_or_else(|| current.max_rounds.clone()),
            start_date: match &opts.start_date {
                Some(explicit) => explicit.clone(),
                None => current.start_date.clone(),
            },
            end_date: match &opts.end_date {
                Some(explicit) => explicit.clone(),
                None => current.end_date.clone(),
            },
        },
    }
}

/// Descriptor for the full `useFetchMatches` side-effect sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchMatchesPlan {
    pub dispatch_start: String,
    pub message_name: String,
    pub payload: FetchMatchesTablePayload,
    pub dispatch_success: String,
    pub dispatch_error: String,
}

pub fn create_fetch_matches_plan(
    current: &MatchesSettings,
    options: Option<&FetchMatchesOptions>,
) -> FetchMatchesPlan {
    FetchMatchesPlan {
        dispatch_start: matches_action_type::FETCH_START.to_string(),
        message_name: MSG_FETCH_MATCHES_TABLE.to_string(),
        payload: build_fetch_matches_payload(current, options),
        dispatch_success: matches_action_type::FETCH_SUCCESS.to_string(),
        dispatch_error: matches_action_type::FETCH_ERROR.to_string(),
    }
}
