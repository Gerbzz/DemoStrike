// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-comment-widget.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demo-status-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-columns-visibility.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table-status-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/demos-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/export-demos-items.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/loading-demos-message.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/no-demos.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/rename-demo-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/selected-demo-count.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/tags-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/update-demos-type-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/use-demos-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/demos/table/use-demos-table.ts

//! Demos table context, provider routing, column definitions, cell view models,
//! context menu descriptors, dialogs, and status bar helpers.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::demos_state::DemosAction;
use super::types::{
    AnalysisStatus, Demo, DemoSource, DemoType, Folder, LoadDemosProgress, LoadDemosStep,
    Part2Error, SortDirection, SortedColumn, Status, compare_date_strings, format_date_utc,
    format_optional_date, last_item, round_number, seconds_to_formatted_minutes_short,
};

/// Persist key matching `TableName.Demos`.
pub const DEMOS_TABLE_PERSIST_KEY: &str = "demos";

/// Exact fuzzy search column IDs from `demos-table-provider.tsx`.
pub const DEMOS_FUZZY_SEARCH_COLUMN_IDS: &[&str] = &[
    "checksum",
    "name",
    "mapName",
    "serverName",
    "clientName",
    "source",
];

/// Default sort configuration from `demos-table-provider.tsx`.
pub fn default_demos_sorted_column() -> SortedColumn {
    SortedColumn {
        id: "date".to_string(),
        direction: SortDirection::Desc,
    }
}

/// WebSocket message constant matching `RendererClientMessageName.UpdateDemosType`.
pub const UPDATE_DEMOS_TYPE_MESSAGE: &str = "update-demos-type";

/// Row ID accessor matching `getRowId` in `demos-table-provider.tsx`.
pub fn demo_row_id(demo: &Demo) -> &str {
    &demo.file_path
}

/// Lightweight pure-Rust table context model matching `DemosTableContext` (`TableInstance<Demo>`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTableInstance {
    pub ready: bool,
    pub rows: Vec<Demo>,
    pub selected_row_ids: Vec<String>,
    pub fuzzy_search_text: String,
    pub sorted_column: SortedColumn,
    pub persist_state_key: String,
    pub persist_scroll_key: String,
}

impl DemosTableInstance {
    pub fn new(rows: Vec<Demo>, selected_row_ids: Vec<String>, fuzzy_search_text: String) -> Self {
        Self {
            ready: true,
            rows,
            selected_row_ids,
            fuzzy_search_text,
            sorted_column: default_demos_sorted_column(),
            persist_state_key: DEMOS_TABLE_PERSIST_KEY.to_string(),
            persist_scroll_key: DEMOS_TABLE_PERSIST_KEY.to_string(),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }

    pub fn get_row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn get_row_ids(&self) -> Vec<String> {
        self.rows.iter().map(|d| d.file_path.clone()).collect()
    }

    pub fn get_selected_row_ids(&self) -> Vec<String> {
        self.selected_row_ids.clone()
    }

    pub fn get_selected_row_count(&self) -> usize {
        self.selected_row_ids.len()
    }

    pub fn get_selected_rows(&self) -> Vec<&Demo> {
        self.rows
            .iter()
            .filter(|d| self.selected_row_ids.contains(&d.file_path))
            .collect()
    }

    pub fn set_fuzzy_search_text(&mut self, text: impl Into<String>) {
        self.fuzzy_search_text = text.into();
    }

    pub fn selection_changed_action(&self) -> DemosAction {
        DemosAction::SelectionChanged {
            demos_path: self.selected_row_ids.clone(),
        }
    }
}

/// Mirrors `useDemosTable`, returning `Err(Part2Error::MissingDemosTableContext)` outside provider.
pub fn require_demos_table(
    table: Option<&DemosTableInstance>,
) -> Result<&DemosTableInstance, Part2Error> {
    table.ok_or(Part2Error::MissingDemosTableContext)
}

/// Text alignment for table columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColumnTextAlign {
    Left,
    Right,
}

/// Cell renderer identifier for `useDemosColumns`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemoColumnCellKind {
    Default,
    Comment,
    Tags,
    Status,
    Source,
}

/// Column definition descriptor matching `Column<Demo>` from `use-demos-columns.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoColumnDef {
    pub id: &'static str,
    pub accessor: &'static str,
    pub header_text: &'static str,
    pub header_tooltip: &'static str,
    pub visibility_text: Option<&'static str>,
    pub cell: DemoColumnCellKind,
    pub width: u32,
    pub max_width: Option<u32>,
    pub allow_resize: bool,
    pub allow_move: bool,
    pub allow_sort: bool,
    pub show_tooltip: bool,
    pub text_align: ColumnTextAlign,
}

/// Exact analysis status sort rank from `use-demos-columns.ts`.
pub const ANALYSIS_STATUS_SORT_ORDER: &[Option<AnalysisStatus>] = &[
    None,
    Some(AnalysisStatus::Pending),
    Some(AnalysisStatus::Analyzing),
    Some(AnalysisStatus::AnalyzeSuccess),
    Some(AnalysisStatus::AnalyzeError),
    Some(AnalysisStatus::Inserting),
    Some(AnalysisStatus::InsertSuccess),
    Some(AnalysisStatus::InsertError),
];

/// Returns the sort index for a demo's analysis status.
pub fn analysis_status_sort_index(status: Option<AnalysisStatus>) -> usize {
    ANALYSIS_STATUS_SORT_ORDER
        .iter()
        .position(|s| *s == status)
        .unwrap_or(0)
}

/// Compares two demos using the `status` column's custom sort comparator.
pub fn compare_demos_by_status<F>(
    demo_a: &Demo,
    demo_b: &Demo,
    direction: SortDirection,
    get_status: F,
) -> Ordering
where
    F: Fn(&str) -> Option<AnalysisStatus>,
{
    let idx_a = analysis_status_sort_index(get_status(&demo_a.checksum));
    let idx_b = analysis_status_sort_index(get_status(&demo_b.checksum));
    match direction {
        SortDirection::Asc => idx_a.cmp(&idx_b),
        SortDirection::Desc => idx_b.cmp(&idx_a),
    }
}

/// Compares two demos by `date` or `analyzeDate` column.
pub fn compare_demos_by_date(
    date_a: Option<&str>,
    date_b: Option<&str>,
    direction: SortDirection,
) -> Ordering {
    let ord = compare_date_strings(date_a, date_b);
    match direction {
        SortDirection::Asc => ord,
        SortDirection::Desc => ord.reverse(),
    }
}

/// Formats a demo cell value for columns that define custom formatters in `use-demos-columns.ts`.
pub fn format_demo_column_value(column_id: &str, demo: &Demo) -> String {
    match column_id {
        "date" => format_date_utc(&demo.date),
        "duration" => seconds_to_formatted_minutes_short(demo.duration),
        "tickrate" => format!("{}", round_number(demo.tickrate, None)),
        "frameRate" => format!("{}", round_number(demo.frame_rate, None)),
        "analyzeDate" => format_optional_date(demo.analyze_date.as_deref()),
        "name" => demo.name.clone(),
        "path" => demo.file_path.clone(),
        "map" => demo.map_name.clone(),
        "server-name" => demo.server_name.clone(),
        "client-name" => demo.client_name.clone(),
        "tickCount" => demo.tick_count.to_string(),
        "game" => demo.game.as_str().to_string(),
        "type" => match demo.demo_type {
            DemoType::POV => "POV".to_string(),
            DemoType::GOTV => "GOTV".to_string(),
        },
        _ => String::new(),
    }
}

/// Returns all 17 demo table column definitions in exact upstream order.
pub fn demos_columns() -> Vec<DemoColumnDef> {
    vec![
        DemoColumnDef {
            id: "comment",
            accessor: "comment",
            header_text: "",
            header_tooltip: "Comment",
            visibility_text: Some("Comment"),
            cell: DemoColumnCellKind::Comment,
            width: 20,
            max_width: None,
            allow_resize: false,
            allow_move: false,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "tags",
            accessor: "tagIds",
            header_text: "",
            header_tooltip: "Tags",
            visibility_text: Some("Tags"),
            cell: DemoColumnCellKind::Tags,
            width: 20,
            max_width: None,
            allow_resize: false,
            allow_move: false,
            allow_sort: false,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "status",
            accessor: "filePath",
            header_text: "",
            header_tooltip: "Status",
            visibility_text: Some("Status"),
            cell: DemoColumnCellKind::Status,
            width: 30,
            max_width: None,
            allow_resize: false,
            allow_move: false,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "game",
            accessor: "game",
            header_text: "Game",
            header_tooltip: "Game",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 50,
            max_width: Some(100),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "source",
            accessor: "source",
            header_text: "Source",
            header_tooltip: "Source",
            visibility_text: None,
            cell: DemoColumnCellKind::Source,
            width: 75,
            max_width: None,
            allow_resize: false,
            allow_move: true,
            allow_sort: false,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "type",
            accessor: "type",
            header_text: "Type",
            header_tooltip: "Type",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 60,
            max_width: Some(120),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "map",
            accessor: "mapName",
            header_text: "Map",
            header_tooltip: "Map",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 120,
            max_width: Some(200),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "name",
            accessor: "name",
            header_text: "Name",
            header_tooltip: "Name",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 400,
            max_width: Some(700),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: true,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "path",
            accessor: "filePath",
            header_text: "Path",
            header_tooltip: "Path",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 200,
            max_width: Some(1200),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: true,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "date",
            accessor: "date",
            header_text: "Date",
            header_tooltip: "Date",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 150,
            max_width: Some(200),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "duration",
            accessor: "duration",
            header_text: "Duration",
            header_tooltip: "Duration",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 90,
            max_width: Some(140),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "tickCount",
            accessor: "tickCount",
            header_text: "Ticks",
            header_tooltip: "Ticks",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 80,
            max_width: Some(120),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Right,
        },
        DemoColumnDef {
            id: "tickrate",
            accessor: "tickrate",
            header_text: "Tickrate",
            header_tooltip: "Tickrate",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 50,
            max_width: Some(100),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Right,
        },
        DemoColumnDef {
            id: "frameRate",
            accessor: "frameRate",
            header_text: "Frame rate",
            header_tooltip: "Frame rate",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 50,
            max_width: Some(100),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Right,
        },
        DemoColumnDef {
            id: "server-name",
            accessor: "serverName",
            header_text: "Server name",
            header_tooltip: "Server name",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 250,
            max_width: Some(500),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "client-name",
            accessor: "clientName",
            header_text: "Client name",
            header_tooltip: "Client name",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 200,
            max_width: None,
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
        DemoColumnDef {
            id: "analyzeDate",
            accessor: "analyzeDate",
            header_text: "Analyze date",
            header_tooltip: "Analyze date",
            visibility_text: None,
            cell: DemoColumnCellKind::Default,
            width: 180,
            max_width: Some(250),
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            show_tooltip: false,
            text_align: ColumnTextAlign::Left,
        },
    ]
}

/// Icon descriptor for `DemoStatusCell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemoStatusIcon {
    ClockBlue,
    WarningRed,
    CheckGreen,
    Spinner { size: u32 },
    TimesOrange,
}

/// View model for `DemoStatusCell`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoStatusCellViewModel {
    pub tooltip: &'static str,
    pub icon: DemoStatusIcon,
}

/// Mirrors `getAnalysisStatusTooltipText` in `demo-status-cell.tsx`.
pub const fn analysis_status_tooltip_text(status: Option<AnalysisStatus>) -> &'static str {
    match status {
        Some(AnalysisStatus::Pending) => "Pending analysis…",
        Some(AnalysisStatus::Analyzing) => "Analyzing…",
        Some(AnalysisStatus::AnalyzeError) => "Analyze error",
        Some(AnalysisStatus::InsertError) => "Insertion error",
        Some(AnalysisStatus::AnalyzeSuccess) | Some(AnalysisStatus::Inserting) => {
            "Inserting into database…"
        }
        Some(AnalysisStatus::InsertSuccess) => "In database",
        None => "Not in database",
    }
}

/// Builds `DemoStatusCell` view model for a given analysis status.
pub const fn build_demo_status_cell(status: Option<AnalysisStatus>) -> DemoStatusCellViewModel {
    let icon = match status {
        Some(AnalysisStatus::Pending) => DemoStatusIcon::ClockBlue,
        Some(AnalysisStatus::AnalyzeError) | Some(AnalysisStatus::InsertError) => {
            DemoStatusIcon::WarningRed
        }
        Some(AnalysisStatus::InsertSuccess) => DemoStatusIcon::CheckGreen,
        Some(AnalysisStatus::Inserting)
        | Some(AnalysisStatus::Analyzing)
        | Some(AnalysisStatus::AnalyzeSuccess) => DemoStatusIcon::Spinner { size: 18 },
        None => DemoStatusIcon::TimesOrange,
    };
    DemoStatusCellViewModel {
        tooltip: analysis_status_tooltip_text(status),
        icon,
    }
}

/// Comment update payload mirroring `DemoCommentWidget`'s `onBlur`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoCommentUpdate {
    pub checksum: String,
    pub comment: String,
}

/// View model for `DemoCommentWidget`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoCommentWidgetViewModel {
    pub key: String,
    pub checksum: String,
    pub comment: String,
}

/// Builds `DemoCommentWidget` view model (returns `None` when `demos` is empty).
pub fn build_demo_comment_widget(demos: &[&Demo]) -> Option<DemoCommentWidgetViewModel> {
    let demo = demos.first()?;
    Some(DemoCommentWidgetViewModel {
        key: format!("comment-{}", demo.checksum),
        checksum: demo.checksum.clone(),
        comment: demo.comment.clone(),
    })
}

/// Returns `Some(DemoCommentUpdate)` only if the comment actually changed.
pub fn build_demo_comment_update(demos: &[&Demo], new_comment: &str) -> Option<DemoCommentUpdate> {
    let demo = demos.first()?;
    if demo.comment == new_comment {
        return None;
    }
    Some(DemoCommentUpdate {
        checksum: demo.checksum.clone(),
        comment: new_comment.to_string(),
    })
}

/// Mirrors `isSeeMatchItemDisabled` inside `demo-context-menu.tsx`.
pub fn is_see_match_item_disabled(
    demos: &[&Demo],
    is_demo_in_database: impl Fn(&str) -> bool,
    is_demo_analysis_in_progress: impl Fn(&str) -> bool,
) -> bool {
    if demos.len() != 1 {
        return true;
    }
    let checksum = &demos[0].checksum;
    !is_demo_in_database(checksum) || is_demo_analysis_in_progress(checksum)
}

/// Item descriptor for `DemoContextMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DemoContextMenuItem {
    NavigateToDemo {
        demo_path: String,
        sibling_demo_paths: Vec<String>,
    },
    NavigateToMatch {
        checksum: String,
        is_disabled: bool,
    },
    Analyze {
        checksums: Vec<String>,
    },
    Comment {
        is_disabled: bool,
    },
    Tags,
    Rename,
    ChangeSource {
        checksums: Vec<String>,
        initial_source: Option<DemoSource>,
    },
    UpdateType(UpdateDemosTypeItemViewModel),
    Export(ExportDemosItemViewModel),
    Copy {
        share_codes: Vec<String>,
        checksums: Vec<String>,
        filepaths: Vec<String>,
    },
    RevealFileInExplorer {
        file_path: String,
    },
    Delete,
    Separator,
}

/// Builds `DemoContextMenu` item list (returns `None` when `demos` is empty).
pub fn build_demo_context_menu(
    demos: &[&Demo],
    sibling_demo_paths: Vec<String>,
    is_demo_in_database: impl Fn(&str) -> bool,
    is_demo_analysis_in_progress: impl Fn(&str) -> bool,
) -> Option<Vec<DemoContextMenuItem>> {
    let selected = last_item(demos)?;
    let checksums: Vec<String> = demos.iter().map(|d| d.checksum.clone()).collect();
    let filepaths: Vec<String> = demos.iter().map(|d| d.file_path.clone()).collect();
    let share_codes: Vec<String> = demos.iter().map(|d| d.share_code.clone()).collect();
    let see_match_disabled =
        is_see_match_item_disabled(demos, is_demo_in_database, is_demo_analysis_in_progress);
    let initial_source = if demos.len() == 1 {
        Some(demos[0].source)
    } else {
        None
    };

    let mut items = vec![
        DemoContextMenuItem::NavigateToDemo {
            demo_path: selected.file_path.clone(),
            sibling_demo_paths,
        },
        DemoContextMenuItem::NavigateToMatch {
            checksum: selected.checksum.clone(),
            is_disabled: see_match_disabled,
        },
        DemoContextMenuItem::Analyze {
            checksums: checksums.clone(),
        },
        DemoContextMenuItem::Separator,
        DemoContextMenuItem::Comment {
            is_disabled: demos.len() != 1,
        },
        DemoContextMenuItem::Tags,
        DemoContextMenuItem::Rename,
        DemoContextMenuItem::ChangeSource {
            checksums: checksums.clone(),
            initial_source,
        },
        DemoContextMenuItem::UpdateType(build_update_demos_type_item(checksums.clone())),
        DemoContextMenuItem::Separator,
    ];

    if let Some(export_item) = build_export_demos_item(&filepaths) {
        items.push(DemoContextMenuItem::Export(export_item));
    }

    items.extend([
        DemoContextMenuItem::Separator,
        DemoContextMenuItem::Copy {
            share_codes,
            checksums,
            filepaths,
        },
        DemoContextMenuItem::Separator,
        DemoContextMenuItem::RevealFileInExplorer {
            file_path: selected.file_path.clone(),
        },
        DemoContextMenuItem::Separator,
        DemoContextMenuItem::Delete,
    ]);

    Some(items)
}

/// View model for `ExportDemosItem` (`export-demos-items.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDemosItemViewModel {
    pub label: &'static str,
    pub demo_paths: Vec<String>,
}

/// Builds `ExportDemosItem` (returns `None` when `filepaths` is empty).
pub fn build_export_demos_item(filepaths: &[String]) -> Option<ExportDemosItemViewModel> {
    if filepaths.is_empty() {
        return None;
    }
    Some(ExportDemosItemViewModel {
        label: "Export",
        demo_paths: filepaths.to_vec(),
    })
}

/// View model for `UpdateDemosTypeItem` (`update-demos-type-item.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemosTypeItemViewModel {
    pub label: &'static str,
    pub checksums: Vec<String>,
    pub options: Vec<DemoType>,
}

/// Request descriptor produced when clicking GOTV or POV in `UpdateDemosTypeItem`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDemosTypeRequest {
    pub message_name: &'static str,
    pub checksums: Vec<String>,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub on_success_action: DemosAction,
    pub on_error_toast_id: &'static str,
    pub on_error_toast_message: &'static str,
}

/// Builds `UpdateDemosTypeItem`.
pub fn build_update_demos_type_item(checksums: Vec<String>) -> UpdateDemosTypeItemViewModel {
    UpdateDemosTypeItemViewModel {
        label: "Change type",
        checksums,
        options: vec![DemoType::GOTV, DemoType::POV],
    }
}

/// Builds the IPC request descriptor and follow-up Redux action for updating demo types.
pub fn build_update_demos_type_request(
    checksums: Vec<String>,
    demo_type: DemoType,
) -> UpdateDemosTypeRequest {
    UpdateDemosTypeRequest {
        message_name: UPDATE_DEMOS_TYPE_MESSAGE,
        on_success_action: DemosAction::TypeUpdated {
            checksums: checksums.clone(),
            demo_type,
        },
        checksums,
        demo_type,
        on_error_toast_id: "update-demos-type-error",
        on_error_toast_message: "An error occurred",
    }
}

/// View model for `DemosColumnsVisibility`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosColumnsVisibilityViewModel {
    pub is_disabled: bool,
}

/// Builds `DemosColumnsVisibility`.
pub fn build_demos_columns_visibility(demos_loaded: bool) -> DemosColumnsVisibilityViewModel {
    DemosColumnsVisibilityViewModel {
        is_disabled: !demos_loaded,
    }
}

/// Formats `DemosCount` plural text (`1 demo` vs `N demos`).
pub fn format_demos_count(row_count: usize) -> String {
    if row_count == 1 {
        "1 demo".to_string()
    } else {
        format!("{row_count} demos")
    }
}

/// Formats `SelectedDemoCount` plural text (`1 demo selected` vs `N demos selected`).
pub fn format_selected_demo_count(selected_count: usize) -> String {
    if selected_count == 1 {
        "1 demo selected".to_string()
    } else {
        format!("{selected_count} demos selected")
    }
}

/// View model for `DemosTableStatusBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTableStatusBarViewModel {
    pub demos_count_text: String,
    pub selected_count_text: String,
}

/// Builds `DemosTableStatusBar`.
pub fn build_demos_table_status_bar(table: &DemosTableInstance) -> DemosTableStatusBarViewModel {
    DemosTableStatusBarViewModel {
        demos_count_text: format_demos_count(table.get_row_count()),
        selected_count_text: format_selected_demo_count(table.get_selected_row_count()),
    }
}

/// Formats `LoadingDemosMessage` text from `LoadDemosProgress`.
pub fn format_loading_demos_message(progress: LoadDemosProgress) -> String {
    if progress.step == LoadDemosStep::ScanningArchives && progress.total > 0 {
        return format!(
            "Scanning archive {} of {}…",
            progress.current, progress.total
        );
    }
    if progress.step == LoadDemosStep::ExtractingArchives && progress.total > 0 {
        return format!(
            "Extracting demo {} of {} from archives…",
            progress.current, progress.total
        );
    }
    if progress.current == 0 || progress.total == 0 {
        return "Loading demos…".to_string();
    }
    format!("Loading {} of {} demos…", progress.current, progress.total)
}

/// Formats `NoDemos` message based on whether filters or fuzzy search are active.
pub fn format_no_demos_message(has_active_filter: bool, fuzzy_search_text: &str) -> &'static str {
    if has_active_filter || !fuzzy_search_text.is_empty() {
        "No demos found with current filters."
    } else {
        "No demos found in the current folder."
    }
}

/// Props descriptor for `RenameDemoDialog` (`rename-demo-dialog.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameDemoDialogViewModel {
    pub checksum: String,
    pub current_name: String,
}

/// Builds `RenameDemoDialog` props (returns `None` when `demos` is empty).
pub fn build_rename_demo_dialog(demos: &[&Demo]) -> Option<RenameDemoDialogViewModel> {
    let demo = demos.first()?;
    Some(RenameDemoDialogViewModel {
        checksum: demo.checksum.clone(),
        current_name: demo.name.clone(),
    })
}

/// Props descriptor for `DemosTagsDialog` (`tags-dialog.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTagsDialogViewModel {
    pub checksums: Vec<String>,
    pub default_tag_ids: Vec<String>,
}

/// Builds `DemosTagsDialog` props, concatenating checksums and tag IDs across selected demos.
pub fn build_demos_tags_dialog(demos: &[&Demo]) -> DemosTagsDialogViewModel {
    let mut checksums = Vec::with_capacity(demos.len());
    let mut default_tag_ids = Vec::new();
    for demo in demos {
        checksums.push(demo.checksum.clone());
        default_tag_ids.extend(demo.tag_ids.iter().cloned());
    }
    DemosTagsDialogViewModel {
        checksums,
        default_tag_ids,
    }
}

/// Render branch for `DemosTable` (`demos-table.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum DemosTableViewState {
    Loading { message: String },
    NoFolders { message: &'static str, show_add_folder_button: bool },
    Error { message: &'static str },
    Empty { message: &'static str },
    Table { row_count: usize },
}

/// Evaluates which UI branch `DemosTable` should render.
pub fn build_demos_table_view(
    status: Status,
    progress: LoadDemosProgress,
    table: &DemosTableInstance,
    folders: &[Folder],
    has_active_filter: bool,
    fuzzy_search_text: &str,
) -> DemosTableViewState {
    if status == Status::Idle || status == Status::Loading || !table.is_ready() {
        return DemosTableViewState::Loading {
            message: format_loading_demos_message(progress),
        };
    }
    if folders.is_empty() {
        return DemosTableViewState::NoFolders {
            message: "No folders found.",
            show_add_folder_button: true,
        };
    }
    if status == Status::Error {
        return DemosTableViewState::Error {
            message: "An error occurred.",
        };
    }
    if table.get_row_count() == 0 {
        return DemosTableViewState::Empty {
            message: format_no_demos_message(has_active_filter, fuzzy_search_text),
        };
    }
    DemosTableViewState::Table {
        row_count: table.get_row_count(),
    }
}

/// Keyboard action resolved by `DemosTableProvider.onKeyDown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemosTableKeyAction {
    OpenDeleteDialog,
    OpenRenameDialog,
    OpenTagsDialog,
    ForwardToCommentWidget,
}

/// Mirrors `onKeyDown` in `demos-table-provider.tsx` (`Enter` on macOS, `F2` otherwise for rename).
pub fn resolve_demos_table_key_action(key: &str, is_mac: bool) -> DemosTableKeyAction {
    let rename_key = if is_mac { "Enter" } else { "F2" };
    if key == "Backspace" {
        DemosTableKeyAction::OpenDeleteDialog
    } else if key == rename_key {
        DemosTableKeyAction::OpenRenameDialog
    } else if key == "t" {
        DemosTableKeyAction::OpenTagsDialog
    } else {
        DemosTableKeyAction::ForwardToCommentWidget
    }
}

/// Navigation target resolved by `DemosTableProvider.handleNavigateToDemo`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemoOpenTarget {
    Match { checksum: String },
    Demo {
        file_path: String,
        sibling_demo_paths: Vec<String>,
    },
}

/// Mirrors `handleNavigateToDemo` in `demos-table-provider.tsx`.
pub fn resolve_demo_open_target(
    demo: &Demo,
    redirect_demo_to_match: bool,
    is_demo_in_database: bool,
    sibling_demo_paths: Vec<String>,
) -> DemoOpenTarget {
    if redirect_demo_to_match && is_demo_in_database {
        DemoOpenTarget::Match {
            checksum: demo.checksum.clone(),
        }
    } else {
        DemoOpenTarget::Demo {
            file_path: demo.file_path.clone(),
            sibling_demo_paths,
        }
    }
}

/// Returns whether `DemosTableProvider`'s mount effect should trigger `fetchDemos()`.
pub const fn should_fetch_demos_on_mount(status: Status) -> bool {
    matches!(status, Status::Idle)
}
