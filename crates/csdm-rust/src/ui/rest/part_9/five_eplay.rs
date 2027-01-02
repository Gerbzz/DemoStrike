// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-current-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-download-sidebar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-last-matches-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-match.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-scoreboard-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/5eplay-scoreboard.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/five-eplay-account-instructions.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/no-5eplay-account.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-accounts.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-scoreboard-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-5eplay-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-current-5eplay-account.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-current-5eplay-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-fetch-last-5eplay-matches.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/five-eplay/use-update-current-5eplay-account.tsx

//! 5EPlay downloads reducer, selectors, scoreboard columns, and view-models.

use serde::{Deserialize, Serialize};

use super::actions::{DownloadsAction, DownloadsRootAction, FiveEPlayAction, PendingAction};
use super::components::{
    DownloadDemoButtonModel, DownloadDemosButtonModel, DownloadsFolderRequiredModel,
    MatchEntryModel, RevealDemoInExplorerButtonModel, SeeDemoButtonModel, WatchDemoButtonModel,
};
use super::errors::five_eplay_fetch_error_message;
use super::types::{
    ColumnDef, ColumnFormatter, ColumnSortKind, DEFAULT_TABLE_ROW_HEIGHT, Download,
    DownloadSource, DownloadStatus, DownloadsClientMessage, DownloadsError, ErrorCode,
    FiveEPlayAccount, FiveEPlayDownload, FiveEPlayMatch, FiveEPlayPlayer, MatchResult,
    ScoreboardCellKind, SelectOption, SortDirection, SortSpec, Status, ToastModel, ToastType,
};

/// State slice matching `State` in `5eplay-reducer.ts`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayState {
    pub status: Status,
    pub accounts: Vec<FiveEPlayAccount>,
    pub matches: Vec<FiveEPlayMatch>,
    pub error_code: Option<ErrorCode>,
    pub selected_match_id: Option<String>,
}

/// Pure reducer implementing `fiveEPlayReducer`.
pub fn five_eplay_reducer(
    mut state: FiveEPlayState,
    action: &DownloadsRootAction,
) -> FiveEPlayState {
    match action {
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::FetchLastMatchesStart) => {
            state.status = Status::Loading;
            state
        }
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::FetchLastMatchesSuccess { matches }) => {
            state.status = Status::Success;
            state.matches = matches.clone();
            if let Some(first_match) = matches.first() {
                state.selected_match_id = Some(first_match.id.clone());
            }
            state
        }
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::FetchLastMatchesError { error_code }) => {
            state.status = Status::Error;
            state.error_code = Some(*error_code);
            state
        }
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::MatchSelected { match_id }) => {
            state.selected_match_id = Some(match_id.clone());
            state
        }
        DownloadsRootAction::Downloads(DownloadsAction::DownloadsAdded { downloads }) => {
            for download in downloads {
                if download.source() != DownloadSource::FiveEPlay {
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
            state.accounts = payload.five_eplay_accounts.clone();
            state
        }
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::AccountAdded { account }) => {
            state.accounts.push(account.clone());
            state
        }
        DownloadsRootAction::FiveEPlay(FiveEPlayAction::AccountsUpdated { accounts }) => {
            FiveEPlayState {
                accounts: accounts.clone(),
                ..FiveEPlayState::default()
            }
        }
        DownloadsRootAction::DownloadFolderChanged => FiveEPlayState::default(),
        _ => state,
    }
}

/// Selector matching `use5EPlayAccounts`.
pub fn select_five_eplay_accounts(state: &FiveEPlayState) -> &[FiveEPlayAccount] {
    &state.accounts
}

/// Selector matching `useCurrent5EPlayAccount`.
pub fn select_current_five_eplay_account(state: &FiveEPlayState) -> Option<&FiveEPlayAccount> {
    state.accounts.iter().find(|account| account.is_current)
}

/// Strict selector matching `useCurrent5EPlayMatch`.
pub fn select_current_five_eplay_match(
    state: &FiveEPlayState,
) -> Result<&FiveEPlayMatch, DownloadsError> {
    let selected_id = state
        .selected_match_id
        .as_deref()
        .ok_or(DownloadsError::SelectedMatchNotFound)?;
    state
        .matches
        .iter()
        .find(|m| m.id == selected_id)
        .ok_or(DownloadsError::SelectedMatchNotFound)
}

/// Builds the IPC message emitted by `useFetchLast5EPlayMatches`.
pub fn five_eplay_fetch_matches_message(state: &FiveEPlayState) -> Option<DownloadsClientMessage> {
    select_current_five_eplay_account(state)
        .map(|account| DownloadsClientMessage::FetchLastFiveEPlayMatches(account.id.clone()))
}

pub fn update_current_five_eplay_account_message(account_id: &str) -> DownloadsClientMessage {
    DownloadsClientMessage::UpdateCurrentFiveEPlayAccount(account_id.to_owned())
}

pub fn update_current_five_eplay_account_error_toast() -> ToastModel {
    ToastModel {
        id: "update-current-5eplay-account-error".to_owned(),
        content: "An error occurred".to_owned(),
        toast_type: ToastType::Error,
    }
}

/// Wraps a `FiveEPlayMatch` as a `FiveEPlayDownload`.
pub fn build_download_from_five_eplay_match(match_data: &FiveEPlayMatch) -> FiveEPlayDownload {
    FiveEPlayDownload {
        game: match_data.game,
        match_id: match_data.id.clone(),
        file_name: match_data.id.clone(),
        demo_url: match_data.demo_url.clone(),
        match_data: match_data.clone(),
    }
}

/// Computes `MatchResult` for `5eplay-download-sidebar.tsx`.
pub fn get_five_eplay_match_result(
    current_account: Option<&FiveEPlayAccount>,
    match_data: &FiveEPlayMatch,
) -> MatchResult {
    let Some(account) = current_account else {
        return MatchResult::Unplayed;
    };
    let Some(player) = match_data.players.iter().find(|p| p.id == account.id) else {
        return MatchResult::Unplayed;
    };
    if player.has_won {
        MatchResult::Victory
    } else {
        MatchResult::Defeat
    }
}

/// Profile URL opened by `5eplay-scoreboard-context-menu.tsx`.
pub fn five_eplay_profile_url(domain_id: &str) -> String {
    format!("https://arena.5eplay.com/data/player/{domain_id}")
}

/// Avatar cell props (`5eplay-avatar-cell.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayAvatarCellModel {
    pub avatar_url: String,
    pub player_name: String,
}

impl From<&FiveEPlayPlayer> for FiveEPlayAvatarCellModel {
    fn from(player: &FiveEPlayPlayer) -> Self {
        Self {
            avatar_url: player.avatar_url.clone(),
            player_name: player.name.clone(),
        }
    }
}

/// Context menu model (`5eplay-scoreboard-context-menu.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayScoreboardContextMenuModel {
    pub domain_id: String,
    pub profile_url: String,
    pub label: String,
}

impl FiveEPlayScoreboardContextMenuModel {
    pub fn new(domain_id: &str) -> Self {
        Self {
            domain_id: domain_id.to_owned(),
            profile_url: five_eplay_profile_url(domain_id),
            label: "Open 5EPlay profile".to_owned(),
        }
    }
}

/// Instructions model (`five-eplay-account-instructions.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FiveEPlayAccountInstructionsModel {
    pub title: String,
    pub site_url: String,
    pub example_url: String,
    pub example_id: String,
}

impl Default for FiveEPlayAccountInstructionsModel {
    fn default() -> Self {
        Self {
            title: "How can I find my 5EPlay ID?".to_owned(),
            site_url: "https://www.5eplay.com/".to_owned(),
            example_url: "https://arena.5eplay.com/data/player/111111".to_owned(),
            example_id: "111111".to_owned(),
        }
    }
}

/// Column definitions mirroring `use5EPlayScoreboardColumns`.
pub fn five_eplay_scoreboard_columns() -> Vec<ColumnDef> {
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

    let mut kast = ColumnDef::basic(
        "kast",
        "kast",
        "KAST",
        "Percentage of rounds in which the player either had a kill, assist, survived or was traded",
    );
    kast.formatter = ColumnFormatter::Round1Decimal;

    let mut adr = ColumnDef::basic(
        "adr",
        "averageDamagePerRound",
        "ADR",
        "Average Damage per Round",
    );
    adr.visibility_text = Some("Average Damage per Round".to_owned());
    adr.formatter = ColumnFormatter::Round1Decimal;

    let mut first_kills = ColumnDef::basic(
        "first-kill-count",
        "firstKillCount",
        "FK",
        "First kills of a round",
    );
    first_kills.visibility_text = Some("First Kills".to_owned());
    first_kills.width = 40;

    let mut first_deaths = ColumnDef::basic(
        "first-death-count",
        "firstDeathCount",
        "FD",
        "First deaths of a round",
    );
    first_deaths.visibility_text = Some("First Deaths".to_owned());
    first_deaths.width = 40;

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
        kast,
        adr,
        first_kills,
        first_deaths,
        ColumnDef::basic("3k-count", "threeKillCount", "3K", "3-kill rounds"),
        ColumnDef::basic("4k-count", "fourKillCount", "4K", "4-kill rounds"),
        ColumnDef::basic("5k-count", "fiveKillCount", "5K", "5-kill rounds"),
    ]
}

/// View-model for `5eplay-scoreboard.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FiveEPlayScoreboardModel {
    pub team_name: String,
    pub team_score: i32,
    pub score_opposite_team: i32,
    pub players: Vec<FiveEPlayPlayer>,
    pub columns: Vec<ColumnDef>,
    pub sorted_column: SortSpec,
    pub fixed_columns_width: bool,
}

/// View-model for `5eplay-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FiveEPlayMatchViewModel {
    pub scoreboards: Vec<FiveEPlayScoreboardModel>,
}

impl FiveEPlayMatchViewModel {
    pub fn build(match_data: &FiveEPlayMatch) -> Self {
        let columns = five_eplay_scoreboard_columns();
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
                    .filter(|player| team.player_ids.contains(&player.uid))
                    .cloned()
                    .collect();

                FiveEPlayScoreboardModel {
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

        Self { scoreboards }
    }
}

/// View-model for `5eplay-action-bar.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FiveEPlayActionBarModel {
    pub refresh_disabled: bool,
    pub account_select_disabled: bool,
    pub account_options: Vec<SelectOption>,
    pub selected_account_id: Option<String>,
    pub download_all: DownloadDemosButtonModel,
    pub show_reveal_folder_button: bool,
}

impl FiveEPlayActionBarModel {
    pub fn build(state: &FiveEPlayState) -> Self {
        let controls_disabled = matches!(state.status, Status::Loading | Status::Idle);
        let downloads = state
            .matches
            .iter()
            .map(|m| Download::FiveEPlay(build_download_from_five_eplay_match(m)))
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
            selected_account_id: select_current_five_eplay_account(state).map(|a| a.id.clone()),
            download_all: DownloadDemosButtonModel::new(downloads, state.status),
            show_reveal_folder_button: true,
        }
    }
}

/// View-model for `5eplay-current-match.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FiveEPlayCurrentMatchModel {
    pub match_id: String,
    pub external_url: String,
    pub external_button_label: String,
    pub demo_link_to_copy: Option<String>,
    pub download_button: DownloadDemoButtonModel,
    pub reveal_button: Option<RevealDemoInExplorerButtonModel>,
    pub see_demo_button: Option<SeeDemoButtonModel>,
    pub watch_demo_button: Option<WatchDemoButtonModel>,
    pub match_view: FiveEPlayMatchViewModel,
}

impl FiveEPlayCurrentMatchModel {
    pub fn build(
        state: &FiveEPlayState,
        download_folder_path: Option<&str>,
        is_mac: bool,
    ) -> Result<Self, DownloadsError> {
        let match_data = select_current_five_eplay_match(state)?;
        Ok(Self {
            match_id: match_data.id.clone(),
            external_url: match_data.url.clone(),
            external_button_label: "See on 5EPlay".to_owned(),
            demo_link_to_copy: (!match_data.demo_url.is_empty())
                .then(|| match_data.demo_url.clone()),
            download_button: DownloadDemoButtonModel::new(
                Download::FiveEPlay(build_download_from_five_eplay_match(match_data)),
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
            match_view: FiveEPlayMatchViewModel::build(match_data),
        })
    }
}

/// View-model for `no-5eplay-account.tsx`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct No5EPlayAccountModel {
    pub domain_id: String,
    pub is_busy: bool,
    pub error_message: Option<String>,
    pub instructions: FiveEPlayAccountInstructionsModel,
}

impl No5EPlayAccountModel {
    pub fn is_submit_disabled(&self) -> bool {
        self.is_busy || self.domain_id.is_empty()
    }
}

/// Builds sidebar entries for `5eplay-download-sidebar.tsx`.
pub fn build_five_eplay_sidebar_entries(state: &FiveEPlayState) -> Vec<MatchEntryModel> {
    let current_account = select_current_five_eplay_account(state);
    let selected_id = state.selected_match_id.as_deref();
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
                get_five_eplay_match_result(current_account, match_data),
                Some(match_data.download_status),
            )
        })
        .collect()
}

/// View-model for `5eplay-last-matches-loader.tsx` and `5eplay-last-matches.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum FiveEPlayLastMatchesLoaderModel {
    FolderRequired(DownloadsFolderRequiredModel),
    NoAccount {
        prompt: String,
        instructions: FiveEPlayAccountInstructionsModel,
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
        action_bar: FiveEPlayActionBarModel,
        sidebar: Vec<MatchEntryModel>,
        current_match: Option<FiveEPlayCurrentMatchModel>,
    },
}

impl FiveEPlayLastMatchesLoaderModel {
    pub fn build(
        state: &FiveEPlayState,
        download_folder_path: Option<&str>,
        is_mac: bool,
    ) -> Self {
        if download_folder_path.is_none() {
            return Self::FolderRequired(DownloadsFolderRequiredModel::default());
        }
        if select_current_five_eplay_account(state).is_none() {
            return Self::NoAccount {
                prompt: "To add a 5EPlay account, enter your 5EPlay ID.".to_owned(),
                instructions: FiveEPlayAccountInstructionsModel::default(),
            };
        }
        if state.status == Status::Loading {
            return Self::Loading {
                message: "Fetching last matches…".to_owned(),
            };
        }
        if state.status == Status::Error {
            return Self::Error {
                message: five_eplay_fetch_error_message(state.error_code).to_owned(),
                error_code: state.error_code,
            };
        }
        if state.matches.is_empty() {
            return Self::NoMatches {
                message: "No matches found for the current account.".to_owned(),
            };
        }
        Self::Loaded {
            action_bar: FiveEPlayActionBarModel::build(state),
            sidebar: build_five_eplay_sidebar_entries(state),
            current_match: FiveEPlayCurrentMatchModel::build(state, download_folder_path, is_mac)
                .ok(),
        }
    }
}
