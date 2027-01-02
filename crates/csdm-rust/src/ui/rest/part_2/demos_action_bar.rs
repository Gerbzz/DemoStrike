// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/analyze-demos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/analyze-not-analyzed-demos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/demo-details-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/demos-filter-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/fuzzy-search-text-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/refresh-demos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/reveal-demos-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/action-bar/watch-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/current-folder-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/demos.tsx

//! View models, button descriptors, filter dropdown intents, and folder selector for `src/ui/demos`.

use serde::{Deserialize, Serialize};

use super::demos_state::{
    ActiveDemosFilters, DemosAction, FetchDemosOptions, select_active_demos_filters,
};
use super::types::{
    AnalysisStatusFilter, DateRange, Demo, DemoSource, DemoType, DemosSettings, Folder, Game,
    format_date_range_boundary, last_item,
};

/// Top-level layout descriptor mirroring `Demos` (`src/ui/demos/demos.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DemosViewDescriptor {
    pub provider: &'static str,
    pub children: Vec<&'static str>,
}

/// Builds the canonical `Demos` page layout tree.
pub fn build_demos_view_descriptor() -> DemosViewDescriptor {
    DemosViewDescriptor {
        provider: "DemosTableProvider",
        children: vec![
            "DemosActionBar",
            "CurrentFolderSelect",
            "DemosTable",
            "DemosTableStatusBar",
        ],
    }
}

/// Descriptor for `AnalyzeDemosButton`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeDemosButtonViewModel {
    pub is_disabled: bool,
    pub demo_checksums: Vec<String>,
}

/// Builds `AnalyzeDemosButton` state.
pub fn build_analyze_demos_button(
    demos_loaded: bool,
    selected_demos: &[&Demo],
) -> AnalyzeDemosButtonViewModel {
    AnalyzeDemosButtonViewModel {
        is_disabled: !demos_loaded,
        demo_checksums: selected_demos.iter().map(|d| d.checksum.clone()).collect(),
    }
}

/// Descriptor for `AnalyzeNotaAnalyzedDemosButton` ("Analyze all demos").
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyzeAllDemosButtonViewModel {
    pub label: &'static str,
    pub is_disabled: bool,
    pub demo_checksums: Vec<String>,
}

/// Builds `AnalyzeNotaAnalyzedDemosButton` state.
pub fn build_analyze_all_demos_button(
    demos_loaded: bool,
    demos: &[&Demo],
) -> AnalyzeAllDemosButtonViewModel {
    AnalyzeAllDemosButtonViewModel {
        label: "Analyze all demos",
        is_disabled: !demos_loaded,
        demo_checksums: demos.iter().map(|d| d.checksum.clone()).collect(),
    }
}

/// Descriptor for `DemoDetailsButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoDetailsButtonViewModel {
    pub is_disabled: bool,
    pub target_demo_path: String,
}

/// Builds `DemoDetailsButton` state (returns `None` when nothing is selected).
pub fn build_demo_details_button(
    demos_loaded: bool,
    selected_demo_paths: &[String],
) -> Option<DemoDetailsButtonViewModel> {
    let target = last_item(selected_demo_paths)?;
    Some(DemoDetailsButtonViewModel {
        is_disabled: !demos_loaded,
        target_demo_path: target.clone(),
    })
}

/// Descriptor for `WatchDemoButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchDemoButtonViewModel {
    pub is_disabled: bool,
    pub demo_path: String,
    pub game: Game,
}

/// Builds `WatchDemoButton` state (returns `None` when nothing is selected).
pub fn build_watch_demo_button(
    demos_loaded: bool,
    selected_demos: &[&Demo],
) -> Option<WatchDemoButtonViewModel> {
    let demo = last_item(selected_demos)?;
    Some(WatchDemoButtonViewModel {
        is_disabled: !demos_loaded,
        demo_path: demo.file_path.clone(),
        game: demo.game,
    })
}

/// Descriptor for `RevealDemosInExplorerButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevealDemosInExplorerButtonViewModel {
    pub is_disabled: bool,
    pub demo_path: String,
}

/// Builds `RevealDemosInExplorerButton` state (returns `None` when nothing is selected).
pub fn build_reveal_demos_in_explorer_button(
    demos_loaded: bool,
    selected_demos: &[&Demo],
) -> Option<RevealDemosInExplorerButtonViewModel> {
    let demo = last_item(selected_demos)?;
    Some(RevealDemosInExplorerButtonViewModel {
        is_disabled: !demos_loaded,
        demo_path: demo.file_path.clone(),
    })
}

/// Descriptor for `RefreshDemosButton`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshDemosButtonViewModel {
    pub is_disabled: bool,
}

/// Builds `RefreshDemosButton` state.
pub fn build_refresh_demos_button(demos_loaded: bool) -> RefreshDemosButtonViewModel {
    RefreshDemosButtonViewModel {
        is_disabled: !demos_loaded,
    }
}

/// Descriptor for `FuzzySearchTextInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FuzzySearchTextInputViewModel {
    pub value: String,
    pub is_disabled: bool,
}

/// Builds `FuzzySearchTextInput` state.
pub fn build_fuzzy_search_text_input(
    demos_loaded: bool,
    fuzzy_search_text: &str,
) -> FuzzySearchTextInputViewModel {
    FuzzySearchTextInputViewModel {
        value: fuzzy_search_text.to_string(),
        is_disabled: !demos_loaded,
    }
}

/// Produces the Redux action emitted when `FuzzySearchTextInput` changes.
pub fn fuzzy_search_input_changed_action(text: impl Into<String>) -> DemosAction {
    DemosAction::FuzzySearchTextChanged { text: text.into() }
}

/// Descriptor for `DemosFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosFilterDropdownViewModel {
    pub is_disabled: bool,
    pub panel_width_px: u32,
    pub active_filters: ActiveDemosFilters,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub sources: Vec<DemoSource>,
    pub tag_ids: Vec<String>,
    pub types: Vec<DemoType>,
    pub analysis_status: AnalysisStatusFilter,
    pub games: Vec<Game>,
}

/// Builds `DemosFilterDropdown` state.
pub fn build_demos_filter_dropdown(
    demos_loaded: bool,
    settings: &DemosSettings,
) -> DemosFilterDropdownViewModel {
    DemosFilterDropdownViewModel {
        is_disabled: !demos_loaded,
        panel_width_px: 424,
        active_filters: select_active_demos_filters(settings),
        start_date: settings.start_date.clone(),
        end_date: settings.end_date.clone(),
        sources: settings.sources.clone(),
        tag_ids: settings.tag_ids.clone(),
        types: settings.types.clone(),
        analysis_status: settings.analysis_status,
        games: settings.games.clone(),
    }
}

/// Change events raised by `DemosFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemosFilterChange {
    Period(Option<DateRange>),
    Sources(Vec<DemoSource>),
    Types(Vec<DemoType>),
    Games(Vec<Game>),
    Tags(Vec<String>),
    AnalysisStatus(AnalysisStatusFilter),
}

/// Maps a filter dropdown change into either a `FetchDemosOptions` refetch or a direct settings update.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemosFilterEffect {
    FetchDemos(FetchDemosOptions),
    UpdateAnalysisStatus(AnalysisStatusFilter),
}

/// Resolves a `DemosFilterChange` into its upstream side effect descriptor.
pub fn apply_demos_filter_change(change: DemosFilterChange) -> DemosFilterEffect {
    match change {
        DemosFilterChange::Period(range) => {
            let start = range.and_then(|r| format_date_range_boundary(r.from));
            let end = range.and_then(|r| format_date_range_boundary(r.to));
            DemosFilterEffect::FetchDemos(FetchDemosOptions {
                start_date: Some(start),
                end_date: Some(end),
                ..FetchDemosOptions::default()
            })
        }
        DemosFilterChange::Sources(sources) => DemosFilterEffect::FetchDemos(FetchDemosOptions {
            sources: Some(sources),
            ..FetchDemosOptions::default()
        }),
        DemosFilterChange::Types(types) => DemosFilterEffect::FetchDemos(FetchDemosOptions {
            types: Some(types),
            ..FetchDemosOptions::default()
        }),
        DemosFilterChange::Games(games) => DemosFilterEffect::FetchDemos(FetchDemosOptions {
            games: Some(games),
            ..FetchDemosOptions::default()
        }),
        DemosFilterChange::Tags(tag_ids) => DemosFilterEffect::FetchDemos(FetchDemosOptions {
            tag_ids: Some(tag_ids),
            ..FetchDemosOptions::default()
        }),
        DemosFilterChange::AnalysisStatus(status) => {
            DemosFilterEffect::UpdateAnalysisStatus(status)
        }
    }
}

/// Slot descriptor for `DemosActionBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosActionBarViewModel {
    pub start: Vec<&'static str>,
    pub end: Vec<&'static str>,
}

/// Builds the canonical `DemosActionBar` slot layout.
pub fn build_demos_action_bar() -> DemosActionBarViewModel {
    DemosActionBarViewModel {
        start: vec![
            "DemoDetailsButton",
            "WatchDemoButton",
            "RevealDemosInExplorerButton",
            "AnalyzeDemosButton",
            "AnalyzeNotaAnalyzedDemosButton",
        ],
        end: vec![
            "RefreshDemosButton",
            "DemosColumnsVisibility",
            "DemosFilterDropdown",
            "FuzzySearchTextInput",
        ],
    }
}

/// Select option item for `CurrentFolderSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderSelectOption {
    pub value: String,
    pub label: String,
}

/// View model mirroring `CurrentFolderSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentFolderSelectViewModel {
    pub can_interact: bool,
    pub select_is_disabled: bool,
    pub selected_folder_path: String,
    pub options: Vec<FolderSelectOption>,
    pub include_sub_folders_visible: bool,
    pub include_sub_folders_checked: bool,
    pub include_sub_folders_disabled: bool,
    pub see_all_folders_checked: bool,
    pub see_all_folders_disabled: bool,
}

/// Builds `CurrentFolderSelect` view model from folders and settings.
pub fn build_current_folder_select(
    demos_loaded: bool,
    folders: &[Folder],
    settings: &DemosSettings,
) -> CurrentFolderSelectViewModel {
    let active_folder = folders
        .iter()
        .find(|f| f.path == settings.current_folder_path);
    let can_interact = demos_loaded && !folders.is_empty();

    CurrentFolderSelectViewModel {
        can_interact,
        select_is_disabled: !demos_loaded || settings.show_all_folders || folders.is_empty(),
        selected_folder_path: settings.current_folder_path.clone(),
        options: folders
            .iter()
            .map(|f| FolderSelectOption {
                value: f.path.clone(),
                label: f.path.clone(),
            })
            .collect(),
        include_sub_folders_visible: active_folder.is_some(),
        include_sub_folders_checked: active_folder.is_some_and(|f| f.include_sub_folders),
        include_sub_folders_disabled: settings.show_all_folders || !can_interact,
        see_all_folders_checked: settings.show_all_folders,
        see_all_folders_disabled: !can_interact,
    }
}

/// Intent emitted by `CurrentFolderSelect` controls (each triggers `fetchDemos()` afterwards).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FolderSelectChange {
    SelectFolder(String),
    ToggleIncludeSubFolders {
        folder_path: String,
        include_sub_folders: bool,
    },
    ToggleShowAllFolders(bool),
}
