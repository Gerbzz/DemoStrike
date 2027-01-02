// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/download-queue.ts

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use super::abort_controller::{AbortController, AbortSignal};
use super::analyses_listener::{AddDemosToAnalysesOptions, AnalysesListener};
use super::messages::{Message, ServerPushMessageName};
use super::server::WebSocketServer;
use super::types::{
    get_archive_format_from_demo_url, ArchiveFormat, DemoRecord, DemoSource, Download,
    DownloadDemoProgressPayload, DownloadDemoSuccess, DownloadSource, ServerError,
};

/// Temporary extension used while downloading so folder scans (`*.dem`) skip incomplete files.
pub const PARTIAL_DOWNLOAD_EXTENSION: &str = ".csdm-partial";

/// Resolves the archive format for a demo download URL, returning an error if unsupported.
pub fn resolve_demo_archive_format(demo_url: &str) -> Result<ArchiveFormat, ServerError> {
    get_archive_format_from_demo_url(demo_url)
        .ok_or_else(|| ServerError::UnsupportedDemoArchive(demo_url.to_owned()))
}

/// Outcome of fetching a remote demo archive stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadFetchOutcome {
    Downloaded,
    Expired404,
}

/// Backend adapter abstracting filesystem, HTTP streaming/decompression, and database operations
/// for `DownloadDemoQueue`.
pub trait DownloadBackend: Send + Sync {
    fn assert_and_get_download_folder_path(&self) -> Result<PathBuf, ServerError>;
    fn is_download_link_expired(&self, demo_url: &str) -> Result<bool, ServerError>;
    fn path_exists(&self, path: &Path) -> bool;
    fn find_partial_files(
        &self,
        download_folder_path: &Path,
        partial_extension: &str,
    ) -> Result<Vec<PathBuf>, ServerError>;
    fn remove_path(&self, path: &Path) -> Result<(), ServerError>;
    fn fetch_and_extract_demo(
        &self,
        demo_url: &str,
        archive_format: ArchiveFormat,
        partial_demo_path: &Path,
        signal: &AbortSignal,
        on_chunk: &mut dyn FnMut(u64, u64),
    ) -> Result<DownloadFetchOutcome, ServerError>;
    fn move_file(&self, from: &Path, to: &Path) -> Result<(), ServerError>;
    fn write_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), ServerError>;
    fn get_demo_from_file_path(&self, demo_path: &Path) -> Result<DemoRecord, ServerError>;
    fn insert_demos(&self, demos: &[DemoRecord]) -> Result<(), ServerError>;
    fn insert_download_history(&self, match_id: &str) -> Result<(), ServerError>;
    fn load_demo_by_path(&self, demo_path: &Path) -> Result<DemoRecord, ServerError>;
    fn current_demos_folder_path(&self) -> Option<PathBuf>;
    fn analyze_downloaded_demos(&self) -> bool;
}

/// Sequential demo download queue faithfully porting `DownloadDemoQueue` from `download-queue.ts`.
#[derive(Default)]
pub struct DownloadDemoQueue {
    downloads: VecDeque<Download>,
    current_download: Option<Download>,
    abort_controllers_per_match_id: HashMap<String, AbortController>,
}

impl DownloadDemoQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build_demo_path(download_folder_path: &Path, file_name: &str) -> PathBuf {
        download_folder_path.join(format!("{file_name}.dem"))
    }

    pub fn build_demo_info_file_path(demo_path: &Path) -> PathBuf {
        PathBuf::from(format!("{}.info", demo_path.display()))
    }

    pub fn build_partial_demo_path(demo_path: &Path) -> PathBuf {
        PathBuf::from(format!(
            "{}{}",
            demo_path.display(),
            PARTIAL_DOWNLOAD_EXTENSION
        ))
    }

    /// Validates and adds a single download to the queue, emitting `DownloadsAdded`.
    pub fn add_download(
        &mut self,
        download: Download,
        server: &WebSocketServer,
        backend: &dyn DownloadBackend,
    ) -> Result<(), ServerError> {
        let download_folder_path = backend.assert_and_get_download_folder_path()?;

        if self.is_match_already_in_queue(&download.match_id) {
            return Err(ServerError::MatchAlreadyInDownloadQueue);
        }

        if Self::is_match_already_downloaded(&download_folder_path, &download, backend) {
            return Err(ServerError::MatchAlreadyDownloaded);
        }

        if backend.is_download_link_expired(&download.demo_url)? {
            return Err(ServerError::DownloadLinkExpired);
        }

        let payload = vec![download.clone()];
        self.downloads.push_back(download);

        if let Ok(msg) = Message::from_typed(ServerPushMessageName::DownloadsAdded, &payload) {
            server.send_push_message(&msg);
        }

        Ok(())
    }

    /// Filters and adds multiple downloads, silently skipping duplicates, already-downloaded,
    /// and expired links (matching `download-queue.ts` lines 78-119).
    pub fn add_downloads(
        &mut self,
        downloads: Vec<Download>,
        server: &WebSocketServer,
        backend: &dyn DownloadBackend,
    ) -> Result<Vec<Download>, ServerError> {
        if downloads.is_empty() {
            return Ok(Vec::new());
        }

        let download_folder_path = backend.assert_and_get_download_folder_path()?;
        let mut valid_downloads = Vec::new();

        for download in downloads {
            if self.is_match_already_in_queue(&download.match_id)
                || valid_downloads
                    .iter()
                    .any(|d: &Download| d.match_id == download.match_id)
            {
                continue;
            }
            if Self::is_match_already_downloaded(&download_folder_path, &download, backend) {
                continue;
            }
            if backend.is_download_link_expired(&download.demo_url)? {
                continue;
            }
            valid_downloads.push(download);
        }

        if valid_downloads.is_empty() {
            return Ok(Vec::new());
        }

        for download in &valid_downloads {
            self.downloads.push_back(download.clone());
        }

        if let Ok(msg) =
            Message::from_typed(ServerPushMessageName::DownloadsAdded, &valid_downloads)
        {
            server.send_push_message(&msg);
        }

        Ok(valid_downloads)
    }

    pub fn has_downloads(&self) -> bool {
        self.current_download.is_some() || !self.downloads.is_empty()
    }

    pub fn get_downloads(&self) -> Vec<Download> {
        let mut all: Vec<Download> = self.downloads.iter().cloned().collect();
        if let Some(current) = &self.current_download {
            all.push(current.clone());
        }
        all
    }

    pub fn abort_download(&mut self, match_id: &str) {
        if let Some(controller) = self.abort_controllers_per_match_id.remove(match_id) {
            controller.abort();
        }
        self.downloads.retain(|d| d.match_id != match_id);
        if self
            .current_download
            .as_ref()
            .is_some_and(|d| d.match_id == match_id)
        {
            self.current_download = None;
        }
    }

    pub fn abort_downloads(&mut self) {
        for (_, controller) in self.abort_controllers_per_match_id.drain() {
            controller.abort();
        }
        self.downloads.clear();
        self.current_download = None;
    }

    /// Processes queued downloads one-by-one until the queue is empty.
    pub fn process_all_downloads(
        &mut self,
        server: &WebSocketServer,
        backend: &dyn DownloadBackend,
        mut analyses_listener: Option<&mut AnalysesListener>,
    ) {
        while self.current_download.is_none() && !self.downloads.is_empty() {
            let _ = self.process_next_download(
                server,
                backend,
                analyses_listener.as_deref_mut(),
            );
        }
    }

    /// Pops and processes the next queued download. Returns `Ok(true)` if one was dequeued.
    pub fn process_next_download(
        &mut self,
        server: &WebSocketServer,
        backend: &dyn DownloadBackend,
        analyses_listener: Option<&mut AnalysesListener>,
    ) -> Result<bool, ServerError> {
        if self.current_download.is_some() {
            return Ok(false);
        }
        let Some(current_download) = self.downloads.pop_front() else {
            return Ok(false);
        };
        if current_download.demo_url.is_empty() {
            return Ok(true);
        }

        self.current_download = Some(current_download.clone());
        let download_folder_path = match backend.assert_and_get_download_folder_path() {
            Ok(path) => path,
            Err(err) => {
                self.current_download = None;
                return Err(err);
            }
        };

        let controller = AbortController::new();
        let signal = controller.signal();
        self.abort_controllers_per_match_id
            .insert(current_download.match_id.clone(), controller);

        let demo_path = Self::build_demo_path(&download_folder_path, &current_download.file_name);
        let partial_demo_path = Self::build_partial_demo_path(&demo_path);
        let info_path = Self::build_demo_info_file_path(&demo_path);

        let result = self.execute_current_download(
            &current_download,
            &download_folder_path,
            &demo_path,
            &partial_demo_path,
            &info_path,
            &signal,
            server,
            backend,
            analyses_listener,
        );

        if let Err(error) = result {
            if !error.is_abort()
                && let Ok(msg) = Message::from_typed(
                    ServerPushMessageName::DownloadDemoError,
                    &current_download.match_id,
                )
            {
                server.send_push_message(&msg);
            }
            if error.is_invalid_demo_header()
                && let Ok(msg) = Message::from_typed(
                    ServerPushMessageName::DownloadDemoCorrupted,
                    &current_download.match_id,
                )
            {
                server.send_push_message(&msg);
            }
            let _ = backend.remove_path(&partial_demo_path);
            let _ = backend.remove_path(&demo_path);
            let _ = backend.remove_path(&info_path);
        }

        self.abort_controllers_per_match_id
            .remove(&current_download.match_id);
        self.current_download = None;
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_current_download(
        &self,
        current_download: &Download,
        download_folder_path: &Path,
        demo_path: &Path,
        partial_demo_path: &Path,
        info_path: &Path,
        signal: &AbortSignal,
        server: &WebSocketServer,
        backend: &dyn DownloadBackend,
        analyses_listener: Option<&mut AnalysesListener>,
    ) -> Result<(), ServerError> {
        // Remove any leftover partial downloads before starting.
        if let Ok(partials) =
            backend.find_partial_files(download_folder_path, PARTIAL_DOWNLOAD_EXTENSION)
        {
            for partial in partials {
                let _ = backend.remove_path(&partial);
            }
        }

        let archive_format = resolve_demo_archive_format(&current_download.demo_url)?;
        let mut current_progress: f64 = 0.0;
        let match_id = current_download.match_id.clone();

        let outcome = backend.fetch_and_extract_demo(
            &current_download.demo_url,
            archive_format,
            partial_demo_path,
            signal,
            &mut |received_bytes, total_bytes| {
                let total = total_bytes.max(1) as f64;
                let progress = (received_bytes as f64) / total;
                // Emit progress updates only every 1% or upon reaching 100%.
                if progress - current_progress >= 0.01 || progress >= 1.0 {
                    let payload = DownloadDemoProgressPayload {
                        match_id: match_id.clone(),
                        progress,
                    };
                    if let Ok(msg) =
                        Message::from_typed(ServerPushMessageName::DownloadDemoProgress, &payload)
                    {
                        server.send_push_message(&msg);
                    }
                    current_progress = progress;
                }
            },
        )?;

        if outcome == DownloadFetchOutcome::Expired404 {
            if let Ok(msg) = Message::from_typed(
                ServerPushMessageName::DownloadDemoExpired,
                &current_download.match_id,
            ) {
                server.send_push_message(&msg);
            }
            return Ok(());
        }

        backend.move_file(partial_demo_path, demo_path)?;

        if current_download.source == DownloadSource::Valve
            && let Some(protobuf_bytes) = &current_download.protobuf_bytes
        {
            backend
                .write_bytes(info_path, protobuf_bytes)
                .map_err(|err| ServerError::WriteDemoInfoFile(err.to_string()))?;
        }

        let mut demo = backend.get_demo_from_file_path(demo_path)?;
        demo.source = DemoSource::from(current_download.source);

        if current_download.source != DownloadSource::Valve {
            if let Some(match_date) = &current_download.match_date {
                demo.date = match_date.clone();
            }
            backend.insert_demos(std::slice::from_ref(&demo))?;
        }
        backend.insert_download_history(&current_download.match_id)?;

        let success_payload = DownloadDemoSuccess {
            demo_checksum: demo.checksum.clone(),
            download: current_download.clone(),
        };
        if let Ok(msg) =
            Message::from_typed(ServerPushMessageName::DownloadDemoSuccess, &success_payload)
        {
            server.send_push_message(&msg);
        }

        if backend
            .current_demos_folder_path()
            .as_deref()
            .is_some_and(|p| p == download_folder_path)
            && let Ok(loaded_demo) = backend.load_demo_by_path(demo_path)
            && let Ok(msg) = Message::from_typed(
                ServerPushMessageName::DownloadDemoInCurrentFolderLoaded,
                &loaded_demo,
            )
        {
            server.send_push_message(&msg);
        }

        if backend.analyze_downloaded_demos()
            && let Some(listener) = analyses_listener
        {
            listener.add_demos_to_analyses(
                std::slice::from_ref(&demo),
                AddDemosToAnalysesOptions::default(),
                server,
            );
        }

        Ok(())
    }

    fn is_match_already_in_queue(&self, match_id: &str) -> bool {
        self.current_download
            .as_ref()
            .is_some_and(|d| d.match_id == match_id)
            || self.downloads.iter().any(|d| d.match_id == match_id)
    }

    fn is_match_already_downloaded(
        download_folder_path: &Path,
        download: &Download,
        backend: &dyn DownloadBackend,
    ) -> bool {
        let demo_path = Self::build_demo_path(download_folder_path, &download.file_name);
        if !backend.path_exists(&demo_path) {
            return false;
        }
        if download.source == DownloadSource::Valve {
            let info_path = Self::build_demo_info_file_path(&demo_path);
            return backend.path_exists(&info_path);
        }
        true
    }
}
