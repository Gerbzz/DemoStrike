//! Ports of core `ui/team` state, actions, reducer, hooks, loader, tabs, and filter bar.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/team-heatmap-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/heatmap/use-heatmap-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/load-team-error.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/matches/use-selected-match-checksums.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-filter-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-name.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team-tabs.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/team.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-active-team-filters.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-current-team-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-fetch-team.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-team-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-team.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/team/use-unsafe-team.ts

use serde::{Deserialize, Serialize};

use super::tags::ChecksumsTagsUpdatedPayload;
use super::types::{
    are_arrays_values_the_same, format_date, is_defuse_map_from_name,
    renderer_client_message_name, route_path, CommentUpdatedPayload, DateRange,
    DeleteMatchesSuccessPayload, DemoRenamedPayload, DemoSource, DemoType, ErrorCode, Game,
    GameMode, HeatmapEvent, MatchesTypeUpdatedPayload, PartialTeamFilters, PlayerResult,
    RadarLevel, Status, TeamFilters, TeamHeatmapFilter, TeamNumber, TeamProfile,
    TeamProfileSettings, UiRestPart7Error,
};

// ---------------------------------------------------------------------------
// heatmap/team-heatmap-actions.ts & team-actions.ts
// ---------------------------------------------------------------------------

/// Actions from `ui/team/heatmap/team-heatmap-actions.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum TeamHeatmapAction {
    #[serde(rename = "team/heatmap/radiusChanged")]
    RadiusChanged(f64),
    #[serde(rename = "team/heatmap/blurChanged")]
    BlurChanged(f64),
    #[serde(rename = "team/heatmap/opacityChanged")]
    OpacityChanged(f64),
    #[serde(rename = "team/heatmap/fetchPointsSuccess")]
    FetchPointsSuccess(TeamHeatmapFilter),
}

/// Actions from `ui/team/team-actions.ts` plus cross-domain actions handled by `teamReducer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum TeamAction {
    #[serde(rename = "team/fetchStart")]
    FetchTeamStart,
    #[serde(rename = "team/fetchSuccess")]
    FetchTeamSuccess(Box<TeamProfile>),
    #[serde(rename = "team/fetchError")]
    FetchTeamError { error_code: ErrorCode },
    #[serde(rename = "team/selectedMatchesChanged")]
    SelectedMatchesChanged { selected_checksums: Vec<String> },
    #[serde(rename = "matches/deleteSuccess")]
    DeleteMatchesSuccess(DeleteMatchesSuccessPayload),
    #[serde(rename = "comment/commentUpdated")]
    CommentUpdated(CommentUpdatedPayload),
    #[serde(rename = "tags/checksumsTagsUpdated")]
    ChecksumsTagsUpdated(ChecksumsTagsUpdatedPayload),
    #[serde(rename = "matches/matchesTypeUpdated")]
    MatchesTypeUpdated(MatchesTypeUpdatedPayload),
    #[serde(rename = "demos/renamed")]
    DemoRenamed(DemoRenamedPayload),
    #[serde(rename = "tags/deleteSuccess")]
    TagDeleted { tag_id: String },
    #[serde(rename = "team/heatmap")]
    Heatmap(TeamHeatmapAction),
}

// ---------------------------------------------------------------------------
// team-reducer.ts
// ---------------------------------------------------------------------------

/// Heatmap sub-state matching `HeatmapState` in `team-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatmapState {
    pub map_name: String,
    pub radius: f64,
    pub blur: f64,
    pub alpha: f64,
    pub event: HeatmapEvent,
    pub radar_level: RadarLevel,
    /// Empty vector means all sides.
    pub sides: Vec<TeamNumber>,
    pub players: Vec<PlayerResult>,
}

impl Default for HeatmapState {
    fn default() -> Self {
        Self {
            map_name: String::new(),
            radius: 14.0,
            blur: 20.0,
            alpha: 1.0,
            event: HeatmapEvent::Kills,
            radar_level: RadarLevel::Upper,
            sides: Vec::new(),
            players: Vec::new(),
        }
    }
}

/// Redux team slice matching `TeamState` in `team-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamState {
    pub status: Status,
    pub error_code: ErrorCode,
    pub team: Option<TeamProfile>,
    pub selected_match_checksums: Vec<String>,
    pub heatmap: HeatmapState,
}

impl Default for TeamState {
    fn default() -> Self {
        initial_team_state()
    }
}

/// Initial state matching `initialState` in `ui/team/team-reducer.ts`.
pub fn initial_team_state() -> TeamState {
    TeamState {
        team: None,
        status: Status::Idle,
        error_code: ErrorCode::UnknownError,
        selected_match_checksums: Vec::new(),
        heatmap: HeatmapState::default(),
    }
}

/// Pure reducer port of `teamReducer` in `ui/team/team-reducer.ts`.
pub fn team_reducer(mut state: TeamState, action: TeamAction) -> TeamState {
    match action {
        TeamAction::FetchTeamStart => {
            state.status = Status::Loading;
            state
        }
        TeamAction::FetchTeamSuccess(profile) => {
            state.status = Status::Success;
            if !profile.maps_stats.is_empty() {
                if let Some(first_defuse_map) = profile
                    .maps_stats
                    .iter()
                    .find(|map| is_defuse_map_from_name(&map.map_name))
                {
                    state.heatmap.map_name = first_defuse_map.map_name.clone();
                } else {
                    state.heatmap.map_name = profile.maps_stats[0].map_name.clone();
                }
            }
            state.team = Some(*profile);
            state
        }
        TeamAction::FetchTeamError { error_code } => {
            state.status = Status::Error;
            state.error_code = error_code;
            state
        }
        TeamAction::DeleteMatchesSuccess(payload) => {
            if let Some(team) = state.team.as_mut() {
                team.matches
                    .retain(|m| !payload.deleted_checksums.contains(&m.checksum));
            }
            state
                .selected_match_checksums
                .retain(|checksum| !payload.deleted_checksums.contains(checksum));
            state
        }
        TeamAction::SelectedMatchesChanged { selected_checksums } => {
            state.selected_match_checksums = selected_checksums;
            state
        }
        TeamAction::CommentUpdated(payload) => {
            if let Some(team) = state.team.as_mut()
                && let Some(match_row) = team
                    .matches
                    .iter_mut()
                    .find(|m| m.checksum == payload.checksum)
            {
                match_row.comment = payload.comment;
            }
            state
        }
        TeamAction::ChecksumsTagsUpdated(payload) => {
            if let Some(team) = state.team.as_mut() {
                for match_row in team
                    .matches
                    .iter_mut()
                    .filter(|m| payload.checksums.contains(&m.checksum))
                {
                    match_row.tag_ids = payload.tag_ids.clone();
                }
            }
            state
        }
        TeamAction::MatchesTypeUpdated(payload) => {
            if let Some(team) = state.team.as_mut() {
                for match_row in team
                    .matches
                    .iter_mut()
                    .filter(|m| payload.checksums.contains(&m.checksum))
                {
                    match_row.match_type = payload.match_type.clone();
                }
            }
            state
        }
        TeamAction::DemoRenamed(payload) => {
            // Preserves upstream substring check: `action.payload.checksum.includes(match.checksum)`.
            if let Some(team) = state.team.as_mut() {
                for match_row in team
                    .matches
                    .iter_mut()
                    .filter(|m| payload.checksum.contains(&m.checksum))
                {
                    match_row.name = payload.name.clone();
                }
            }
            state
        }
        TeamAction::Heatmap(TeamHeatmapAction::OpacityChanged(alpha)) => {
            state.heatmap.alpha = alpha;
            state
        }
        TeamAction::Heatmap(TeamHeatmapAction::BlurChanged(blur)) => {
            state.heatmap.blur = blur;
            state
        }
        TeamAction::Heatmap(TeamHeatmapAction::RadiusChanged(radius)) => {
            state.heatmap.radius = radius;
            state
        }
        TeamAction::Heatmap(TeamHeatmapAction::FetchPointsSuccess(payload)) => {
            if state.heatmap.map_name != payload.map_name {
                state.heatmap.radar_level = RadarLevel::Upper;
            } else {
                state.heatmap.radar_level = payload.radar_level;
            }
            state.heatmap.event = payload.event;
            state.heatmap.map_name = payload.map_name;
            state.heatmap.sides = payload.sides;
            state.heatmap.players = payload.players;
            state
        }
        TeamAction::TagDeleted { .. } => initial_team_state(),
    }
}

// ---------------------------------------------------------------------------
// Selectors / hooks
// ---------------------------------------------------------------------------

/// Port of `useTeamState`.
pub fn use_team_state(state: &TeamState) -> &TeamState {
    state
}

/// Port of `useTeam`; errors if `team` is not loaded yet.
pub fn use_team(state: &TeamState) -> Result<&TeamProfile, UiRestPart7Error> {
    state.team.as_ref().ok_or(UiRestPart7Error::TeamNotDefined)
}

/// Port of `useUnsafeTeam`.
pub fn use_unsafe_team(state: &TeamState) -> Option<&TeamProfile> {
    state.team.as_ref()
}

/// Port of `useHeatmapState`.
pub fn use_heatmap_state(state: &TeamState) -> &HeatmapState {
    &state.heatmap
}

/// Port of `useSelectedMatchChecksums`.
pub fn use_selected_match_checksums(state: &TeamState) -> &[String] {
    &state.selected_match_checksums
}

/// Port of `useCurrentTeamName`.
pub fn use_current_team_name(name_param: Option<&str>) -> Result<&str, UiRestPart7Error> {
    name_param.ok_or(UiRestPart7Error::MissingTeamName)
}

// ---------------------------------------------------------------------------
// use-active-team-filters.ts
// ---------------------------------------------------------------------------

/// Result of `useActiveTeamFilters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActiveTeamFilters {
    pub has_active_filter: bool,
    pub has_active_sources_filter: bool,
    pub has_active_games_filter: bool,
    pub has_active_demo_types_filter: bool,
    pub has_active_game_modes_filter: bool,
    pub has_active_tags_filter: bool,
    pub has_active_game_length_filter: bool,
    pub has_active_period_filter: bool,
}

/// Port of `useActiveTeamFilters`.
///
/// Upstream compares against `defaultSettings.playerProfile.*` (identical empty defaults to
/// `defaultSettings.teamProfile.*`).
pub fn compute_active_team_filters(settings: &TeamProfileSettings) -> ActiveTeamFilters {
    let defaults = TeamProfileSettings::default();
    let has_active_sources_filter =
        !are_arrays_values_the_same(&defaults.demo_sources, &settings.demo_sources);
    let has_active_games_filter = !are_arrays_values_the_same(&defaults.games, &settings.games);
    let has_active_game_modes_filter =
        !are_arrays_values_the_same(&defaults.game_modes, &settings.game_modes);
    let has_active_demo_types_filter =
        !are_arrays_values_the_same(&defaults.demo_types, &settings.demo_types);
    let has_active_tags_filter = !are_arrays_values_the_same(&defaults.tag_ids, &settings.tag_ids);
    let has_active_game_length_filter =
        !are_arrays_values_the_same(&defaults.max_rounds, &settings.max_rounds);
    let has_active_period_filter =
        defaults.start_date != settings.start_date || defaults.end_date != settings.end_date;

    let has_active_filter = has_active_sources_filter
        || has_active_games_filter
        || has_active_game_modes_filter
        || has_active_demo_types_filter
        || has_active_tags_filter
        || has_active_game_length_filter
        || has_active_period_filter;

    ActiveTeamFilters {
        has_active_filter,
        has_active_sources_filter,
        has_active_games_filter,
        has_active_demo_types_filter,
        has_active_game_modes_filter,
        has_active_tags_filter,
        has_active_game_length_filter,
        has_active_period_filter,
    }
}

// ---------------------------------------------------------------------------
// use-fetch-team.ts
// ---------------------------------------------------------------------------

/// Request envelope built by `useFetchTeam`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FetchTeamRequest {
    pub message_name: &'static str,
    pub payload: TeamFilters,
    pub updated_settings: TeamProfileSettings,
}

/// Builds the `FetchTeam` payload and next persisted `TeamProfileSettings`.
pub fn build_fetch_team_request(
    team_name: impl Into<String>,
    current: &TeamProfileSettings,
    overrides: Option<&PartialTeamFilters>,
) -> FetchTeamRequest {
    let default_name = team_name.into();
    let name = overrides
        .and_then(|f| f.name.clone())
        .unwrap_or(default_name);
    let demo_sources = overrides
        .and_then(|f| f.demo_sources.clone())
        .unwrap_or_else(|| current.demo_sources.clone());
    let games = overrides
        .and_then(|f| f.games.clone())
        .unwrap_or_else(|| current.games.clone());
    let game_modes = overrides
        .and_then(|f| f.game_modes.clone())
        .unwrap_or_else(|| current.game_modes.clone());
    let demo_types = overrides
        .and_then(|f| f.demo_types.clone())
        .unwrap_or_else(|| current.demo_types.clone());
    let tag_ids = overrides
        .and_then(|f| f.tag_ids.clone())
        .unwrap_or_else(|| current.tag_ids.clone());
    let max_rounds = overrides
        .and_then(|f| f.max_rounds.clone())
        .unwrap_or_else(|| current.max_rounds.clone());
    let start_date = match overrides.and_then(|f| f.start_date.clone()) {
        Some(explicit) => explicit,
        None => current.start_date.clone(),
    };
    let end_date = match overrides.and_then(|f| f.end_date.clone()) {
        Some(explicit) => explicit,
        None => current.end_date.clone(),
    };

    let payload = TeamFilters {
        name,
        start_date: start_date.clone(),
        end_date: end_date.clone(),
        demo_sources: demo_sources.clone(),
        games: games.clone(),
        demo_types: demo_types.clone(),
        game_modes: game_modes.clone(),
        tag_ids: tag_ids.clone(),
        max_rounds: max_rounds.clone(),
    };
    let updated_settings = TeamProfileSettings {
        demo_sources,
        games,
        game_modes,
        demo_types,
        tag_ids,
        max_rounds,
        start_date,
        end_date,
    };

    FetchTeamRequest {
        message_name: renderer_client_message_name::FETCH_TEAM,
        payload,
        updated_settings,
    }
}

/// Converts a fetch team result into the corresponding `TeamAction`.
pub fn finalize_fetch_team_result(result: Result<TeamProfile, ErrorCode>) -> TeamAction {
    match result {
        Ok(team) => TeamAction::FetchTeamSuccess(Box::new(team)),
        Err(error_code) => TeamAction::FetchTeamError { error_code },
    }
}

// ---------------------------------------------------------------------------
// load-team-error.tsx
// ---------------------------------------------------------------------------

/// Props model matching `LoadTeamError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoadTeamErrorProps {
    pub error_code: ErrorCode,
}

/// Resolves the localized error text matching `load-team-error.tsx`.
pub fn load_team_error_message(error_code: ErrorCode, has_active_filter: bool) -> &'static str {
    match error_code {
        ErrorCode::TeamNotFound if has_active_filter => "No data was found with active filters.",
        ErrorCode::TeamNotFound => "This team is not in any analyzed demos.",
        _ => "An error occurred.",
    }
}

// ---------------------------------------------------------------------------
// team-loader.tsx
// ---------------------------------------------------------------------------

/// Rendered branch of `TeamLoader`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum TeamLoaderView {
    Loading { message: &'static str },
    Error { error_code: ErrorCode, message: &'static str },
    Outlet,
}

/// Determines whether `TeamLoader`'s `useEffect` triggers `fetchTeam()`.
pub fn should_trigger_team_fetch(status: Status, should_fetch: &mut bool) -> bool {
    if status == Status::Idle || *should_fetch {
        *should_fetch = false;
        true
    } else {
        false
    }
}

/// Resolves the view branch rendered by `TeamLoader`.
pub fn resolve_team_loader_view(state: &TeamState, has_active_filter: bool) -> TeamLoaderView {
    match state.status {
        Status::Idle | Status::Loading => TeamLoaderView::Loading {
            message: "Loading team…",
        },
        Status::Error => TeamLoaderView::Error {
            error_code: state.error_code,
            message: load_team_error_message(state.error_code, has_active_filter),
        },
        Status::Success => TeamLoaderView::Outlet,
    }
}

// ---------------------------------------------------------------------------
// team-name.tsx
// ---------------------------------------------------------------------------

/// View model matching `TeamName` (returns `None` when no team is loaded).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamNameViewModel {
    pub name: String,
}

pub fn build_team_name_view(state: &TeamState) -> Option<TeamNameViewModel> {
    use_unsafe_team(state).map(|team| TeamNameViewModel {
        name: team.name.clone(),
    })
}

// ---------------------------------------------------------------------------
// team-tabs.tsx
// ---------------------------------------------------------------------------

/// Navigation tab descriptor matching `TeamTabs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamTabItem {
    pub url: &'static str,
    pub label: &'static str,
}

pub fn build_team_tabs() -> [TeamTabItem; 5] {
    [
        TeamTabItem {
            url: route_path::TEAM_OVERVIEW,
            label: "Overview",
        },
        TeamTabItem {
            url: route_path::TEAM_MAPS,
            label: "Maps",
        },
        TeamTabItem {
            url: route_path::TEAM_HEATMAP,
            label: "Heatmap",
        },
        TeamTabItem {
            url: route_path::TEAM_PERFORMANCE,
            label: "Performance",
        },
        TeamTabItem {
            url: route_path::TEAM_MATCHES,
            label: "Matches",
        },
    ]
}

// ---------------------------------------------------------------------------
// team-filter-dropdown.tsx
// ---------------------------------------------------------------------------

/// Individual filter change event from `TeamFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TeamFilterChange {
    Games(Vec<Game>),
    Sources(Vec<DemoSource>),
    GameModes(Vec<GameMode>),
    Tags(Vec<String>),
    MatchLength(Vec<u32>),
    DemoTypes(Vec<DemoType>),
    Period(Option<DateRange>),
}

/// Converts a `TeamFilterChange` into a `PartialTeamFilters` patch.
pub fn team_filter_change_to_patch(change: TeamFilterChange) -> PartialTeamFilters {
    let mut patch = PartialTeamFilters::default();
    match change {
        TeamFilterChange::Games(games) => patch.games = Some(games),
        TeamFilterChange::Sources(sources) => patch.demo_sources = Some(sources),
        TeamFilterChange::GameModes(modes) => patch.game_modes = Some(modes),
        TeamFilterChange::Tags(tag_ids) => patch.tag_ids = Some(tag_ids),
        TeamFilterChange::MatchLength(max_rounds) => patch.max_rounds = Some(max_rounds),
        TeamFilterChange::DemoTypes(demo_types) => patch.demo_types = Some(demo_types),
        TeamFilterChange::Period(range) => {
            let start = format_date(range.as_ref().and_then(|r| r.from));
            let end = format_date(range.as_ref().and_then(|r| r.to));
            patch.start_date = Some(start);
            patch.end_date = Some(end);
        }
    }
    patch
}

/// View model matching `TeamFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamFilterDropdownModel {
    pub settings: TeamProfileSettings,
    pub active_filters: ActiveTeamFilters,
}

pub fn build_team_filter_dropdown_model(settings: &TeamProfileSettings) -> TeamFilterDropdownModel {
    TeamFilterDropdownModel {
        settings: settings.clone(),
        active_filters: compute_active_team_filters(settings),
    }
}

// ---------------------------------------------------------------------------
// team-action-bar.tsx & team.tsx
// ---------------------------------------------------------------------------

/// Model matching `TeamActionBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamActionBarModel {
    pub start_team_name: Option<TeamNameViewModel>,
    pub end_filter_dropdown: TeamFilterDropdownModel,
}

pub fn build_team_action_bar_model(
    state: &TeamState,
    settings: &TeamProfileSettings,
) -> TeamActionBarModel {
    TeamActionBarModel {
        start_team_name: build_team_name_view(state),
        end_filter_dropdown: build_team_filter_dropdown_model(settings),
    }
}

/// Composite page model matching `Team` (`team.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TeamPageModel {
    pub tabs: [TeamTabItem; 5],
    pub action_bar: TeamActionBarModel,
    pub loader_view: TeamLoaderView,
}

pub fn build_team_page_model(state: &TeamState, settings: &TeamProfileSettings) -> TeamPageModel {
    let action_bar = build_team_action_bar_model(state, settings);
    let loader_view = resolve_team_loader_view(state, action_bar.end_filter_dropdown.active_filters.has_active_filter);
    TeamPageModel {
        tabs: build_team_tabs(),
        action_bar,
        loader_view,
    }
}
