// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/downloads-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/pending/pending-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/valve-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-actions.ts

//! Redux-style action enums matching every upstream action creator under `ui/downloads/`.

use serde::{Deserialize, Serialize};

use super::types::{
    DemoSummary, Download, DownloadDemoProgressPayload, DownloadDemoSuccess, ErrorCode,
    FaceitAccount, FaceitMatch, FiveEPlayAccount, FiveEPlayMatch, InitializeAppSuccessPayload,
    RenownAccount, RenownMatch, ValveMatch,
};

/// Shared download actions (`downloads-actions.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DownloadsAction {
    /// `downloads/downloadDemoError`
    DownloadDemoError { match_id: String },
    /// `downloads/downloadDemoExpired`
    DownloadDemoExpired { match_id: String },
    /// `downloads/downloadDemoSuccess`
    DownloadDemoSuccess(DownloadDemoSuccess),
    /// `downloads/downloadDemoCorrupted`
    DownloadDemoCorrupted { match_id: String },
    /// `downloads/downloadsAdded`
    DownloadsAdded { downloads: Vec<Download> },
    /// `downloads/downloadProgress`
    DownloadDemoProgressChanged(DownloadDemoProgressPayload),
    /// `downloads/demoDownloadedInCurrentFolderLoaded`
    DemoDownloadedInCurrentFolderLoaded(DemoSummary),
}

impl DownloadsAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::DownloadDemoError { .. } => "downloads/downloadDemoError",
            Self::DownloadDemoExpired { .. } => "downloads/downloadDemoExpired",
            Self::DownloadDemoSuccess(_) => "downloads/downloadDemoSuccess",
            Self::DownloadDemoCorrupted { .. } => "downloads/downloadDemoCorrupted",
            Self::DownloadsAdded { .. } => "downloads/downloadsAdded",
            Self::DownloadDemoProgressChanged(_) => "downloads/downloadProgress",
            Self::DemoDownloadedInCurrentFolderLoaded(_) => {
                "downloads/demoDownloadedInCurrentFolderLoaded"
            }
        }
    }
}

/// Pending queue actions (`pending/pending-actions.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PendingAction {
    /// `downloads/pending/abortDemoDownload`
    AbortDownload { match_id: String },
    /// `downloads/pending/abortDownloads`
    AbortDownloads,
}

impl PendingAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::AbortDownload { .. } => "downloads/pending/abortDemoDownload",
            Self::AbortDownloads => "downloads/pending/abortDownloads",
        }
    }
}

/// Valve downloads actions (`valve/valve-actions.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValveAction {
    /// `downloads/valve/fetchLastMatchesStart`
    FetchLastMatchesStart,
    /// `downloads/valve/fetchLastMatchesSuccess`
    FetchLastMatchesSuccess { matches: Vec<ValveMatch> },
    /// `downloads/valve/fetchLastMatchesError`
    FetchLastMatchesError { error_code: ErrorCode },
    /// `downloads/valve/currentSteamIdDetected`
    CurrentSteamIdDetected { steam_id: String },
    /// `downloads/valve/matchSelected`
    MatchSelected { match_id: String },
    /// `downloads/valve/steamIdSelected`
    SteamIdSelected { steam_id: String },
}

impl ValveAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::FetchLastMatchesStart => "downloads/valve/fetchLastMatchesStart",
            Self::FetchLastMatchesSuccess { .. } => "downloads/valve/fetchLastMatchesSuccess",
            Self::FetchLastMatchesError { .. } => "downloads/valve/fetchLastMatchesError",
            Self::CurrentSteamIdDetected { .. } => "downloads/valve/currentSteamIdDetected",
            Self::MatchSelected { .. } => "downloads/valve/matchSelected",
            Self::SteamIdSelected { .. } => "downloads/valve/steamIdSelected",
        }
    }
}

/// FACEIT downloads actions (`faceit/faceit-actions.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FaceitAction {
    /// `downloads/faceit/fetchLastMatchesStart`
    FetchLastMatchesStart,
    /// `downloads/faceit/fetchLastMatchesSuccess`
    FetchLastMatchesSuccess { matches: Vec<FaceitMatch> },
    /// `downloads/faceit/fetchLastMatchesError`
    FetchLastMatchesError { error_code: ErrorCode },
    /// `downloads/faceit/accountAdded`
    AccountAdded { account: FaceitAccount },
    /// `downloads/faceit/accountsUpdated`
    AccountsUpdated { accounts: Vec<FaceitAccount> },
    /// `downloads/faceit/matchSelected`
    MatchSelected { match_id: String },
}

impl FaceitAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::FetchLastMatchesStart => "downloads/faceit/fetchLastMatchesStart",
            Self::FetchLastMatchesSuccess { .. } => "downloads/faceit/fetchLastMatchesSuccess",
            Self::FetchLastMatchesError { .. } => "downloads/faceit/fetchLastMatchesError",
            Self::AccountAdded { .. } => "downloads/faceit/accountAdded",
            Self::AccountsUpdated { .. } => "downloads/faceit/accountsUpdated",
            Self::MatchSelected { .. } => "downloads/faceit/matchSelected",
        }
    }
}

/// 5EPlay downloads actions (`five-eplay/5eplay-actions.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FiveEPlayAction {
    /// `downloads/5eplay/fetchLastMatchesStart`
    FetchLastMatchesStart,
    /// `downloads/5eplay/fetchLastMatchesSuccess`
    FetchLastMatchesSuccess { matches: Vec<FiveEPlayMatch> },
    /// `downloads/5eplay/fetchLastMatchesError`
    FetchLastMatchesError { error_code: ErrorCode },
    /// `downloads/5eplay/accountAdded`
    AccountAdded { account: FiveEPlayAccount },
    /// `downloads/5eplay/accountsUpdated`
    AccountsUpdated { accounts: Vec<FiveEPlayAccount> },
    /// `downloads/5eplay/matchSelected`
    MatchSelected { match_id: String },
}

impl FiveEPlayAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::FetchLastMatchesStart => "downloads/5eplay/fetchLastMatchesStart",
            Self::FetchLastMatchesSuccess { .. } => "downloads/5eplay/fetchLastMatchesSuccess",
            Self::FetchLastMatchesError { .. } => "downloads/5eplay/fetchLastMatchesError",
            Self::AccountAdded { .. } => "downloads/5eplay/accountAdded",
            Self::AccountsUpdated { .. } => "downloads/5eplay/accountsUpdated",
            Self::MatchSelected { .. } => "downloads/5eplay/matchSelected",
        }
    }
}

/// Renown downloads actions (`renown/renown-actions.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RenownAction {
    /// `downloads/renown/fetchLastMatchesStart`
    FetchLastMatchesStart,
    /// `downloads/renown/fetchLastMatchesSuccess`
    FetchLastMatchesSuccess { matches: Vec<RenownMatch> },
    /// `downloads/renown/fetchLastMatchesError`
    FetchLastMatchesError { error_code: ErrorCode },
    /// `downloads/renown/accountAdded`
    AccountAdded { account: RenownAccount },
    /// `downloads/renown/accountsUpdated`
    AccountsUpdated { accounts: Vec<RenownAccount> },
    /// `downloads/renown/matchSelected`
    MatchSelected { match_id: String },
}

impl RenownAction {
    pub fn action_type(&self) -> &'static str {
        match self {
            Self::FetchLastMatchesStart => "downloads/renown/fetchLastMatchesStart",
            Self::FetchLastMatchesSuccess { .. } => "downloads/renown/fetchLastMatchesSuccess",
            Self::FetchLastMatchesError { .. } => "downloads/renown/fetchLastMatchesError",
            Self::AccountAdded { .. } => "downloads/renown/accountAdded",
            Self::AccountsUpdated { .. } => "downloads/renown/accountsUpdated",
            Self::MatchSelected { .. } => "downloads/renown/matchSelected",
        }
    }
}

/// Unified action envelope routed through `downloads_reducer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DownloadsRootAction {
    Downloads(DownloadsAction),
    Pending(PendingAction),
    Valve(ValveAction),
    Faceit(FaceitAction),
    FiveEPlay(FiveEPlayAction),
    Renown(RenownAction),
    /// Cross-slice bootstrap action (`csdm/ui/bootstrap/bootstrap-actions`).
    InitializeAppSuccess(InitializeAppSuccessPayload),
    /// Cross-slice settings action (`csdm/ui/settings/settings-actions`).
    DownloadFolderChanged,
}
