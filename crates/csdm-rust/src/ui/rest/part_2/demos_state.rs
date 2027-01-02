// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-active-demos-filters.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demo-sources.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-loaded.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-demos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-fetch-demos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-fuzzy-search-text.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-selected-demos-paths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/use-selected-demos.ts

//! Demos Redux-equivalent actions, reducer, selectors, source labels, and fetch workflow helpers.

use serde::{Deserialize, Serialize};

use super::demos_table::DemosTableInstance;
use super::types::{
    AnalysisStatus, AnalysisStatusFilter, Demo, DemoSource, DemoType, DemosSettings,
    DemosTableFilter, Game, InsertedMatchPayload, LoadDemosProgress, LoadDemosStep, Status,
    are_slices_values_the_same, is_analysis_error_status, is_analysis_in_progress_status,
};

/// Exact payload for `demos/fetchSuccess`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchDemosSuccessPayload {
    pub demos: Vec<Demo>,
    pub match_checksums: Vec<String>,
}

/// Actions handled by `demos_reducer`, covering all 11 actions in `demos-actions.ts`
/// plus cross-slice actions referenced by `demos-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum DemosAction {
    #[serde(rename = "demos/fetchStart")]
    FetchStart,
    #[serde(rename = "demos/fetchProgress")]
    FetchProgress(LoadDemosProgress),
    #[serde(rename = "demos/fetchError")]
    FetchError,
    #[serde(rename = "demos/fetchSuccess")]
    FetchSuccess(FetchDemosSuccessPayload),
    #[serde(rename = "demos/deleteSuccess")]
    DeleteSuccess(Vec<String>),
    #[serde(rename = "demos/sourceUpdated")]
    SourceUpdated {
        checksums: Vec<String>,
        source: DemoSource,
    },
    #[serde(rename = "demos/typeUpdated")]
    TypeUpdated {
        checksums: Vec<String>,
        #[serde(rename = "type")]
        demo_type: DemoType,
    },
    #[serde(rename = "demos/selectionChanged")]
    SelectionChanged {
        #[serde(rename = "demosPath")]
        demos_path: Vec<String>,
    },
    #[serde(rename = "demos/fuzzySearchTextChanged")]
    FuzzySearchTextChanged { text: String },
    #[serde(rename = "demos/renamed")]
    Renamed { checksum: String, name: String },
    #[serde(rename = "demos/deleted")]
    Deleted { checksums: Vec<String> },
    // Cross-slice actions handled by `demosReducer`
    #[serde(rename = "comment/updated")]
    CommentUpdated { checksum: String, comment: String },
    #[serde(rename = "tags/checksumsTagsUpdated")]
    ChecksumsTagsUpdated {
        checksums: Vec<String>,
        #[serde(rename = "tagIds")]
        tag_ids: Vec<String>,
    },
    #[serde(rename = "matches/typeUpdated")]
    MatchesTypeUpdated {
        checksums: Vec<String>,
        #[serde(rename = "type")]
        demo_type: DemoType,
    },
    #[serde(rename = "downloads/demoDownloadedInCurrentFolderLoaded")]
    DemoDownloadedInCurrentFolderLoaded(Demo),
    #[serde(rename = "analyses/insertMatchSuccess")]
    InsertMatchSuccess(InsertedMatchPayload),
    #[serde(rename = "folders/added")]
    FolderAdded,
    #[serde(rename = "folders/updated")]
    FolderUpdated,
    #[serde(rename = "folders/removed")]
    FolderRemoved,
    #[serde(rename = "tags/deleted")]
    TagDeleted,
}

impl DemosAction {
    /// Returns the exact Redux action type string.
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::FetchStart => "demos/fetchStart",
            Self::FetchProgress(_) => "demos/fetchProgress",
            Self::FetchError => "demos/fetchError",
            Self::FetchSuccess(_) => "demos/fetchSuccess",
            Self::DeleteSuccess(_) => "demos/deleteSuccess",
            Self::SourceUpdated { .. } => "demos/sourceUpdated",
            Self::TypeUpdated { .. } => "demos/typeUpdated",
            Self::SelectionChanged { .. } => "demos/selectionChanged",
            Self::FuzzySearchTextChanged { .. } => "demos/fuzzySearchTextChanged",
            Self::Renamed { .. } => "demos/renamed",
            Self::Deleted { .. } => "demos/deleted",
            Self::CommentUpdated { .. } => "comment/updated",
            Self::ChecksumsTagsUpdated { .. } => "tags/checksumsTagsUpdated",
            Self::MatchesTypeUpdated { .. } => "matches/typeUpdated",
            Self::DemoDownloadedInCurrentFolderLoaded(_) => {
                "downloads/demoDownloadedInCurrentFolderLoaded"
            }
            Self::InsertMatchSuccess(_) => "analyses/insertMatchSuccess",
            Self::FolderAdded => "folders/added",
            Self::FolderUpdated => "folders/updated",
            Self::FolderRemoved => "folders/removed",
            Self::TagDeleted => "tags/deleted",
        }
    }
}

/// Redux state slice matching `DemosState` from `src/ui/demos/demos-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosState {
    pub status: Status,
    pub entities: Vec<Demo>,
    pub selected_demos_path: Vec<String>,
    pub fuzzy_search_text: String,
    pub progress: LoadDemosProgress,
}

impl Default for DemosState {
    fn default() -> Self {
        Self::initial()
    }
}

impl DemosState {
    /// Returns the exact upstream `initialState`.
    pub fn initial() -> Self {
        Self {
            status: Status::Idle,
            entities: Vec::new(),
            selected_demos_path: Vec::new(),
            fuzzy_search_text: String::new(),
            progress: LoadDemosProgress {
                step: LoadDemosStep::LoadingDemos,
                current: 0,
                total: 0,
            },
        }
    }
}

/// Pure reducer mirroring `demosReducer` from `src/ui/demos/demos-reducer.ts`.
pub fn demos_reducer(mut state: DemosState, action: DemosAction) -> DemosState {
    match action {
        DemosAction::FetchStart => {
            state.status = Status::Loading;
            state.entities.clear();
            state.progress = DemosState::initial().progress;
            state
        }
        DemosAction::FetchSuccess(payload) => {
            state.status = Status::Success;
            state.entities = payload.demos;
            state
        }
        DemosAction::FetchError => {
            state.status = Status::Error;
            state
        }
        DemosAction::FetchProgress(progress) => {
            state.progress = progress;
            state
        }
        DemosAction::DeleteSuccess(paths) => {
            state.entities.retain(|demo| !paths.contains(&demo.file_path));
            state
        }
        DemosAction::SelectionChanged { demos_path } => {
            state.selected_demos_path = demos_path;
            state
        }
        DemosAction::CommentUpdated { checksum, comment } => {
            for demo in state.entities.iter_mut().filter(|d| d.checksum == checksum) {
                demo.comment = comment.clone();
            }
            state
        }
        DemosAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
            for demo in state
                .entities
                .iter_mut()
                .filter(|d| checksums.contains(&d.checksum))
            {
                demo.tag_ids = tag_ids.clone();
            }
            state
        }
        DemosAction::SourceUpdated { checksums, source } => {
            for demo in state
                .entities
                .iter_mut()
                .filter(|d| checksums.contains(&d.checksum))
            {
                demo.source = source;
            }
            state
        }
        DemosAction::TypeUpdated {
            checksums,
            demo_type,
        }
        | DemosAction::MatchesTypeUpdated {
            checksums,
            demo_type,
        } => {
            for demo in state
                .entities
                .iter_mut()
                .filter(|d| checksums.contains(&d.checksum))
            {
                demo.demo_type = demo_type;
            }
            state
        }
        DemosAction::Renamed { checksum, name } => {
            if let Some(demo) = state.entities.iter_mut().find(|d| d.checksum == checksum) {
                demo.name = name;
            }
            state
        }
        DemosAction::FuzzySearchTextChanged { text } => {
            state.fuzzy_search_text = text;
            state
        }
        DemosAction::DemoDownloadedInCurrentFolderLoaded(demo) => {
            // Replace existing entry computed from an incomplete download when filePath matches.
            if let Some(existing) = state
                .entities
                .iter_mut()
                .find(|d| d.file_path == demo.file_path)
            {
                *existing = demo;
            } else {
                state.entities.push(demo);
            }
            state
        }
        DemosAction::InsertMatchSuccess(payload) => {
            for demo in state.entities.iter_mut().filter(|d| {
                d.checksum == payload.checksum
                    || (!payload.demo_file_path.is_empty() && d.file_path == payload.demo_file_path)
            }) {
                payload.apply_to(demo);
            }
            state
        }
        DemosAction::Deleted { .. }
        | DemosAction::FolderAdded
        | DemosAction::FolderUpdated
        | DemosAction::FolderRemoved
        | DemosAction::TagDeleted => DemosState::initial(),
    }
}

/// Mirrors `useDemosState`.
pub fn select_demos_state(state: &DemosState) -> &DemosState {
    state
}

/// Mirrors `useDemosStatus`.
pub fn select_demos_status(state: &DemosState) -> Status {
    state.status
}

/// Mirrors `useDemosLoaded`.
pub fn select_demos_loaded(state: &DemosState) -> bool {
    state.status != Status::Idle && state.status != Status::Loading
}

/// Mirrors `useFuzzySearchText`.
pub fn select_fuzzy_search_text(state: &DemosState) -> &str {
    &state.fuzzy_search_text
}

/// Mirrors `useDemos`, filtering entities by the configured `AnalysisStatusFilter`.
pub fn select_demos<'a, F>(
    state: &'a DemosState,
    analysis_status_filter: AnalysisStatusFilter,
    mut get_demo_analysis_status: F,
) -> Vec<&'a Demo>
where
    F: FnMut(&str) -> Option<AnalysisStatus>,
{
    if analysis_status_filter == AnalysisStatusFilter::All {
        return state.entities.iter().collect();
    }

    state
        .entities
        .iter()
        .filter(|demo| match get_demo_analysis_status(&demo.checksum) {
            None => analysis_status_filter == AnalysisStatusFilter::NotInDatabase,
            Some(status) => {
                (analysis_status_filter == AnalysisStatusFilter::InProgress
                    && is_analysis_in_progress_status(status))
                    || (analysis_status_filter == AnalysisStatusFilter::Pending
                        && status == AnalysisStatus::Pending)
                    || (analysis_status_filter == AnalysisStatusFilter::Error
                        && is_analysis_error_status(status))
                    || (analysis_status_filter == AnalysisStatusFilter::InDatabase
                        && status == AnalysisStatus::InsertSuccess)
            }
        })
        .collect()
}

/// Mirrors `useSelectedDemosPaths`.
pub fn select_selected_demos_paths(table: &DemosTableInstance) -> Vec<String> {
    table.get_selected_row_ids()
}

/// Mirrors `useSelectedDemos`.
pub fn select_selected_demos(table: &DemosTableInstance) -> Vec<&Demo> {
    table.get_selected_rows()
}

/// Return value of `useActiveDemosFilters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveDemosFilters {
    pub has_active_filter: bool,
    pub has_active_sources_filter: bool,
    pub has_active_tags_filter: bool,
    pub has_active_types_filter: bool,
    pub has_active_games_filter: bool,
}

/// Mirrors `useActiveDemosFilters`.
///
/// Note: upstream omits `hasActiveGamesFilter` from the `hasActiveFilter` disjunction
/// while still returning `hasActiveGamesFilter` separately. That exact behavior is preserved here.
pub fn select_active_demos_filters(settings: &DemosSettings) -> ActiveDemosFilters {
    let defaults = DemosSettings::default();
    let has_active_sources_filter = !are_slices_values_the_same(&defaults.sources, &settings.sources);
    let has_active_types_filter = !are_slices_values_the_same(&defaults.types, &settings.types);
    let has_active_games_filter = !are_slices_values_the_same(&defaults.games, &settings.games);
    let has_active_tags_filter = !are_slices_values_the_same(&defaults.tag_ids, &settings.tag_ids);
    let has_active_period_filter =
        defaults.start_date != settings.start_date || defaults.end_date != settings.end_date;
    let has_active_analysis_status_filter = defaults.analysis_status != settings.analysis_status;

    let has_active_filter = has_active_sources_filter
        || has_active_types_filter
        || has_active_tags_filter
        || has_active_period_filter
        || has_active_analysis_status_filter;

    ActiveDemosFilters {
        has_active_filter,
        has_active_sources_filter,
        has_active_tags_filter,
        has_active_types_filter,
        has_active_games_filter,
    }
}

/// Display descriptor for a demo source option matching `useDemoSources`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DemoSourceOption {
    pub value: DemoSource,
    pub name: &'static str,
}

/// Mirrors `useGetDemoSourceName`.
pub const fn get_demo_source_name(source: DemoSource) -> &'static str {
    match source {
        DemoSource::Cevo => "CEVO",
        DemoSource::Challengermode => "Challengermode",
        DemoSource::Ebot => "eBot",
        DemoSource::Esl => "ESL",
        DemoSource::Esea => "ESEA",
        DemoSource::Esplay => "Esplay",
        DemoSource::Esportal => "Esportal",
        DemoSource::Esportligaen => "Esportligaen",
        DemoSource::FaceIt => "FACEIT",
        DemoSource::Fastcup => "FASTCUP",
        DemoSource::FiveEPlay => "5EPlay",
        DemoSource::Gamersclub => "Gamers Club",
        DemoSource::MatchZy => "MatchZy",
        DemoSource::PerfectWorld => "Perfect World",
        DemoSource::Popflash => "PopFlash",
        DemoSource::Renown => "Renown",
        DemoSource::Valve => "Valve",
        DemoSource::Pracc => "PRACC",
        DemoSource::Xplay => "XPLAY.GG",
        DemoSource::Unknown => "Unknown",
    }
}

/// Mirrors `useDemoSources` (exact upstream ordering across all 20 sources).
pub const DEMO_SOURCE_OPTIONS: &[DemoSourceOption] = &[
    DemoSourceOption { value: DemoSource::Cevo, name: get_demo_source_name(DemoSource::Cevo) },
    DemoSourceOption { value: DemoSource::Challengermode, name: get_demo_source_name(DemoSource::Challengermode) },
    DemoSourceOption { value: DemoSource::Ebot, name: get_demo_source_name(DemoSource::Ebot) },
    DemoSourceOption { value: DemoSource::Esl, name: get_demo_source_name(DemoSource::Esl) },
    DemoSourceOption { value: DemoSource::Esea, name: get_demo_source_name(DemoSource::Esea) },
    DemoSourceOption { value: DemoSource::Esplay, name: get_demo_source_name(DemoSource::Esplay) },
    DemoSourceOption { value: DemoSource::Esportal, name: get_demo_source_name(DemoSource::Esportal) },
    DemoSourceOption { value: DemoSource::Esportligaen, name: get_demo_source_name(DemoSource::Esportligaen) },
    DemoSourceOption { value: DemoSource::FaceIt, name: get_demo_source_name(DemoSource::FaceIt) },
    DemoSourceOption { value: DemoSource::Fastcup, name: get_demo_source_name(DemoSource::Fastcup) },
    DemoSourceOption { value: DemoSource::FiveEPlay, name: get_demo_source_name(DemoSource::FiveEPlay) },
    DemoSourceOption { value: DemoSource::Gamersclub, name: get_demo_source_name(DemoSource::Gamersclub) },
    DemoSourceOption { value: DemoSource::MatchZy, name: get_demo_source_name(DemoSource::MatchZy) },
    DemoSourceOption { value: DemoSource::PerfectWorld, name: get_demo_source_name(DemoSource::PerfectWorld) },
    DemoSourceOption { value: DemoSource::Popflash, name: get_demo_source_name(DemoSource::Popflash) },
    DemoSourceOption { value: DemoSource::Pracc, name: get_demo_source_name(DemoSource::Pracc) },
    DemoSourceOption { value: DemoSource::Renown, name: get_demo_source_name(DemoSource::Renown) },
    DemoSourceOption { value: DemoSource::Valve, name: get_demo_source_name(DemoSource::Valve) },
    DemoSourceOption { value: DemoSource::Xplay, name: get_demo_source_name(DemoSource::Xplay) },
    DemoSourceOption { value: DemoSource::Unknown, name: get_demo_source_name(DemoSource::Unknown) },
];

/// Partial override passed to `useFetchDemos(options)`.
///
/// `start_date` and `end_date` use `Option<Option<String>>` to preserve JavaScript's
/// `'startDate' in options` distinction between omitted (`None`) and explicitly cleared (`Some(None)`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchDemosOptions {
    pub sources: Option<Vec<DemoSource>>,
    pub types: Option<Vec<DemoType>>,
    pub games: Option<Vec<Game>>,
    pub tag_ids: Option<Vec<String>>,
    pub start_date: Option<Option<String>>,
    pub end_date: Option<Option<String>>,
    pub analysis_status: Option<AnalysisStatusFilter>,
}

/// Persisted demos settings patch emitted by `useFetchDemos` on success.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchDemosSettingsUpdate {
    pub sources: Vec<DemoSource>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub tag_ids: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

/// Request descriptor matching the WebSocket message sent by `useFetchDemos`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchDemosRequest {
    pub message_name: String,
    pub progress_push_event: String,
    pub filter: DemosTableFilter,
    pub settings_update: FetchDemosSettingsUpdate,
}

/// WebSocket message constant matching `RendererClientMessageName.FetchDemosTable`.
pub const FETCH_DEMOS_TABLE_MESSAGE: &str = "fetch-demos-table";
/// Server push event constant matching `ServerPushMessageName.FetchDemosProgress`.
pub const FETCH_DEMOS_PROGRESS_EVENT: &str = "fetch-demos-progress";

/// Builds the merged `DemosTableFilter` and settings patch from current settings and optional overrides.
pub fn build_fetch_demos_request(
    settings: &DemosSettings,
    options: Option<&FetchDemosOptions>,
) -> FetchDemosRequest {
    let sources = options
        .and_then(|o| o.sources.clone())
        .unwrap_or_else(|| settings.sources.clone());
    let types = options
        .and_then(|o| o.types.clone())
        .unwrap_or_else(|| settings.types.clone());
    let games = options
        .and_then(|o| o.games.clone())
        .unwrap_or_else(|| settings.games.clone());
    let tag_ids = options
        .and_then(|o| o.tag_ids.clone())
        .unwrap_or_else(|| settings.tag_ids.clone());
    let start_date = match options.and_then(|o| o.start_date.clone()) {
        Some(explicit) => explicit,
        None => settings.start_date.clone(),
    };
    let end_date = match options.and_then(|o| o.end_date.clone()) {
        Some(explicit) => explicit,
        None => settings.end_date.clone(),
    };
    let analysis_status = options
        .and_then(|o| o.analysis_status)
        .unwrap_or(settings.analysis_status);

    let settings_update = FetchDemosSettingsUpdate {
        sources: sources.clone(),
        types: types.clone(),
        games: games.clone(),
        tag_ids: tag_ids.clone(),
        start_date: start_date.clone(),
        end_date: end_date.clone(),
    };

    FetchDemosRequest {
        message_name: FETCH_DEMOS_TABLE_MESSAGE.to_string(),
        progress_push_event: FETCH_DEMOS_PROGRESS_EVENT.to_string(),
        filter: DemosTableFilter {
            sources,
            types,
            games,
            tag_ids,
            start_date,
            end_date,
            analysis_status,
        },
        settings_update,
    }
}
