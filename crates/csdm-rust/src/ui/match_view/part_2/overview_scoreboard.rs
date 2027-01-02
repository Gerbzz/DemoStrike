// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-config-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-share-code-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-player-data-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-deaths-video-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-events-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-kills-video-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-rounds-video-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-video-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/scoreboard-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/match-information.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/rounds-timeline.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard-avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/use-scoreboard-columns.ts

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::types::{
    build_match_video_path, format_seconds_to_minutes, format_time_to_damage, format_utc_date,
    get_demo_source_name, get_team_color, get_team_score_class_name, is_counter_strike_startable,
    is_video_generation_available, round_number, CrosshairDecodeError,
    GeneratePlayersEventPayload, MatchData, MatchPlayer, Perspective, PlayerColor, Round,
    TeamNumber, ToastMessage, ToastType, VideoSettings,
};

pub const DEFAULT_TABLE_ROW_HEIGHT: u32 = 36;

// ---------------------------------------------------------------------------
// Context menu items
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-config-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyCrosshairConfigItemView {
    pub steam_id: String,
    pub label: String,
    pub crosshair_share_code: String,
}

pub fn build_copy_crosshair_config_item(
    match_data: &MatchData,
    steam_id: &str,
) -> Option<CopyCrosshairConfigItemView> {
    let player = match_data
        .players
        .iter()
        .find(|p| p.steam_id == steam_id)?;
    let code = player.crosshair_share_code.as_ref()?;
    Some(CopyCrosshairConfigItemView {
        steam_id: steam_id.to_string(),
        label: "Crosshair config".to_string(),
        crosshair_share_code: code.clone(),
    })
}

/// Outcome of clicking "Crosshair config": either clipboard text or error toast.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CopyCrosshairConfigOutcome {
    Copied(String),
    Error(ToastMessage),
}

/// Decodes via a caller-supplied `csgo-sharecode` adapter and maps errors identically to upstream.
pub fn execute_copy_crosshair_config(
    crosshair_share_code: &str,
    decoder: impl Fn(&str) -> Result<String, CrosshairDecodeError>,
) -> CopyCrosshairConfigOutcome {
    match decoder(crosshair_share_code) {
        Ok(convars) => CopyCrosshairConfigOutcome::Copied(convars),
        Err(err) => {
            let content = match err {
                CrosshairDecodeError::InvalidCrosshairShareCode => {
                    "Invalid crosshair share code".to_string()
                }
                CrosshairDecodeError::Other(_) => "An error occurred".to_string(),
            };
            CopyCrosshairConfigOutcome::Error(ToastMessage {
                id: "copy-crosshair-config-error".to_string(),
                toast_type: ToastType::Error,
                content,
            })
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-crosshair-share-code-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyCrosshairShareCodeItemView {
    pub steam_id: String,
    pub label: String,
    pub crosshair_share_code: String,
}

pub fn build_copy_crosshair_share_code_item(
    match_data: &MatchData,
    steam_id: &str,
) -> Option<CopyCrosshairShareCodeItemView> {
    let player = match_data
        .players
        .iter()
        .find(|p| p.steam_id == steam_id)?;
    let code = player.crosshair_share_code.as_ref()?;
    Some(CopyCrosshairShareCodeItemView {
        steam_id: steam_id.to_string(),
        label: "Crosshair share code".to_string(),
        crosshair_share_code: code.clone(),
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/copy-player-data-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyPlayerDataItemView {
    pub steam_id: String,
    pub steam_id_label: String,
    pub crosshair_share_code: Option<CopyCrosshairShareCodeItemView>,
    pub crosshair_config: Option<CopyCrosshairConfigItemView>,
}

pub fn build_copy_player_data_item(
    match_data: &MatchData,
    steam_id: &str,
) -> CopyPlayerDataItemView {
    CopyPlayerDataItemView {
        steam_id: steam_id.to_string(),
        steam_id_label: "Steam ID".to_string(),
        crosshair_share_code: build_copy_crosshair_share_code_item(match_data, steam_id),
        crosshair_config: build_copy_crosshair_config_item(match_data, steam_id),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-events-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayerVideoEventKind {
    Kills,
    Deaths,
    Rounds,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerEventsDialogState {
    pub steam_id: String,
    pub kind: PlayerVideoEventKind,
    pub perspective: Option<Perspective>,
    pub start_seconds_before_event: i32,
    pub end_seconds_after_event: i32,
    pub seconds_before_label: String,
    pub seconds_after_label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerEventsSubmission {
    pub payload: GeneratePlayersEventPayload,
    pub navigate_to: String,
    pub navigate_delay_ms: u64,
}

impl GeneratePlayerEventsDialogState {
    pub fn new_for_kills(steam_id: impl Into<String>) -> Self {
        Self {
            steam_id: steam_id.into(),
            kind: PlayerVideoEventKind::Kills,
            perspective: Some(Perspective::Player),
            start_seconds_before_event: 2,
            end_seconds_after_event: 2,
            seconds_before_label: "Seconds before each kill to start the sequence".to_string(),
            seconds_after_label: "Seconds after each kill to stop the sequence".to_string(),
        }
    }

    pub fn new_for_deaths(steam_id: impl Into<String>) -> Self {
        Self {
            steam_id: steam_id.into(),
            kind: PlayerVideoEventKind::Deaths,
            perspective: Some(Perspective::Player),
            start_seconds_before_event: 2,
            end_seconds_after_event: 2,
            seconds_before_label: "Seconds before each death to start the sequence".to_string(),
            seconds_after_label: "Seconds after each death to stop the sequence".to_string(),
        }
    }

    pub fn new_for_rounds(steam_id: impl Into<String>) -> Self {
        Self {
            steam_id: steam_id.into(),
            kind: PlayerVideoEventKind::Rounds,
            perspective: None,
            start_seconds_before_event: 0,
            end_seconds_after_event: 2,
            seconds_before_label: "Seconds before the round starts to start the sequence"
                .to_string(),
            seconds_after_label: "Seconds after the round ends or the player dies to stop the sequence"
                .to_string(),
        }
    }

    pub fn submit(
        &self,
        match_data: &MatchData,
        settings: VideoSettings,
    ) -> GeneratePlayerEventsSubmission {
        GeneratePlayerEventsSubmission {
            payload: GeneratePlayersEventPayload {
                match_checksum: match_data.checksum.clone(),
                steam_ids: vec![self.steam_id.clone()],
                perspective: self.perspective,
                rounds: Vec::new(),
                weapons: Vec::new(),
                settings,
                start_seconds_before_event: self.start_seconds_before_event,
                end_seconds_after_event: self.end_seconds_after_event,
                preserve_existing_sequences: false,
                voice_steam_ids: None,
            },
            navigate_to: build_match_video_path(&match_data.checksum),
            navigate_delay_ms: 300,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-kills-video-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerKillsVideoItemView {
    pub steam_id: String,
    pub label: String,
    pub dialog_defaults: GeneratePlayerEventsDialogState,
}

pub fn build_generate_player_kills_video_item(steam_id: &str) -> GeneratePlayerKillsVideoItemView {
    GeneratePlayerKillsVideoItemView {
        steam_id: steam_id.to_string(),
        label: "Kills".to_string(),
        dialog_defaults: GeneratePlayerEventsDialogState::new_for_kills(steam_id),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-deaths-video-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerDeathsVideoItemView {
    pub steam_id: String,
    pub label: String,
    pub dialog_defaults: GeneratePlayerEventsDialogState,
}

pub fn build_generate_player_deaths_video_item(
    steam_id: &str,
) -> GeneratePlayerDeathsVideoItemView {
    GeneratePlayerDeathsVideoItemView {
        steam_id: steam_id.to_string(),
        label: "Deaths".to_string(),
        dialog_defaults: GeneratePlayerEventsDialogState::new_for_deaths(steam_id),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-rounds-video-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerRoundsVideoItemView {
    pub steam_id: String,
    pub label: String,
    pub dialog_defaults: GeneratePlayerEventsDialogState,
}

pub fn build_generate_player_rounds_video_item(
    steam_id: &str,
) -> GeneratePlayerRoundsVideoItemView {
    GeneratePlayerRoundsVideoItemView {
        steam_id: steam_id.to_string(),
        label: "Rounds".to_string(),
        dialog_defaults: GeneratePlayerEventsDialogState::new_for_rounds(steam_id),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/generate-player-video-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratePlayerVideoItemView {
    pub label: String,
    pub kills: GeneratePlayerKillsVideoItemView,
    pub deaths: GeneratePlayerDeathsVideoItemView,
    pub rounds: GeneratePlayerRoundsVideoItemView,
}

pub fn build_generate_player_video_item(steam_id: &str) -> GeneratePlayerVideoItemView {
    GeneratePlayerVideoItemView {
        label: "Generate video".to_string(),
        kills: build_generate_player_kills_video_item(steam_id),
        deaths: build_generate_player_deaths_video_item(steam_id),
        rounds: build_generate_player_rounds_video_item(steam_id),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/context-menu/scoreboard-context-menu.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardContextMenuView {
    pub checksum: String,
    pub steam_id: String,
    pub name: String,
    pub demo_path: String,
    pub tag_ids: Vec<String>,
    pub show_watch_player: bool,
    pub copy_data: CopyPlayerDataItemView,
    pub generate_video: Option<GeneratePlayerVideoItemView>,
}

pub fn build_scoreboard_context_menu(
    match_data: &MatchData,
    steam_id: &str,
    name: &str,
    demo_path: &str,
    tag_ids: Vec<String>,
) -> ScoreboardContextMenuView {
    let show_watch_player = is_counter_strike_startable(match_data.game);
    let generate_video = is_video_generation_available(match_data.game)
        .then(|| build_generate_player_video_item(steam_id));
    ScoreboardContextMenuView {
        checksum: match_data.checksum.clone(),
        steam_id: steam_id.to_string(),
        name: name.to_string(),
        demo_path: demo_path.to_string(),
        tag_ids,
        show_watch_player,
        copy_data: build_copy_player_data_item(match_data, steam_id),
        generate_video,
    }
}

// ---------------------------------------------------------------------------
// Match information
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/match-information.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamScoresView {
    pub team_name_a: String,
    pub team_name_b: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub score_class_team_a: String,
    pub score_class_team_b: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchInfoField {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchInformationView {
    pub map_name: String,
    pub thumbnail_alt: String,
    pub team_scores: TeamScoresView,
    pub formatted_date_utc: String,
    pub formatted_duration: String,
    pub tag_ids: Vec<String>,
    pub checksum: String,
    pub fields: Vec<MatchInfoField>,
    pub comment_resizable: bool,
}

pub fn build_match_information_view(match_data: &MatchData) -> MatchInformationView {
    let team_scores = TeamScoresView {
        team_name_a: match_data.team_a.name.clone(),
        team_name_b: match_data.team_b.name.clone(),
        score_team_a: match_data.team_a.score,
        score_team_b: match_data.team_b.score,
        score_class_team_a: get_team_score_class_name(
            match_data.team_a.score,
            match_data.team_b.score,
        )
        .to_string(),
        score_class_team_b: get_team_score_class_name(
            match_data.team_b.score,
            match_data.team_a.score,
        )
        .to_string(),
    };
    let fields = vec![
        MatchInfoField {
            name: "Source".to_string(),
            value: get_demo_source_name(match_data.source).to_string(),
        },
        MatchInfoField {
            name: "Name".to_string(),
            value: match_data.name.clone(),
        },
        MatchInfoField {
            name: "Client name".to_string(),
            value: match_data.client_name.clone(),
        },
        MatchInfoField {
            name: "Server name".to_string(),
            value: match_data.server_name.clone(),
        },
        MatchInfoField {
            name: "Tickrate".to_string(),
            value: match_data.tickrate.round().to_string(),
        },
        MatchInfoField {
            name: "Framerate".to_string(),
            value: match_data.frame_rate.round().to_string(),
        },
        MatchInfoField {
            name: "Checksum".to_string(),
            value: match_data.checksum.clone(),
        },
    ];
    MatchInformationView {
        map_name: match_data.map_name.clone(),
        thumbnail_alt: match_data.map_name.clone(),
        team_scores,
        formatted_date_utc: format_utc_date(&match_data.date),
        formatted_duration: format_seconds_to_minutes(match_data.duration),
        tag_ids: match_data.tag_ids.clone(),
        checksum: match_data.checksum.clone(),
        fields,
        comment_resizable: false,
    }
}

// ---------------------------------------------------------------------------
// Rounds timeline
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/rounds-timeline.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TimelineAlignment {
    FlexStart,
    FlexEnd,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundsTimelineSegment {
    pub round_number: i32,
    pub winner_side: TeamNumber,
    pub side_team_a: TeamNumber,
    pub align_self: TimelineAlignment,
    pub background_color: String,
    pub is_next_round_side_switch: bool,
}

pub fn build_rounds_timeline(rounds: &[Round]) -> Vec<RoundsTimelineSegment> {
    rounds
        .iter()
        .enumerate()
        .map(|(index, round)| {
            let is_next_round_side_switch = if index + 1 < rounds.len() {
                round.team_a_side != rounds[index + 1].team_a_side
            } else {
                false
            };
            RoundsTimelineSegment {
                round_number: round.number,
                winner_side: round.winner_side,
                side_team_a: round.team_a_side,
                align_self: if round.team_a_side == round.winner_side {
                    TimelineAlignment::FlexStart
                } else {
                    TimelineAlignment::FlexEnd
                },
                background_color: get_team_color(round.winner_side).to_string(),
                is_next_round_side_switch,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Scoreboard avatar cell, table descriptor, and columns
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard-avatar-cell.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardAvatarCellProps {
    pub player_name: String,
    pub avatar_url: Option<String>,
    pub player_color: Option<PlayerColor>,
}

impl From<&MatchPlayer> for ScoreboardAvatarCellProps {
    fn from(player: &MatchPlayer) -> Self {
        Self {
            player_name: player.name.clone(),
            avatar_url: player.avatar.clone(),
            player_color: player.color,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/scoreboard.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardView {
    pub team_name: String,
    pub score: i32,
    pub score_opposite_team: i32,
    pub is_ready: bool,
    pub loading_message: Option<String>,
    pub rows: Vec<MatchPlayer>,
}

pub fn build_scoreboard_view(
    team_name: impl Into<String>,
    score: i32,
    score_opposite_team: i32,
    is_ready: bool,
    rows: Vec<MatchPlayer>,
) -> ScoreboardView {
    ScoreboardView {
        team_name: team_name.into(),
        score,
        score_opposite_team,
        is_ready,
        loading_message: (!is_ready).then(|| "Loading…".to_string()),
        rows,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/use-scoreboard-columns.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ColumnTextAlign {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreboardCellKind {
    Default,
    Avatar,
    Tags,
    Bans,
    Rank,
    KillDeathDiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreboardFormatterKind {
    None,
    Round0,
    Round1,
    Round2,
    TimeToDamageNoUnit,
}

impl ScoreboardFormatterKind {
    pub fn format_f64(self, value: f64) -> String {
        match self {
            Self::None => value.to_string(),
            Self::Round0 => round_number(value, 0).to_string(),
            Self::Round1 => round_number(value, 1).to_string(),
            Self::Round2 => round_number(value, 2).to_string(),
            Self::TimeToDamageNoUnit => format_time_to_damage(Some(value), false),
        }
    }

    pub fn format_opt_f64(self, value: Option<f64>) -> String {
        match self {
            Self::TimeToDamageNoUnit => format_time_to_damage(value, false),
            _ => value.map_or_else(|| "-".to_string(), |v| self.format_f64(v)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScoreboardSortKind {
    Default,
    KillDeathDiff,
    NullableNumber,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardColumn {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    pub visibility_text: Option<String>,
    pub width: u32,
    pub max_width: Option<u32>,
    pub text_align: ColumnTextAlign,
    pub cell_kind: ScoreboardCellKind,
    pub formatter: ScoreboardFormatterKind,
    pub sort_kind: ScoreboardSortKind,
    pub no_padding: bool,
    pub allow_hiding: bool,
    pub allow_resize: bool,
    pub allow_sort: bool,
}

fn num_col(
    id: &'static str,
    accessor: &'static str,
    header_text: &'static str,
    header_tooltip: &'static str,
    visibility_text: Option<&'static str>,
    width: u32,
) -> ScoreboardColumn {
    ScoreboardColumn {
        id: id.to_string(),
        accessor: accessor.to_string(),
        header_text: header_text.to_string(),
        header_tooltip: header_tooltip.to_string(),
        visibility_text: visibility_text.map(str::to_string),
        width,
        max_width: Some(100),
        text_align: ColumnTextAlign::Right,
        cell_kind: ScoreboardCellKind::Default,
        formatter: ScoreboardFormatterKind::None,
        sort_kind: ScoreboardSortKind::Default,
        no_padding: false,
        allow_hiding: true,
        allow_resize: true,
        allow_sort: true,
    }
}

/// Builds the exact scoreboard column list from `use-scoreboard-columns.ts`.
pub fn build_scoreboard_columns(is_defuse_map: bool) -> Vec<ScoreboardColumn> {
    let mut columns = vec![
        ScoreboardColumn {
            id: "avatar".to_string(),
            accessor: "avatar".to_string(),
            header_text: String::new(),
            header_tooltip: "Avatar".to_string(),
            visibility_text: None,
            width: DEFAULT_TABLE_ROW_HEIGHT,
            max_width: None,
            text_align: ColumnTextAlign::Left,
            cell_kind: ScoreboardCellKind::Avatar,
            formatter: ScoreboardFormatterKind::None,
            sort_kind: ScoreboardSortKind::Default,
            no_padding: true,
            allow_hiding: false,
            allow_resize: false,
            allow_sort: false,
        },
        ScoreboardColumn {
            id: "tags".to_string(),
            accessor: "tagIds".to_string(),
            header_text: String::new(),
            header_tooltip: "Tags".to_string(),
            visibility_text: Some("Tags".to_string()),
            width: 20,
            max_width: None,
            text_align: ColumnTextAlign::Left,
            cell_kind: ScoreboardCellKind::Tags,
            formatter: ScoreboardFormatterKind::None,
            sort_kind: ScoreboardSortKind::Default,
            no_padding: false,
            allow_hiding: true,
            allow_resize: false,
            allow_sort: false,
        },
        ScoreboardColumn {
            id: "bans".to_string(),
            accessor: "lastBanDate".to_string(),
            header_text: String::new(),
            header_tooltip: "Bans".to_string(),
            visibility_text: Some("Bans".to_string()),
            width: 20,
            max_width: None,
            text_align: ColumnTextAlign::Left,
            cell_kind: ScoreboardCellKind::Bans,
            formatter: ScoreboardFormatterKind::None,
            sort_kind: ScoreboardSortKind::Default,
            no_padding: false,
            allow_hiding: true,
            allow_resize: false,
            allow_sort: false,
        },
        ScoreboardColumn {
            id: "rank".to_string(),
            accessor: "rank".to_string(),
            header_text: "Rank".to_string(),
            header_tooltip: "Rank".to_string(),
            visibility_text: None,
            width: 65,
            max_width: None,
            text_align: ColumnTextAlign::Left,
            cell_kind: ScoreboardCellKind::Rank,
            formatter: ScoreboardFormatterKind::None,
            sort_kind: ScoreboardSortKind::Default,
            no_padding: true,
            allow_hiding: true,
            allow_resize: false,
            allow_sort: false,
        },
        ScoreboardColumn {
            id: "name".to_string(),
            accessor: "name".to_string(),
            header_text: "Name".to_string(),
            header_tooltip: "Name".to_string(),
            visibility_text: None,
            width: 160,
            max_width: None,
            text_align: ColumnTextAlign::Left,
            cell_kind: ScoreboardCellKind::Default,
            formatter: ScoreboardFormatterKind::None,
            sort_kind: ScoreboardSortKind::Default,
            no_padding: false,
            allow_hiding: false,
            allow_resize: true,
            allow_sort: true,
        },
        num_col("kill-count", "killCount", "K", "Kills", Some("Kills"), 40),
        num_col(
            "assist-count",
            "assistCount",
            "A",
            "Assists",
            Some("Assists"),
            40,
        ),
        num_col(
            "death-count",
            "deathCount",
            "D",
            "Deaths",
            Some("Deaths"),
            40,
        ),
        ScoreboardColumn {
            cell_kind: ScoreboardCellKind::KillDeathDiff,
            sort_kind: ScoreboardSortKind::KillDeathDiff,
            ..num_col(
                "kill-death-diff",
                "killCount",
                "K/D diff",
                "Kill/Death difference",
                None,
                50,
            )
        },
        num_col(
            "kill-death-ratio",
            "killDeathRatio",
            "K/D",
            "Kill-Death Ratio",
            None,
            50,
        ),
        num_col(
            "damage-health",
            "damageHealth",
            "DMG",
            "Damage",
            Some("Damage"),
            60,
        ),
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round1,
            ..num_col(
                "kast",
                "kast",
                "KAST",
                "Percentage of rounds in which the player either had a kill, assist, survived or was traded",
                None,
                50,
            )
        },
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::TimeToDamageNoUnit,
            sort_kind: ScoreboardSortKind::NullableNumber,
            ..num_col(
                "average-time-to-damage",
                "averageTimeToDamage",
                "TTD",
                "Average time in milliseconds between the moment the player saw an enemy and the moment they damaged them",
                Some("Average time to damage"),
                50,
            )
        },
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::TimeToDamageNoUnit,
            sort_kind: ScoreboardSortKind::NullableNumber,
            ..num_col(
                "average-time-to-kill",
                "averageTimeToKill",
                "TTK",
                "Average time in milliseconds between the moment the player saw an enemy and the moment they killed them",
                Some("Average time to kill"),
                50,
            )
        },
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round1,
            ..num_col(
                "adr",
                "averageDamagePerRound",
                "ADR",
                "Average Damage per Round",
                Some("Average Damage per Round"),
                50,
            )
        },
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round1,
            ..num_col(
                "udr",
                "averageUtilityDamagePerRound",
                "UDR",
                "Utility damage per round",
                Some("Utility Damage per Round"),
                50,
            )
        },
        num_col(
            "headshot-count",
            "headshotCount",
            "HS",
            "Headshot",
            Some("Headshot"),
            50,
        ),
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round0,
            ..num_col(
                "headshot-percent",
                "headshotPercentage",
                "HS%",
                "Headshot Percentage",
                Some("Headshot percentage"),
                50,
            )
        },
        num_col("mvp", "mvpCount", "MVP", "Most Valuable Player", None, 50),
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round2,
            ..num_col(
                "hltv-rating-2",
                "hltvRating2",
                "HLTV 2.0",
                "Estimated HLTV 2.0 rating",
                None,
                60,
            )
        },
        ScoreboardColumn {
            formatter: ScoreboardFormatterKind::Round2,
            ..num_col(
                "hltv-rating",
                "hltvRating",
                "HLTV",
                "HLTV 1.0 rating",
                None,
                60,
            )
        },
        num_col(
            "utility-damage",
            "utilityDamage",
            "UD",
            "Total Utility Damage Dealt",
            Some("Utility Damage"),
            50,
        ),
        num_col(
            "first-kill-count",
            "firstKillCount",
            "FK",
            "First kills of a round",
            Some("First Kills"),
            40,
        ),
        num_col(
            "first-death-count",
            "firstDeathCount",
            "FD",
            "First deaths of a round",
            Some("First Deaths"),
            40,
        ),
        num_col(
            "trade-kill-count",
            "tradeKillCount",
            "TK",
            "Trade Kills (Kill revenged within 5s after a teammate died)",
            Some("Trade Kills"),
            40,
        ),
        num_col(
            "trade-death-count",
            "tradeDeathCount",
            "TD",
            "Trade Deaths (Death revenged by a teammate within 5s after the player died)",
            Some("Trade Deaths"),
            40,
        ),
        num_col(
            "first-trade-kill-count",
            "firstTradeKillCount",
            "FTK",
            "First Trade Kills (Kill that revenged the first death of the round within 5s)",
            Some("First Trade Kills"),
            40,
        ),
        num_col(
            "first-trade-death-count",
            "firstTradeDeathCount",
            "FTD",
            "First Trade Deaths (First death of the round, revenged by a teammate within 5s)",
            Some("First Trade Deaths"),
            40,
        ),
        num_col(
            "wallbangKillCount",
            "wallbangKillCount",
            "WB",
            "Wallbang Kill",
            Some("Wallbang Kills"),
            40,
        ),
        num_col(
            "collateralKillCount",
            "collateralKillCount",
            "CK",
            "Collateral Kill (two or more enemies killed with a single bullet)",
            Some("Collateral Kills"),
            40,
        ),
        num_col(
            "noScopeKillCount",
            "noScopeKillCount",
            "NS",
            "No Scope Kill",
            Some("No Scope Kills"),
            40,
        ),
        num_col("score", "score", "S", "Score", Some("Score"), 40),
    ];

    if is_defuse_map {
        columns.push(num_col(
            "bomb-planted-count",
            "bombPlantedCount",
            "BP",
            "Bomb Planted",
            Some("Bomb Planted"),
            40,
        ));
        columns.push(num_col(
            "bomb-defused-count",
            "bombDefusedCount",
            "BD",
            "Bomb Defused",
            Some("Bomb Defused"),
            40,
        ));
    } else {
        columns.push(num_col(
            "hostage-rescued-count",
            "hostageRescuedCount",
            "HR",
            "Hostage Rescued",
            Some("Hostage Rescued"),
            40,
        ));
    }

    columns.extend([
        num_col(
            "five-kill-count",
            "fiveKillCount",
            "5K",
            "5-kill rounds",
            None,
            40,
        ),
        num_col(
            "four-kill-count",
            "fourKillCount",
            "4K",
            "4-kill rounds",
            None,
            40,
        ),
        num_col(
            "three-kill-count",
            "threeKillCount",
            "3K",
            "3-kill rounds",
            None,
            40,
        ),
        num_col(
            "two-kill-count",
            "twoKillCount",
            "2K",
            "2-kill rounds",
            None,
            40,
        ),
        num_col(
            "1-vs-five-won-count",
            "vsFiveWonCount",
            "1v5",
            "1 versus 5 won",
            None,
            40,
        ),
        num_col(
            "1-vs-four-won-count",
            "vsFourWonCount",
            "1v4",
            "1 versus 4 won",
            None,
            40,
        ),
        num_col(
            "1-vs-three-won-count",
            "vsThreeWonCount",
            "1v3",
            "1 versus 3 won",
            None,
            40,
        ),
        num_col(
            "1-vs-two-won-count",
            "vsTwoWonCount",
            "1v2",
            "1 versus 2 won",
            None,
            40,
        ),
        num_col(
            "1-vs-one-won-count",
            "vsOneWonCount",
            "1v1",
            "1 versus 1 won",
            None,
            40,
        ),
    ]);

    columns
}

/// Companion sort function for `kill-death-diff` column.
pub fn kill_death_diff_sort(a: &MatchPlayer, b: &MatchPlayer) -> Ordering {
    let diff_a = a.kill_count - a.death_count;
    let diff_b = b.kill_count - b.death_count;
    diff_a.cmp(&diff_b)
}

/// Companion sort function for nullable numeric columns (TTD / TTK); `None` sorts last.
pub fn nullable_number_sort(a: Option<f64>, b: Option<f64>) -> Ordering {
    match (a, b) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}
