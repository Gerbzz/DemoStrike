// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/current-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/faceit-scoreboard-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/last-matches-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/no-faceit-account.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/scoreboard.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/sidebar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-current-faceit-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-current-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-scoreboard-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-faceit-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-fetch-last-faceit-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-selected-match-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/faceit/use-update-current-faceit-account.tsx

//! FACEIT downloads reducer, selectors, scoreboard columns, and view-models.

use serde::{Deserialize, Serialize};

use super::actions::{DownloadsAction, DownloadsRootAction, FaceitAction, PendingAction};
use super::components::{
    DownloadDemoButtonModel, DownloadDemosButtonModel, DownloadsFolderRequiredModel,
    MatchEntryModel, RevealDemoInExplorerButtonModel, SeeDemoButtonModel, WatchDemoButtonModel,
};
use super::errors::faceit_fetch_error_message;
use super::types::{
    ColumnDef, ColumnFormatter, ColumnSortKind, DEFAULT_TABLE_ROW_HEIGHT, Download,
    DownloadSource, DownloadStatus, DownloadsClientMessage, DownloadsError, ErrorCode,
    FaceitAccount, FaceitDownload, FaceitMatch, FaceitPlayer, MatchResult, ScoreboardCellKind,
    SelectOption, SortDirection, SortSpec, Status, ToastModel, ToastType,
};

/// State slice matching `FaceitState` (`faceit-reducer.ts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitState {
    pub status: Status,
    pub accounts: Vec<FaceitAccount>,
    pub matches: Vec<FaceitMatch>,
    pub error_code: Option<ErrorCode>,
    pub selected_match_id: Option<String>,
}

/// Pure reducer implementing `faceitReducer`.
pub fn faceit_reducer(mut state: FaceitState, action: &DownloadsRootAction) -> FaceitState {
    match action {
        DownloadsRootAction::Faceit(FaceitAction::FetchLastMatchesStart) => {
            state.status = Status::Loading;
            state
        }
        DownloadsRootAction::Faceit(FaceitAction::FetchLastMatchesSuccess { matches }) => {
            state.status = Status::Success;
            state.matches = matches.clone();
            if let Some(first_match) = matches.first() {
                state.selected_match_id = Some(first_match.id.clone());
            }
            state
        }
        DownloadsRootAction::Faceit(FaceitAction::FetchLastMatchesError { error_code }) => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
            state
        }
        DownloadsRootAction::Faceit(FaceitAction::MatchSelected { match_id }) => {
            state.selected_match_id = Some(match_id.clone());
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded { downloads }) => {
            for download in downloads {
                if download.source() != DownloadSource::Faceit {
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
        DownloadsRootAction::InitializeAppSuccess(payload) => {
            state.accounts = payload.faceit_accounts.clone();
            state
        }
        DownloadsRootAction::Faceit(FaceitAction::AccountAdded { account }) => {
            state.accounts.push(account.clone());
            state
        }
        DownloadsRootAction::Faceit(FaceitAction::AccountsUpdated { accounts }) => FaceitState {
            accounts: accounts.clone(),
            ..FaceitState::default()
        },
        DownloadsRootAction::DownloadFolderChanged => FaceitState::default(),
        _ => state,
    }
}

/// Selector matching `useFaceitAccounts`.
pub fn select_faceit_accounts(state: &FaceitState) -> &[FaceitAccount] {
    &state.accounts
}

/// Selector matching `useCurrentFaceitAccount`.
pub fn select_current_faceit_account(state: &FaceitState) -> Option<&FaceitAccount> {
    state.accounts.iter().find(|account| account.is_current)
}

/// Selector matching `useFaceitMatches`.
pub fn select_faceit_matches(state: &FaceitState) -> &[FaceitMatch] {
    &state.matches
}

/// Selector matching `useFaceitStatus`.
pub fn select_faceit_status(state: &FaceitState) -> Status {
    state.status
}

/// Selector matching `useSelectedMatchId`.
pub fn select_faceit_selected_match_id(state: &FaceitState) -> Option<&str> {
    state.selected_match_id.as_deref()
}

/// Strict selector matching `useCurrentMatch`.
pub fn select_current_faceit_match(state: &FaceitState) -> Result<&FaceitMatch, DownloadsError> {
    let selected_id = select_faceit_selected_match_id(state)
        .ok_or(DownloadsError::SelectedMatchNotFound)?;
    state
        .matches
        .iter()
        .find(|m| m.id == selected_id)
        .ok_or(DownloadsError::SelectedMatchNotFound)
}

/// Builds the IPC message emitted by `useFetchLastFaceitMatches`.
pub fn faceit_fetch_matches_message(state: &FaceitState) -> Option<DownloadsClientMessage> {
    select_current_faceit_account(state)
        .map(|account| DownloadsClientMessage::FetchLastFaceitMatches(account.id.clone()))
}

/// Builds the IPC message and error toast contract for `useUpdateCurrentFaceitAccount`.
pub fn update_current_faceit_account_message(account_id: &str) -> DownloadsClientMessage {
    DownloadsClientMessage::UpdateCurrentFaceitAccount(account_id.to_owned())
}

pub fn update_current_faceit_account_error_toast() -> ToastModel {
    ToastModel {
        id: "update-current-faceit-account-error".to_owned(),
        content: "An error occurred".to_owned(),
        toast_type: ToastType::Error,
    }
}

/// Wraps a `FaceitMatch` as a `FaceitDownload`.
pub fn build_download_from_faceit_match(match_data: &FaceitMatch) -> FaceitDownload {
    FaceitDownload {
        game: match_data.game,
        match_id: match_data.id.clone(),
        file_name: match_data.id.clone(),
        demo_url: match_data.demo_url.clone(),
        match_data: match_data.clone(),
    }
}

/// Computes `MatchResult` for `faceit/sidebar.tsx`.
pub fn get_faceit_match_result(
    current_account: Option<&FaceitAccount>,
    match_data: &FaceitMatch,
) -> MatchResult {
    let Some(account) = current_account else {
        return MatchResult::Unplayed;
    };
    let Some(player) = match_data.players.iter().find(|p| p.id == account.id) else {
        return MatchResult::Unplayed;
    };
    if match_data.winner_id == player.team_id {
        MatchResult::Victory
    } else {
        MatchResult::Defeat
    }
}

/// Avatar cell props (`faceit/avatar-cell.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitAvatarCellModel {
    pub avatar_url: String,
    pub player_name: String,
}

impl From<&FaceitPlayer> for FaceitAvatarCellModel {
    fn from(player: &FaceitPlayer) -> Self {
        Self {
            avatar_url: player.avatar_url.clone(),
            player_name: player.name.clone(),
        }
    }
}

/// Scoreboard context menu model (`faceit/faceit-scoreboard-context-menu.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FaceitScoreboardContextMenuModel {
    pub player_nickname: String,
}

/// Column definitions mirroring `useFaceitScoreboardColumns`.
pub fn faceit_scoreboard_columns() -> Vec<ColumnDef> {
    let mut kd_diff = ColumnDef::basic(
        "kill-death-diff",
        "killCount",
        "K/D diff",
        "Kill/Death difference",
    );
    kd_diff.cell_kind = ScoreboardCellKind::KillDeathDiff;
    kd_diff.sort_kind = ColumnSortKind::KillDeathDiff;

    let mut kd_ratio = ColumnDef::basic(
        "kill-death-ratio",
        "killDeathRatio",
        "K/D",
        "Kill-Death Ratio",
    );
    kd_ratio.formatter = ColumnFormatter::Round1Decimal;

    let mut hs_percent = ColumnDef::basic(
        "headshot-percent",
        "headshotPercentage",
        "HS%",
        "Headshot Percentage",
    );
    hs_percent.formatter = ColumnFormatter::Round1Decimal;

    vec![
        ColumnDef {
            id: "avatar".to_owned(),
            accessor: "avatarUrl".to_owned(),
            header_text: String::new(),
            header_tooltip: "Avatar".to_owned(),
            visibility_text: None,
            width: DEFAULT_TABLE_ROW_HEIGHT,
            max_width: None,
            text_align: None,
            cell_kind: ScoreboardCellKind::Avatar,
            sort_kind: ColumnSortKind::Default,
            formatter: ColumnFormatter::None,
            no_padding: true,
            allow_move: false,
            allow_resize: false,
            allow_sort: false,
        },
        ColumnDef {
            id: "name".to_owned(),
            accessor: "name".to_owned(),
            header_text: "Name".to_owned(),
            header_tooltip: "Name".to_owned(),
            visibility_text: None,
            width: 300,
            max_width: None,
            text_align: None,
            cell_kind: ScoreboardCellKind::Default,
            sort_kind: ColumnSortKind::Default,
            formatter: ColumnFormatter::None,
            no_padding: false,
            allow_move: true,
            allow_resize: true,
            allow_sort: true,
        },
        ColumnDef::basic("kill-count", "killCount", "K", "Kills"),
        ColumnDef::basic("assist-count", "assistCount", "A", "Assists"),
        ColumnDef::basic("death-count", "deathCount", "D", "Deaths"),
        kd_diff,
        kd_ratio,
        ColumnDef::basic("headshot-count", "headshotCount", "HS", "Headshot"),
        hs_percent,
        ColumnDef::basic("mvp", "mvpCount", "MVP", "Most Valuable Player"),
        ColumnDef::basic("3k-count", "threeKillCount", "3K", "3-kill rounds"),
        ColumnDef::basic("4k-count", "fourKillCount", "4K", "4-kill rounds"),
        ColumnDef::basic("5k-count", "fiveKillCount", "5K", "5-kill rounds"),
    ]
}

/// View-model for `faceit/scoreboard.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitScoreboardModel {
    pub team_name: String,
    pub team_score: i32,
    pub score_opposite_team: i32,
    pub players: Vec<FaceitPlayer>,
    pub columns: Vec<ColumnDef>,
    pub sorted_column: SortSpec,
    pub fixed_columns_width: bool,
}

/// View-model for `faceit/match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitMatchViewModel {
    pub show_warning: bool,
    pub scoreboards: Vec<FaceitScoreboardModel>,
}

impl FaceitMatchViewModel {
    pub fn build(match_data: &FaceitMatch) -> Self {
        let columns = faceit_scoreboard_columns();
        let scoreboards = match_data
            .teams
            .iter()
            .enumerate()
            .map(|(index, team)| {
                let opposite_score = if index == 0 && match_data.teams.len() > 1 {
                    match_data.teams[1].score
                } else {
                    match_data.teams[0].score
                };
                let players = match_data
                    .players
                    .iter()
                    .filter(|player| player.team_name == team.name)
                    .cloned()
                    .collect();

                FaceitScoreboardModel {
                    team_name: team.name.clone(),
                    team_score: team.score,
                    score_opposite_team: opposite_score,
                    players,
                    columns: columns.clone(),
                    sorted_column: SortSpec {
                        id: "kill-count".to_owned(),
                        direction: SortDirection::Desc,
                    },
                    fixed_columns_width: true,
                }
            })
            .collect();

        Self {
            show_warning: true,
            scoreboards,
        }
    }
}

/// View-model for `faceit/action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitActionBarModel {
    pub refresh_disabled: bool,
    pub account_select_disabled: bool,
    pub account_options: Vec<SelectOption>,
    pub selected_account_id: Option<String>,
    pub download_all: DownloadDemosButtonModel,
    pub show_reveal_folder_button: bool,
}

impl FaceitActionBarModel {
    pub fn build(state: &FaceitState) -> Self {
        let controls_disabled = matches!(state.status, Status::Loading | Status::Idle);
        let downloads = state
            .matches
            .iter()
            .map(|m| Download::Faceit(build_download_from_faceit_match(m)))
            .collect();
        Self {
            refresh_disabled: controls_disabled,
            account_select_disabled: controls_disabled,
            account_options: state
                .accounts
                .iter()
                .map(|a| SelectOption {
                    value: a.id.clone(),
                    label: a.nickname.clone(),
                })
                .collect(),
            selected_account_id: select_current_faceit_account(state).map(|a| a.id.clone()),
            download_all: DownloadDemosButtonModel::new(downloads, state.status),
            show_reveal_folder_button: true,
        }
    }
}

/// View-model for `faceit/current-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FaceitCurrentMatchModel {
    pub match_id: String,
    pub external_url: String,
    pub external_button_label: String,
    pub demo_link_to_copy: Option<String>,
    pub download_button: DownloadDemoButtonModel,
    pub reveal_button: Option<RevealDemoInExplorerButtonModel>,
    pub see_demo_button: Option<SeeDemoButtonModel>,
    pub watch_demo_button: Option<WatchDemoButtonModel>,
    pub match_view: FaceitMatchViewModel,
}

impl FaceitCurrentMatchModel {
    pub fn build(
        state: &FaceitState,
        download_folder_path: Option<&str>,
        is_mac: bool,
    ) -> Result<Self, DownloadsError> {
        let match_data = select_current_faceit_match(state)?;
        Ok(Self {
            match_id: match_data.id.clone(),
            external_url: match_data.url.clone(),
            external_button_label: "See on FACEIT".to_owned(),
            demo_link_to_copy: (!match_data.demo_url.is_empty())
                .then(|| match_data.demo_url.clone()),
            download_button: DownloadDemoButtonModel::new(
                Download::Faceit(build_download_from_faceit_match(match_data)),
                match_data.download_status,
            ),
            reveal_button: RevealDemoInExplorerButtonModel::try_new(
                download_folder_path,
                &match_data.id,
                match_data.download_status,
            )
            .ok(),
            see_demo_button: SeeDemoButtonModel::try_new(
                download_folder_path,
                &match_data.id,
                match_data.download_status,
            )
            .ok(),
            watch_demo_button: WatchDemoButtonModel::build(
                download_folder_path,
                &match_data.id,
                match_data.download_status,
                match_data.game,
                is_mac,
            ),
            match_view: FaceitMatchViewModel::build(match_data),
        })
    }
}

/// View-model for `faceit/no-faceit-account.tsx`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoFaceitAccountModel {
    pub nickname: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
}

impl NoFaceitAccountModel {
    pub fn is_submit_disabled(&self) -> bool {
        self.is_busy || self.nickname.is_empty()
    }
}

/// Builds sidebar entries for `faceit/sidebar.tsx` (defaults missing teams' scores to 0).
pub fn build_faceit_sidebar_entries(state: &FaceitState) -> Vec<MatchEntryModel> {
    let current_account = select_current_faceit_account(state);
    let selected_id = select_faceit_selected_match_id(state);
    state
        .matches
        .iter()
        .map(|match_data| {
            MatchEntryModel::new(
                match_data.id.clone(),
                match_data.map_name.clone(),
                match_data.game,
                &match_data.date,
                match_data.duration_in_seconds,
                match_data.teams.first().map(|t| t.score).unwrap_or(0),
                match_data.teams.get(1).map(|t| t.score).unwrap_or(0),
                None,
                None,
                selected_id == Some(match_data.id.as_str()),
                get_faceit_match_result(current_account, match_data),
                Some(match_data.download_status),
            )
        })
        .collect()
}

/// View-model for `faceit/last-matches-loader.tsx` and `faceit/last-matches.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FaceitLastMatchesLoaderModel {
    FolderRequired(DownloadsFolderRequiredModel),
    NoAccount {
        prompt: String,
    },
    Loading {
        message: String,
    },
    Error {
        message: String,
        error_code: Option<ErrorCode>,
    },
    NoMatches {
        message: String,
    },
    Loaded {
        action_bar: FaceitActionBarModel,
        sidebar: Vec<MatchEntryModel>,
        current_match: Option<FaceitCurrentMatchModel>,
    },
}

impl FaceitLastMatchesLoaderModel {
    pub fn build(state: &FaceitState, download_folder_path: Option<&str>, is_mac: bool) -> Self {
        if download_folder_path.is_none() {
            return Self::FolderRequired(DownloadsFolderRequiredModel::default());
        }
        if select_current_faceit_account(state).is_none() {
            return Self::NoAccount {
                prompt: "To add a FACEIT account, enter your FACEIT nickname.".to_owned(),
            };
        }
        if state.status == Status::Loading {
            return Self::Loading {
                message: "Fetching last matches…".to_owned(),
            };
        }
        if state.status == Status::Error {
            return Self::Error {
                message: faceit_fetch_error_message(state.error_code).to_owned(),
                error_code: state.error_code,
            };
        }
        if state.matches.is_empty() {
            return Self::NoMatches {
                message: "No matches found for the current account.".to_owned(),
            };
        }
        Self::Loaded {
            action_bar: FaceitActionBarModel::build(state),
            sidebar: build_faceit_sidebar_entries(state),
            current_match: FaceitCurrentMatchModel::build(state, download_folder_path, is_mac).ok(),
        }
    }
}
