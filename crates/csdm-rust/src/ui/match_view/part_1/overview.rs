// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/copy-match-share-code.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/export-match-as-xlsx-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/export-match-to-json-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/reveal-match-demo-in-explorer-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/scoreboard-columns-visibility.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/see-demo-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/watch-match-at-tick-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/action-bar/watch-match-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/match-overview-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/match-overview-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/match-overview.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/overview/scoreboard/bans-cell.tsx

//! Match overview action bar descriptors, watch-at-tick dialog reducer, context/provider config, and bans cell.

use serde::{Deserialize, Serialize};

use super::types::{
    Game, MatchData, MatchPlayer, MatchViewError, Round, SortDirection, SortedColumn, TableName,
    WatchDemoPayload, is_counter_strike_startable, is_defuse_map_from_name,
};

// ---------------------------------------------------------------------------
// action-bar/copy-match-share-code.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyMatchShareCodeButtonProps {
    pub share_code: String,
}

pub fn build_copy_match_share_code_button(match_data: &MatchData) -> CopyMatchShareCodeButtonProps {
    CopyMatchShareCodeButtonProps {
        share_code: match_data.share_code.clone(),
    }
}

// ---------------------------------------------------------------------------
// action-bar/export-match-as-xlsx-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchAsXlsxButtonProps {
    pub checksums: Vec<String>,
}

pub fn build_export_match_as_xlsx_button(match_data: &MatchData) -> ExportMatchAsXlsxButtonProps {
    ExportMatchAsXlsxButtonProps {
        checksums: vec![match_data.checksum.clone()],
    }
}

// ---------------------------------------------------------------------------
// action-bar/export-match-to-json-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchToJsonButtonProps {
    pub label: String,
    pub checksums: Vec<String>,
}

pub fn build_export_match_to_json_button(match_data: &MatchData) -> ExportMatchToJsonButtonProps {
    ExportMatchToJsonButtonProps {
        label: "JSON export".to_string(),
        checksums: vec![match_data.checksum.clone()],
    }
}

// ---------------------------------------------------------------------------
// action-bar/reveal-match-demo-in-explorer-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RevealMatchDemoOutcome {
    RevealInExplorer { path: String },
    OpenUpdateDemoLocationDialog { checksum: String, demo_file_path: String },
}

pub fn resolve_reveal_match_demo_action(
    match_data: &MatchData,
    file_exists: bool,
) -> RevealMatchDemoOutcome {
    if file_exists {
        RevealMatchDemoOutcome::RevealInExplorer {
            path: match_data.demo_file_path.clone(),
        }
    } else {
        RevealMatchDemoOutcome::OpenUpdateDemoLocationDialog {
            checksum: match_data.checksum.clone(),
            demo_file_path: match_data.demo_file_path.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// action-bar/see-demo-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SeeDemoOutcome {
    NavigateToDemo { demo_file_path: String },
    OpenUpdateDemoLocationDialog { checksum: String, demo_file_path: String },
}

pub fn resolve_see_demo_action(match_data: &MatchData, demo_exists: bool) -> SeeDemoOutcome {
    if demo_exists {
        SeeDemoOutcome::NavigateToDemo {
            demo_file_path: match_data.demo_file_path.clone(),
        }
    } else {
        SeeDemoOutcome::OpenUpdateDemoLocationDialog {
            checksum: match_data.checksum.clone(),
            demo_file_path: match_data.demo_file_path.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// action-bar/watch-match-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchMatchButtonProps {
    pub demo_path: String,
    pub game: Game,
}

pub fn build_watch_match_button(match_data: &MatchData) -> WatchMatchButtonProps {
    WatchMatchButtonProps {
        demo_path: match_data.demo_file_path.clone(),
        game: match_data.game,
    }
}

// ---------------------------------------------------------------------------
// action-bar/watch-match-at-tick-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchAtTickDialogState {
    pub tick: String,
    pub is_cs_running_dialog_visible: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum WatchAtTickAction {
    TickChanged(String),
    ShowCsRunningDialog,
    Reset,
}

pub fn watch_at_tick_reducer(
    mut state: WatchAtTickDialogState,
    action: &WatchAtTickAction,
) -> WatchAtTickDialogState {
    match action {
        WatchAtTickAction::TickChanged(tick) => state.tick = tick.clone(),
        WatchAtTickAction::ShowCsRunningDialog => state.is_cs_running_dialog_visible = true,
        WatchAtTickAction::Reset => return WatchAtTickDialogState::default(),
    }
    state
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum WatchAtTickSubmitOutcome {
    NoOp,
    ShowCsRunningDialog,
    WatchDemo(WatchDemoPayload),
}

pub fn submit_watch_at_tick(
    match_data: &MatchData,
    state: &WatchAtTickDialogState,
    is_kill_cs_required: bool,
) -> Result<WatchAtTickSubmitOutcome, MatchViewError> {
    if state.tick.is_empty() {
        return Ok(WatchAtTickSubmitOutcome::NoOp);
    }
    let parsed_tick = state
        .tick
        .parse::<i64>()
        .map_err(|_| MatchViewError::InvalidTick(state.tick.clone()))?;
    if is_kill_cs_required {
        return Ok(WatchAtTickSubmitOutcome::ShowCsRunningDialog);
    }
    Ok(WatchAtTickSubmitOutcome::WatchDemo(WatchDemoPayload {
        demo_path: match_data.demo_file_path.clone(),
        start_tick: parsed_tick,
        focus_steam_id: None,
    }))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchMatchAtTickButtonView {
    pub visible: bool,
    pub label: String,
}

pub fn build_watch_match_at_tick_button(game: Game, is_mac: bool) -> WatchMatchAtTickButtonView {
    WatchMatchAtTickButtonView {
        visible: is_counter_strike_startable(game, is_mac),
        label: "Watch at tick".to_string(),
    }
}

// ---------------------------------------------------------------------------
// action-bar/scoreboard-columns-visibility.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardColumnsVisibilityProps {
    pub primary_table_key: TableName,
    pub linked_table_keys: Vec<TableName>,
    pub is_disabled: bool,
}

pub fn build_scoreboard_columns_visibility(
    context: &MatchOverviewContextValue,
) -> ScoreboardColumnsVisibilityProps {
    ScoreboardColumnsVisibilityProps {
        primary_table_key: context.table_team_a.persist_state_key,
        linked_table_keys: vec![context.table_team_b.persist_state_key],
        is_disabled: false,
    }
}

// ---------------------------------------------------------------------------
// action-bar/action-bar.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchActionBarView {
    pub watch_match: WatchMatchButtonProps,
    pub watch_at_tick: WatchMatchAtTickButtonView,
    pub reveal_demo_path: String,
    pub see_demo_path: String,
    pub copy_share_code: CopyMatchShareCodeButtonProps,
    pub export_xlsx: ExportMatchAsXlsxButtonProps,
    pub export_json: ExportMatchToJsonButtonProps,
    pub columns_visibility: ScoreboardColumnsVisibilityProps,
}

pub fn build_match_action_bar(
    match_data: &MatchData,
    context: &MatchOverviewContextValue,
    is_mac: bool,
) -> MatchActionBarView {
    MatchActionBarView {
        watch_match: build_watch_match_button(match_data),
        watch_at_tick: build_watch_match_at_tick_button(match_data.game, is_mac),
        reveal_demo_path: match_data.demo_file_path.clone(),
        see_demo_path: match_data.demo_file_path.clone(),
        copy_share_code: build_copy_match_share_code_button(match_data),
        export_xlsx: build_export_match_as_xlsx_button(match_data),
        export_json: build_export_match_to_json_button(match_data),
        columns_visibility: build_scoreboard_columns_visibility(context),
    }
}

// ---------------------------------------------------------------------------
// match-overview-context.ts & match-overview-provider.tsx
// ---------------------------------------------------------------------------

pub fn get_match_player_row_id(player: &MatchPlayer) -> String {
    player.steam_id.clone()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardTableDescriptor {
    pub data: Vec<MatchPlayer>,
    pub row_selection: String,
    pub persist_state_key: TableName,
    pub is_defuse_map: bool,
    pub sorted_column: SortedColumn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchOverviewContextValue {
    pub table_team_a: ScoreboardTableDescriptor,
    pub table_team_b: ScoreboardTableDescriptor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardContextMenuProps {
    pub steam_id: String,
    pub name: String,
    pub demo_path: String,
    pub tag_ids: Vec<String>,
}

pub fn build_scoreboard_context_menu(
    match_data: &MatchData,
    selected_players: &[MatchPlayer],
) -> Option<ScoreboardContextMenuProps> {
    if selected_players.len() != 1 {
        return None;
    }
    let player = &selected_players[0];
    Some(ScoreboardContextMenuProps {
        steam_id: player.steam_id.clone(),
        name: player.name.clone(),
        demo_path: match_data.demo_file_path.clone(),
        tag_ids: player.tag_ids.clone(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ScoreboardKeyAction {
    OpenPlayersTagsDialog {
        default_tag_ids: Vec<String>,
        steam_ids: Vec<String>,
    },
}

pub fn handle_scoreboard_key_down(
    key: &str,
    selected_players: &[MatchPlayer],
) -> Option<ScoreboardKeyAction> {
    if key == "t" && selected_players.len() == 1 {
        let player = &selected_players[0];
        return Some(ScoreboardKeyAction::OpenPlayersTagsDialog {
            default_tag_ids: player.tag_ids.clone(),
            steam_ids: vec![player.steam_id.clone()],
        });
    }
    None
}

pub fn build_match_overview_context(match_data: &MatchData) -> MatchOverviewContextValue {
    let is_defuse_map = is_defuse_map_from_name(&match_data.map_name);
    let default_sort = SortedColumn {
        id: "damage-health".to_string(),
        direction: SortDirection::Desc,
    };
    let players_a: Vec<MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_a.name)
        .cloned()
        .collect();
    let players_b: Vec<MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_b.name)
        .cloned()
        .collect();

    MatchOverviewContextValue {
        table_team_a: ScoreboardTableDescriptor {
            data: players_a,
            row_selection: "single".to_string(),
            persist_state_key: TableName::MatchScoreboard,
            is_defuse_map,
            sorted_column: default_sort.clone(),
        },
        table_team_b: ScoreboardTableDescriptor {
            data: players_b,
            row_selection: "single".to_string(),
            persist_state_key: TableName::MatchScoreboard,
            is_defuse_map,
            sorted_column: default_sort,
        },
    }
}

// ---------------------------------------------------------------------------
// match-overview.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardSectionProps {
    pub team_name: String,
    pub score: i32,
    pub score_opposite_team: i32,
    pub table: ScoreboardTableDescriptor,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchOverviewView {
    pub action_bar: MatchActionBarView,
    pub scoreboard_team_a: ScoreboardSectionProps,
    pub rounds_timeline: Vec<Round>,
    pub scoreboard_team_b: ScoreboardSectionProps,
}

pub fn build_match_overview_view(match_data: &MatchData, is_mac: bool) -> MatchOverviewView {
    let context = build_match_overview_context(match_data);
    let action_bar = build_match_action_bar(match_data, &context, is_mac);

    MatchOverviewView {
        action_bar,
        scoreboard_team_a: ScoreboardSectionProps {
            team_name: match_data.team_a.name.clone(),
            score: match_data.team_a.score,
            score_opposite_team: match_data.team_b.score,
            table: context.table_team_a,
        },
        rounds_timeline: match_data.rounds.clone(),
        scoreboard_team_b: ScoreboardSectionProps {
            team_name: match_data.team_b.name.clone(),
            score: match_data.team_b.score,
            score_opposite_team: match_data.team_a.score,
            table: context.table_team_b,
        },
    }
}

// ---------------------------------------------------------------------------
// scoreboard/bans-cell.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BansCellView {
    pub show_vac_banned: bool,
    pub show_game_banned: bool,
    pub show_community_banned: bool,
}

pub fn build_bans_cell(last_ban_date: Option<&str>) -> BansCellView {
    BansCellView {
        show_vac_banned: last_ban_date.is_some(),
        show_game_banned: false,
        show_community_banned: false,
    }
}
