//! Shared self-contained domain types and pure utility helpers for `ui::rest::part_2`.

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error type returned by pure-Rust view-model, selector, and changelog helpers in `part_2`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Part2Error {
    #[error("useDemosTable must be used within a DemosTableContext.Provider")]
    MissingDemosTableContext,
    #[error("no versions found in the changelog")]
    ChangelogNoVersionsFound,
    #[error("failed to fetch changelog: {0}")]
    ChangelogFetchFailed(String),
}

/// Async loading status matching `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

/// Database connection status matching `csdm/ui/bootstrap/database-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatabaseStatus {
    #[default]
    Idle,
    Connected,
    Disconnected,
    Error,
}

/// Counter-Strike game identifier matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    CSGO,
    #[serde(rename = "CS2")]
    CS2,
    #[serde(rename = "CS2 LT")]
    CS2LT,
}

impl Game {
    pub const ALL: &'static [Self] = &[Self::CSGO, Self::CS2, Self::CS2LT];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CSGO => "CSGO",
            Self::CS2 => "CS2",
            Self::CS2LT => "CS2 LT",
        }
    }
}

/// Demo source platform matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

/// Demo recording type matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "POV")]
    POV,
    #[serde(rename = "GOTV")]
    GOTV,
}

/// Demo analysis pipeline status matching `csdm/common/types/analysis-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "analyzing")]
    Analyzing,
    #[serde(rename = "analyze-error")]
    AnalyzeError,
    #[serde(rename = "analyze-success")]
    AnalyzeSuccess,
    #[serde(rename = "inserting-match")]
    Inserting,
    #[serde(rename = "insert-error")]
    InsertError,
    #[serde(rename = "insert-success")]
    InsertSuccess,
}

/// Mirrors `isAnalysisErrorStatus` from `src/ui/analyses/analysis-status.ts`.
pub const fn is_analysis_error_status(status: AnalysisStatus) -> bool {
    matches!(
        status,
        AnalysisStatus::InsertError | AnalysisStatus::AnalyzeError
    )
}

/// Mirrors `isAnalysisInProgressStatus` from `src/ui/analyses/analysis-status.ts`.
pub const fn is_analysis_in_progress_status(status: AnalysisStatus) -> bool {
    matches!(
        status,
        AnalysisStatus::Pending | AnalysisStatus::Analyzing | AnalysisStatus::Inserting
    )
}

/// Mirrors `isAnalysisDoneStatus` from `src/ui/analyses/analysis-status.ts`.
pub const fn is_analysis_done_status(status: AnalysisStatus) -> bool {
    !matches!(
        status,
        AnalysisStatus::AnalyzeError | AnalysisStatus::InsertSuccess | AnalysisStatus::InsertError
    )
}

/// Analysis status filter option matching `csdm/common/types/analysis-status-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AnalysisStatusFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "not-in-database")]
    NotInDatabase,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "in-database")]
    InDatabase,
    #[serde(rename = "error")]
    Error,
}

/// Step reported while loading demos matching `csdm/common/types/load-demos-progress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LoadDemosStep {
    #[serde(rename = "scanning-archives")]
    ScanningArchives,
    #[serde(rename = "extracting-archives")]
    ExtractingArchives,
    #[default]
    #[serde(rename = "loading-demos")]
    LoadingDemos,
}

/// Progress snapshot reported while loading demos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct LoadDemosProgress {
    pub step: LoadDemosStep,
    pub current: usize,
    pub total: usize,
}

/// Demo entity matching `csdm/common/types/demo`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: String,
    pub network_protocol: i32,
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valve_match: Option<serde_json::Value>,
    pub analyze_date: Option<String>,
}

/// Partial payload dispatched by `insertMatchSuccess` to synchronize a demo entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertedMatchPayload {
    pub checksum: String,
    #[serde(default)]
    pub demo_file_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<DemoSource>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub demo_type: Option<DemoType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tickrate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_rate: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag_ids: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analyze_date: Option<Option<String>>,
}

impl InsertedMatchPayload {
    /// Applies non-empty fields onto `demo`, mirroring `Object.assign(demo, action.payload)`.
    pub fn apply_to(&self, demo: &mut Demo) {
        demo.checksum = self.checksum.clone();
        if let Some(game) = self.game {
            demo.game = game;
        }
        if let Some(name) = &self.name {
            demo.name = name.clone();
        }
        if let Some(source) = self.source {
            demo.source = source;
        }
        if let Some(demo_type) = self.demo_type {
            demo.demo_type = demo_type;
        }
        if let Some(date) = &self.date {
            demo.date = date.clone();
        }
        if let Some(server_name) = &self.server_name {
            demo.server_name = server_name.clone();
        }
        if let Some(client_name) = &self.client_name {
            demo.client_name = client_name.clone();
        }
        if let Some(tick_count) = self.tick_count {
            demo.tick_count = tick_count;
        }
        if let Some(tickrate) = self.tickrate {
            demo.tickrate = tickrate;
        }
        if let Some(frame_rate) = self.frame_rate {
            demo.frame_rate = frame_rate;
        }
        if let Some(duration) = self.duration {
            demo.duration = duration;
        }
        if let Some(map_name) = &self.map_name {
            demo.map_name = map_name.clone();
        }
        if let Some(comment) = &self.comment {
            demo.comment = comment.clone();
        }
        if let Some(share_code) = &self.share_code {
            demo.share_code = share_code.clone();
        }
        if let Some(tag_ids) = &self.tag_ids {
            demo.tag_ids = tag_ids.clone();
        }
        if let Some(analyze_date) = &self.analyze_date {
            demo.analyze_date = analyze_date.clone();
        }
    }
}

/// Configured demo folder entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub path: String,
    pub include_sub_folders: bool,
}

/// Demos section of settings matching `defaultSettings.demos`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosSettings {
    pub show_all_folders: bool,
    pub current_folder_path: String,
    pub sources: Vec<DemoSource>,
    pub tag_ids: Vec<String>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

impl Default for DemosSettings {
    fn default() -> Self {
        Self {
            show_all_folders: false,
            current_folder_path: String::new(),
            sources: Vec::new(),
            tag_ids: Vec::new(),
            types: Vec::new(),
            games: Vec::new(),
            start_date: None,
            end_date: None,
            analysis_status: AnalysisStatusFilter::All,
        }
    }
}

/// Query filter payload sent with `RendererClientMessageName.FetchDemosTable`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTableFilter {
    pub sources: Vec<DemoSource>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub tag_ids: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

/// Map entity matching `csdm/common/types/map`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapEntry {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: f64,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

/// Calendar date range matching `csdm/common/date/date-range`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateRange {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

/// Table sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

/// Currently sorted table column descriptor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortedColumn {
    pub id: String,
    pub direction: SortDirection,
}

/// Mirrors `formatDate(date)` (`fr-CA` -> `YYYY-MM-DD`).
pub fn format_date_range_boundary(date: Option<NaiveDate>) -> Option<String> {
    date.map(|d| d.format("%Y-%m-%d").to_string())
}

/// Formats an RFC3339 date string in UTC (`YYYY-MM-DD HH:MM:SS UTC`), falling back to raw input.
pub fn format_date_utc(value: &str) -> String {
    match DateTime::parse_from_rfc3339(value) {
        Ok(dt) => dt.with_timezone(&Utc).format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        Err(_) => value.to_string(),
    }
}

/// Formats an optional RFC3339 date string, returning empty string when absent.
pub fn format_optional_date(value: Option<&str>) -> String {
    match value {
        Some(raw) if !raw.is_empty() => format_date_utc(raw),
        _ => String::new(),
    }
}

/// Compares two RFC3339 timestamp strings chronologically (invalid/empty sorts first).
pub fn compare_date_strings(a: Option<&str>, b: Option<&str>) -> std::cmp::Ordering {
    let parse = |s: Option<&str>| {
        s.and_then(|v| DateTime::parse_from_rfc3339(v).ok())
            .map(|dt| dt.timestamp_millis())
    };
    match (parse(a), parse(b)) {
        (Some(ta), Some(tb)) => ta.cmp(&tb),
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, None) => a.unwrap_or("").cmp(b.unwrap_or("")),
    }
}

/// Formats duration in seconds to short `MM:SS` or `HH:MM:SS` string.
pub fn seconds_to_formatted_minutes_short(seconds: f64) -> String {
    let total = if seconds.is_finite() && seconds > 0.0 {
        seconds.round() as u64
    } else {
        0
    };
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours:02}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes:02}:{secs:02}")
    }
}

/// Mirrors `roundNumber` from `csdm/common/math/round-number`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }
    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Mirrors `areArraysValuesTheSame` from `csdm/common/array/are-arrays-values-the-same`.
pub fn are_slices_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().all(|value| b.contains(value))
}

/// Mirrors `lastArrayItem` from `csdm/common/array/last-array-item`.
pub fn last_item<T>(items: &[T]) -> Option<&T> {
    items.last()
}

/// Returns current UNIX epoch time in milliseconds via `chrono::Utc`.
pub fn now_epoch_ms() -> i64 {
    Utc::now().timestamp_millis()
}
