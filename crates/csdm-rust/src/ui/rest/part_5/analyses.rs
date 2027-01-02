//! Pure-Rust port of `ui/analyses/**` (21 upstream `.ts`/`.tsx` files).

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/remove-all-analyses-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/action-bar/remove-analyses-succeed-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analyses.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analysis-logs.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/analysis-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/no-analysis.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/analyses-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/analyses-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/remove-demo-from-analyses-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/see-demo-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/context-menu/see-match-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/status-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/table/use-analyses-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-analyses-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-analyses.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-get-demo-analysis-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-is-demo-analysis-in-progress.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/analyses/use-selected-analysis-demo-id.ts

use super::types::{
    ANALYSIS_ERRORS_DOCS_URL, Analysis, AnalysisStatus, ColumnDescriptor,
    GITHUB_BUG_REPORT_URL, NavigationTarget, RendererClientMessage, SortDirection, SortedColumn,
    TableName, compare_date_strings, format_date_utc, is_error_code,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Port of `isAnalysisErrorStatus` (`ui/analyses/analysis-status.ts`).
pub const fn is_analysis_error_status(status: AnalysisStatus) -> bool {
    matches!(status, AnalysisStatus::InsertError | AnalysisStatus::AnalyzeError)
}

/// Port of `isAnalysisInProgressStatus` (`ui/analyses/analysis-status.ts`).
pub const fn is_analysis_in_progress_status(status: AnalysisStatus) -> bool {
    matches!(
        status,
        AnalysisStatus::Pending | AnalysisStatus::Analyzing | AnalysisStatus::Inserting
    )
}

/// Port of `isAnalysisDoneStatus` (`ui/analyses/analysis-status.ts`).
///
/// Matches upstream logic verbatim: returns `true` for statuses other than
/// `AnalyzeError`, `InsertSuccess`, and `InsertError`.
pub const fn is_analysis_done_status(status: AnalysisStatus) -> bool {
    !matches!(
        status,
        AnalysisStatus::AnalyzeError | AnalysisStatus::InsertSuccess | AnalysisStatus::InsertError
    )
}

/// Label returned by `StatusCell` (`ui/analyses/table/status-cell.tsx`).
pub const fn analysis_status_cell_label(status: AnalysisStatus) -> &'static str {
    match status {
        AnalysisStatus::Analyzing => "Analyzing",
        AnalysisStatus::AnalyzeError | AnalysisStatus::InsertError => "Error",
        AnalysisStatus::AnalyzeSuccess | AnalysisStatus::Inserting => "Inserting",
        AnalysisStatus::InsertSuccess => "Done",
        AnalysisStatus::Pending => "Pending",
    }
}

/// Action types matching `ui/analyses/analyses-actions.ts` and handled external actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum AnalysesAction {
    #[serde(rename = "analyses/demosAdded")]
    DemosAddedToAnalyses(Vec<Analysis>),
    #[serde(rename = "analyses/demosRemoved")]
    DemoRemovedFromAnalyses(Vec<String>),
    #[serde(rename = "analyses/updated")]
    AnalysisUpdated(Analysis),
    #[serde(rename = "analyses/insertMatchSuccess")]
    InsertMatchSuccess { checksum: String },
    #[serde(rename = "analyses/analysisSelected")]
    AnalysisSelected(Analysis),
    #[serde(rename = "matches/deleteSuccess")]
    DeleteMatchesSuccess { deleted_checksums: Vec<String> },
    #[serde(rename = "app/initializeSuccess")]
    InitializeAppSuccess { analyses: Vec<Analysis> },
}

/// Redux slice state matching `AnalysesState` (`ui/analyses/analyses-reducer.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysesState {
    pub analyses: Vec<Analysis>,
    pub selected_demo_path: Option<String>,
}

/// Pure reducer port of `analysesReducer` (`ui/analyses/analyses-reducer.ts`).
pub fn analyses_reducer(state: &AnalysesState, action: AnalysesAction) -> AnalysesState {
    let mut next = state.clone();
    match action {
        AnalysesAction::DemosAddedToAnalyses(items) => {
            for analysis in items {
                let already_exists = next
                    .analyses
                    .iter()
                    .any(|a| a.demo_checksum == analysis.demo_checksum);
                if !already_exists {
                    next.analyses.push(analysis);
                }
            }
        }
        AnalysesAction::AnalysisUpdated(updated) => {
            if let Some(slot) = next
                .analyses
                .iter_mut()
                .find(|a| a.demo_checksum == updated.demo_checksum)
            {
                *slot = updated;
            }
        }
        AnalysesAction::DemoRemovedFromAnalyses(checksums) => {
            next.analyses
                .retain(|analysis| !checksums.contains(&analysis.demo_checksum));
            // Preserves upstream check: `action.payload.includes(state.selectedDemoPath)`.
            if let Some(selected_path) = next.selected_demo_path.as_deref()
                && checksums.iter().any(|checksum| checksum == selected_path)
            {
                next.selected_demo_path = None;
            }
        }
        AnalysesAction::AnalysisSelected(analysis) => {
            next.selected_demo_path = Some(analysis.demo_path);
        }
        AnalysesAction::InsertMatchSuccess { .. } => {
            // Defined in analyses-actions.ts; not mutated directly by analysesReducer.
        }
        AnalysesAction::DeleteMatchesSuccess { deleted_checksums } => {
            next.analyses
                .retain(|analysis| !deleted_checksums.contains(&analysis.demo_checksum));
        }
        AnalysesAction::InitializeAppSuccess { analyses } => {
            next.analyses = analyses;
        }
    }
    next
}

/// Selector port of `useAnalysesState`.
pub fn select_analyses_state(state: &AnalysesState) -> &AnalysesState {
    state
}

/// Selector port of `useAnalyses`.
pub fn select_analyses(state: &AnalysesState) -> &[Analysis] {
    &state.analyses
}

/// Selector port of `useSelectedAnalysis` (`use-selected-analysis-demo-id.ts`).
pub fn select_selected_analysis(state: &AnalysesState) -> Option<&Analysis> {
    let selected_path = state.selected_demo_path.as_deref()?;
    state
        .analyses
        .iter()
        .find(|analysis| analysis.demo_path == selected_path)
}

/// Selector port of `useGetDemoAnalysisStatus`.
pub fn get_demo_analysis_status(
    analyses: &[Analysis],
    match_checksums: &[String],
    checksum: &str,
) -> Option<AnalysisStatus> {
    if let Some(analysis) = analyses.iter().find(|a| a.demo_checksum == checksum) {
        return Some(analysis.status);
    }

    if match_checksums.iter().any(|c| c == checksum) {
        return Some(AnalysisStatus::InsertSuccess);
    }

    None
}

/// Selector port of `useIsDemoAnalysisInProgress`.
pub fn is_demo_analysis_in_progress(analyses: &[Analysis], checksum: &str) -> bool {
    analyses
        .iter()
        .any(|analysis| analysis.demo_checksum == checksum && is_analysis_in_progress_status(analysis.status))
}

/// Button view model for `RemoveAllAnalysesButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveAllAnalysesButtonModel {
    pub label: String,
    pub is_disabled: bool,
    pub checksums: Vec<String>,
}

impl RemoveAllAnalysesButtonModel {
    pub fn from_analyses(analyses: &[Analysis]) -> Self {
        Self {
            label: "Remove all".to_string(),
            is_disabled: analyses.is_empty(),
            checksums: analyses.iter().map(|a| a.demo_checksum.clone()).collect(),
        }
    }

    pub fn build_remove_message(&self) -> Option<RendererClientMessage> {
        if self.is_disabled {
            None
        } else {
            Some(RendererClientMessage::RemoveDemosFromAnalyses(
                self.checksums.clone(),
            ))
        }
    }
}

/// Button view model for `RemoveAnalysesSucceedButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveAnalysesSucceedButtonModel {
    pub label: String,
    pub is_disabled: bool,
    pub checksums: Vec<String>,
}

impl RemoveAnalysesSucceedButtonModel {
    pub fn from_analyses(analyses: &[Analysis]) -> Self {
        let checksums: Vec<String> = analyses
            .iter()
            .filter(|a| a.status == AnalysisStatus::InsertSuccess)
            .map(|a| a.demo_checksum.clone())
            .collect();
        Self {
            label: "Remove succeed analyses".to_string(),
            is_disabled: checksums.is_empty(),
            checksums,
        }
    }

    pub fn build_remove_message(&self) -> Option<RendererClientMessage> {
        if self.is_disabled {
            None
        } else {
            Some(RendererClientMessage::RemoveDemosFromAnalyses(
                self.checksums.clone(),
            ))
        }
    }
}

/// Action bar descriptor matching `AnalysesActionBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysesActionBarModel {
    pub remove_all: RemoveAllAnalysesButtonModel,
    pub remove_succeed: RemoveAnalysesSucceedButtonModel,
}

impl AnalysesActionBarModel {
    pub fn from_analyses(analyses: &[Analysis]) -> Self {
        Self {
            remove_all: RemoveAllAnalysesButtonModel::from_analyses(analyses),
            remove_succeed: RemoveAnalysesSucceedButtonModel::from_analyses(analyses),
        }
    }
}

/// Empty state descriptor matching `NoAnalysis`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoAnalysisModel {
    pub message: String,
}

impl Default for NoAnalysisModel {
    fn default() -> Self {
        Self {
            message: "No demo analysis in progress.".to_string(),
        }
    }
}

/// Structured error block rendered inside `AnalysisLogs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisErrorDetails {
    pub error_code_label: Option<String>,
    pub docs_url: Option<String>,
    pub issue_url: String,
    pub conditional_report_note: bool,
}

/// View model matching `AnalysisLogs` (`ui/analyses/analysis-logs.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisLogsModel {
    pub logs: Vec<String>,
    pub error: Option<AnalysisErrorDetails>,
    pub raw_output: Option<String>,
}

/// Generates cumulative status log lines matching `useGenerateLogs`.
pub fn generate_analysis_logs(status: AnalysisStatus) -> Vec<String> {
    let mut logs = vec!["Pending analysis\u{2026}".to_string()];
    let analyzing = "Analyzing demo\u{2026}".to_string();
    let analyze_error = "An error occurred while analyzing the demo.".to_string();
    let analyze_success = "Analysis succeed.".to_string();
    let inserting = "Inserting match\u{2026}".to_string();

    match status {
        AnalysisStatus::Pending => logs,
        AnalysisStatus::Analyzing => {
            logs.push(analyzing);
            logs
        }
        AnalysisStatus::AnalyzeError => {
            logs.push(analyzing);
            logs.push(analyze_error);
            logs
        }
        AnalysisStatus::AnalyzeSuccess => {
            logs.push(analyzing);
            logs.push(analyze_success);
            logs
        }
        AnalysisStatus::Inserting => {
            logs.push(analyzing);
            logs.push(analyze_success);
            logs.push(inserting);
            logs
        }
        AnalysisStatus::InsertSuccess => {
            logs.push(analyzing);
            logs.push(analyze_success);
            logs.push(inserting);
            logs.push("Match inserted into the database.".to_string());
            logs
        }
        AnalysisStatus::InsertError => {
            logs.push(analyzing);
            logs.push(analyze_success);
            logs.push(inserting);
            logs.push("An error occurred while inserting the match into the database.".to_string());
            logs
        }
    }
}

/// Builds `AnalysisLogsModel` for the currently selected analysis (returns `None` if none selected).
pub fn build_analysis_logs_model(selected: Option<&Analysis>) -> Option<AnalysisLogsModel> {
    let analysis = selected?;
    let logs = generate_analysis_logs(analysis.status);
    let error = if is_analysis_error_status(analysis.status) {
        if is_error_code(analysis.error_code) {
            let label = analysis
                .error_code
                .map(|c| c.analysis_error_label().to_string());
            Some(AnalysisErrorDetails {
                error_code_label: label,
                docs_url: Some(ANALYSIS_ERRORS_DOCS_URL.to_string()),
                issue_url: GITHUB_BUG_REPORT_URL.to_string(),
                conditional_report_note: true,
            })
        } else {
            Some(AnalysisErrorDetails {
                error_code_label: None,
                docs_url: None,
                issue_url: GITHUB_BUG_REPORT_URL.to_string(),
                conditional_report_note: false,
            })
        }
    } else {
        None
    };

    let raw_output = if analysis.output.is_empty() {
        None
    } else {
        Some(analysis.output.clone())
    };

    Some(AnalysisLogsModel {
        logs,
        error,
        raw_output,
    })
}

/// Column identifiers matching `useAnalysesColumns`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisColumnId {
    Source,
    Status,
    DemoPath,
    Map,
    DateAdded,
}

impl AnalysisColumnId {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Status => "status",
            Self::DemoPath => "demo-path",
            Self::Map => "map",
            Self::DateAdded => "date-added",
        }
    }
}

/// Returns the 5 column descriptors matching `use-analyses-columns.ts`.
pub fn analyses_columns() -> Vec<ColumnDescriptor> {
    vec![
        ColumnDescriptor {
            allow_resize: false,
            allow_sort: false,
            cell_kind: Some("source".to_string()),
            ..ColumnDescriptor::default_column("source", "source", "Source", "Source", 75.0)
        },
        ColumnDescriptor {
            max_width: Some(250.0),
            cell_kind: Some("status".to_string()),
            ..ColumnDescriptor::default_column("status", "status", "Status", "Status", 150.0)
        },
        ColumnDescriptor {
            max_width: Some(1000.0),
            ..ColumnDescriptor::default_column(
                "demo-path",
                "demoPath",
                "Demo path",
                "Demo path",
                700.0,
            )
        },
        ColumnDescriptor {
            max_width: Some(200.0),
            ..ColumnDescriptor::default_column("map", "mapName", "Map", "Map", 140.0)
        },
        ColumnDescriptor {
            max_width: Some(250.0),
            ..ColumnDescriptor::default_column(
                "date-added",
                "addedAt",
                "Date added",
                "Date added",
                200.0,
            )
        },
    ]
}

/// Formats an analysis row's `addedAt` cell matching `useAnalysesColumns`.
pub fn format_analysis_added_at(added_at: &str) -> String {
    format_date_utc(added_at)
}

/// Sorts analyses rows by column ID and direction.
pub fn sort_analyses(rows: &mut [Analysis], sorted: &SortedColumn) {
    let dir = sorted.direction;
    rows.sort_by(|a, b| {
        let ord = match sorted.id.as_str() {
            "status" => analysis_status_cell_label(a.status).cmp(analysis_status_cell_label(b.status)),
            "demo-path" => a.demo_path.cmp(&b.demo_path),
            "map" => a.map_name.cmp(&b.map_name),
            "date-added" => return compare_date_strings(Some(&a.added_at), Some(&b.added_at), dir),
            _ => Ordering::Equal,
        };
        match dir {
            SortDirection::Asc => ord,
            SortDirection::Desc => ord.reverse(),
        }
    });
}

/// Row ID getter matching `getRowId(analysis)` in `analyses-table.tsx`.
pub fn analysis_row_id(analysis: &Analysis) -> &str {
    &analysis.demo_path
}

/// Context menu item descriptors for `analyses-context-menu.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeeMatchItemModel {
    pub label: String,
    pub is_disabled: bool,
    pub checksum: Option<String>,
}

impl SeeMatchItemModel {
    pub fn from_selected(selected: Option<&Analysis>) -> Self {
        let is_disabled = selected
            .map(|a| a.status != AnalysisStatus::InsertSuccess)
            .unwrap_or(true);
        Self {
            label: "See match".to_string(),
            is_disabled,
            checksum: selected.map(|a| a.demo_checksum.clone()),
        }
    }

    pub fn activate(&self) -> Option<NavigationTarget> {
        if self.is_disabled {
            return None;
        }
        self.checksum
            .clone()
            .map(|checksum| NavigationTarget::Match { checksum })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeeDemoItemModel {
    pub label: String,
    pub is_disabled: bool,
    pub demo_path: Option<String>,
}

impl SeeDemoItemModel {
    pub fn from_selected(selected: Option<&Analysis>) -> Self {
        Self {
            label: "See demo".to_string(),
            is_disabled: selected.is_none(),
            demo_path: selected.map(|a| a.demo_path.clone()),
        }
    }

    pub fn activate(&self) -> Option<NavigationTarget> {
        if self.is_disabled {
            return None;
        }
        self.demo_path
            .clone()
            .map(|demo_path| NavigationTarget::Demo { demo_path })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoveDemoFromAnalysesItemModel {
    pub label: String,
    pub checksum: Option<String>,
}

impl RemoveDemoFromAnalysesItemModel {
    pub fn from_selected(selected: Option<&Analysis>) -> Self {
        Self {
            label: "Remove".to_string(),
            checksum: selected.map(|a| a.demo_checksum.clone()),
        }
    }

    pub fn build_remove_message(&self) -> Option<RendererClientMessage> {
        self.checksum
            .clone()
            .map(|checksum| RendererClientMessage::RemoveDemosFromAnalyses(vec![checksum]))
    }
}

/// Full context menu view model matching `AnalysesContextMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysesContextMenuModel {
    pub see_match: SeeMatchItemModel,
    pub see_demo: SeeDemoItemModel,
    pub reveal_file_path: String,
    pub remove_demo: RemoveDemoFromAnalysesItemModel,
}

impl AnalysesContextMenuModel {
    pub fn from_selected(selected: Option<&Analysis>) -> Option<Self> {
        let analysis = selected?;
        Some(Self {
            see_match: SeeMatchItemModel::from_selected(Some(analysis)),
            see_demo: SeeDemoItemModel::from_selected(Some(analysis)),
            reveal_file_path: analysis.demo_path.clone(),
            remove_demo: RemoveDemoFromAnalysesItemModel::from_selected(Some(analysis)),
        })
    }
}

/// Table view model matching `AnalysesTable`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AnalysesTableModel {
    Empty(NoAnalysisModel),
    Ready {
        persist_scroll_key: TableName,
        row_selection: String,
        action_bar: AnalysesActionBarModel,
        columns: Vec<ColumnDescriptor>,
        rows: Vec<Analysis>,
        selected_row_ids: Vec<String>,
    },
}

/// Top-level composite view model matching `Analyses` (`ui/analyses/analyses.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysesViewModel {
    pub table: AnalysesTableModel,
    pub logs: Option<AnalysisLogsModel>,
}

/// Builds the full `AnalysesViewModel` from slice state.
pub fn build_analyses_view_model(state: &AnalysesState) -> AnalysesViewModel {
    let selected = select_selected_analysis(state);
    let table = if state.analyses.is_empty() {
        AnalysesTableModel::Empty(NoAnalysisModel::default())
    } else {
        let selected_row_ids = selected
            .map(|a| vec![analysis_row_id(a).to_string()])
            .unwrap_or_default();
        AnalysesTableModel::Ready {
            persist_scroll_key: TableName::Analyses,
            row_selection: "single".to_string(),
            action_bar: AnalysesActionBarModel::from_analyses(&state.analyses),
            columns: analyses_columns(),
            rows: state.analyses.clone(),
            selected_row_ids,
        }
    };

    AnalysesViewModel {
        table,
        logs: build_analysis_logs_model(selected),
    }
}
