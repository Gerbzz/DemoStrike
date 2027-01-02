// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/dowload-required-tooltip.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demo-from-share-code-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/download-demos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-folder-required.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending-downloads-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/reveal-demo-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/reveal-download-folder-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/see-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/watch-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-date.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-download-status.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-entry.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-result-text.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/sidebar/match-score.tsx

//! Pure-Rust props and view-models for shared downloads UI and sidebar components.

use serde::{Deserialize, Serialize};

use super::errors::{
    download_demo_error_message, download_demos_error_message, get_downloaded_demo_path,
    is_counter_strike_startable, share_code_error_message,
};
use super::types::{
    Download, DownloadStatus, DownloadsClientMessage, DownloadsError, DownloadsRoute, ErrorCode,
    Game, MatchResult, Status, TeamNumber, ToastModel, ToastType, format_duration_seconds,
    parse_utc_datetime,
};

/// Tooltip model from `dowload-required-tooltip.tsx` (filename typo preserved).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadRequiredTooltipModel {
    pub content: String,
    pub placement: String,
}

impl Default for DownloadRequiredTooltipModel {
    fn default() -> Self {
        Self {
            content: "You must download the demo first".to_owned(),
            placement: "top".to_owned(),
        }
    }
}

/// View-model for `download-demo-button.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadDemoButtonModel {
    pub download: Download,
    pub status: DownloadStatus,
    pub is_disabled: bool,
    pub tooltip: Option<String>,
    pub label: String,
}

impl DownloadDemoButtonModel {
    pub fn new(download: Download, status: DownloadStatus) -> Self {
        let mut is_disabled = true;
        let tooltip = match status {
            DownloadStatus::Expired => Some("Download link expired".to_owned()),
            DownloadStatus::Corrupted => {
                is_disabled = false;
                Some("The demo is corrupted".to_owned())
            }
            DownloadStatus::Downloading => Some("Download in progress".to_owned()),
            DownloadStatus::Downloaded => Some("Demo already downloaded".to_owned()),
            DownloadStatus::Error | DownloadStatus::NotDownloaded => {
                is_disabled = false;
                None
            }
        };

        Self {
            download,
            status,
            is_disabled,
            tooltip,
            label: "Download".to_owned(),
        }
    }

    pub fn click_message(&self) -> DownloadsClientMessage {
        DownloadsClientMessage::AddDownload(self.download.clone())
    }

    pub fn error_toast(error_code: ErrorCode) -> ToastModel {
        ToastModel {
            id: "download-demos-error".to_owned(),
            content: download_demo_error_message(error_code).to_owned(),
            toast_type: ToastType::Error,
        }
    }
}

/// State machine for `DownloadDemoFromShareCodeDialog`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareCodeDialogState {
    pub share_code: String,
    pub status: Status,
    pub error: Option<String>,
    pub cs_is_running: bool,
}

impl ShareCodeDialogState {
    pub const PLACEHOLDER: &'static str = "CSGO-XXXXX-XXXXX-XXXXX-XXXXX-XXXXX";

    pub fn is_share_code_empty(&self) -> bool {
        self.share_code.is_empty()
    }

    pub fn can_close(&self) -> bool {
        self.status != Status::Loading
    }

    pub fn is_submit_disabled(&self) -> bool {
        self.is_share_code_empty()
    }

    pub fn is_loading(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn set_share_code(&mut self, share_code: String) {
        self.share_code = share_code;
    }

    /// Evaluates submit guard; returns `Some(message)` when ready to dispatch immediately.
    pub fn begin_submit(&mut self, cs_running: bool) -> Option<DownloadsClientMessage> {
        if self.is_share_code_empty() {
            return None;
        }
        if cs_running {
            self.status = Status::Idle;
            self.cs_is_running = true;
            None
        } else {
            self.status = Status::Loading;
            self.cs_is_running = false;
            self.error = None;
            Some(DownloadsClientMessage::AddDownloadFromShareCode(
                self.share_code.clone(),
            ))
        }
    }

    pub fn confirm_while_cs_running(&mut self) -> DownloadsClientMessage {
        self.status = Status::Loading;
        self.cs_is_running = false;
        DownloadsClientMessage::AddDownloadFromShareCode(self.share_code.clone())
    }

    pub fn mark_error(&mut self, error_code: ErrorCode) {
        self.status = Status::Error;
        self.error = Some(share_code_error_message(error_code));
    }
}

/// View-model for `download-demos-button.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DownloadDemosButtonModel {
    pub downloads: Vec<Download>,
    pub loading_status: Status,
    pub is_disabled: bool,
    pub label: String,
}

impl DownloadDemosButtonModel {
    pub fn new(downloads: Vec<Download>, loading_status: Status) -> Self {
        let is_disabled = downloads.is_empty() || loading_status != Status::Success;
        Self {
            downloads,
            loading_status,
            is_disabled,
            label: "Download all".to_owned(),
        }
    }

    pub fn click_message(&self) -> DownloadsClientMessage {
        DownloadsClientMessage::AddDownloads(self.downloads.clone())
    }

    pub fn error_toast(error_code: ErrorCode) -> ToastModel {
        ToastModel {
            id: "download-demos-error".to_owned(),
            content: download_demos_error_message(error_code).to_owned(),
            toast_type: ToastType::Error,
        }
    }
}

/// View-model for `downloads-folder-required.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadsFolderRequiredModel {
    pub message: String,
    pub button_label: String,
}

impl Default for DownloadsFolderRequiredModel {
    fn default() -> Self {
        Self {
            message: "A downloads folder is required.".to_owned(),
            button_label: "Select downloads folder".to_owned(),
        }
    }
}

/// Tab descriptor rendered inside `downloads.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadsTabModel {
    pub route: DownloadsRoute,
    pub url: String,
    pub label: String,
    pub badge_count: Option<usize>,
}

/// View-model for `pending-downloads-link.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingDownloadsLinkModel {
    pub url: String,
    pub label: String,
    pub pending_download_count: usize,
}

impl PendingDownloadsLinkModel {
    pub fn new(pending_download_count: usize) -> Self {
        Self {
            url: DownloadsRoute::Pending.path().to_owned(),
            label: "Pending downloads".to_owned(),
            pending_download_count,
        }
    }
}

/// View-model for `downloads.tsx` top navigation shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadsShellModel {
    pub tabs: Vec<DownloadsTabModel>,
}

impl DownloadsShellModel {
    pub fn new(pending_download_count: usize) -> Self {
        let pending = PendingDownloadsLinkModel::new(pending_download_count);
        Self {
            tabs: vec![
                DownloadsTabModel {
                    route: DownloadsRoute::Valve,
                    url: DownloadsRoute::Valve.path().to_owned(),
                    label: "Valve".to_owned(),
                    badge_count: None,
                },
                DownloadsTabModel {
                    route: DownloadsRoute::Faceit,
                    url: DownloadsRoute::Faceit.path().to_owned(),
                    label: "FACEIT".to_owned(),
                    badge_count: None,
                },
                DownloadsTabModel {
                    route: DownloadsRoute::Renown,
                    url: DownloadsRoute::Renown.path().to_owned(),
                    label: "Renown".to_owned(),
                    badge_count: None,
                },
                DownloadsTabModel {
                    route: DownloadsRoute::FiveEPlay,
                    url: DownloadsRoute::FiveEPlay.path().to_owned(),
                    label: "5EPlay".to_owned(),
                    badge_count: None,
                },
                DownloadsTabModel {
                    route: DownloadsRoute::Pending,
                    url: pending.url,
                    label: pending.label,
                    badge_count: Some(pending.pending_download_count),
                },
            ],
        }
    }
}

/// View-model for `reveal-demo-in-explorer-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealDemoInExplorerButtonModel {
    pub demo_path: String,
    pub is_disabled: bool,
    pub tooltip: Option<DownloadRequiredTooltipModel>,
}

impl RevealDemoInExplorerButtonModel {
    pub fn try_new(
        download_folder_path: Option<&str>,
        demo_file_name: &str,
        download_status: DownloadStatus,
    ) -> Result<Self, DownloadsError> {
        let folder = download_folder_path
            .filter(|p| !p.is_empty())
            .ok_or(DownloadsError::DownloadFolderRequired)?;
        let is_disabled = download_status != DownloadStatus::Downloaded;
        Ok(Self {
            demo_path: format!("{folder}/{demo_file_name}.dem"),
            is_disabled,
            tooltip: is_disabled.then(DownloadRequiredTooltipModel::default),
        })
    }
}

/// View-model for `reveal-download-folder-in-explorer-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealDownloadFolderButtonModel {
    pub download_folder: Option<String>,
    pub is_disabled: bool,
    pub label: String,
    pub tooltip: Option<String>,
}

impl RevealDownloadFolderButtonModel {
    pub fn new(download_folder: Option<String>) -> Self {
        let is_disabled = download_folder.is_none();
        Self {
            download_folder,
            is_disabled,
            label: "Reveal download folder".to_owned(),
            tooltip: is_disabled
                .then(|| "A download folder is required. You can change it from settings.".to_owned()),
        }
    }
}

/// View-model for `see-demo-button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeeDemoButtonModel {
    pub demo_path: String,
    pub is_disabled: bool,
    pub tooltip: Option<DownloadRequiredTooltipModel>,
}

impl SeeDemoButtonModel {
    pub fn try_new(
        download_folder_path: Option<&str>,
        demo_file_name: &str,
        download_status: DownloadStatus,
    ) -> Result<Self, DownloadsError> {
        let folder = download_folder_path
            .filter(|p| !p.is_empty())
            .ok_or(DownloadsError::DownloadFolderRequired)?;
        let is_disabled = download_status != DownloadStatus::Downloaded;
        Ok(Self {
            demo_path: format!("{folder}/{demo_file_name}.dem"),
            is_disabled,
            tooltip: is_disabled.then(DownloadRequiredTooltipModel::default),
        })
    }
}

/// View-model for `watch-demo-button.tsx` (`None` when CS is not startable on the current OS).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchDemoButtonModel {
    pub demo_path: Option<String>,
    pub game: Game,
    pub is_disabled: bool,
    pub tooltip: Option<DownloadRequiredTooltipModel>,
}

impl WatchDemoButtonModel {
    pub fn build(
        download_folder_path: Option<&str>,
        demo_file_name: &str,
        download_status: DownloadStatus,
        game: Game,
        is_mac: bool,
    ) -> Option<Self> {
        if !is_counter_strike_startable(game, is_mac) {
            return None;
        }
        let is_disabled = download_status != DownloadStatus::Downloaded;
        Some(Self {
            demo_path: get_downloaded_demo_path(download_folder_path, demo_file_name),
            game,
            is_disabled,
            tooltip: is_disabled.then(DownloadRequiredTooltipModel::default),
        })
    }
}

/// View-model for `sidebar/match-date.tsx` formatted in UTC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchDateModel {
    pub raw_date: String,
    pub date_only_utc: String,
    pub full_datetime_utc: String,
}

impl MatchDateModel {
    pub fn from_iso(date: &str) -> Self {
        match parse_utc_datetime(date) {
            Some(dt) => Self {
                raw_date: date.to_owned(),
                date_only_utc: dt.format("%Y-%m-%d").to_string(),
                full_datetime_utc: dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            },
            None => Self {
                raw_date: date.to_owned(),
                date_only_utc: date.to_owned(),
                full_datetime_utc: date.to_owned(),
            },
        }
    }
}

/// Icon kind rendered by `sidebar/match-download-status.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MatchDownloadStatusIcon {
    ExclamationTriangle,
    Download,
    Spinner,
    Expired,
    FileCorrupted,
    CheckCircle,
}

/// View-model for `sidebar/match-download-status.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchDownloadStatusModel {
    pub status: DownloadStatus,
    pub icon: MatchDownloadStatusIcon,
    pub icon_size: u32,
    pub color_class: String,
    pub tooltip: String,
}

impl MatchDownloadStatusModel {
    pub fn new(status: DownloadStatus) -> Self {
        let (icon, color_class, tooltip) = match status {
            DownloadStatus::Error => (
                MatchDownloadStatusIcon::ExclamationTriangle,
                "text-red-400",
                "Error on download",
            ),
            DownloadStatus::NotDownloaded => (
                MatchDownloadStatusIcon::Download,
                "text-orange-400",
                "Not downloaded",
            ),
            DownloadStatus::Downloading => (
                MatchDownloadStatusIcon::Spinner,
                "",
                "Downloading…",
            ),
            DownloadStatus::Expired => (
                MatchDownloadStatusIcon::Expired,
                "text-orange-400",
                "Expired",
            ),
            DownloadStatus::Corrupted => (
                MatchDownloadStatusIcon::FileCorrupted,
                "text-orange-400",
                "Corrupted",
            ),
            DownloadStatus::Downloaded => (
                MatchDownloadStatusIcon::CheckCircle,
                "text-green-400",
                "Downloaded",
            ),
        };
        Self {
            status,
            icon,
            icon_size: 16,
            color_class: color_class.to_owned(),
            tooltip: tooltip.to_owned(),
        }
    }
}

/// View-model for `sidebar/match-result-text.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchResultTextModel {
    pub result: MatchResult,
    pub text: String,
    pub class_name: String,
}

impl MatchResultTextModel {
    pub fn new(result: MatchResult) -> Self {
        let (text, color) = match result {
            MatchResult::Defeat => ("Defeat", "text-red-400"),
            MatchResult::Victory => ("Victory", "text-green-400"),
            MatchResult::Tied => ("Tied", "text-blue-400"),
            MatchResult::Unplayed => ("Unplayed", "text-gray-800"),
        };
        Self {
            result,
            text: text.to_owned(),
            class_name: format!("text-caption {color}"),
        }
    }
}

/// View-model for `sidebar/match-score.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchScoreModel {
    pub score: i32,
    pub team_number: Option<TeamNumber>,
    pub use_team_text: bool,
}

impl MatchScoreModel {
    pub fn new(score: i32, team_number: Option<TeamNumber>) -> Self {
        Self {
            score,
            team_number,
            use_team_text: team_number.is_some(),
        }
    }
}

/// View-model for `sidebar/match-entry.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchEntryModel {
    pub match_id: String,
    pub is_selected: bool,
    pub result: MatchResult,
    pub result_text: MatchResultTextModel,
    pub border_left_class: String,
    pub download_status: Option<MatchDownloadStatusModel>,
    pub map_name: String,
    pub score_on_the_left: MatchScoreModel,
    pub score_on_the_right: MatchScoreModel,
    pub date: MatchDateModel,
    pub formatted_duration: String,
    pub duration_seconds: u32,
    pub game: Game,
}

impl MatchEntryModel {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        match_id: String,
        map_name: String,
        game: Game,
        date: &str,
        duration_seconds: u32,
        score_on_the_left: i32,
        score_on_the_right: i32,
        side_on_the_left: Option<TeamNumber>,
        side_on_the_right: Option<TeamNumber>,
        is_selected: bool,
        result: MatchResult,
        download_status: Option<DownloadStatus>,
    ) -> Self {
        let border_left_class = match result {
            MatchResult::Defeat => "border-l-red-700",
            MatchResult::Victory => "border-l-green-400",
            MatchResult::Tied => "border-l-blue-400",
            MatchResult::Unplayed => "border-l-gray-800",
        }
        .to_owned();

        Self {
            match_id,
            is_selected,
            result,
            result_text: MatchResultTextModel::new(result),
            border_left_class,
            download_status: download_status.map(MatchDownloadStatusModel::new),
            map_name,
            score_on_the_left: MatchScoreModel::new(score_on_the_left, side_on_the_left),
            score_on_the_right: MatchScoreModel::new(score_on_the_right, side_on_the_right),
            date: MatchDateModel::from_iso(date),
            formatted_duration: format_duration_seconds(duration_seconds),
            duration_seconds,
            game,
        }
    }
}
