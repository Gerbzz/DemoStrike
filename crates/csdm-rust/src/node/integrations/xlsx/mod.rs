// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/cell-value.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/column.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-sheet-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/sheet-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/xlsx-output.ts

pub mod match_export;
pub mod matches_export;
pub mod player_export;
pub mod players_export;
pub mod workbook;

use std::path::PathBuf;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use self::workbook::{Workbook, WorkbookError};

/// Cell value union ported from `node/xlsx/cell-value.ts` (`string | number | boolean | Date`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CellValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Date(NaiveDate),
}

impl From<String> for CellValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for CellValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

impl From<i32> for CellValue {
    fn from(value: i32) -> Self {
        Self::Integer(i64::from(value))
    }
}

impl From<u32> for CellValue {
    fn from(value: u32) -> Self {
        Self::Integer(i64::from(value))
    }
}

impl From<i64> for CellValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

impl From<usize> for CellValue {
    fn from(value: usize) -> Self {
        Self::Integer(value as i64)
    }
}

impl From<f64> for CellValue {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<bool> for CellValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}

impl From<NaiveDate> for CellValue {
    fn from(value: NaiveDate) -> Self {
        Self::Date(value)
    }
}

/// Column definition ported from `node/xlsx/column.ts`.
pub struct Column<RowType> {
    pub name: &'static str,
    pub cell_formatter: fn(&RowType) -> CellValue,
}

impl<RowType> Column<RowType> {
    pub const fn new(name: &'static str, cell_formatter: fn(&RowType) -> CellValue) -> Self {
        Self {
            name,
            cell_formatter,
        }
    }
}

/// Serializable column schema metadata for introspection and tests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnSchema {
    pub name: &'static str,
}

/// Match / multi-match XLSX sheet identifiers (`node/xlsx/sheet-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SheetName {
    General,
    Players,
    Rounds,
    Kills,
    Weapons,
    Clutches,
    Utility,
    PlayersFlashbangMatrix,
}

impl SheetName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Rounds => "rounds",
            Self::Kills => "kills",
            Self::Weapons => "weapons",
            Self::Clutches => "clutches",
            Self::Utility => "utility",
            Self::PlayersFlashbangMatrix => "players-flashbang-matrix",
        }
    }
}

/// Player / multi-player XLSX sheet identifiers (`node/xlsx/player-sheet-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlayerSheetName {
    General,
    Players,
    Clutch,
    Maps,
    Utility,
    Economy,
    Rounds,
}

impl PlayerSheetName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Clutch => "clutch",
            Self::Maps => "maps",
            Self::Utility => "utility",
            Self::Economy => "economy",
            Self::Rounds => "rounds",
        }
    }
}

/// Output mode for XLSX generation (`node/xlsx/xlsx-output.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum XlsxOutputType {
    SingleFile,
    MultipleFiles,
}

/// Output target kind (`file` vs `folder`) ported from `node/xlsx/xlsx-output.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "path", rename_all = "lowercase")]
pub enum XlsxOutput {
    File(PathBuf),
    Folder(PathBuf),
}

/// Base sheet trait ported from `abstract class Sheet<RowType>` (`node/xlsx/sheet.ts`).
pub trait Sheet<RowType> {
    fn name(&self) -> &'static str;
    fn columns(&self) -> Vec<Column<RowType>>;

    /// Registers the sheet in `workbook` and emits the header row when columns are non-empty.
    fn initialize_sheet(&self, workbook: &mut Workbook) -> Result<(), WorkbookError> {
        let name = self.name();
        workbook.add_sheet(name)?;
        let column_names: Vec<CellValue> = self
            .columns()
            .into_iter()
            .map(|c| CellValue::String(c.name.to_string()))
            .collect();
        if !column_names.is_empty() {
            workbook.add_row_to_sheet(name, &column_names)?;
        }
        Ok(())
    }

    /// Formats and appends one row using this sheet's column formatters.
    fn write_row(&self, workbook: &mut Workbook, row: &RowType) -> Result<(), WorkbookError> {
        let cols = self.columns();
        let cells: Vec<CellValue> = cols.iter().map(|c| (c.cell_formatter)(row)).collect();
        workbook.add_row_to_sheet(self.name(), &cells)
    }

    /// Appends raw pre-formatted cells directly to this sheet.
    fn write_cells(&self, workbook: &mut Workbook, cells: &[CellValue]) -> Result<(), WorkbookError> {
        workbook.add_row_to_sheet(self.name(), cells)
    }

    /// Convenience helper returning all column names in order.
    fn column_names(&self) -> Vec<&'static str> {
        self.columns().into_iter().map(|c| c.name).collect()
    }
}
