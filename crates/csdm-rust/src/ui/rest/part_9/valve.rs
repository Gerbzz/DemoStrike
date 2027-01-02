// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/current-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/download-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/fetch-matches-confirmation.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/fetch-matches-error.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/last-matches-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/no-matches-found.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/sidebar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-current-steamid.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-error-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-match-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-player.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-selected-steam-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/use-valve-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/valve/valve-reducer.ts

//! Valve downloads reducer, selectors, download builder, and view-models.

use serde::{Deserialize, Serialize};

use super::actions::{DownloadsAction, DownloadsRootAction, PendingAction, ValveAction};
use super::components::{
    DownloadDemoButtonModel, DownloadDemosButtonModel, DownloadsFolderRequiredModel,
    MatchEntryModel, RevealDemoInExplorerButtonModel, SeeDemoButtonModel, WatchDemoButtonModel,
};
use super::errors::{get_boiler_error_message_from_error_code, get_downloaded_demo_path};
use super::types::{
    Download, DownloadSource, DownloadStatus, DownloadsClientMessage, DownloadsError, ErrorCode,
    Game, MatchResult, Status, TeamNumber, ValveDownload, ValveMatch, ValveMatchResult,
    ValvePlayer,
};

/// State slice matching `ValveState` (`valve-reducer.ts`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveState {
    pub status: Status,
    pub matches: Vec<ValveMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_match_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_steam_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_steam_id: Option<String>,
    pub error_code: Option<ErrorCode>,
}

/// Builds a `ValveDownload` from a `ValveMatch` (`build-download-from-valve-match.ts`).
pub fn build_download_from_valve_match(match_data: &ValveMatch) -> ValveDownload {
    ValveDownload {
        game: match_data.game,
        match_id: match_data.id.clone(),
        file_name: match_data.name.clone(),
        demo_url: match_data.demo_url.clone(),
        match_data: match_data.clone(),
    }
}

/// Pure reducer implementing `valveReducer`.
pub fn valve_reducer(mut state: ValveState, action: &DownloadsRootAction) -> ValveState {
    match action {
        DownloadsRootAction::Valve(ValveAction::FetchLastMatchesStart) => {
            state.status = Status::Loading;
            state.matches.clear();
            state.error_code = None;
            state
        }
        DownloadsRootAction::Valve(ValveAction::FetchLastMatchesSuccess { matches }) => {
            state.status = Status::Success;
            state.matches = matches.clone();
            if let Some(first_match) = matches.first() {
                state.selected_match_id = Some(first_match.id.clone());
                state.selected_steam_id = state.current_steam_id.clone();
            }
            state
        }
        DownloadsRootAction::Valve(ValveAction::FetchLastMatchesError { error_code }) => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
            state
        }
        DownloadsRootAction::Valve(ValveAction::CurrentSteamIdDetected { steam_id }) => {
            state.current_steam_id = Some(steam_id.clone());
            state.selected_steam_id = Some(steam_id.clone());
            state
        }
        DownloadsRootAction::Valve(ValveAction::SteamIdSelected { steam_id }) => {
            state.selected_steam_id = Some(steam_id.clone());
            state
        }
        DownloadsRootAction::Valve(ValveAction::MatchSelected { match_id }) => {
            state.selected_match_id = Some(match_id.clone());
            state.selected_steam_id = state.current_steam_id.clone();
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded { downloads }) => {
            for download in downloads {
                if download.source() != DownloadSource::Valve {
                    continue;
                }
                if let Some(m) = state
                    .matches
                    .iter_mut()
                    .find(|m| m.id == download.match_id())
                {
                    m.download_status = DownloadStatus::Downloading;
                }
            }
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoSuccess(payload)) => {
            if let Some(m) = state
                .matches
                .iter_mut()
                .find(|m| m.id == payload.download.match_id())
            {
                m.download_status = DownloadStatus::Downloaded;
            }
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoExpired { match_id }) => {
            if let Some(m) = state.matches.iter_mut().find(|m| m.id == *match_id) {
                m.download_status = DownloadStatus::Expired;
            }
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoCorrupted { match_id }) => {
            if let Some(m) = state.matches.iter_mut().find(|m| m.id == *match_id) {
                m.download_status = DownloadStatus::Corrupted;
            }
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadDemoError { match_id }) => {
            if let Some(m) = state.matches.iter_mut().find(|m| m.id == *match_id) {
                m.download_status = DownloadStatus::Error;
            }
            state
        }
        DownloadsRootAction::Pending(PendingAction::AbortDownload { match_id }) => {
            if let Some(m) = state.matches.iter_mut().find(|m| m.id == *match_id) {
                m.download_status = DownloadStatus::NotDownloaded;
            }
            state
        }
        DownloadsRootAction::Pending(PendingAction::AbortDownloads) => {
            for m in &mut state.matches {
                if m.download_status == DownloadStatus::Downloading {
                    m.download_status = DownloadStatus::NotDownloaded;
                }
            }
            state
        }
        DownloadsRootAction::DownloadFolderChanged => ValveState::default(),
        _ => state,
    }
}

/// Selector matching `useStatus`.
pub fn select_valve_status(state: &ValveState) -> Status {
    state.status
}

/// Selector matching `useErrorCode`.
pub fn select_valve_error_code(state: &ValveState) -> Option<ErrorCode> {
    state.error_code
}

/// Selector matching `useMatches`.
pub fn select_valve_matches(state: &ValveState) -> &[ValveMatch] {
    &state.matches
}

/// Strict selector matching `useCurrentSteamId`.
pub fn select_current_steam_id(state: &ValveState) -> Result<&str, DownloadsError> {
    state
        .current_steam_id
        .as_deref()
        .ok_or(DownloadsError::MissingCurrentValveSteamId)
}

/// Strict selector matching `useSelectedMatchId`.
pub fn select_valve_selected_match_id(state: &ValveState) -> Result<&str, DownloadsError> {
    state
        .selected_match_id
        .as_deref()
        .ok_or(DownloadsError::MissingSelectedValveMatchId)
}

/// Strict selector matching `useSelectedMatch`.
pub fn select_valve_selected_match(state: &ValveState) -> Result<&ValveMatch, DownloadsError> {
    let selected_id = select_valve_selected_match_id(state)?;
    state
        .matches
        .iter()
        .find(|m| m.id == selected_id)
        .ok_or(DownloadsError::MissingSelectedValveMatch)
}

/// Strict selector matching `useSelectedSteamId` (rejects `None` or empty string).
pub fn select_valve_selected_steam_id(state: &ValveState) -> Result<&str, DownloadsError> {
    state
        .selected_steam_id
        .as_deref()
        .filter(|id| !id.is_empty())
        .ok_or(DownloadsError::MissingSelectedSteamId)
}

/// Strict selector matching `useSelectedPlayer`.
pub fn select_valve_selected_player(state: &ValveState) -> Result<&ValvePlayer, DownloadsError> {
    let selected_match = select_valve_selected_match(state)?;
    let selected_steam_id = select_valve_selected_steam_id(state)?;
    selected_match
        .players
        .iter()
        .find(|player| player.steam_id == selected_steam_id)
        .ok_or(DownloadsError::MissingSelectedValvePlayer)
}

/// Computes `MatchResult` for a player, faithfully preserving upstream half-swap semantics:
/// `ValveMatchResult::{TWon, CtWon}` indicate the winning team at the *end* of the match.
pub fn get_valve_match_result_for_player(
    match_result: ValveMatchResult,
    player: Option<&ValvePlayer>,
) -> MatchResult {
    let Some(player) = player else {
        return MatchResult::Unplayed;
    };

    if match_result == ValveMatchResult::Tied {
        return MatchResult::Tied;
    }

    if match_result == ValveMatchResult::TWon && player.start_match_team_number == TeamNumber::Ct {
        return MatchResult::Victory;
    }

    if match_result == ValveMatchResult::CtWon && player.start_match_team_number == TeamNumber::T {
        return MatchResult::Victory;
    }

    MatchResult::Defeat
}

/// Builds sidebar entries for `valve/sidebar.tsx`.
pub fn build_valve_sidebar_entries(
    state: &ValveState,
) -> Result<Vec<MatchEntryModel>, DownloadsError> {
    let current_steam_id = select_current_steam_id(state)?;
    let selected_match_id = select_valve_selected_match_id(state)?;

    let entries = state
        .matches
        .iter()
        .map(|match_data| {
            let player = match_data
                .players
                .iter()
                .find(|p| p.steam_id == current_steam_id);
            let result = get_valve_match_result_for_player(match_data.result, player);

            let (score_left, score_right, side_left, side_right) = match player {
                Some(p) if p.start_match_team_number != TeamNumber::Ct => (
                    match_data.score_team_started_t,
                    match_data.score_team_started_ct,
                    TeamNumber::T,
                    TeamNumber::Ct,
                ),
                _ => (
                    match_data.score_team_started_ct,
                    match_data.score_team_started_t,
                    TeamNumber::Ct,
                    TeamNumber::T,
                ),
            };

            MatchEntryModel::new(
                match_data.id.clone(),
                match_data.map_name.clone(),
                match_data.game,
                &match_data.date,
                match_data.duration_in_seconds,
                score_left,
                score_right,
                Some(side_left),
                Some(side_right),
                selected_match_id == match_data.id,
                result,
                Some(match_data.download_status),
            )
        })
        .collect();

    Ok(entries)
}

/// View-model for `valve/action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValveActionBarModel {
    pub refresh_disabled: bool,
    pub download_all: DownloadDemosButtonModel,
    pub show_reveal_folder_button: bool,
    pub show_share_code_button: bool,
}

impl ValveActionBarModel {
    pub fn build(state: &ValveState) -> Self {
        let downloads = state
            .matches
            .iter()
            .map(|m| Download::Valve(build_download_from_valve_match(m)))
            .collect();
        Self {
            refresh_disabled: state.status == Status::Loading,
            download_all: DownloadDemosButtonModel::new(downloads, state.status),
            show_reveal_folder_button: true,
            show_share_code_button: true,
        }
    }

    pub fn fetch_message() -> DownloadsClientMessage {
        DownloadsClientMessage::FetchLastValveMatches
    }
}

/// View-model for `valve/download-demo-button.tsx`.
pub fn build_valve_download_demo_button(
    state: &ValveState,
) -> Result<DownloadDemoButtonModel, DownloadsError> {
    let selected_match = select_valve_selected_match(state)?;
    let download = Download::Valve(build_download_from_valve_match(selected_match));
    Ok(DownloadDemoButtonModel::new(
        download,
        selected_match.download_status,
    ))
}

/// View-model for `valve/current-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ValveCurrentMatchModel {
    pub match_id: String,
    pub game: Game,
    pub demo_path: Option<String>,
    pub selected_steam_id: String,
    pub share_code: String,
    pub demo_link_to_copy: Option<String>,
    pub download_button: DownloadDemoButtonModel,
    pub reveal_button: Option<RevealDemoInExplorerButtonModel>,
    pub see_demo_button: Option<SeeDemoButtonModel>,
    pub watch_demo_button: Option<WatchDemoButtonModel>,
}

impl ValveCurrentMatchModel {
    pub fn build(
        state: &ValveState,
        download_folder_path: Option<&str>,
        is_mac: bool,
    ) -> Result<Self, DownloadsError> {
        let match_data = select_valve_selected_match(state)?;
        let selected_player = select_valve_selected_player(state)?;
        let downloaded_demo_path = get_downloaded_demo_path(download_folder_path, &match_data.name);
        let demo_path = (match_data.download_status == DownloadStatus::Downloaded)
            .then_some(downloaded_demo_path)
            .flatten();

        Ok(Self {
            match_id: match_data.id.clone(),
            game: match_data.game,
            demo_path,
            selected_steam_id: selected_player.steam_id.clone(),
            share_code: match_data.sharecode.clone(),
            demo_link_to_copy: (!match_data.demo_url.is_empty())
                .then(|| match_data.demo_url.clone()),
            download_button: DownloadDemoButtonModel::new(
                Download::Valve(build_download_from_valve_match(match_data)),
                match_data.download_status,
            ),
            reveal_button: RevealDemoInExplorerButtonModel::try_new(
                download_folder_path,
                &match_data.name,
                match_data.download_status,
            )
            .ok(),
            see_demo_button: SeeDemoButtonModel::try_new(
                download_folder_path,
                &match_data.name,
                match_data.download_status,
            )
            .ok(),
            watch_demo_button: WatchDemoButtonModel::build(
                download_folder_path,
                &match_data.name,
                match_data.download_status,
                match_data.game,
                is_mac,
            ),
        })
    }
}

/// View-model for `valve/fetch-matches-confirmation.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValveFetchConfirmationModel {
    pub message: String,
    pub continue_label: String,
}

impl Default for ValveFetchConfirmationModel {
    fn default() -> Self {
        Self {
            message: "It will close Counter-Strike if it's running and start automatically for a few seconds.".to_owned(),
            continue_label: "Continue".to_owned(),
        }
    }
}

/// View-model for `valve/fetch-matches-error.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValveFetchErrorModel {
    pub error: String,
}

/// View-model for `valve/no-matches-found.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValveNoMatchesFoundModel {
    pub message: String,
}

impl Default for ValveNoMatchesFoundModel {
    fn default() -> Self {
        Self {
            message: "No matches found for the current Steam account.".to_owned(),
        }
    }
}

/// View-model for `valve/last-matches-loader.tsx` and `valve/last-matches.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ValveLastMatchesLoaderModel {
    FolderRequired(DownloadsFolderRequiredModel),
    Confirmation(ValveFetchConfirmationModel),
    Loading {
        message: String,
    },
    Error(ValveFetchErrorModel),
    NoMatches(ValveNoMatchesFoundModel),
    Loaded {
        action_bar: ValveActionBarModel,
        sidebar: Vec<MatchEntryModel>,
        current_match: Option<ValveCurrentMatchModel>,
    },
}

impl ValveLastMatchesLoaderModel {
    pub fn build(state: &ValveState, download_folder_path: Option<&str>, is_mac: bool) -> Self {
        if download_folder_path.is_none() {
            return Self::FolderRequired(DownloadsFolderRequiredModel::default());
        }

        match state.status {
            Status::Idle => Self::Confirmation(ValveFetchConfirmationModel::default()),
            Status::Loading => Self::Loading {
                message: "Fetching last matches…".to_owned(),
            },
            Status::Error => {
                let mut error_message = "An error occurred.".to_owned();
                if let Some(error_code) = state.error_code {
                    error_message =
                        get_boiler_error_message_from_error_code(&error_message, error_code);
                }
                Self::Error(ValveFetchErrorModel {
                    error: error_message,
                })
            }
            Status::Success => {
                if state.matches.is_empty() {
                    return Self::NoMatches(ValveNoMatchesFoundModel::default());
                }
                Self::Loaded {
                    action_bar: ValveActionBarModel::build(state),
                    sidebar: build_valve_sidebar_entries(state).unwrap_or_default(),
                    current_match: ValveCurrentMatchModel::build(
                        state,
                        download_folder_path,
                        is_mac,
                    )
                    .ok(),
                }
            }
        }
    }
}
