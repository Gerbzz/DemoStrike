// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/download-actions.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/download-entry.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads-list.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-downloads.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/remove-download-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/remove-downloads-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-download-progress.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-download-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-downloads.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-pending-download-count.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/use-pending-downloads-state.ts

//! Pending downloads reducer, queue selectors, and view-models.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::actions::{DownloadsAction, DownloadsRootAction, PendingAction};
use super::components::{
    DownloadsFolderRequiredModel, RevealDemoInExplorerButtonModel, SeeDemoButtonModel,
};
use super::types::{
    Download, DownloadStatus, DownloadsClientMessage, DownloadsFilter, Game, ToastModel, ToastType,
    format_duration_seconds,
};

/// State slice matching `PendingDownloadsState` (`pending-downloads-reducer.ts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PendingDownloadsState {
    pub downloads: Vec<Download>,
    pub progress: BTreeMap<String, f64>,
    pub status: BTreeMap<String, DownloadStatus>,
}

/// Pure reducer implementing `pendingDownloadsReducer`.
pub fn pending_downloads_reducer(
    mut state: PendingDownloadsState,
    action: &DownloadsRootAction,
) -> PendingDownloadsState {
    match action {
        DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded { downloads }) => {
            for download in downloads {
                let match_id = download.match_id().to_owned();
                state.progress.insert(match_id.clone(), 0.0);
                state.status.insert(match_id, DownloadStatus::NotDownloaded);
                let already_exists = state
                    .downloads
                    .iter()
                    .any(|existing| existing.match_id() == download.match_id());
                if !already_exists {
                    state.downloads.push(download.clone());
                }
            }
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoProgressChanged(payload)) => {
            state
                .progress
                .insert(payload.match_id.clone(), payload.progress);
            state
                .status
                .insert(payload.match_id.clone(), DownloadStatus::Downloading);
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoSuccess(payload)) => {
            state.status.insert(
                payload.download.match_id().to_owned(),
                DownloadStatus::Downloaded,
            );
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoError { match_id }) => {
            state.status.insert(match_id.clone(), DownloadStatus::Error);
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoExpired { match_id }) => {
            state
                .status
                .insert(match_id.clone(), DownloadStatus::Expired);
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoCorrupted { match_id }) => {
            state
                .status
                .insert(match_id.clone(), DownloadStatus::Corrupted);
            state
        }
        DownloadsRootAction::Pending(PendingAction::AbortDownload { match_id }) => {
            state.status.remove(match_id);
            state.progress.remove(match_id);
            state
                .downloads
                .retain(|download| download.match_id() != match_id);
            state
        }
        DownloadsRootAction::Pending(PendingAction::AbortDownloads) => {
            PendingDownloadsState::default()
        }
        DownloadsRootAction::InitializeAppSuccess(payload) => {
            for download in &payload.downloads {
                let already_exists = state
                    .downloads
                    .iter()
                    .any(|existing| existing.match_id() == download.match_id());
                if !already_exists {
                    state.downloads.push(download.clone());
                }
            }
            state
        }
        _ => state,
    }
}

/// Selector matching `useDownloadProgress`.
pub fn select_download_progress(state: &PendingDownloadsState) -> &BTreeMap<String, f64> {
    &state.progress
}

/// Selector matching `useDownloadStatus`.
pub fn select_download_status(state: &PendingDownloadsState) -> &BTreeMap<String, DownloadStatus> {
    &state.status
}

/// Selector matching `useDownloads`.
pub fn select_downloads(state: &PendingDownloadsState) -> &[Download] {
    &state.downloads
}

/// Selector matching `usePendingDownloadCount` (`NotDownloaded` or `Downloading`).
pub fn select_pending_download_count(state: &PendingDownloadsState) -> usize {
    state
        .status
        .values()
        .filter(|status| status.is_pending())
        .count()
}

/// Filters queued downloads by status, source, pending-only flag, and map name substring.
pub fn filter_pending_downloads<'a>(
    state: &'a PendingDownloadsState,
    filter: &DownloadsFilter,
) -> Vec<&'a Download> {
    state
        .downloads
        .iter()
        .filter(|download| {
            let status = state
                .status
                .get(download.match_id())
                .copied()
                .unwrap_or(DownloadStatus::NotDownloaded);
            filter.matches(download.source(), status, download.map_name())
        })
        .collect()
}

/// Returns status counts across all tracked downloads in `state.status`.
pub fn summarize_pending_statuses(state: &PendingDownloadsState) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for status in state.status.values() {
        let key = match status {
            DownloadStatus::NotDownloaded => "not-downloaded",
            DownloadStatus::Downloading => "downloading",
            DownloadStatus::Downloaded => "downloaded",
            DownloadStatus::Error => "error",
            DownloadStatus::Expired => "expired",
            DownloadStatus::Corrupted => "corrupted",
        };
        *counts.entry(key.to_owned()).or_insert(0) += 1;
    }
    counts
}

/// View-model for `pending/remove-download-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveDownloadButtonModel {
    pub match_id: String,
}

impl RemoveDownloadButtonModel {
    pub fn click_message(&self) -> DownloadsClientMessage {
        DownloadsClientMessage::AbortDownload(self.match_id.clone())
    }

    pub fn success_action(&self) -> PendingAction {
        PendingAction::AbortDownload {
            match_id: self.match_id.clone(),
        }
    }

    pub fn error_toast() -> ToastModel {
        ToastModel {
            id: "remove-download-error".to_owned(),
            content: "An error occurred".to_owned(),
            toast_type: ToastType::Error,
        }
    }
}

/// View-model for `pending/remove-downloads-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveDownloadsButtonModel {
    pub is_disabled: bool,
    pub label: String,
}

impl RemoveDownloadsButtonModel {
    pub fn new(download_count: usize) -> Self {
        Self {
            is_disabled: download_count == 0,
            label: "Remove downloads".to_owned(),
        }
    }

    pub fn click_message() -> DownloadsClientMessage {
        DownloadsClientMessage::AbortDownloads
    }

    pub fn success_action() -> PendingAction {
        PendingAction::AbortDownloads
    }

    pub fn error_toast() -> ToastModel {
        ToastModel {
            id: "remove-downloads-error".to_owned(),
            content: "An error occurred".to_owned(),
            toast_type: ToastType::Error,
        }
    }
}

/// Status icon shown in `pending/download-actions.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PendingStatusIcon {
    CheckCircle,
    Clock,
    FileCorrupted,
    ExclamationTriangle,
    Pending,
}

/// Bottom area rendered by `pending/download-actions.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PendingDownloadBottomContent {
    None,
    ProgressBar {
        percent: f64,
    },
    DownloadedActions {
        see_demo: Option<SeeDemoButtonModel>,
        reveal_demo: Option<RevealDemoInExplorerButtonModel>,
    },
    Message {
        text: String,
    },
}

/// View-model for `pending/download-actions.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadActionsModel {
    pub match_id: String,
    pub demo_file_name: String,
    pub status: DownloadStatus,
    pub progress_ratio: f64,
    pub status_icon: Option<PendingStatusIcon>,
    pub bottom_content: PendingDownloadBottomContent,
    pub remove_button: RemoveDownloadButtonModel,
}

impl DownloadActionsModel {
    pub fn build(
        state: &PendingDownloadsState,
        match_id: &str,
        demo_file_name: &str,
        download_folder_path: Option<&str>,
    ) -> Self {
        let progress_ratio = state.progress.get(match_id).copied().unwrap_or(0.0);
        let status = state
            .status
            .get(match_id)
            .copied()
            .unwrap_or(DownloadStatus::NotDownloaded);

        let (status_icon, bottom_content) = match status {
            DownloadStatus::Downloading => (
                None,
                PendingDownloadBottomContent::ProgressBar {
                    percent: progress_ratio * 100.0,
                },
            ),
            DownloadStatus::Downloaded => (
                Some(PendingStatusIcon::CheckCircle),
                PendingDownloadBottomContent::DownloadedActions {
                    see_demo: SeeDemoButtonModel::try_new(
                        download_folder_path,
                        demo_file_name,
                        status,
                    )
                    .ok(),
                    reveal_demo: RevealDemoInExplorerButtonModel::try_new(
                        download_folder_path,
                        demo_file_name,
                        status,
                    )
                    .ok(),
                },
            ),
            DownloadStatus::Expired => (
                Some(PendingStatusIcon::Clock),
                PendingDownloadBottomContent::Message {
                    text: "The download link has expired.".to_owned(),
                },
            ),
            DownloadStatus::Corrupted => (
                Some(PendingStatusIcon::FileCorrupted),
                PendingDownloadBottomContent::Message {
                    text: "The downloaded demo is corrupted. You can retry later.".to_owned(),
                },
            ),
            DownloadStatus::Error => (
                Some(PendingStatusIcon::ExclamationTriangle),
                PendingDownloadBottomContent::Message {
                    text: "An error occurred while downloading the demo.".to_owned(),
                },
            ),
            DownloadStatus::NotDownloaded => (
                Some(PendingStatusIcon::Pending),
                PendingDownloadBottomContent::None,
            ),
        };

        Self {
            match_id: match_id.to_owned(),
            demo_file_name: demo_file_name.to_owned(),
            status,
            progress_ratio,
            status_icon,
            bottom_content,
            remove_button: RemoveDownloadButtonModel {
                match_id: match_id.to_owned(),
            },
        }
    }
}

/// View-model for `pending/download-entry.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadEntryModel {
    pub match_id: String,
    pub map_name: String,
    pub game: Game,
    pub duration_seconds: u32,
    pub formatted_duration: String,
    pub date: String,
    pub demo_file_name: String,
    pub actions: DownloadActionsModel,
}

impl DownloadEntryModel {
    pub fn build(
        state: &PendingDownloadsState,
        download: &Download,
        download_folder_path: Option<&str>,
    ) -> Self {
        let duration_seconds = download.duration_in_seconds();
        Self {
            match_id: download.match_id().to_owned(),
            map_name: download.map_name().to_owned(),
            game: download.game(),
            duration_seconds,
            formatted_duration: format_duration_seconds(duration_seconds),
            date: download.date().to_owned(),
            demo_file_name: download.file_name().to_owned(),
            actions: DownloadActionsModel::build(
                state,
                download.match_id(),
                download.file_name(),
                download_folder_path,
            ),
        }
    }
}

/// View-model for `pending/action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingActionBarModel {
    pub show_share_code_button: bool,
    pub show_reveal_folder_button: bool,
    pub remove_downloads_button: RemoveDownloadsButtonModel,
}

impl PendingActionBarModel {
    pub fn new(download_count: usize) -> Self {
        Self {
            show_share_code_button: true,
            show_reveal_folder_button: true,
            remove_downloads_button: RemoveDownloadsButtonModel::new(download_count),
        }
    }
}

/// View-model for `pending/pending-downloads-list.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PendingDownloadsListModel {
    Empty { message: String },
    Entries { entries: Vec<DownloadEntryModel> },
}

impl PendingDownloadsListModel {
    pub fn build(state: &PendingDownloadsState, download_folder_path: Option<&str>) -> Self {
        if state.downloads.is_empty() {
            return Self::Empty {
                message: "No pending downloads.".to_owned(),
            };
        }
        Self::Entries {
            entries: state
                .downloads
                .iter()
                .map(|download| DownloadEntryModel::build(state, download, download_folder_path))
                .collect(),
        }
    }
}

/// View-model for `pending/pending-downloads.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum PendingDownloadsViewModel {
    FolderRequired(DownloadsFolderRequiredModel),
    Ready {
        action_bar: PendingActionBarModel,
        list: PendingDownloadsListModel,
    },
}

impl PendingDownloadsViewModel {
    pub fn build(state: &PendingDownloadsState, download_folder_path: Option<&str>) -> Self {
        if download_folder_path.is_none() {
            return Self::FolderRequired(DownloadsFolderRequiredModel::default());
        }
        Self::Ready {
            action_bar: PendingActionBarModel::new(state.downloads.len()),
            list: PendingDownloadsListModel::build(state, download_folder_path),
        }
    }
}
