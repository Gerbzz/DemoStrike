// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/server-push-message-name.ts

use std::fmt;
use std::str::FromStr;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::game_client_message_name::GameVideoSequencePayload;
use super::shared_server_message_name::{SharedServerMessageName, SharedServerMessagePayload};
use super::super::counter_strike::CounterStrikeErrorPayload;
use super::super::types::{
    Analysis, DemoRecord, Download, DownloadDemoProgressPayload, DownloadDemoSuccess, ErrorCode,
    ExportDemoPlayersVoiceErrorPayload, ExportDemoPlayersVoiceProgressPayload,
    ExportToXlsxProgressPayload, ExportToXlsxSuccessPayload, LoadDemosProgress, ValveMatchRecord,
    Video,
};

/// Message names pushed from the WebSocket server to the renderer Electron process
/// and connected CLI processes, including shared server messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ServerPushMessageName {
    #[serde(rename = "settings-updated")]
    SettingsUpdated,
    #[serde(rename = "optimize-database-success")]
    OptimizeDatabaseSuccess,
    #[serde(rename = "demos-to-fetch-progress")]
    FetchDemosProgress,
    #[serde(rename = "navigate-to-demo")]
    NavigateToDemo,
    #[serde(rename = "navigate-to-match")]
    NavigateToMatch,
    #[serde(rename = "demos-added-to-analyses")]
    DemosAddedToAnalyses,
    #[serde(rename = "demos-removed-from-analyses")]
    DemosRemovedFromAnalyses,
    #[serde(rename = "video-added-to-queue")]
    VideoAddedToQueue,
    #[serde(rename = "videos-removed-from-queue")]
    VideosRemovedFromQueue,
    #[serde(rename = "video-updated")]
    VideoUpdated,
    #[serde(rename = "video-queue-paused")]
    VideoQueuePaused,
    #[serde(rename = "video-queue-resumed")]
    VideoQueueResumed,
    #[serde(rename = "analysis-status-changed")]
    AnalysisUpdated,
    #[serde(rename = "inserting-match-positions")]
    InsertingMatchPositions,
    #[serde(rename = "match-inserted")]
    MatchInserted,
    #[serde(rename = "fetch-last-valve-matches-start")]
    FetchLastValveMatchesStart,
    #[serde(rename = "fetch-last-valve-matches-success")]
    FetchLastValveMatchesSuccess,
    #[serde(rename = "fetch-last-valve-matches-error")]
    FetchLastValveMatchesError,
    #[serde(rename = "fetch-last-valve-matches-steam-id-detected")]
    FetchLastValveMatchesSteamIdDetected,
    #[serde(rename = "downloads-added")]
    DownloadsAdded,
    #[serde(rename = "download-demo-expired")]
    DownloadDemoExpired,
    #[serde(rename = "download-demo-progress")]
    DownloadDemoProgress,
    #[serde(rename = "download-demo-corrupted")]
    DownloadDemoCorrupted,
    #[serde(rename = "download-error")]
    DownloadDemoError,
    #[serde(rename = "download-demo-success")]
    DownloadDemoSuccess,
    #[serde(rename = "downloaded-demo-in-current-folder-loaded")]
    DownloadDemoInCurrentFolderLoaded,
    #[serde(rename = "export-to-xslx-progress")]
    ExportToXlsxProgress,
    #[serde(rename = "export-to-xslx-sheet-progress")]
    ExportToXlsxSheetProgress,
    #[serde(rename = "export-to-xslx-success")]
    ExportToXlsxSuccess,
    #[serde(rename = "export-to-xslx-error")]
    ExportToXlsxError,
    #[serde(rename = "export-demo-players-voice-progress")]
    ExportDemoPlayersVoiceProgress,
    #[serde(rename = "export-demo-players-voice-done")]
    ExportDemoPlayersVoiceDone,
    #[serde(rename = "export-demo-players-voice-error")]
    ExportDemoPlayersVoiceError,
    #[serde(rename = "starting-counter-strike")]
    StartingCounterStrike,
    #[serde(rename = "counter-strike-error")]
    CounterStrikeError,
    #[serde(rename = "reset-tables-state-success")]
    ResetTablesStateSuccess,
    #[serde(rename = "ignored-steam-accounts-changed")]
    IgnoredSteamAccountsChanged,
    #[serde(rename = "team-names-updated")]
    TeamNamesUpdated,
    #[serde(rename = "add-video-sequence")]
    AddVideoSequence,
    #[serde(rename = "reply")]
    Reply,
    #[serde(rename = "reply-error")]
    ReplyError,
    #[serde(rename = "new-banned-accounts")]
    NewBannedAccounts,
    #[serde(rename = "new-banned-accounts-error")]
    NewBannedAccountsError,
}

impl ServerPushMessageName {
    pub const ALL: [ServerPushMessageName; 43] = [
        Self::SettingsUpdated,
        Self::OptimizeDatabaseSuccess,
        Self::FetchDemosProgress,
        Self::NavigateToDemo,
        Self::NavigateToMatch,
        Self::DemosAddedToAnalyses,
        Self::DemosRemovedFromAnalyses,
        Self::VideoAddedToQueue,
        Self::VideosRemovedFromQueue,
        Self::VideoUpdated,
        Self::VideoQueuePaused,
        Self::VideoQueueResumed,
        Self::AnalysisUpdated,
        Self::InsertingMatchPositions,
        Self::MatchInserted,
        Self::FetchLastValveMatchesStart,
        Self::FetchLastValveMatchesSuccess,
        Self::FetchLastValveMatchesError,
        Self::FetchLastValveMatchesSteamIdDetected,
        Self::DownloadsAdded,
        Self::DownloadDemoExpired,
        Self::DownloadDemoProgress,
        Self::DownloadDemoCorrupted,
        Self::DownloadDemoError,
        Self::DownloadDemoSuccess,
        Self::DownloadDemoInCurrentFolderLoaded,
        Self::ExportToXlsxProgress,
        Self::ExportToXlsxSheetProgress,
        Self::ExportToXlsxSuccess,
        Self::ExportToXlsxError,
        Self::ExportDemoPlayersVoiceProgress,
        Self::ExportDemoPlayersVoiceDone,
        Self::ExportDemoPlayersVoiceError,
        Self::StartingCounterStrike,
        Self::CounterStrikeError,
        Self::ResetTablesStateSuccess,
        Self::IgnoredSteamAccountsChanged,
        Self::TeamNamesUpdated,
        Self::AddVideoSequence,
        Self::Reply,
        Self::ReplyError,
        Self::NewBannedAccounts,
        Self::NewBannedAccountsError,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SettingsUpdated => "settings-updated",
            Self::OptimizeDatabaseSuccess => "optimize-database-success",
            Self::FetchDemosProgress => "demos-to-fetch-progress",
            Self::NavigateToDemo => "navigate-to-demo",
            Self::NavigateToMatch => "navigate-to-match",
            Self::DemosAddedToAnalyses => "demos-added-to-analyses",
            Self::DemosRemovedFromAnalyses => "demos-removed-from-analyses",
            Self::VideoAddedToQueue => "video-added-to-queue",
            Self::VideosRemovedFromQueue => "videos-removed-from-queue",
            Self::VideoUpdated => "video-updated",
            Self::VideoQueuePaused => "video-queue-paused",
            Self::VideoQueueResumed => "video-queue-resumed",
            Self::AnalysisUpdated => "analysis-status-changed",
            Self::InsertingMatchPositions => "inserting-match-positions",
            Self::MatchInserted => "match-inserted",
            Self::FetchLastValveMatchesStart => "fetch-last-valve-matches-start",
            Self::FetchLastValveMatchesSuccess => "fetch-last-valve-matches-success",
            Self::FetchLastValveMatchesError => "fetch-last-valve-matches-error",
            Self::FetchLastValveMatchesSteamIdDetected => {
                "fetch-last-valve-matches-steam-id-detected"
            }
            Self::DownloadsAdded => "downloads-added",
            Self::DownloadDemoExpired => "download-demo-expired",
            Self::DownloadDemoProgress => "download-demo-progress",
            Self::DownloadDemoCorrupted => "download-demo-corrupted",
            Self::DownloadDemoError => "download-error",
            Self::DownloadDemoSuccess => "download-demo-success",
            Self::DownloadDemoInCurrentFolderLoaded => "downloaded-demo-in-current-folder-loaded",
            Self::ExportToXlsxProgress => "export-to-xslx-progress",
            Self::ExportToXlsxSheetProgress => "export-to-xslx-sheet-progress",
            Self::ExportToXlsxSuccess => "export-to-xslx-success",
            Self::ExportToXlsxError => "export-to-xslx-error",
            Self::ExportDemoPlayersVoiceProgress => "export-demo-players-voice-progress",
            Self::ExportDemoPlayersVoiceDone => "export-demo-players-voice-done",
            Self::ExportDemoPlayersVoiceError => "export-demo-players-voice-error",
            Self::StartingCounterStrike => "starting-counter-strike",
            Self::CounterStrikeError => "counter-strike-error",
            Self::ResetTablesStateSuccess => "reset-tables-state-success",
            Self::IgnoredSteamAccountsChanged => "ignored-steam-accounts-changed",
            Self::TeamNamesUpdated => "team-names-updated",
            Self::AddVideoSequence => "add-video-sequence",
            Self::Reply => "reply",
            Self::ReplyError => "reply-error",
            Self::NewBannedAccounts => "new-banned-accounts",
            Self::NewBannedAccountsError => "new-banned-accounts-error",
        }
    }

    pub const fn to_shared(self) -> Option<SharedServerMessageName> {
        match self {
            Self::Reply => Some(SharedServerMessageName::Reply),
            Self::ReplyError => Some(SharedServerMessageName::ReplyError),
            Self::NewBannedAccounts => Some(SharedServerMessageName::NewBannedAccounts),
            Self::NewBannedAccountsError => Some(SharedServerMessageName::NewBannedAccountsError),
            _ => None,
        }
    }
}

impl From<SharedServerMessageName> for ServerPushMessageName {
    fn from(shared: SharedServerMessageName) -> Self {
        match shared {
            SharedServerMessageName::Reply => Self::Reply,
            SharedServerMessageName::ReplyError => Self::ReplyError,
            SharedServerMessageName::NewBannedAccounts => Self::NewBannedAccounts,
            SharedServerMessageName::NewBannedAccountsError => Self::NewBannedAccountsError,
        }
    }
}

impl fmt::Display for ServerPushMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ServerPushMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown ServerPushMessageName: {s}"))
    }
}

/// Typed push payloads matching `ServerPushMessagePayload` in TypeScript.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ServerPushMessagePayload {
    Empty,
    Settings(Value),
    LoadDemosProgress(LoadDemosProgress),
    StringValue(String),
    StringList(Vec<String>),
    Analyses(Vec<Analysis>),
    Analysis(Analysis),
    Video(Box<Video>),
    MatchTable(Value),
    ValveMatches(Vec<ValveMatchRecord>),
    ErrorCode(ErrorCode),
    Downloads(Vec<Download>),
    DownloadProgress(DownloadDemoProgressPayload),
    DownloadSuccess(DownloadDemoSuccess),
    Demo(DemoRecord),
    ExportToXlsxProgress(ExportToXlsxProgressPayload),
    ExportToXlsxSuccess(ExportToXlsxSuccessPayload),
    ExportDemoPlayersVoiceProgress(ExportDemoPlayersVoiceProgressPayload),
    ExportDemoPlayersVoiceError(ExportDemoPlayersVoiceErrorPayload),
    CounterStrikeError(CounterStrikeErrorPayload),
    TeamNamesUpdated(usize),
    AddVideoSequence(GameVideoSequencePayload),
    Shared(SharedServerMessagePayload),
}

/// Callback signature matching `ServerPushListener` in TypeScript.
pub type ServerPushListener = Arc<dyn Fn(Option<Value>) + Send + Sync>;
