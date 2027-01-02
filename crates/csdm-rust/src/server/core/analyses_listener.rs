// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/analyses-listener.ts

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde_json::Value;

use super::get_error_code_from_error::get_error_code_from_error;
use super::messages::{Message, ServerPushMessageName};
use super::server::WebSocketServer;
use super::types::{
    Analysis, AnalysisStatus, AnalyzeSettings, DemoRecord, DemoSource, ErrorCode, ServerError,
};

/// Maximum number of concurrent demo analyses permitted (from `common/analyses.ts`).
pub const MAX_CONCURRENT_ANALYSES: usize = 8;

/// Options when enqueueing demos for analysis.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddDemosToAnalysesOptions {
    pub analyze_positions: Option<bool>,
    pub client_id: Option<String>,
}

/// Request passed to the demo analyzer backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzeDemoRequest {
    pub demo_path: String,
    pub output_folder_path: PathBuf,
    pub source: DemoSource,
    pub analyze_positions: bool,
}

/// Request passed to match insertion after demo analysis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsertMatchRequest {
    pub checksum: String,
    pub demo_path: String,
    pub output_folder_path: PathBuf,
}

/// Streaming callbacks invoked while a demo is being analyzed.
pub trait AnalyzeDemoCallbacks {
    fn on_map_geometry_download(&mut self, map_name: &str);
    fn on_stdout(&mut self, data: &str);
    fn on_stderr(&mut self, data: &str);
}

/// Pluggable backend for executing demo analysis and database insertion.
pub trait DemoAnalyzerBackend: Send + Sync {
    fn analyze_settings(&self) -> AnalyzeSettings;
    fn analyze_demo(
        &self,
        request: &AnalyzeDemoRequest,
        callbacks: &mut dyn AnalyzeDemoCallbacks,
    ) -> Result<(), ServerError>;
    fn insert_match(&self, request: &InsertMatchRequest) -> Result<Value, ServerError>;
}

/// Manages queued and active demo analyses, multi-client ownership tracking,
/// status transitions, and WebSocket push notifications.
pub struct AnalysesListener {
    analyses: VecDeque<Analysis>,
    current_analyses: Vec<Analysis>,
    /// Tracks which client connections queued or wait for a demo so its pending analysis
    /// can be canceled when the last of them disconnects. GUI-queued demos are untracked.
    client_ids_per_checksum: HashMap<String, HashSet<String>>,
    output_folder_path: PathBuf,
}

impl Default for AnalysesListener {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalysesListener {
    pub fn new() -> Self {
        let output_folder_path = std::env::temp_dir().join("cs-demo-manager");
        Self {
            analyses: VecDeque::new(),
            current_analyses: Vec::new(),
            client_ids_per_checksum: HashMap::new(),
            output_folder_path,
        }
    }

    pub fn with_output_folder(output_folder_path: PathBuf) -> Self {
        Self {
            output_folder_path,
            ..Self::new()
        }
    }

    pub fn output_folder_path(&self) -> &Path {
        &self.output_folder_path
    }

    pub fn get_analysis_output_folder_path(&self, demo_checksum: &str) -> PathBuf {
        self.output_folder_path.join(demo_checksum)
    }

    pub fn remove_demos_by_checksums(&mut self, checksums: &[String]) {
        self.analyses
            .retain(|analysis| !checksums.iter().any(|c| c == &analysis.demo_checksum));
        for checksum in checksums {
            self.client_ids_per_checksum.remove(checksum);
        }
    }

    /// Removes pending analyses that were owned exclusively by `client_id`.
    /// Analyses shared with another still-connected client or queued by the GUI are preserved.
    pub fn remove_demos_added_by_client(
        &mut self,
        client_id: &str,
        server: &WebSocketServer,
    ) -> Vec<String> {
        let mut checksums = Vec::new();
        for (checksum, client_ids) in &mut self.client_ids_per_checksum {
            if client_ids.remove(client_id) && client_ids.is_empty() {
                checksums.push(checksum.clone());
            }
        }

        if !checksums.is_empty() {
            self.remove_demos_by_checksums(&checksums);
            if let Ok(msg) =
                Message::from_typed(ServerPushMessageName::DemosRemovedFromAnalyses, &checksums)
            {
                server.send_push_message(&msg);
            }
        }

        checksums
    }

    /// Enqueues demos not already pending, updates multi-client ownership tracking,
    /// and notifies clients via `ServerPushMessageName::DemosAddedToAnalyses`.
    pub fn add_demos_to_analyses(
        &mut self,
        demos: &[DemoRecord],
        options: AddDemosToAnalysesOptions,
        server: &WebSocketServer,
    ) -> Vec<Analysis> {
        let client_id = options.client_id.as_deref();
        let demos_not_in_pending: Vec<&DemoRecord> = demos
            .iter()
            .filter(|demo| {
                !self
                    .analyses
                    .iter()
                    .any(|analysis| analysis.demo_checksum == demo.checksum)
            })
            .collect();

        if let Some(cid) = client_id {
            // Record this client as an extra owner for any already-pending tracked demo
            // so the analysis survives the original client's disconnection.
            for demo in demos {
                if let Some(owners) = self.client_ids_per_checksum.get_mut(&demo.checksum) {
                    owners.insert(cid.to_owned());
                }
            }
        }

        if demos_not_in_pending.is_empty() {
            return Vec::new();
        }

        let added: Vec<Analysis> = demos_not_in_pending
            .into_iter()
            .map(|demo| Analysis {
                added_at: Utc::now().to_rfc3339(),
                status: AnalysisStatus::Pending,
                demo_checksum: demo.checksum.clone(),
                demo_path: demo.file_path.clone(),
                map_name: demo.map_name.clone(),
                source: demo.source,
                output: String::new(),
                error_code: None,
                analyze_positions: options.analyze_positions,
            })
            .collect();

        for analysis in &added {
            self.analyses.push_back(analysis.clone());
            if let Some(cid) = client_id {
                let mut set = HashSet::new();
                set.insert(cid.to_owned());
                self.client_ids_per_checksum
                    .insert(analysis.demo_checksum.clone(), set);
            }
        }

        if let Ok(msg) = Message::from_typed(ServerPushMessageName::DemosAddedToAnalyses, &added) {
            server.send_push_message(&msg);
        }

        added
    }

    pub fn get_analyses(&self) -> Vec<Analysis> {
        let mut all: Vec<Analysis> = self.analyses.iter().cloned().collect();
        all.extend(self.current_analyses.iter().cloned());
        all
    }

    pub fn has_pending_analyses(&self) -> bool {
        !self.analyses.is_empty()
    }

    pub fn has_analyses_in_progress(&self) -> bool {
        self.has_pending_analyses() || !self.current_analyses.is_empty()
    }

    pub fn clear(&mut self) {
        self.analyses.clear();
        self.current_analyses.clear();
        self.client_ids_per_checksum.clear();
    }

    /// Computes effective concurrency cap matching `analyses-listener.ts` lines 127-130.
    pub fn effective_max_concurrency(settings: &AnalyzeSettings) -> usize {
        let configured = settings
            .max_concurrent_analyses
            .unwrap_or(MAX_CONCURRENT_ANALYSES / 2);
        MAX_CONCURRENT_ANALYSES.min(configured).max(1)
    }

    /// Processes all pending analyses sequentially through `backend`, honoring
    /// `analyze_positions` overrides, corrupted-demo fallback insertion, and status push events.
    pub fn process_pending_analyses(
        &mut self,
        server: &WebSocketServer,
        backend: &dyn DemoAnalyzerBackend,
    ) -> Vec<Analysis> {
        let settings = backend.analyze_settings();
        let max_concurrent = Self::effective_max_concurrency(&settings);
        let mut completed = Vec::new();

        while !self.analyses.is_empty() {
            while self.current_analyses.len() < max_concurrent {
                let Some(analysis) = self.analyses.pop_front() else {
                    break;
                };
                // Once started, an analysis cannot be canceled by client disconnect.
                self.client_ids_per_checksum.remove(&analysis.demo_checksum);
                self.current_analyses.push(analysis);
            }

            let batch = std::mem::take(&mut self.current_analyses);
            for mut analysis in batch {
                self.process_single_analysis(
                    &mut analysis,
                    settings.analyze_positions,
                    server,
                    backend,
                );
                completed.push(analysis);
            }
        }

        completed
    }

    fn process_single_analysis(
        &self,
        analysis: &mut Analysis,
        default_analyze_positions: bool,
        server: &WebSocketServer,
        backend: &dyn DemoAnalyzerBackend,
    ) {
        let checksum = analysis.demo_checksum.clone();
        let demo_path = analysis.demo_path.clone();
        let output_folder_path = self.get_analysis_output_folder_path(&checksum);

        Self::update_analysis_status(analysis, AnalysisStatus::Analyzing, None, server);

        let request = AnalyzeDemoRequest {
            demo_path: demo_path.clone(),
            output_folder_path: output_folder_path.clone(),
            source: analysis.source,
            analyze_positions: analysis
                .analyze_positions
                .unwrap_or(default_analyze_positions),
        };

        struct PushCallbacks<'a> {
            analysis: &'a mut Analysis,
            server: &'a WebSocketServer,
        }

        impl AnalyzeDemoCallbacks for PushCallbacks<'_> {
            fn on_map_geometry_download(&mut self, map_name: &str) {
                self.analysis
                    .output
                    .push_str(&format!("Downloading the map geometry of {map_name}...\n"));
                if let Ok(msg) =
                    Message::from_typed(ServerPushMessageName::AnalysisUpdated, self.analysis)
                {
                    self.server.send_push_message(&msg);
                }
            }

            fn on_stdout(&mut self, data: &str) {
                self.analysis.output.push_str(data);
                if let Ok(msg) =
                    Message::from_typed(ServerPushMessageName::AnalysisUpdated, self.analysis)
                {
                    self.server.send_push_message(&msg);
                }
            }

            fn on_stderr(&mut self, data: &str) {
                self.analysis.output.push_str(data);
                if let Ok(msg) =
                    Message::from_typed(ServerPushMessageName::AnalysisUpdated, self.analysis)
                {
                    self.server.send_push_message(&msg);
                }
            }
        }

        let analyze_result = {
            let mut callbacks = PushCallbacks { analysis, server };
            backend.analyze_demo(&request, &mut callbacks)
        };

        match analyze_result {
            Ok(()) => {
                Self::update_analysis_status(analysis, AnalysisStatus::AnalyzeSuccess, None, server);
                self.insert_match(analysis, &checksum, &demo_path, &output_folder_path, server, backend);
            }
            Err(error) => {
                let is_corrupted = error.is_corrupted_demo();
                if !is_corrupted {
                    analysis.output.push_str(&error.to_string());
                }
                Self::update_analysis_status(analysis, AnalysisStatus::AnalyzeError, None, server);
                // If the demo is corrupted, we still attempt to insert it into the database.
                if is_corrupted {
                    self.insert_match(
                        analysis,
                        &checksum,
                        &demo_path,
                        &output_folder_path,
                        server,
                        backend,
                    );
                }
            }
        }
    }

    fn insert_match(
        &self,
        analysis: &mut Analysis,
        checksum: &str,
        demo_path: &str,
        output_folder_path: &Path,
        server: &WebSocketServer,
        backend: &dyn DemoAnalyzerBackend,
    ) {
        Self::update_analysis_status(analysis, AnalysisStatus::Inserting, None, server);
        let request = InsertMatchRequest {
            checksum: checksum.to_owned(),
            demo_path: demo_path.to_owned(),
            output_folder_path: output_folder_path.to_path_buf(),
        };

        match backend.insert_match(&request) {
            Ok(match_table) => {
                Self::update_analysis_status(analysis, AnalysisStatus::InsertSuccess, None, server);
                server.send_push_message(&Message::new(
                    ServerPushMessageName::MatchInserted,
                    match_table,
                ));
            }
            Err(error) => {
                let mut error_output = error.to_string();
                if let Some(cause) = error.cause_detail() {
                    error_output.push('\n');
                    error_output.push_str(cause);
                }
                analysis.output.push_str(&error_output);
                let code = get_error_code_from_error(&error);
                Self::update_analysis_status(
                    analysis,
                    AnalysisStatus::InsertError,
                    Some(code),
                    server,
                );
            }
        }
    }

    fn update_analysis_status(
        analysis: &mut Analysis,
        status: AnalysisStatus,
        error_code: Option<ErrorCode>,
        server: &WebSocketServer,
    ) {
        analysis.status = status;
        analysis.error_code = error_code;
        if let Ok(msg) = Message::from_typed(ServerPushMessageName::AnalysisUpdated, analysis) {
            server.send_push_message(&msg);
        }
    }
}
