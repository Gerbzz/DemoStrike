// Ported from: rust-candidate/ported/demo-import.tsx
// Ported from: rust-candidate/ported/drop-zone.tsx
// Ported from: rust-candidate/ported/demos.tsx
// Ported from: rust-candidate/ported/import-queue-view.tsx
// Ported from: rust-candidate/ported/local-library.tsx

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::types::{LibrarySnapshot, MatchDetail, MatchSummary};

pub const DEMO_FOLDER_KEY: &str = "csdm-port-demo-folder";
pub const IMPORT_QUEUE_POLL_INTERVAL_MS: u64 = 1200;

// ---------------------------------------------------------------------------
// Demo Import (`demo-import.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReceipt {
    pub path: String,
    pub match_id: i64,
    pub map_name: String,
    pub player_count: usize,
    pub round_count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportJobState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl ImportJobState {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }

    pub fn badge_class(self) -> &'static str {
        match self {
            Self::Completed => "ds-pill ds-pill-ok",
            Self::Running | Self::Queued => "ds-pill ds-pill-accent",
            Self::Failed => "ds-pill ds-pill-err",
            Self::Cancelled => "ds-pill",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Running => "Analyzing",
            Self::Completed => "Imported",
            Self::Failed => "Failed",
            Self::Cancelled => "Cancelled",
            Self::Queued => "Queued",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportJob {
    pub id: i64,
    pub demo_path: String,
    pub state: ImportJobState,
    pub recovered: bool,
    pub receipt: Option<ImportReceipt>,
    pub error: Option<String>,
    pub created_at: String,
}

impl ImportJob {
    pub fn summary_text(&self) -> String {
        if let Some(ref receipt) = self.receipt {
            format!(
                "{} · {} rounds · {} players",
                receipt.map_name, receipt.round_count, receipt.player_count
            )
        } else if let Some(ref err) = self.error {
            err.clone()
        } else if self.recovered {
            "Resumed after restart".to_string()
        } else {
            "Waiting in queue".to_string()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFileEntry {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_at: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoImportState {
    pub demo_path: String,
    pub working: bool,
    pub folder_status: String,
    pub error: String,
}

impl DemoImportState {
    pub fn can_submit_demo(&self) -> bool {
        !self.working && !self.demo_path.trim().is_empty()
    }
}

// ---------------------------------------------------------------------------
// Drop Zone (`drop-zone.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DroppedFileCandidate {
    pub name: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DropOutcome {
    EnqueueAndNavigate {
        demo_paths: Vec<String>,
        route: &'static str,
    },
    FallbackToMatchesPicker,
    Ignored,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DropZoneState {
    pub dragging: bool,
}

pub fn evaluate_dropped_files(files: &[DroppedFileCandidate]) -> DropOutcome {
    let mut enqueue_paths = Vec::new();
    let mut saw_dem_name = false;

    for file in files {
        if file.name.to_ascii_lowercase().ends_with(".dem") {
            saw_dem_name = true;
        }
        if let Some(ref path) = file.path
            && path.to_ascii_lowercase().ends_with(".dem")
        {
            enqueue_paths.push(path.clone());
        }
    }

    if !enqueue_paths.is_empty() {
        DropOutcome::EnqueueAndNavigate {
            demo_paths: enqueue_paths,
            route: "/analyses",
        }
    } else if saw_dem_name {
        DropOutcome::FallbackToMatchesPicker
    } else {
        DropOutcome::Ignored
    }
}

// ---------------------------------------------------------------------------
// Local Demo Folder Browser (`demos.tsx`)
// ---------------------------------------------------------------------------

pub fn format_demo_size(bytes: u64) -> String {
    if bytes < 1024 * 1024 {
        format!("{:.1} KB", (bytes as f64) / 1024.0)
    } else {
        format!("{:.1} MB", (bytes as f64) / (1024.0 * 1024.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DemosViewStatus {
    #[default]
    Idle,
    Loading,
    Ready,
    Error,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemosBrowserState {
    pub folder: String,
    pub folder_input: String,
    pub files: Vec<DemoFileEntry>,
    pub status: DemosViewStatus,
    pub error: String,
    pub picker_error: String,
    pub search: String,
    pub queued_paths: BTreeMap<String, String>,
    pub batch_busy: bool,
    pub import_notice: String,
    pub import_error: String,
}

impl DemosBrowserState {
    pub fn open_folder(&mut self, path: &str) -> bool {
        let next = path.trim();
        if next.is_empty() {
            return false;
        }
        self.folder_input = next.to_string();
        self.folder = next.to_string();
        self.status = DemosViewStatus::Loading;
        self.error.clear();
        true
    }

    pub fn visible_files(&self) -> Vec<&DemoFileEntry> {
        let needle = self.search.to_lowercase();
        self.files
            .iter()
            .filter(|f| f.name.to_lowercase().contains(&needle))
            .collect()
    }

    pub fn button_label_for_path(&self, path: &str) -> &'static str {
        match self.queued_paths.get(path).map(String::as_str) {
            Some("queueing") => "Queueing...",
            Some("queued" | "running") => "Queued",
            Some("completed") => "Imported",
            _ => "Import",
        }
    }
}

// ---------------------------------------------------------------------------
// Import Queue View (`import-queue-view.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportQueueState {
    pub jobs: Vec<ImportJob>,
    pub loading: bool,
    pub error: String,
    pub cancelling_id: Option<i64>,
}

impl ImportQueueState {
    pub fn has_active_jobs(&self) -> bool {
        self.jobs.iter().any(|job| job.state.is_active())
    }

    pub fn prepend_or_replace(&mut self, job: ImportJob) {
        self.jobs.retain(|existing| existing.id != job.id);
        self.jobs.insert(0, job);
    }

    pub fn update_job(&mut self, updated: ImportJob) {
        for item in &mut self.jobs {
            if item.id == updated.id {
                *item = updated;
                return;
            }
        }
    }

    pub fn latest_completed_library_path(&self) -> Option<&str> {
        self.jobs
            .iter()
            .find(|job| job.state == ImportJobState::Completed && job.receipt.is_some())
            .and_then(|job| job.receipt.as_ref())
            .map(|r| r.path.as_str())
    }
}

// ---------------------------------------------------------------------------
// Local Library Inspector (`local-library.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LocalLibraryTab {
    #[default]
    Overview,
    Rounds,
    Players,
    Utility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LocalLibraryState {
    pub path: String,
    pub snapshot: Option<LibrarySnapshot>,
    pub load_state: DemosViewStatus,
    pub load_error: String,
    pub selected_id: Option<i64>,
    pub detail: Option<MatchDetail>,
    pub detail_error: String,
    pub tab: LocalLibraryTab,
    pub search: String,
    pub detail_request_serial: u64,
}

impl LocalLibraryState {
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            snapshot: None,
            load_state: DemosViewStatus::Loading,
            load_error: String::new(),
            selected_id: None,
            detail: None,
            detail_error: String::new(),
            tab: LocalLibraryTab::Overview,
            search: String::new(),
            detail_request_serial: 0,
        }
    }

    pub fn apply_snapshot(&mut self, snapshot: LibrarySnapshot) {
        self.selected_id = snapshot.matches.first().map(|m| m.id);
        self.snapshot = Some(snapshot);
        self.load_state = DemosViewStatus::Ready;
        self.load_error.clear();
    }

    pub fn select_match(&mut self, match_id: i64) -> u64 {
        self.detail_request_serial += 1;
        self.selected_id = Some(match_id);
        self.detail = None;
        self.detail_error.clear();
        self.tab = LocalLibraryTab::Overview;
        self.detail_request_serial
    }

    pub fn apply_detail_if_current(&mut self, serial: u64, detail: MatchDetail) -> bool {
        if serial == self.detail_request_serial {
            self.detail = Some(detail);
            self.detail_error.clear();
            true
        } else {
            false
        }
    }

    pub fn filtered_matches(&self) -> Vec<&MatchSummary> {
        let Some(ref snap) = self.snapshot else {
            return Vec::new();
        };
        let needle = self.search.to_lowercase();
        snap.matches
            .iter()
            .filter(|m| {
                format!("{} {}", m.file_name, m.map_name)
                    .to_lowercase()
                    .contains(&needle)
            })
            .collect()
    }
}
