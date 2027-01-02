// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/build-rows.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/column-visibility.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/columns-visibility-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/comment-widget.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/date-sort-function.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/get-table-row-height.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/kill-death-diff-sort-function.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/nullable-number-sort-function.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-legend.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-rectangle.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar-separator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/status-bar/table-status-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/table-types.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/use-table-comment-widget-visibility.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/table/use-table.ts
//! Complete headless table engine: column metadata, sorting, fuzzy filtering,
//! selection state machine, virtualization windowing, visibility controls,
//! comment widget visibility state machine, and status bar models.

use std::cmp::Ordering;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::helpers::parse_date_epoch_ms;
use super::types::{ColumnState, Platform, RowSelection, SortDirection, TextAlign, UiComponentError};

pub const MIN_COLUMN_WIDTH: u32 = 20;
pub const DEFAULT_MAX_COLUMN_WIDTH: u32 = 400;
pub const DEFAULT_TABLE_ROW_HEIGHT: f64 = 32.0;
pub const DEFAULT_OVERSCAN: usize = 10;
pub const SHOW_COMMENT_KEY: &str = "C";

// --- table/get-table-row-height.ts ---

pub fn parse_table_row_height(css_value: &str) -> f64 {
    css_value
        .trim()
        .strip_suffix("px")
        .unwrap_or(css_value.trim())
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(DEFAULT_TABLE_ROW_HEIGHT)
}

// --- table/table-types.ts ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortedColumn {
    pub id: String,
    pub direction: Option<SortDirection>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CellValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
}

impl CellValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(n) => Some(*n as f64),
            Self::Float(f) => Some(*f),
            _ => None,
        }
    }

    pub fn as_display_string(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(b) => b.to_string(),
            Self::Int(n) => n.to_string(),
            Self::Float(f) => f.to_string(),
            Self::Text(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuiltinSortKind {
    Default,
    Date,
    KillDeathDiff,
    NullableNumber,
    OptionalNumberNullsLast,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnDef {
    pub id: String,
    pub accessor_key: String,
    pub width: u32,
    pub header_text: String,
    pub header_tooltip: String,
    pub visibility_text: Option<String>,
    pub visible: bool,
    pub show_tooltip: bool,
    pub allow_hiding: bool,
    pub allow_resize: bool,
    pub allow_move: bool,
    pub allow_sort: bool,
    pub text_align: TextAlign,
    pub no_padding: bool,
    pub max_width: Option<u32>,
    pub cell_kind: Option<String>,
    pub sort_kind: BuiltinSortKind,
}

impl ColumnDef {
    pub fn new(
        id: impl Into<String>,
        accessor_key: impl Into<String>,
        width: u32,
        header_text: impl Into<String>,
        header_tooltip: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            accessor_key: accessor_key.into(),
            width,
            header_text: header_text.into(),
            header_tooltip: header_tooltip.into(),
            visibility_text: None,
            visible: true,
            show_tooltip: false,
            allow_hiding: true,
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            text_align: TextAlign::Left,
            no_padding: false,
            max_width: None,
            cell_kind: None,
            sort_kind: BuiltinSortKind::Default,
        }
    }

    pub fn visibility_label(&self) -> &str {
        self.visibility_text.as_deref().unwrap_or(&self.header_text)
    }
}

/// Trait implemented by row types rendered in `TableState<T>` and `build_rows`.
pub trait TableRowData {
    fn row_id(&self) -> &str;
    fn field_value(&self, key: &str) -> CellValue;
    fn kill_death_diff(&self) -> Option<i32> {
        None
    }
}

// --- table/date-sort-function.ts ---

/// Empty or missing date strings are always sorted last regardless of `direction`.
pub fn compare_date_strings(a: &str, b: &str, direction: Option<SortDirection>) -> Ordering {
    let empty_a = a.is_empty();
    let empty_b = b.is_empty();
    match (empty_a, empty_b) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => {
            let ta = parse_date_epoch_ms(a).unwrap_or(i64::MIN);
            let tb = parse_date_epoch_ms(b).unwrap_or(i64::MIN);
            match direction {
                Some(SortDirection::Asc) => ta.cmp(&tb),
                _ => tb.cmp(&ta),
            }
        }
    }
}

// --- table/kill-death-diff-sort-function.ts ---

pub fn compare_kill_death_diff(
    kill_a: i32,
    death_a: i32,
    kill_b: i32,
    death_b: i32,
    direction: Option<SortDirection>,
) -> Ordering {
    let diff_a = kill_a - death_a;
    let diff_b = kill_b - death_b;
    match direction {
        Some(SortDirection::Asc) => diff_a.cmp(&diff_b),
        _ => diff_b.cmp(&diff_a),
    }
}

// --- table/nullable-number-sort-function.ts ---

/// `None` values are always placed last regardless of `direction`.
pub fn compare_nullable_f64(
    a: Option<f64>,
    b: Option<f64>,
    direction: Option<SortDirection>,
) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(va), Some(vb)) => match direction {
            Some(SortDirection::Asc) => va.total_cmp(&vb),
            _ => vb.total_cmp(&va),
        },
    }
}

pub fn compare_nullable_i32(
    a: Option<i32>,
    b: Option<i32>,
    direction: Option<SortDirection>,
) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(va), Some(vb)) => match direction {
            Some(SortDirection::Asc) => va.cmp(&vb),
            _ => vb.cmp(&va),
        },
    }
}

// --- table/build-rows.ts ---

fn compare_default_cell_values(a: &CellValue, b: &CellValue, is_asc: bool) -> Ordering {
    let ord = match (a, b) {
        (CellValue::Text(sa), CellValue::Text(sb)) => {
            sa.to_lowercase().cmp(&sb.to_lowercase())
        }
        (CellValue::Int(na), CellValue::Int(nb)) => na.cmp(nb),
        (CellValue::Float(fa), CellValue::Float(fb)) => fa.total_cmp(fb),
        (CellValue::Int(na), CellValue::Float(fb)) => (*na as f64).total_cmp(fb),
        (CellValue::Float(fa), CellValue::Int(nb)) => fa.total_cmp(&(*nb as f64)),
        (CellValue::Bool(ba), CellValue::Bool(bb)) => ba.cmp(bb),
        (CellValue::Null, CellValue::Null) => Ordering::Equal,
        (CellValue::Null, _) => Ordering::Less,
        (_, CellValue::Null) => Ordering::Greater,
        _ => a
            .as_display_string()
            .to_lowercase()
            .cmp(&b.as_display_string().to_lowercase()),
    };
    if is_asc { ord } else { ord.reverse() }
}

/// Computes `match-sorter` style `CONTAINS` ranking (higher is better; `0` means no match).
fn fuzzy_match_rank(candidate: &str, needle_lower: &str) -> u8 {
    let cand_lower = candidate.to_lowercase();
    if cand_lower == needle_lower {
        4 // EQUAL
    } else if cand_lower.starts_with(needle_lower) {
        3 // STARTS_WITH
    } else if cand_lower
        .split_whitespace()
        .any(|word| word.starts_with(needle_lower))
    {
        2 // WORD_STARTS_WITH
    } else if cand_lower.contains(needle_lower) {
        1 // CONTAINS
    } else {
        0 // NO_MATCH
    }
}

pub fn build_rows<T: TableRowData + Clone>(
    data: &[T],
    columns: &[ColumnDef],
    sorted_column: Option<&SortedColumn>,
    fuzzy_search_text: Option<&str>,
    fuzzy_search_column_ids: Option<&[String]>,
) -> Vec<T> {
    let mut rows: Vec<T> = data.to_vec();

    if let Some(sc) = sorted_column
        && let Some(direction) = sc.direction
        && let Some(col) = columns.iter().find(|c| c.id == sc.id)
    {
        let is_asc = direction == SortDirection::Asc;
        rows.sort_by(|row_a, row_b| match col.sort_kind {
            BuiltinSortKind::Date => {
                let a = row_a.field_value(&col.accessor_key).as_display_string();
                let b = row_b.field_value(&col.accessor_key).as_display_string();
                compare_date_strings(&a, &b, Some(direction))
            }
            BuiltinSortKind::KillDeathDiff => {
                let da = row_a.kill_death_diff().unwrap_or(0);
                let db = row_b.kill_death_diff().unwrap_or(0);
                compare_kill_death_diff(da, 0, db, 0, Some(direction))
            }
            BuiltinSortKind::NullableNumber | BuiltinSortKind::OptionalNumberNullsLast => {
                let va = row_a.field_value(&col.accessor_key).as_f64();
                let vb = row_b.field_value(&col.accessor_key).as_f64();
                compare_nullable_f64(va, vb, Some(direction))
            }
            BuiltinSortKind::Default => {
                let va = row_a.field_value(&col.accessor_key);
                let vb = row_b.field_value(&col.accessor_key);
                compare_default_cell_values(&va, &vb, is_asc)
            }
        });
    }

    let Some(search) = fuzzy_search_text else {
        return rows;
    };
    if search.is_empty() {
        return rows;
    }
    let Some(keys) = fuzzy_search_column_ids else {
        return rows;
    };
    if keys.is_empty() {
        return rows;
    }

    let needle = search.to_lowercase();
    let mut scored: Vec<(u8, usize, T)> = rows
        .into_iter()
        .enumerate()
        .filter_map(|(idx, row)| {
            let best_rank = keys
                .iter()
                .map(|key| {
                    let val = row.field_value(key).as_display_string();
                    fuzzy_match_rank(&val, &needle)
                })
                .max()
                .unwrap_or(0);
            if best_rank > 0 {
                Some((best_rank, idx, row))
            } else {
                None
            }
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, row)| row).collect()
}

// --- table/use-table.ts ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualItem {
    pub index: usize,
    pub start: f64,
    pub end: f64,
    pub size: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VirtualWindow {
    pub items: Vec<VirtualItem>,
    pub total_size: f64,
    pub padding_top: f64,
    pub padding_bottom: f64,
}

pub fn compute_virtual_window(
    row_count: usize,
    row_height: f64,
    scroll_offset: f64,
    viewport_height: f64,
    overscan: usize,
) -> VirtualWindow {
    let total_size = row_count as f64 * row_height;
    if row_count == 0 || row_height <= 0.0 {
        return VirtualWindow {
            items: Vec::new(),
            total_size: 0.0,
            padding_top: 0.0,
            padding_bottom: 0.0,
        };
    }

    let clamped_scroll = scroll_offset.max(0.0);
    let first_visible = (clamped_scroll / row_height).floor() as usize;
    let visible_count = (viewport_height.max(0.0) / row_height).ceil() as usize;
    let start_idx = first_visible.saturating_sub(overscan).min(row_count);
    let end_idx = (first_visible + visible_count + overscan).min(row_count);

    let items: Vec<VirtualItem> = (start_idx..end_idx)
        .map(|index| {
            let start = index as f64 * row_height;
            VirtualItem {
                index,
                start,
                end: start + row_height,
                size: row_height,
            }
        })
        .collect();

    let padding_top = items.first().map(|i| i.start).unwrap_or(0.0);
    let padding_bottom = items
        .last()
        .map(|i| (total_size - i.end).max(0.0))
        .unwrap_or(0.0);

    VirtualWindow {
        items,
        total_size,
        padding_top,
        padding_bottom,
    }
}

/// Complete Rust state machine mirroring `useTable` (`table/use-table.ts`).
#[derive(Debug, Clone)]
pub struct TableState<T: TableRowData + Clone> {
    data: Vec<T>,
    columns: Vec<ColumnDef>,
    row_selection: RowSelection,
    initial_sorted_column: Option<SortedColumn>,
    sorted_column: Option<SortedColumn>,
    column_order: Vec<String>,
    column_visibility: HashMap<String, bool>,
    columns_width: HashMap<String, u32>,
    selected_row_ids: Vec<String>,
    last_selected_row_index: usize,
    fuzzy_search_text: Option<String>,
    fuzzy_search_column_ids: Option<Vec<String>>,
    dragged_column_index: Option<usize>,
    drag_over_column_index: Option<usize>,
    is_ready: bool,
    scroll_offset: f64,
    fixed_columns_width: bool,
    cached_rows: Vec<T>,
}

impl<T: TableRowData + Clone> TableState<T> {
    pub fn new(
        data: Vec<T>,
        columns: Vec<ColumnDef>,
        row_selection: RowSelection,
        sorted_column: Option<SortedColumn>,
        fuzzy_search_column_ids: Option<Vec<String>>,
        fixed_columns_width: bool,
        has_persist_state_key: bool,
    ) -> Self {
        let column_order = columns.iter().map(|c| c.id.clone()).collect();
        let columns_width = columns.iter().map(|c| (c.id.clone(), c.width)).collect();
        let mut state = Self {
            data,
            columns,
            row_selection,
            initial_sorted_column: sorted_column.clone(),
            sorted_column,
            column_order,
            column_visibility: HashMap::new(),
            columns_width,
            selected_row_ids: Vec::new(),
            last_selected_row_index: 0,
            fuzzy_search_text: None,
            fuzzy_search_column_ids,
            dragged_column_index: None,
            drag_over_column_index: None,
            is_ready: !has_persist_state_key,
            scroll_offset: 0.0,
            fixed_columns_width,
            cached_rows: Vec::new(),
        };
        state.rebuild_rows();
        state
    }

    fn rebuild_rows(&mut self) {
        self.cached_rows = build_rows(
            &self.data,
            &self.columns,
            self.sorted_column.as_ref(),
            self.fuzzy_search_text.as_deref(),
            self.fuzzy_search_column_ids.as_deref(),
        );
    }

    pub fn is_ready(&self) -> bool {
        self.is_ready
    }

    pub fn set_data(&mut self, data: Vec<T>) {
        self.data = data;
        self.rebuild_rows();
    }

    pub fn get_data(&self) -> &[T] {
        &self.data
    }

    pub fn get_rows(&self) -> &[T] {
        &self.cached_rows
    }

    pub fn get_row_ids(&self) -> Vec<&str> {
        self.cached_rows.iter().map(TableRowData::row_id).collect()
    }

    pub fn get_row_count(&self) -> usize {
        self.cached_rows.len()
    }

    pub fn get_selected_row_ids(&self) -> &[String] {
        &self.selected_row_ids
    }

    pub fn get_selected_row_count(&self) -> usize {
        self.selected_row_ids.len()
    }

    pub fn get_selected_rows(&self) -> Vec<&T> {
        let mut selected = Vec::new();
        for id in &self.selected_row_ids {
            if let Some(row) = self.cached_rows.iter().find(|r| r.row_id() == id) {
                selected.push(row);
            }
        }
        selected
    }

    pub fn is_row_selected(&self, row_id: &str) -> bool {
        self.selected_row_ids.iter().any(|id| id == row_id)
    }

    pub fn is_selection_enabled(&self) -> bool {
        self.row_selection != RowSelection::None
    }

    pub fn get_ordered_columns(&self) -> Vec<&ColumnDef> {
        let mut remaining: Vec<&ColumnDef> = self.columns.iter().collect();
        if self.column_order.is_empty() {
            return remaining;
        }
        let mut ordered = Vec::with_capacity(remaining.len());
        for col_id in &self.column_order {
            if let Some(idx) = remaining.iter().position(|c| c.id == *col_id) {
                ordered.push(remaining.remove(idx));
            }
        }
        ordered.extend(remaining);
        ordered
    }

    pub fn get_hideable_columns(&self) -> Vec<&ColumnDef> {
        self.columns
            .iter()
            .filter(|c| c.allow_hiding && c.visible)
            .collect()
    }

    pub fn get_column_width(&self, column_id: &str) -> Option<u32> {
        self.columns_width.get(column_id).copied()
    }

    pub fn get_total_fixed_width(&self) -> Option<u32> {
        if self.fixed_columns_width {
            Some(self.columns.iter().map(|c| c.width).sum())
        } else {
            None
        }
    }

    pub fn get_column_sort_direction(&self, column_id: &str) -> Option<SortDirection> {
        let sc = self.sorted_column.as_ref()?;
        if sc.id == column_id {
            sc.direction
        } else {
            None
        }
    }

    pub fn is_column_visible(&self, column_id: &str) -> bool {
        if let Some(col) = self.columns.iter().find(|c| c.id == column_id)
            && !col.visible
        {
            return false;
        }
        self.column_visibility
            .get(column_id)
            .copied()
            .unwrap_or(true)
    }

    pub fn show_column(&mut self, column_id: &str) {
        self.column_visibility.insert(column_id.to_string(), true);
    }

    pub fn hide_column(&mut self, column_id: &str) {
        self.column_visibility.insert(column_id.to_string(), false);
    }

    pub fn select_row(&mut self, row_id: &str) {
        self.selected_row_ids = vec![row_id.to_string()];
    }

    pub fn deselect_all(&mut self) {
        self.selected_row_ids.clear();
    }

    pub fn select_all(&mut self) {
        if self.row_selection == RowSelection::Multiple {
            self.selected_row_ids = self
                .cached_rows
                .iter()
                .map(|r| r.row_id().to_string())
                .collect();
        }
    }

    pub fn set_fuzzy_search_text(&mut self, text: String) {
        self.fuzzy_search_text = Some(text);
        self.rebuild_rows();
    }

    pub fn set_scroll_offset(&mut self, offset: f64) {
        self.scroll_offset = offset.max(0.0);
    }

    pub fn scroll_offset(&self) -> f64 {
        self.scroll_offset
    }

    pub fn restore_scroll_offset(&mut self, raw: &str) -> bool {
        if let Ok(parsed) = raw.trim().parse::<i64>() {
            self.scroll_offset = (parsed.max(0)) as f64;
            true
        } else {
            false
        }
    }

    /// Cycles column sort: `None -> Asc -> Desc -> None` (switching column starts at `Asc`).
    pub fn toggle_column_sort(&mut self, column_id: &str) -> Option<SortDirection> {
        let next = match &self.sorted_column {
            None => SortedColumn {
                id: column_id.to_string(),
                direction: Some(SortDirection::Asc),
            },
            Some(current) if current.id == column_id => SortedColumn {
                id: column_id.to_string(),
                direction: match current.direction {
                    Some(SortDirection::Asc) => Some(SortDirection::Desc),
                    Some(SortDirection::Desc) => None,
                    None => Some(SortDirection::Asc),
                },
            },
            Some(_) => SortedColumn {
                id: column_id.to_string(),
                direction: Some(SortDirection::Asc),
            },
        };
        let dir = next.direction;
        self.sorted_column = Some(next);
        self.rebuild_rows();
        dir
    }

    pub fn resize_column(&mut self, column_id: &str, new_width: u32) -> Result<(), UiComponentError> {
        let col = self
            .columns
            .iter()
            .find(|c| c.id == column_id)
            .ok_or_else(|| UiComponentError::ColumnNotFound(column_id.to_string()))?;
        let max_width = col.max_width.unwrap_or(DEFAULT_MAX_COLUMN_WIDTH);
        if new_width < MIN_COLUMN_WIDTH || new_width > max_width {
            return Err(UiComponentError::InvalidColumnWidth {
                width: new_width,
                min: MIN_COLUMN_WIDTH,
                max: max_width,
            });
        }
        self.columns_width.insert(column_id.to_string(), new_width);
        Ok(())
    }

    pub fn start_column_drag(&mut self, index: usize) {
        self.dragged_column_index = Some(index);
    }

    pub fn drag_enter_column(&mut self, index: usize) {
        self.drag_over_column_index = Some(index);
    }

    pub fn drag_over_column_index(&self) -> Option<usize> {
        self.drag_over_column_index
    }

    pub fn end_column_drag(&mut self) {
        self.dragged_column_index = None;
        self.drag_over_column_index = None;
    }

    pub fn drop_column(&mut self, destination_index: usize) -> Result<(), UiComponentError> {
        let Some(source_index) = self.dragged_column_index else {
            return Ok(());
        };
        let len = self.column_order.len();
        if source_index >= len || destination_index >= len {
            self.end_column_drag();
            return Err(UiComponentError::InvalidDragIndices {
                from_index: source_index,
                destination: destination_index,
                len,
            });
        }
        let moved = self.column_order.remove(source_index);
        self.column_order.insert(destination_index, moved);
        self.end_column_drag();
        Ok(())
    }

    pub fn handle_row_mouse_down(
        &mut self,
        row_index: usize,
        ctrl_or_cmd: bool,
        shift: bool,
    ) {
        if self.row_selection == RowSelection::None || row_index >= self.cached_rows.len() {
            return;
        }
        let row_id = self.cached_rows[row_index].row_id().to_string();
        if self.row_selection == RowSelection::Single {
            self.selected_row_ids = vec![row_id];
            return;
        }

        let mut next = if ctrl_or_cmd {
            self.selected_row_ids.clone()
        } else {
            Vec::new()
        };
        let mut next_last = self.last_selected_row_index;

        if shift {
            let start = row_index.min(self.last_selected_row_index);
            let end = row_index.max(self.last_selected_row_index);
            for idx in start..=end {
                if let Some(row) = self.cached_rows.get(idx) {
                    next.push(row.row_id().to_string());
                }
            }
        } else if ctrl_or_cmd {
            if let Some(pos) = next.iter().position(|id| id == &row_id) {
                next.remove(pos);
            } else {
                next.push(row_id);
            }
            next_last = row_index;
        } else {
            next.push(row_id);
            next_last = row_index;
        }

        self.last_selected_row_index = next_last;
        self.selected_row_ids = next;
    }

    pub fn handle_row_context_menu(&mut self, row_id: &str) {
        if self.row_selection != RowSelection::None && !self.is_row_selected(row_id) {
            self.selected_row_ids = vec![row_id.to_string()];
        }
    }

    /// Handles `ArrowDown`, `ArrowUp`, and `Enter` row keyboard navigation.
    /// Returns `true` when the caller should invoke `onSelectWithKeyboard`.
    pub fn handle_row_key_down(
        &mut self,
        row_index: usize,
        key: &str,
        shift: bool,
        meta: bool,
        platform: Platform,
    ) -> bool {
        if self.row_selection == RowSelection::None || row_index >= self.cached_rows.len() {
            return false;
        }
        match key {
            "ArrowDown" => {
                if platform == Platform::Mac && meta {
                    return true;
                }
                let next_idx = row_index + 1;
                if next_idx >= self.cached_rows.len() {
                    return false;
                }
                self.move_selection_to_adjacent(row_index, next_idx, shift);
                false
            }
            "ArrowUp" => {
                if row_index == 0 {
                    return false;
                }
                self.move_selection_to_adjacent(row_index, row_index - 1, shift);
                false
            }
            "Enter" => platform == Platform::Windows,
            _ => false,
        }
    }

    fn move_selection_to_adjacent(&mut self, current_idx: usize, target_idx: usize, shift: bool) {
        let current_id = self.cached_rows[current_idx].row_id().to_string();
        let target_id = self.cached_rows[target_idx].row_id().to_string();
        if self.row_selection == RowSelection::Multiple && shift {
            if self.is_row_selected(&target_id) {
                self.selected_row_ids.retain(|id| id != &current_id);
            } else {
                self.selected_row_ids.push(target_id);
            }
        } else {
            self.selected_row_ids = vec![target_id];
        }
    }

    pub fn load_column_states(&mut self, states: &[ColumnState]) {
        if !states.is_empty() {
            self.column_order = states.iter().map(|s| s.id.clone()).collect();
        }
        for state in states {
            if let Some(width_slot) = self.columns_width.get_mut(&state.id)
                && *width_slot > 0
            {
                *width_slot = state.width;
            }
            if !state.is_visible {
                self.column_visibility.insert(state.id.clone(), false);
            }
            if let Some(direction) = state.sort_direction {
                self.sorted_column = Some(SortedColumn {
                    id: state.id.clone(),
                    direction: Some(direction),
                });
            }
        }
        self.is_ready = true;
        self.rebuild_rows();
    }

    pub fn export_column_states(&self) -> Vec<ColumnState> {
        self.get_ordered_columns()
            .into_iter()
            .map(|col| ColumnState {
                id: col.id.clone(),
                is_visible: self.column_visibility.get(&col.id).copied().unwrap_or(true),
                width: self.columns_width.get(&col.id).copied().unwrap_or(col.width),
                sort_direction: self.get_column_sort_direction(&col.id),
            })
            .collect()
    }

    /// Mirrors `ResetTablesStateSuccess` server push handler.
    pub fn reset_state(&mut self) {
        self.sorted_column = self.initial_sorted_column.clone();
        self.columns_width = self
            .columns
            .iter()
            .map(|c| (c.id.clone(), c.width))
            .collect();
        self.column_visibility.clear();
        self.rebuild_rows();
    }

    pub fn virtual_window(&self, row_height: f64, viewport_height: f64) -> VirtualWindow {
        compute_virtual_window(
            self.cached_rows.len(),
            row_height,
            self.scroll_offset,
            viewport_height,
            DEFAULT_OVERSCAN,
        )
    }
}

// --- table/column-visibility.tsx & columns-visibility-dropdown.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnVisibilityItem {
    pub column_id: String,
    pub label: String,
    pub is_visible: bool,
}

pub fn get_sorted_column_visibility_items<T: TableRowData + Clone>(
    table: &TableState<T>,
) -> Vec<ColumnVisibilityItem> {
    let mut items: Vec<ColumnVisibilityItem> = table
        .get_hideable_columns()
        .into_iter()
        .map(|col| ColumnVisibilityItem {
            column_id: col.id.clone(),
            label: col.visibility_label().to_string(),
            is_visible: table.is_column_visible(&col.id),
        })
        .collect();
    items.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    items
}

pub fn toggle_column_visibility_synced<T: TableRowData + Clone>(
    primary: &mut TableState<T>,
    synced: &mut [&mut TableState<T>],
    column_id: &str,
) -> bool {
    let currently_visible = primary.is_column_visible(column_id);
    if currently_visible {
        primary.hide_column(column_id);
        for other in synced.iter_mut() {
            other.hide_column(column_id);
        }
        false
    } else {
        primary.show_column(column_id);
        for other in synced.iter_mut() {
            other.show_column(column_id);
        }
        true
    }
}

// --- table/comment-widget.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCommentWidgetState {
    pub key: String,
    pub comment: String,
    pub editor_focused: bool,
    pub is_open: bool,
}

impl TableCommentWidgetState {
    pub fn new(key: impl Into<String>, comment: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            comment: comment.into(),
            editor_focused: false,
            is_open: true,
        }
    }

    /// Mirrors Tab-key focus trap inside `TableCommentWidget`.
    pub fn handle_key_down(&mut self, key: &str, is_editor_dom_focused: bool) -> bool {
        if key == "Tab" && !is_editor_dom_focused {
            self.editor_focused = true;
            return true;
        }
        false
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.editor_focused = false;
    }
}

// --- table/use-table-comment-widget-visibility.ts ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TableCommentWidgetVisibility {
    is_widget_visible: bool,
    temporarily_hidden_for_nav: bool,
}

impl TableCommentWidgetVisibility {
    pub fn is_visible(&self) -> bool {
        self.is_widget_visible
    }

    pub fn show(&mut self) {
        self.is_widget_visible = true;
        self.temporarily_hidden_for_nav = false;
    }

    pub fn hide(&mut self) {
        self.is_widget_visible = false;
        self.temporarily_hidden_for_nav = false;
    }

    /// Table-level key handler (`C` toggles unless Ctrl/Cmd is held).
    pub fn on_table_key_down(&mut self, key: &str, ctrl_or_cmd: bool) {
        if !ctrl_or_cmd && key.to_ascii_uppercase() == SHOW_COMMENT_KEY {
            self.is_widget_visible = !self.is_widget_visible;
            self.temporarily_hidden_for_nav = false;
        }
    }

    /// Document-level key handler (`Escape` hides, `ArrowUp`/`ArrowDown` temporarily hides).
    pub fn on_document_key_down(&mut self, key: &str, is_content_editable_target: bool) {
        if !self.is_widget_visible {
            return;
        }
        match key {
            "Escape" => self.hide(),
            "ArrowDown" | "ArrowUp" if !is_content_editable_target => {
                self.is_widget_visible = false;
                self.temporarily_hidden_for_nav = true;
            }
            _ => {}
        }
    }

    /// Restores visibility on `keyup` after an arrow-key temporary hide.
    pub fn on_document_key_up(&mut self) {
        if self.temporarily_hidden_for_nav {
            self.is_widget_visible = true;
            self.temporarily_hidden_for_nav = false;
        }
    }
}

// --- table/status-bar/* ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableStatusBarRectangle {
    pub class_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableStatusBarLegend {
    pub text: String,
    pub rectangle: TableStatusBarRectangle,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TableStatusBarItem {
    Legend(TableStatusBarLegend),
    Separator,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableStatusBarModel {
    pub items: Vec<TableStatusBarItem>,
}

impl TableStatusBarModel {
    pub const fn separator_glyph() -> &'static str {
        "|"
    }
}

// --- table/table.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableHeaderView {
    pub id: String,
    pub text: String,
    pub tooltip: String,
    pub width: Option<u32>,
    pub sort_direction: Option<SortDirection>,
    pub drag_enabled: bool,
    pub sort_enabled: bool,
    pub resize_enabled: bool,
    pub has_drag_over: bool,
    pub text_align: TextAlign,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableRowView {
    pub row_id: String,
    pub row_index: usize,
    pub is_selected: bool,
    pub cells: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSnapshotView {
    pub row_count: usize,
    pub headers: Vec<TableHeaderView>,
    pub visible_rows: Vec<TableRowView>,
    pub padding_top: f64,
    pub padding_bottom: f64,
    pub total_size: f64,
}

pub fn build_table_snapshot<T: TableRowData + Clone>(
    table: &TableState<T>,
    row_height: f64,
    viewport_height: f64,
) -> TableSnapshotView {
    let ordered = table.get_ordered_columns();
    let headers: Vec<TableHeaderView> = ordered
        .iter()
        .filter(|col| table.is_column_visible(&col.id))
        .map(|col| TableHeaderView {
            id: col.id.clone(),
            text: col.header_text.clone(),
            tooltip: col.header_tooltip.clone(),
            width: table.get_column_width(&col.id),
            sort_direction: if col.allow_sort {
                table.get_column_sort_direction(&col.id)
            } else {
                None
            },
            drag_enabled: col.allow_move,
            sort_enabled: col.allow_sort,
            resize_enabled: col.allow_resize,
            has_drag_over: table
                .get_ordered_columns()
                .iter()
                .position(|c| c.id == col.id)
                == table.drag_over_column_index(),
            text_align: col.text_align,
        })
        .collect();

    let window = table.virtual_window(row_height, viewport_height);
    let rows = table.get_rows();
    let visible_rows = window
        .items
        .iter()
        .filter_map(|item| {
            let row = rows.get(item.index)?;
            let cells = ordered
                .iter()
                .filter(|col| table.is_column_visible(&col.id))
                .map(|col| {
                    (
                        col.id.clone(),
                        row.field_value(&col.accessor_key).as_display_string(),
                    )
                })
                .collect();
            Some(TableRowView {
                row_id: row.row_id().to_string(),
                row_index: item.index,
                is_selected: table.is_row_selected(row.row_id()),
                cells,
            })
        })
        .collect();

    TableSnapshotView {
        row_count: rows.len(),
        headers,
        visible_rows,
        padding_top: window.padding_top,
        padding_bottom: window.padding_bottom,
        total_size: window.total_size,
    }
}
