// Ported from: rust-candidate/ported/matches.tsx
// Ported from: rust-candidate/ported/matches-table.tsx
// Ported from: rust-candidate/ported/use-matches-columns.tsx
// Ported from: rust-candidate/ported/source-cell.tsx

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::library_import::{ImportJob, ImportJobState};
use super::types::{MatchSummary, duration_seconds, format_duration};

pub const MANUAL_LIBRARY_CHANGE_KEY: &str = "csdm-port-manual-library-change";
pub const INTENDED_IMPORT_JOB_KEY: &str = "csdm-port-intended-import-job-id";

/// Columns stripped from Player & Team Matches tables in offline DemoStrike (`use-matches-columns.tsx`).
pub const OFFLINE_REMOVED_MATCH_COLUMN_IDS: &[&str] = &["tags", "bans"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    #[default]
    Left,
    Right,
    Center,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    #[default]
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableColumnDef {
    pub id: &'static str,
    pub header_text: &'static str,
    pub header_tooltip: &'static str,
    pub width: u16,
    pub text_align: TextAlign,
    pub allow_hiding: bool,
}

/// Exact 9-column Matches library table definition from `matches.tsx`.
pub const MATCHES_TABLE_COLUMNS: &[TableColumnDef] = &[
    TableColumnDef { id: "fileName", header_text: "Demo", header_tooltip: "Demo file name", width: 245, text_align: TextAlign::Left, allow_hiding: true },
    TableColumnDef { id: "mapName", header_text: "Map", header_tooltip: "Recorded map", width: 112, text_align: TextAlign::Left, allow_hiding: true },
    TableColumnDef { id: "scoreCt", header_text: "CT", header_tooltip: "Recorded CT score", width: 52, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "scoreT", header_text: "T", header_tooltip: "Recorded T score", width: 52, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "roundCount", header_text: "Rounds", header_tooltip: "Recorded rounds", width: 84, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "playerCount", header_text: "Players", header_tooltip: "Recorded players", width: 84, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "utilityCount", header_text: "Utility", header_tooltip: "Recorded utility events", width: 82, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "duration", header_text: "Duration", header_tooltip: "Duration from recorded ticks and tick rate", width: 96, text_align: TextAlign::Left, allow_hiding: true },
    TableColumnDef { id: "importedAt", header_text: "Imported", header_tooltip: "DemoStrike import time", width: 175, text_align: TextAlign::Left, allow_hiding: true },
];

pub fn filter_offline_match_columns<T: AsRef<str>>(column_ids: &[T]) -> Vec<String> {
    column_ids
        .iter()
        .map(|c| c.as_ref().to_string())
        .filter(|id| !OFFLINE_REMOVED_MATCH_COLUMN_IDS.contains(&id.as_str()))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum MatchSortColumn {
    FileName,
    MapName,
    ScoreCt,
    ScoreT,
    RoundCount,
    PlayerCount,
    UtilityCount,
    Duration,
    #[default]
    ImportedAt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchesTableQuery {
    pub fuzzy_search: String,
    pub sort_column: MatchSortColumn,
    pub sort_direction: SortDirection,
}

impl Default for MatchesTableQuery {
    fn default() -> Self {
        Self {
            fuzzy_search: String::new(),
            sort_column: MatchSortColumn::ImportedAt,
            sort_direction: SortDirection::Desc,
        }
    }
}

/// Filters (fuzzy search over `fileName` & `mapName`) and sorts `MatchSummary` rows
/// matching `matches.tsx`'s `useTable` configuration.
pub fn filter_and_sort_matches<'a>(
    matches: &'a [MatchSummary],
    query: &MatchesTableQuery,
) -> Vec<&'a MatchSummary> {
    let needle = query.fuzzy_search.trim().to_lowercase();
    let mut rows: Vec<&'a MatchSummary> = matches
        .iter()
        .filter(|m| {
            if needle.is_empty() {
                return true;
            }
            m.file_name.to_lowercase().contains(&needle)
                || m.map_name.to_lowercase().contains(&needle)
        })
        .collect();

    rows.sort_by(|a, b| {
        let ord = match query.sort_column {
            MatchSortColumn::FileName => a
                .file_name
                .to_lowercase()
                .cmp(&b.file_name.to_lowercase()),
            MatchSortColumn::MapName => {
                a.map_name.to_lowercase().cmp(&b.map_name.to_lowercase())
            }
            MatchSortColumn::ScoreCt => a.score_ct.cmp(&b.score_ct),
            MatchSortColumn::ScoreT => a.score_t.cmp(&b.score_t),
            MatchSortColumn::RoundCount => a.round_count.cmp(&b.round_count),
            MatchSortColumn::PlayerCount => a.player_count.cmp(&b.player_count),
            MatchSortColumn::UtilityCount => a.utility_count.cmp(&b.utility_count),
            MatchSortColumn::Duration => duration_seconds(a).cmp(&duration_seconds(b)),
            MatchSortColumn::ImportedAt => a.imported_at.cmp(&b.imported_at),
        };
        let directed = match query.sort_direction {
            SortDirection::Asc => ord,
            SortDirection::Desc => ord.reverse(),
        };
        directed.then_with(|| a.id.cmp(&b.id))
    });

    rows
}

pub fn format_match_duration_cell(summary: &MatchSummary) -> String {
    format_duration(duration_seconds(summary))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryProbe {
    pub path: String,
    pub exists: bool,
    pub match_count: usize,
}

// ---------------------------------------------------------------------------
// Empty Matches Welcome / Recovered Import Job Guard (`matches-table.tsx`)
// ---------------------------------------------------------------------------

pub fn can_open_recovered_job(
    job: &ImportJob,
    manual_library_change: bool,
    intended_import_job_id: Option<i64>,
) -> bool {
    !manual_library_change || intended_import_job_id == Some(job.id)
}

pub fn import_job_welcome_status_message(job: &ImportJob) -> String {
    match job.state {
        ImportJobState::Failed => format!(
            "Import failed: {}",
            job.error.as_deref().unwrap_or("Unknown error")
        ),
        ImportJobState::Running => {
            if job.recovered {
                "Resuming demo analysis after restart. Large matches may take several minutes.".to_string()
            } else {
                "Analyzing demo in the import queue. Large matches may take several minutes.".to_string()
            }
        }
        ImportJobState::Cancelled => "Import cancelled. No match was saved.".to_string(),
        ImportJobState::Completed => {
            if job.receipt.is_some() {
                "Import complete. Opening the saved library.".to_string()
            } else {
                "Import complete, but its library receipt is unavailable.".to_string()
            }
        }
        ImportJobState::Queued => {
            if job.recovered {
                "Demo queued again after restart.".to_string()
            } else {
                "Demo queued for import.".to_string()
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmptyMatchesWelcomeState {
    pub library_path_input: String,
    pub picker_error: String,
    pub queued: Option<ImportJob>,
    pub cancelling: bool,
    pub cancel_error: String,
    pub choice_generation: u64,
    pub import_request_generation: u64,
}

impl EmptyMatchesWelcomeState {
    pub fn begin_import(&mut self) {
        self.import_request_generation = self.choice_generation;
    }

    pub fn open_manually(&mut self, selected: impl Into<String>) {
        self.choice_generation += 1;
        self.library_path_input = selected.into();
    }

    pub fn accept_new_import(
        &mut self,
        job: ImportJob,
        manual_library_change: bool,
        intended_import_job_id: Option<i64>,
    ) -> Option<String> {
        if self.choice_generation != self.import_request_generation {
            return None;
        }
        let open_path = if job.state == ImportJobState::Completed
            && (!job.recovered
                || can_open_recovered_job(&job, manual_library_change, intended_import_job_id))
        {
            job.receipt.as_ref().map(|r| r.path.clone())
        } else {
            None
        };
        self.queued = Some(job);
        open_path
    }
}

// ---------------------------------------------------------------------------
// Source Cell Badge (`source-cell.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCellModel {
    pub raw_source: String,
    pub badge_label: String,
}

pub fn format_demo_source_label(source: &str) -> String {
    let trimmed = source.trim();
    match trimmed.to_ascii_lowercase().as_str() {
        "" | "unknown" => "Local".to_string(),
        "valve" => "Valve".to_string(),
        "faceit" => "FACEIT".to_string(),
        "esea" => "ESEA".to_string(),
        "esportal" => "Esportal".to_string(),
        "popflash" => "PopFlash".to_string(),
        "cevo" => "CEVO".to_string(),
        "challengermode" => "Challengermode".to_string(),
        "ebot" => "eBot".to_string(),
        "esl" => "ESL".to_string(),
        "5eplay" => "5EPlay".to_string(),
        "renown" => "Renown".to_string(),
        "fastcup" => "FASTCUP".to_string(),
        "perfectworld" => "Perfect World".to_string(),
        _ => trimmed.to_string(),
    }
}

impl SourceCellModel {
    pub fn new(source: &str) -> Self {
        Self {
            raw_source: source.to_string(),
            badge_label: format_demo_source_label(source),
        }
    }
}
