// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/clutches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/end-reason.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/kill-feed.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-economy-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-information.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-icon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-tags.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-top-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-current-round.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-update-round-comment.tsx

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::rounds_overview::{build_rounds_navigation_bar, RoundsNavError, RoundsNavigationBarView};
use super::types::{
    build_match_round_path, build_match_rounds_path, format_milliseconds_to_timer, format_money,
    round_number, sum_by_i32, translate_economy_type, EconomyType, Game, KeyboardEventInput, Kill,
    MatchData, Round, RoundEndReason, TeamNumber, ToastMessage, ToastType,
    UpdateRoundCommentPayload, UpdateRoundTagsPayload, GRENADE_DECOY, GRENADE_FLASHBANG,
    GRENADE_HE, GRENADE_INCENDIARY, GRENADE_MOLOTOV, GRENADE_SMOKE,
};

pub const MAX_VISIBLE_ROUND_TAGS: usize = 10;
pub const ECONOMY_CHART_COLORS: [&str; 3] = ["#12805c", "#0d66d0", "#cb6f10"];

// ---------------------------------------------------------------------------
// use-current-round.ts
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-current-round.ts
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoundError {
    #[error("Round number {0} not found.")]
    NotFound(i32),
    #[error(transparent)]
    Nav(#[from] RoundsNavError),
}

pub fn select_current_round(match_data: &MatchData, round_number: i32) -> Result<&Round, RoundError> {
    match_data
        .rounds
        .iter()
        .find(|r| r.number == round_number)
        .ok_or(RoundError::NotFound(round_number))
}

// ---------------------------------------------------------------------------
// round-actions.ts & comment components
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-actions.ts
pub const ROUND_COMMENT_UPDATED_ACTION_TYPE: &str = "round/commentUpdated";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundCommentUpdatedAction {
    pub action_type: String,
    pub payload: UpdateRoundCommentPayload,
}

pub fn round_comment_updated(checksum: String, number: i32, comment: String) -> RoundCommentUpdatedAction {
    RoundCommentUpdatedAction {
        action_type: ROUND_COMMENT_UPDATED_ACTION_TYPE.to_string(),
        payload: UpdateRoundCommentPayload {
            checksum,
            number,
            comment,
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/use-update-round-comment.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateRoundCommentOutcome {
    Dispatched(RoundCommentUpdatedAction),
    Error(ToastMessage),
}

pub fn execute_update_round_comment(
    payload: UpdateRoundCommentPayload,
    send_ok: bool,
) -> UpdateRoundCommentOutcome {
    if send_ok {
        UpdateRoundCommentOutcome::Dispatched(round_comment_updated(
            payload.checksum,
            payload.number,
            payload.comment,
        ))
    } else {
        UpdateRoundCommentOutcome::Error(ToastMessage {
            id: "comment-update-error".to_string(),
            toast_type: ToastType::Error,
            content: "An error occurred".to_string(),
        })
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-icon.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundCommentIconView {
    pub markdown: String,
    pub max_tooltip_height_px: u32,
}

pub fn build_round_comment_icon(comment: &str) -> RoundCommentIconView {
    RoundCommentIconView {
        markdown: comment.to_string(),
        max_tooltip_height_px: 400,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-comment-input.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundCommentInputProps {
    pub checksum: String,
    pub number: i32,
    pub current_comment: String,
}

impl RoundCommentInputProps {
    pub fn to_update_payload(&self, new_comment: impl Into<String>) -> UpdateRoundCommentPayload {
        UpdateRoundCommentPayload {
            checksum: self.checksum.clone(),
            number: self.number,
            comment: new_comment.into(),
        }
    }
}

// ---------------------------------------------------------------------------
// round-tags.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-tags.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundTagsView {
    pub title: String,
    pub visible_tag_ids: Vec<String>,
    pub hidden_tag_ids: Vec<String>,
    pub hidden_count_badge: Option<String>,
    pub empty_message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UpdateRoundTagsOutcome {
    Dispatched(UpdateRoundTagsPayload),
    Error(ToastMessage),
}

pub fn build_round_tags_view(round: &Round) -> RoundTagsView {
    let split_at = round.tag_ids.len().min(MAX_VISIBLE_ROUND_TAGS);
    let visible_tag_ids = round.tag_ids[..split_at].to_vec();
    let hidden_tag_ids = round.tag_ids[split_at..].to_vec();
    let hidden_count_badge = (!hidden_tag_ids.is_empty()).then(|| format!("+{}", hidden_tag_ids.len()));
    let empty_message = visible_tag_ids.is_empty().then(|| "No tags".to_string());
    RoundTagsView {
        title: "Tags".to_string(),
        visible_tag_ids,
        hidden_tag_ids,
        hidden_count_badge,
        empty_message,
    }
}

pub fn execute_update_round_tags(
    checksum: &str,
    round_number: i32,
    tag_ids: Vec<String>,
    send_ok: bool,
) -> UpdateRoundTagsOutcome {
    if send_ok {
        UpdateRoundTagsOutcome::Dispatched(UpdateRoundTagsPayload {
            checksum: checksum.to_string(),
            round_number,
            tag_ids,
        })
    } else {
        UpdateRoundTagsOutcome::Error(ToastMessage {
            id: "update-round-tags-error".to_string(),
            toast_type: ToastType::Error,
            content: "An error occurred.".to_string(),
        })
    }
}

// ---------------------------------------------------------------------------
// clutches.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/clutches.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClutchLineView {
    pub key: String,
    pub clutcher_name: String,
    pub side: TeamNumber,
    pub opponent_count: i32,
    pub won: bool,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClutchesPanelView {
    pub title: String,
    pub empty_message: Option<String>,
    pub lines: Vec<ClutchLineView>,
}

pub fn build_clutches_panel(match_data: &MatchData, round: &Round) -> ClutchesPanelView {
    let lines: Vec<ClutchLineView> = match_data
        .clutches
        .iter()
        .filter(|c| c.round_number == round.number)
        .map(|c| ClutchLineView {
            key: format!("{}-{}", c.clutcher_name, c.tick),
            clutcher_name: c.clutcher_name.clone(),
            side: c.side,
            opponent_count: c.opponent_count,
            won: c.won,
            text: if c.won {
                format!("{} won a 1v{}", c.clutcher_name, c.opponent_count)
            } else {
                format!("{} lost a 1v{}", c.clutcher_name, c.opponent_count)
            },
        })
        .collect();
    let empty_message = lines
        .is_empty()
        .then(|| "No clutches in this round".to_string());
    ClutchesPanelView {
        title: "Clutches".to_string(),
        empty_message,
        lines,
    }
}

// ---------------------------------------------------------------------------
// end-reason.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/end-reason.tsx
pub fn round_end_reason_text(end_reason: i32) -> &'static str {
    match RoundEndReason::from_i32(end_reason) {
        RoundEndReason::TargetBombed => "Target Successfully Bombed!",
        RoundEndReason::TerroristsEscaped => "Terrorists escaped!",
        RoundEndReason::CounterTerroristsStoppedEscape => {
            "Counter-Terrorists stopped Terrorists from escape!"
        }
        RoundEndReason::TerroristsStopped => "Escaping terrorists have all been neutralized!",
        RoundEndReason::BombDefused => "The bomb has been defused!",
        RoundEndReason::CtWin => "Counter-Terrorists win!",
        RoundEndReason::TerroristWin => "Terrorists win!",
        RoundEndReason::Draw => "Round draw!",
        RoundEndReason::HostagesRescued => "All Hostages have been rescued!",
        RoundEndReason::TargetSaved => "Target has been saved!",
        RoundEndReason::HostagesNotRescued => "Hostages have not been rescued!",
        RoundEndReason::TerroristsNotEscaped => "Terrorists have not escaped!",
        RoundEndReason::GameStart => "Game Commencing!",
        RoundEndReason::TerroristsSurrender => "Terrorists surrender!",
        RoundEndReason::CounterTerroristsSurrender => "Counter-Terrorists surrender!",
        RoundEndReason::TerroristsPlanted => "Terrorists Planted the bomb!",
        RoundEndReason::CounterTerroristsReachedHostage => {
            "Counter-Terrorists Reached the hostage!"
        }
        RoundEndReason::Unknown => "Unknown",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndReasonPanelView {
    pub title: String,
    pub text: String,
}

pub fn build_end_reason_panel(round: &Round) -> EndReasonPanelView {
    EndReasonPanelView {
        title: "Round end reason".to_string(),
        text: round_end_reason_text(round.end_reason).to_string(),
    }
}

// ---------------------------------------------------------------------------
// kill-feed.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/kill-feed.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundKillFeedItem {
    pub kill: Kill,
    pub watch_tick: i64,
    pub focus_steam_id: Option<String>,
    pub time_to_kill: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundKillFeedPanelView {
    pub title: String,
    pub tickrate: f64,
    pub round_freezetime_end_tick: i64,
    pub items: Vec<RoundKillFeedItem>,
}

pub fn build_round_kill_feed_panel(match_data: &MatchData, round: &Round) -> RoundKillFeedPanelView {
    let pre_roll = (match_data.tickrate * 5.0) as i64;
    let items = match_data
        .kills
        .iter()
        .filter(|k| k.round_number == round.number)
        .map(|k| RoundKillFeedItem {
            kill: k.clone(),
            watch_tick: k.tick - pre_roll,
            focus_steam_id: k.killer_steam_id.clone(),
            time_to_kill: k.time_to_kill,
        })
        .collect();
    RoundKillFeedPanelView {
        title: "Kills".to_string(),
        tickrate: match_data.tickrate,
        round_freezetime_end_tick: round.freezetime_end_tick,
        items,
    }
}

// ---------------------------------------------------------------------------
// players-economy-chart.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-economy-chart.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomySeriesData {
    pub player_names_team_a: Vec<String>,
    pub player_names_team_b: Vec<String>,
    pub cash_data_team_a: Vec<i32>,
    pub cash_data_team_b: Vec<i32>,
    pub cash_spent_data_team_a: Vec<i32>,
    pub cash_spent_data_team_b: Vec<i32>,
    pub equipment_value_data_team_a: Vec<i32>,
    pub equipment_value_data_team_b: Vec<i32>,
    pub max_value: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyBarSeries {
    pub name: String,
    pub label_position: String,
    pub data: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyChartOption {
    pub colors: Vec<String>,
    pub x_axis_max: i32,
    pub x_axis_inverse: bool,
    pub y_axis_position: String,
    pub y_axis_categories: Vec<String>,
    pub series: Vec<EconomyBarSeries>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyOverviewView {
    pub name: String,
    pub cash: String,
    pub equipment_value: String,
    pub cash_spent: String,
    pub economy_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersEconomyChartView {
    pub title: String,
    pub team_a_overview: TeamEconomyOverviewView,
    pub team_b_overview: TeamEconomyOverviewView,
    pub chart_option_team_a: EconomyChartOption,
    pub chart_option_team_b: EconomyChartOption,
    pub chart_height_team_a: usize,
    pub chart_height_team_b: usize,
}

pub fn build_economy_series_data(match_data: &MatchData, round: &Round) -> EconomySeriesData {
    let mut player_names_team_a = Vec::new();
    let mut cash_data_team_a = Vec::new();
    let mut cash_spent_data_team_a = Vec::new();
    let mut equipment_value_data_team_a = Vec::new();
    let mut player_names_team_b = Vec::new();
    let mut cash_data_team_b = Vec::new();
    let mut cash_spent_data_team_b = Vec::new();
    let mut equipment_value_data_team_b = Vec::new();

    for player in &match_data.players {
        let Some(econ) = match_data
            .players_economies
            .iter()
            .find(|e| e.round_number == round.number && e.player_steam_id == player.steam_id)
        else {
            continue;
        };
        if player.team_name == match_data.team_a.name {
            player_names_team_a.push(player.name.clone());
            cash_data_team_a.push(econ.start_money);
            cash_spent_data_team_a.push(econ.money_spent);
            equipment_value_data_team_a.push(econ.equipment_value);
        } else {
            player_names_team_b.push(player.name.clone());
            cash_data_team_b.push(econ.start_money);
            cash_spent_data_team_b.push(econ.money_spent);
            equipment_value_data_team_b.push(econ.equipment_value);
        }
    }

    let max_value = cash_data_team_a
        .iter()
        .chain(&cash_data_team_b)
        .chain(&cash_spent_data_team_a)
        .chain(&cash_spent_data_team_b)
        .chain(&equipment_value_data_team_a)
        .chain(&equipment_value_data_team_b)
        .copied()
        .fold(0i32, i32::max);

    EconomySeriesData {
        player_names_team_a,
        player_names_team_b,
        cash_data_team_a,
        cash_data_team_b,
        cash_spent_data_team_a,
        cash_spent_data_team_b,
        equipment_value_data_team_a,
        equipment_value_data_team_b,
        max_value,
    }
}

pub fn build_players_economy_chart(match_data: &MatchData, round: &Round) -> PlayersEconomyChartView {
    let data = build_economy_series_data(match_data, round);
    let chart_height_team_a = data.player_names_team_a.len() * 100;
    let chart_height_team_b = data.player_names_team_b.len() * 100;

    let chart_option_team_a = EconomyChartOption {
        colors: ECONOMY_CHART_COLORS.iter().map(|s| (*s).to_string()).collect(),
        x_axis_max: data.max_value,
        x_axis_inverse: true,
        y_axis_position: "right".to_string(),
        y_axis_categories: data.player_names_team_a,
        series: vec![
            EconomyBarSeries {
                name: "Cash".to_string(),
                label_position: "left".to_string(),
                data: data.cash_data_team_a,
            },
            EconomyBarSeries {
                name: "Cash spent".to_string(),
                label_position: "left".to_string(),
                data: data.cash_spent_data_team_a,
            },
            EconomyBarSeries {
                name: "Equipment value".to_string(),
                label_position: "left".to_string(),
                data: data.equipment_value_data_team_a,
            },
        ],
    };

    let chart_option_team_b = EconomyChartOption {
        colors: ECONOMY_CHART_COLORS.iter().map(|s| (*s).to_string()).collect(),
        x_axis_max: data.max_value,
        x_axis_inverse: false,
        y_axis_position: "left".to_string(),
        y_axis_categories: data.player_names_team_b,
        series: vec![
            EconomyBarSeries {
                name: "Cash".to_string(),
                label_position: "right".to_string(),
                data: data.cash_data_team_b,
            },
            EconomyBarSeries {
                name: "Cash spent".to_string(),
                label_position: "right".to_string(),
                data: data.cash_spent_data_team_b,
            },
            EconomyBarSeries {
                name: "Equipment value".to_string(),
                label_position: "right".to_string(),
                data: data.equipment_value_data_team_b,
            },
        ],
    };

    PlayersEconomyChartView {
        title: "Teams economy".to_string(),
        team_a_overview: TeamEconomyOverviewView {
            name: match_data.team_a.name.clone(),
            cash: format_money(round.team_a_start_money),
            equipment_value: format_money(round.team_a_equipment_value),
            cash_spent: format_money(round.team_a_money_spent),
            economy_label: translate_economy_type(round.team_a_economy_type).to_string(),
        },
        team_b_overview: TeamEconomyOverviewView {
            name: match_data.team_b.name.clone(),
            cash: format_money(round.team_b_start_money),
            equipment_value: format_money(round.team_b_equipment_value),
            cash_spent: format_money(round.team_b_money_spent),
            economy_label: translate_economy_type(round.team_b_economy_type).to_string(),
        },
        chart_option_team_a,
        chart_option_team_b,
        chart_height_team_a,
        chart_height_team_b,
    }
}

// ---------------------------------------------------------------------------
// players-information.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/players-information.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundInfoView {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub time_alive_seconds: f64,
    pub kills: usize,
    pub headshot_kills: usize,
    pub trade_kills: usize,
    pub airborne_kills: usize,
    pub blinded_kills: usize,
    pub chicken_kills: usize,
    pub deaths: usize,
    pub trade_deaths: usize,
    pub blinded_deaths: usize,
    pub flashbangs: usize,
    pub he_grenades: usize,
    pub smokes: usize,
    pub decoys: usize,
    pub fire_grenades: usize,
    pub weapon_shots: usize,
    pub damage_dealt: i32,
    pub opponents_hurt: usize,
    pub own_team_damage: i32,
    pub own_damage: i32,
    pub cash: String,
    pub cash_spent: String,
    pub equipment_value: String,
    pub strategy: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersInformationView {
    pub title: String,
    pub team_a: Vec<PlayerRoundInfoView>,
    pub team_b: Vec<PlayerRoundInfoView>,
}

pub fn build_players_information(match_data: &MatchData, round: &Round) -> PlayersInformationView {
    let round_shots: Vec<_> = match_data
        .shots
        .iter()
        .filter(|s| s.round_number == round.number)
        .collect();
    let round_kills: Vec<_> = match_data
        .kills
        .iter()
        .filter(|k| k.round_number == round.number)
        .collect();
    let round_damages: Vec<_> = match_data
        .damages
        .iter()
        .filter(|d| d.round_number == round.number)
        .collect();
    let round_chickens: Vec<_> = match_data
        .chicken_deaths
        .iter()
        .filter(|c| c.round_number == round.number)
        .collect();
    let round_economies: Vec<_> = match_data
        .players_economies
        .iter()
        .filter(|e| e.round_number == round.number)
        .collect();

    let build_team = |team_name: &str| -> Vec<PlayerRoundInfoView> {
        match_data
            .players
            .iter()
            .filter(|p| p.team_name == team_name)
            .map(|player| {
                let death_tick = round_kills
                    .iter()
                    .find(|k| k.victim_steam_id == player.steam_id)
                    .map_or(round.end_officially_tick, |k| k.tick);
                let time_alive_seconds =
                    round_number((death_tick - round.freezetime_end_tick) as f64 / match_data.tickrate, 0);

                let kills: Vec<_> = round_kills
                    .iter()
                    .filter(|k| k.killer_steam_id.as_deref() == Some(player.steam_id.as_str()))
                    .collect();
                let deaths: Vec<_> = round_kills
                    .iter()
                    .filter(|k| k.victim_steam_id == player.steam_id)
                    .collect();
                let player_shots: Vec<_> = round_shots
                    .iter()
                    .filter(|s| s.player_steam_id == player.steam_id)
                    .collect();
                let player_damages: Vec<_> = round_damages
                    .iter()
                    .filter(|d| d.attacker_steam_id == player.steam_id)
                    .collect();

                let damage_dealt = sum_by_i32(&player_damages, |d| d.health_damage);
                let own_damage: i32 = player_damages
                    .iter()
                    .filter(|d| d.victim_steam_id == player.steam_id)
                    .map(|d| d.health_damage)
                    .sum();
                let own_team_damage: i32 = player_damages
                    .iter()
                    .filter(|d| d.victim_team_name == player.team_name)
                    .map(|d| d.health_damage)
                    .sum();
                let opponents_hurt: HashSet<&str> = player_damages
                    .iter()
                    .filter(|d| {
                        d.victim_steam_id != player.steam_id
                            && d.victim_team_name != player.team_name
                    })
                    .map(|d| d.victim_steam_id.as_str())
                    .collect();

                let econ = round_economies
                    .iter()
                    .find(|e| e.player_steam_id == player.steam_id);
                let start_money = econ.map_or(0, |e| e.start_money);
                let money_spent = econ.map_or(0, |e| e.money_spent);
                let equipment_value = econ.map_or(0, |e| e.equipment_value);
                let economy_type = econ.map_or(EconomyType::Eco, |e| e.economy_type);

                PlayerRoundInfoView {
                    steam_id: player.steam_id.clone(),
                    name: player.name.clone(),
                    avatar: player.avatar.clone(),
                    time_alive_seconds,
                    kills: kills.len(),
                    headshot_kills: kills.iter().filter(|k| k.is_headshot).count(),
                    trade_kills: kills.iter().filter(|k| k.is_trade_kill).count(),
                    airborne_kills: kills.iter().filter(|k| k.is_killer_airborne).count(),
                    blinded_kills: kills.iter().filter(|k| k.is_killer_blinded).count(),
                    chicken_kills: round_chickens
                        .iter()
                        .filter(|c| c.killer_steam_id == player.steam_id)
                        .count(),
                    deaths: deaths.len(),
                    trade_deaths: deaths.iter().filter(|k| k.is_trade_death).count(),
                    blinded_deaths: deaths.iter().filter(|k| k.is_victim_blinded).count(),
                    flashbangs: player_shots
                        .iter()
                        .filter(|s| s.weapon_name == GRENADE_FLASHBANG)
                        .count(),
                    he_grenades: player_shots
                        .iter()
                        .filter(|s| s.weapon_name == GRENADE_HE)
                        .count(),
                    smokes: player_shots
                        .iter()
                        .filter(|s| s.weapon_name == GRENADE_SMOKE)
                        .count(),
                    decoys: player_shots
                        .iter()
                        .filter(|s| s.weapon_name == GRENADE_DECOY)
                        .count(),
                    fire_grenades: player_shots
                        .iter()
                        .filter(|s| {
                            s.weapon_name == GRENADE_INCENDIARY || s.weapon_name == GRENADE_MOLOTOV
                        })
                        .count(),
                    weapon_shots: player_shots.len(),
                    damage_dealt,
                    opponents_hurt: opponents_hurt.len(),
                    own_team_damage,
                    own_damage,
                    cash: format_money(start_money),
                    cash_spent: format_money(money_spent),
                    equipment_value: format_money(equipment_value),
                    strategy: translate_economy_type(economy_type).to_string(),
                }
            })
            .collect()
    };

    PlayersInformationView {
        title: "Players stats".to_string(),
        team_a: build_team(&match_data.team_a.name),
        team_b: build_team(&match_data.team_b.name),
    }
}

// ---------------------------------------------------------------------------
// round-top-bar.tsx & round.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round-top-bar.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundTopBarView {
    pub round_number: i32,
    pub team_a_name: String,
    pub team_a_side: TeamNumber,
    pub team_a_score: i32,
    pub formatted_duration: String,
    pub team_b_name: String,
    pub team_b_side: TeamNumber,
    pub team_b_score: i32,
    pub demo_path: String,
    pub game: Game,
    pub start_tick: i64,
}

pub fn build_round_top_bar(match_data: &MatchData, round: &Round) -> RoundTopBarView {
    RoundTopBarView {
        round_number: round.number,
        team_a_name: match_data.team_a.name.clone(),
        team_a_side: round.team_a_side,
        team_a_score: round.team_a_score,
        formatted_duration: format_milliseconds_to_timer(round.duration),
        team_b_name: match_data.team_b.name.clone(),
        team_b_side: round.team_b_side,
        team_b_score: round.team_b_score,
        demo_path: match_data.demo_file_path.clone(),
        game: match_data.game,
        start_tick: round.start_tick,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/round/round.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RoundPageView {
    NotFound {
        message: String,
    },
    Loaded {
        top_bar: RoundTopBarView,
        kill_feed: RoundKillFeedPanelView,
        clutches: ClutchesPanelView,
        end_reason: EndReasonPanelView,
        tags: RoundTagsView,
        comment_input: RoundCommentInputProps,
        economy_chart: PlayersEconomyChartView,
        players_information: PlayersInformationView,
        navigation_bar: RoundsNavigationBarView,
    },
}

pub fn build_round_page(
    match_data: &MatchData,
    checksum: &str,
    round_number: i32,
) -> Result<RoundPageView, RoundsNavError> {
    let Some(round) = match_data.rounds.iter().find(|r| r.number == round_number) else {
        return Ok(RoundPageView::NotFound {
            message: format!("Round number {round_number} not found."),
        });
    };
    Ok(RoundPageView::Loaded {
        top_bar: build_round_top_bar(match_data, round),
        kill_feed: build_round_kill_feed_panel(match_data, round),
        clutches: build_clutches_panel(match_data, round),
        end_reason: build_end_reason_panel(round),
        tags: build_round_tags_view(round),
        comment_input: RoundCommentInputProps {
            checksum: round.match_checksum.clone(),
            number: round.number,
            current_comment: round.comment.clone(),
        },
        economy_chart: build_players_economy_chart(match_data, round),
        players_information: build_players_information(match_data, round),
        navigation_bar: build_rounds_navigation_bar(match_data, Some(checksum), Some(round_number))?,
    })
}

pub fn handle_round_keydown(
    event: KeyboardEventInput<'_>,
    checksum: &str,
    round_number: i32,
    round_count: usize,
) -> Option<String> {
    if event.has_modifier_key() || event.is_editable_target {
        return None;
    }
    if event.key == "ArrowRight" && round_count as i32 > round_number {
        return Some(build_match_round_path(checksum, round_number + 1));
    }
    if event.key == "ArrowLeft" {
        return if round_number > 1 {
            Some(build_match_round_path(checksum, round_number - 1))
        } else {
            Some(build_match_rounds_path(checksum))
        };
    }
    None
}
