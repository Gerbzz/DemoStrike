// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/current-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/last-matches-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/no-renown-account.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/renown-scoreboard-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/scoreboard.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/sidebar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-current-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-current-renown-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-fetch-last-renown-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-scoreboard-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-renown-status.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-selected-match-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/renown/use-update-current-renown-account.tsx

//! Renown downloads reducer, selectors, scoreboard columns, and view-models.

use serde::{Deserialize, Serialize};

use super::actions::{DownloadsAction, DownloadsRootAction, PendingAction, RenownAction};
use super::components::{
    DownloadDemoButtonModel, DownloadDemosButtonModel, DownloadsFolderRequiredModel,
    MatchEntryModel, RevealDemoInExplorerButtonModel, SeeDemoButtonModel, WatchDemoButtonModel,
};
use super::errors::renown_fetch_error_message;
use super::types::{
    ColumnDef, ColumnFormatter, ColumnSortKind, DEFAULT_TABLE_ROW_HEIGHT, Download,
    DownloadSource, DownloadStatus, DownloadsClientMessage, DownloadsError, ErrorCode,
    MatchResult, RenownAccount, RenownDownload, RenownMatch, RenownPlayer, ScoreboardCellKind,
    SelectOption, SortDirection, SortSpec, Status, ToastModel, ToastType,
};

/// State slice matching `State` in `renown-reducer.ts`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownState {
    pub status: Status,
    pub accounts: Vec<RenownAccount>,
    pub matches: Vec<RenownMatch>,
    pub error_code: Option<ErrorCode>,
    pub selected_match_id: Option<String>,
}

/// Pure reducer implementing `renownReducer`.
pub fn renown_reducer(mut state: RenownState, action: &DownloadsRootAction) -> RenownState {
    match action {
        DownloadsRootAction::Renown(RenownAction::FetchLastMatchesStart) => {
            state.status = Status::Loading;
            state
        }
        DownloadsRootAction::Renown(RenownAction::FetchLastMatchesSuccess { matches }) => {
            state.status = Status::Success;
            state.matches = matches.clone();
            if let Some(first_match) = matches.first() {
                state.selected_match_id = Some(first_match.id.clone());
            }
            state
        }
        DownloadsRootAction::Renown(RenownAction::FetchLastMatchesError { error_code }) => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
            state
        }
        DownloadsRootAction::Renown(RenownAction::MatchSelected { match_id }) => {
            state.selected_match_id = Some(match_id.clone());
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded { downloads }) => {
            for download in downloads {
                if download.source() != DownloadSource::Renown {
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
            state.accounts = payload.renown_accounts.clone();
            state
        }
        DownloadsRootAction::Renown(RenownAction::AccountAdded { account }) => {
            state.accounts.push(account.clone());
            state
        }
        DownloadsRootAction::Renown(RenownAction::AccountsUpdated { accounts }) => RenownState {
            accounts: accounts.clone(),
            ..RenownState::default()
        },
        DownloadsRootAction::DownloadFolderChanged => RenownState::default(),
        _ => state,
    }
}

/// Selector matching `useRenownAccounts`.
pub fn select_renown_accounts(state: &RenownState) -> &[RenownAccount] {
    &state.accounts
}

/// Selector matching `useCurrentRenownAccount`.
pub fn select_current_renown_account(state: &RenownState) -> Option<&RenownAccount> {
    state.accounts.iter().find(|account| account.is_current)
}

/// Selector matching `useRenownMatches`.
pub fn select_renown_matches(state: &RenownState) -> &[RenownMatch] {
    &state.matches
}

/// Selector matching `useRenownStatus`.
pub fn select_renown_status(state: &RenownState) -> Status {
    state.status
}

/// Selector matching `useSelectedMatchId`.
pub fn select_renown_selected_match_id(state: &RenownState) -> Option<&str> {
    state.selected_match_id.as_deref()
}

/// Strict selector matching `useCurrentMatch`.
pub fn select_current_renown_match(state: &RenownState) -> Result<&RenownMatch, DownloadsError> {
    let selected_id = select_renown_selected_match_id(state)
        .ok_or(DownloadsError::SelectedMatchNotFound)?;
    state
        .matches
        .iter()
        .find(|m| m.id == selected_id)
        .ok_or(DownloadsError::SelectedMatchNotFound)
}

/// Builds the IPC message emitted by `useFetchLastRenownMatches`.
pub fn renown_fetch_matches_message(state: &RenownState) -> Option<DownloadsClientMessage> {
    select_current_renown_account(state)
        .map(|account| DownloadsClientMessage::FetchLastRenownMatches(account.id.clone()))
}

pub fn update_current_renown_account_message(steam_id: &str) -> DownloadsClientMessage {
    DownloadsClientMessage::UpdateCurrentRenownAccount(steam_id.to_owned())
}

pub fn update_current_renown_account_error_toast() -> ToastModel {
    ToastModel {
        id: "update-current-renown-account-error".to_owned(),
        content: "An error occurred".to_owned(),
        toast_type: ToastType::Error,
    }
}

/// Wraps a `RenownMatch` as a `RenownDownload`.
pub fn build_download_from_renown_match(match_data: &RenownMatch) -> RenownDownload {
    RenownDownload {
        game: match_data.game,
        match_id: match_data.id.clone(),
        file_name: match_data.id.clone(),
        demo_url: match_data.demo_url.clone(),
        match_data: match_data.clone(),
    }
}

/// Computes `MatchResult` for `renown/sidebar.tsx` (matches `player.steamId === currentAccount.id`).
pub fn get_renown_match_result(
    current_account: Option<&RenownAccount>,
    match_data: &RenownMatch,
) -> MatchResult {
    let Some(account) = current_account else {
        return MatchResult::Unplayed;
    };
    let Some(player) = match_data.players.iter().find(|p| p.steam_id == account.id) else {
        return MatchResult::Unplayed;
    };
    if match_data.winner_team_name == player.team_name {
        MatchResult::Victory
    } else {
        MatchResult::Defeat
    }
}

/// Default sort descriptor matching `renown/scoreboard.tsx` verbatim (`asc` when not on Leetify).
pub fn renown_scoreboard_default_sort(is_on_leetify: bool) -> SortSpec {
    if is_on_leetify {
        SortSpec {
            id: "leetify-rating".to_owned(),
            direction: SortDirection::Desc,
        }
    } else {
        SortSpec {
            id: "kill-count".to_owned(),
            direction: SortDirection::Asc,
        }
    }
}

/// Avatar cell props (`renown/avatar-cell.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownAvatarCellModel {
    pub avatar_url: String,
    pub player_name: String,
}

impl From<&RenownPlayer> for RenownAvatarCellModel {
    fn from(player: &RenownPlayer) -> Self {
        Self {
            avatar_url: player.avatar_url.clone(),
            player_name: player.name.clone(),
        }
    }
}

/// Context menu model (`renown/renown-scoreboard-context-menu.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenownScoreboardContextMenuModel {
    pub steam_id: String,
    pub has_renown_profile_item: bool,
    pub has_leetify_profile_item: bool,
}

impl RenownScoreboardContextMenuModel {
    pub fn new(steam_id: &str) -> Self {
        Self {
            steam_id: steam_id.to_owned(),
            has_renown_profile_item: true,
            has_leetify_profile_item: true,
        }
    }
}

/// Column definitions mirroring `useRenownScoreboardColumns` (including both `mvp` and `mvp-count`).
pub fn renown_scoreboard_columns() -> Vec<ColumnDef> {
    let mut leetify_rating =
        ColumnDef::basic("leetify-rating", "leetifyRating", "LR", "Leetify Rating");
    leetify_rating.width = 60;
    leetify_rating.cell_kind = ScoreboardCellKind::LeetifyRatingDiff;

    let mut adr = ColumnDef::basic("adr", "adr", "ADR", "Average Damage per Round");
    adr.visibility_text = Some("Average Damage per Round".to_owned());
    adr.formatter = ColumnFormatter::Round1Decimal;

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

    let mut udr = ColumnDef::basic("udr", "utilityDamage", "UDR", "Utility damage per round");
    udr.visibility_text = Some("Utility Damage per Round".to_owned());
    udr.formatter = ColumnFormatter::Round1Decimal;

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
        leetify_rating,
        adr,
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
        udr,
        ColumnDef::basic("mvp-count", "mvpCount", "MVP", "Most Valuable Player"),
    ]
}

/// View-model for `renown/scoreboard.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownScoreboardModel {
    pub team_name: String,
    pub team_score: i32,
    pub score_opposite_team: i32,
    pub players: Vec<RenownPlayer>,
    pub columns: Vec<ColumnDef>,
    pub is_on_leetify: bool,
    pub sorted_column: SortSpec,
    pub fixed_columns_width: bool,
}

/// View-model for `renown/match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownMatchViewModel {
    pub is_on_leetify: bool,
    pub team1: RenownScoreboardModel,
    pub team2: RenownScoreboardModel,
}

impl RenownMatchViewModel {
    pub fn build(match_data: &RenownMatch) -> Self {
        let is_on_leetify = match_data.leetify_match_url.is_some();
        let columns = renown_scoreboard_columns();
        let sorted_column = renown_scoreboard_default_sort(is_on_leetify);

        let team1_players = match_data
            .players
            .iter()
            .filter(|player| player.team_name == "team1")
            .cloned()
            .collect();
        let team2_players = match_data
            .players
            .iter()
            .filter(|player| player.team_name == "team2")
            .cloned()
            .collect();

        Self {
            is_on_leetify,
            team1: RenownScoreboardModel {
                team_name: match_data.team1.name.clone(),
                team_score: match_data.team1.score,
                score_opposite_team: match_data.team2.score,
                players: team1_players,
                columns: columns.clone(),
                is_on_leetify,
                sorted_column: sorted_column.clone(),
                fixed_columns_width: true,
            },
            team2: RenownScoreboardModel {
                team_name: match_data.team2.name.clone(),
                team_score: match_data.team2.score,
                score_opposite_team: match_data.team1.score,
                players: team2_players,
                columns,
                is_on_leetify,
                sorted_column,
                fixed_columns_width: true,
            },
        }
    }
}

/// View-model for `renown/action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownActionBarModel {
    pub refresh_disabled: bool,
    pub account_select_disabled: bool,
    pub account_options: Vec<SelectOption>,
    pub selected_account_id: Option<String>,
    pub download_all: DownloadDemosButtonModel,
    pub show_reveal_folder_button: bool,
}

impl RenownActionBarModel {
    pub fn build(state: &RenownState) -> Self {
        let controls_disabled = matches!(state.status, Status::Loading | Status::Idle);
        let downloads = state
            .matches
            .iter()
            .map(|m| Download::Renown(build_download_from_renown_match(m)))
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
            selected_account_id: select_current_renown_account(state).map(|a| a.id.clone()),
            download_all: DownloadDemosButtonModel::new(downloads, state.status),
            show_reveal_folder_button: true,
        }
    }
}

/// View-model for `renown/current-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenownCurrentMatchModel {
    pub match_id: String,
    pub external_url: String,
    pub external_button_label: String,
    pub leetify_match_url: Option<String>,
    pub demo_link_to_copy: Option<String>,
    pub download_button: DownloadDemoButtonModel,
    pub reveal_button: Option<RevealDemoInExplorerButtonModel>,
    pub see_demo_button: Option<SeeDemoButtonModel>,
    pub watch_demo_button: Option<WatchDemoButtonModel>,
    pub match_view: RenownMatchViewModel,
}

impl RenownCurrentMatchModel {
    pub fn build(
        state: &RenownState,
        download_folder_path: Option<&str>,
        is_mac: bool,
    ) -> Result<Self, DownloadsError> {
        let match_data = select_current_renown_match(state)?;
        Ok(Self {
            match_id: match_data.id.clone(),
            external_url: match_data.url.clone(),
            external_button_label: "See on Renown".to_owned(),
            leetify_match_url: match_data.leetify_match_url.clone(),
            demo_link_to_copy: (!match_data.demo_url.is_empty())
                .then(|| match_data.demo_url.clone()),
            download_button: DownloadDemoButtonModel::new(
                Download::Renown(build_download_from_renown_match(match_data)),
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
            match_view: RenownMatchViewModel::build(match_data),
        })
    }
}

/// View-model for `renown/no-renown-account.tsx`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoRenownAccountModel {
    pub steam_id: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
}

impl NoRenownAccountModel {
    pub fn is_submit_disabled(&self) -> bool {
        self.is_busy || self.steam_id.is_empty()
    }
}

/// Builds sidebar entries for `renown/sidebar.tsx`.
pub fn build_renown_sidebar_entries(state: &RenownState) -> Vec<MatchEntryModel> {
    let current_account = select_current_renown_account(state);
    let selected_id = select_renown_selected_match_id(state);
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
                match_data.team1.score,
                match_data.team2.score,
                None,
                None,
                selected_id == Some(match_data.id.as_str()),
                get_renown_match_result(current_account, match_data),
                Some(match_data.download_status),
            )
        })
        .collect()
}

/// View-model for `renown/last-matches-loader.tsx` and `renown/last-matches.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum RenownLastMatchesLoaderModel {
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
        action_bar: RenownActionBarModel,
        sidebar: Vec<MatchEntryModel>,
        current_match: Option<RenownCurrentMatchModel>,
    },
}

impl RenownLastMatchesLoaderModel {
    pub fn build(state: &RenownState, download_folder_path: Option<&str>, is_mac: bool) -> Self {
        if download_folder_path.is_none() || download_folder_path == Some("") {
            return Self::FolderRequired(DownloadsFolderRequiredModel::default());
        }
        if select_current_renown_account(state).is_none() {
            return Self::NoAccount {
                prompt: "No Renown account configured yet. Enter your Steam ID to get started."
                    .to_owned(),
            };
        }
        if state.status == Status::Loading {
            return Self::Loading {
                message: "Fetching last matches…".to_owned(),
            };
        }
        if state.status == Status::Error {
            return Self::Error {
                message: renown_fetch_error_message(state.error_code).to_owned(),
                error_code: state.error_code,
            };
        }
        if state.matches.is_empty() {
            return Self::NoMatches {
                message: "No matches found for the current account.".to_owned(),
            };
        }
        Self::Loaded {
            action_bar: RenownActionBarModel::build(state),
            sidebar: build_renown_sidebar_entries(state),
            current_match: RenownCurrentMatchModel::build(state, download_folder_path, is_mac).ok(),
        }
    }
}
