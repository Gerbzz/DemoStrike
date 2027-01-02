// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/round-entry.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-entries.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-history.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/play-demo-at-tick-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/rounds-navigation-bar.tsx

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::types::{
    build_match_round_path, build_match_rounds_path, format_money, get_team_color,
    is_counter_strike_startable, translate_economy_type, Game, KeyboardEventInput, Kill,
    MatchData, MatchPlayer, PlayerColor, Round, TagInfo, TeamNumber,
};

pub const MAX_VISIBLE_ROUND_HISTORY_TAGS: usize = 9;

// ---------------------------------------------------------------------------
// play-demo-at-tick-button.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/play-demo-at-tick-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayDemoAtTickRequest {
    pub demo_path: String,
    pub start_tick: i64,
    pub focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlayDemoAtTickAction {
    ConfirmKillCounterStrike,
    WatchDemo(PlayDemoAtTickRequest),
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayDemoAtTickButtonState {
    pub demo_path: String,
    pub game: Game,
    pub tick: i64,
    pub tooltip: String,
    pub focus_steam_id: Option<String>,
    pub size: u32,
    pub is_checking_cs_status: bool,
    pub is_visible: bool,
}

impl PlayDemoAtTickButtonState {
    pub fn new(
        demo_path: impl Into<String>,
        game: Game,
        tick: i64,
        tooltip: impl Into<String>,
        focus_steam_id: Option<String>,
        size: Option<u32>,
    ) -> Self {
        Self {
            demo_path: demo_path.into(),
            game,
            tick,
            tooltip: tooltip.into(),
            focus_steam_id,
            size: size.unwrap_or(30),
            is_checking_cs_status: false,
            is_visible: is_counter_strike_startable(game),
        }
    }

    pub fn on_click(&mut self, should_kill_cs: bool) -> PlayDemoAtTickAction {
        if !self.is_visible || self.is_checking_cs_status {
            return PlayDemoAtTickAction::Ignored;
        }
        self.is_checking_cs_status = true;
        let action = if should_kill_cs {
            PlayDemoAtTickAction::ConfirmKillCounterStrike
        } else {
            PlayDemoAtTickAction::WatchDemo(self.build_request())
        };
        self.is_checking_cs_status = false;
        action
    }

    pub fn build_request(&self) -> PlayDemoAtTickRequest {
        PlayDemoAtTickRequest {
            demo_path: self.demo_path.clone(),
            start_tick: self.tick,
            focus_steam_id: self.focus_steam_id.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// round-entry.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/round-entry.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundAvatarView {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub color: Option<PlayerColor>,
    pub has_been_killed: bool,
    pub opacity: f64,
    pub kill_dot_colors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundEconomyRowView {
    pub title: String,
    pub value_team_a: String,
    pub value_team_b: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundEntryView {
    pub round_number: i32,
    pub match_checksum: String,
    pub comment: String,
    pub has_comment: bool,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub winner_side: TeamNumber,
    pub bomb_event_site: Option<String>,
    pub avatars_team_a: Vec<RoundAvatarView>,
    pub avatars_team_b: Vec<RoundAvatarView>,
    pub kills: Vec<Kill>,
    pub economy_rows: Vec<RoundEconomyRowView>,
    pub watch_round_tick: i64,
    pub freezetime_end_tick: i64,
    pub tickrate: f64,
}

fn build_avatars(players: &[&MatchPlayer], kills: &[Kill]) -> Vec<RoundAvatarView> {
    players
        .iter()
        .map(|player| {
            let has_been_killed = kills.iter().any(|k| k.victim_steam_id == player.steam_id);
            let kill_dot_colors: Vec<String> = kills
                .iter()
                .filter(|k| k.killer_steam_id.as_deref() == Some(player.steam_id.as_str()))
                .map(|k| get_team_color(k.killer_side).to_string())
                .collect();
            RoundAvatarView {
                steam_id: player.steam_id.clone(),
                name: player.name.clone(),
                avatar: player.avatar.clone(),
                color: player.color,
                has_been_killed,
                opacity: if has_been_killed { 0.3 } else { 1.0 },
                kill_dot_colors,
            }
        })
        .collect()
}

pub fn build_round_entry(match_data: &MatchData, round: &Round) -> RoundEntryView {
    let players_team_a: Vec<&MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_a.name)
        .collect();
    let players_team_b: Vec<&MatchPlayer> = match_data
        .players
        .iter()
        .filter(|p| p.team_name == match_data.team_b.name)
        .collect();
    let kills: Vec<Kill> = match_data
        .kills
        .iter()
        .filter(|k| k.round_number == round.number)
        .cloned()
        .collect();

    let bomb_exploded_site = match_data
        .bombs_exploded
        .iter()
        .find(|b| b.round_number == round.number)
        .map(|b| b.site.as_str())
        .filter(|s| !s.is_empty());
    let bomb_defused_site = match_data
        .bombs_defused
        .iter()
        .find(|b| b.round_number == round.number)
        .map(|b| b.site.as_str())
        .filter(|s| !s.is_empty());
    let bomb_event_site = bomb_exploded_site
        .or(bomb_defused_site)
        .map(str::to_string);

    let economy_rows = vec![
        RoundEconomyRowView {
            title: "Cash".to_string(),
            value_team_a: format_money(round.team_a_start_money),
            value_team_b: format_money(round.team_b_start_money),
        },
        RoundEconomyRowView {
            title: "Cash spent".to_string(),
            value_team_a: format_money(round.team_a_money_spent),
            value_team_b: format_money(round.team_b_money_spent),
        },
        RoundEconomyRowView {
            title: "Equipment value".to_string(),
            value_team_a: format_money(round.team_a_equipment_value),
            value_team_b: format_money(round.team_b_equipment_value),
        },
        RoundEconomyRowView {
            title: "Economy type".to_string(),
            value_team_a: translate_economy_type(round.team_a_economy_type).to_string(),
            value_team_b: translate_economy_type(round.team_b_economy_type).to_string(),
        },
    ];

    RoundEntryView {
        round_number: round.number,
        match_checksum: round.match_checksum.clone(),
        comment: round.comment.clone(),
        has_comment: !round.comment.is_empty(),
        team_a_side: round.team_a_side,
        team_b_side: round.team_b_side,
        team_a_score: round.team_a_score,
        team_b_score: round.team_b_score,
        winner_side: round.winner_side,
        bomb_event_site,
        avatars_team_a: build_avatars(&players_team_a, &kills),
        avatars_team_b: build_avatars(&players_team_b, &kills),
        kills,
        economy_rows,
        watch_round_tick: round.start_tick,
        freezetime_end_tick: round.freezetime_end_tick,
        tickrate: match_data.tickrate,
    }
}

// ---------------------------------------------------------------------------
// rounds-entries.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-entries.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundsEntriesItem {
    pub entry: RoundEntryView,
    pub show_side_switch_after: bool,
}

pub fn build_rounds_entries(match_data: &MatchData) -> Vec<RoundsEntriesItem> {
    let rounds = &match_data.rounds;
    rounds
        .iter()
        .enumerate()
        .map(|(index, round)| {
            let show_side_switch_after = if index + 1 < rounds.len() {
                round.team_a_side != rounds[index + 1].team_a_side
            } else {
                false
            };
            RoundsEntriesItem {
                entry: build_round_entry(match_data, round),
                show_side_switch_after,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// rounds-history.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds-history.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundsHistoryColumn {
    pub round_number: i32,
    pub team_a_won: bool,
    pub team_b_won: bool,
    pub end_reason: i32,
    pub visible_tags: Vec<TagInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundsHistoryView {
    pub team_a_name: String,
    pub team_b_name: String,
    pub grid_template_columns: String,
    pub columns: Vec<RoundsHistoryColumn>,
}

pub fn build_rounds_history(match_data: &MatchData, all_tags: &[TagInfo]) -> RoundsHistoryView {
    let columns = match_data
        .rounds
        .iter()
        .map(|round| {
            let visible_tags: Vec<TagInfo> = all_tags
                .iter()
                .filter(|tag| round.tag_ids.contains(&tag.id))
                .take(MAX_VISIBLE_ROUND_HISTORY_TAGS)
                .cloned()
                .collect();
            RoundsHistoryColumn {
                round_number: round.number,
                team_a_won: round.winner_team_name == match_data.team_a.name,
                team_b_won: round.winner_team_name == match_data.team_b.name,
                end_reason: round.end_reason,
                visible_tags,
            }
        })
        .collect();
    RoundsHistoryView {
        team_a_name: match_data.team_a.name.clone(),
        team_b_name: match_data.team_b.name.clone(),
        grid_template_columns: format!("auto repeat({}, 40px)", match_data.rounds.len()),
        columns,
    }
}

// ---------------------------------------------------------------------------
// rounds.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/overview/rounds.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RoundsOverviewView {
    Empty {
        message: String,
    },
    Loaded {
        history: RoundsHistoryView,
        entries: Vec<RoundsEntriesItem>,
        navigation_bar: RoundsNavigationBarView,
    },
}

pub fn build_rounds_overview(
    match_data: &MatchData,
    all_tags: &[TagInfo],
) -> Result<RoundsOverviewView, RoundsNavError> {
    if match_data.rounds.is_empty() {
        return Ok(RoundsOverviewView::Empty {
            message: "No rounds found.".to_string(),
        });
    }
    Ok(RoundsOverviewView::Loaded {
        history: build_rounds_history(match_data, all_tags),
        entries: build_rounds_entries(match_data),
        navigation_bar: build_rounds_navigation_bar(match_data, Some(&match_data.checksum), None)?,
    })
}

pub fn handle_rounds_overview_keydown(
    event: KeyboardEventInput<'_>,
    checksum: &str,
    round_count: usize,
) -> Option<String> {
    if event.has_modifier_key() || event.is_editable_target {
        return None;
    }
    if event.key == "ArrowRight" && round_count > 1 {
        return Some(build_match_round_path(checksum, 1));
    }
    None
}

// ---------------------------------------------------------------------------
// rounds-navigation-bar.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/rounds/rounds-navigation-bar.tsx
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RoundsNavError {
    #[error("Missing checksum parameter in url")]
    MissingChecksum,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundNavLink {
    pub label: String,
    pub to: String,
    pub end: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundsNavigationBarView {
    pub overview_url: String,
    pub previous_round_url: String,
    pub next_round_url: String,
    pub round_links: Vec<RoundNavLink>,
}

pub fn build_rounds_navigation_bar(
    match_data: &MatchData,
    checksum: Option<&str>,
    current_round_number: Option<i32>,
) -> Result<RoundsNavigationBarView, RoundsNavError> {
    let checksum = checksum.ok_or(RoundsNavError::MissingChecksum)?;
    let overview_url = build_match_rounds_path(checksum);
    let round_count = match_data.rounds.len() as i32;
    let (previous_round_url, next_round_url) = match current_round_number {
        Some(current) => (
            build_match_round_path(checksum, (current - 1).max(1)),
            build_match_round_path(checksum, (current + 1).min(round_count)),
        ),
        None => (overview_url.clone(), build_match_round_path(checksum, 1)),
    };
    let round_links = match_data
        .rounds
        .iter()
        .map(|round| RoundNavLink {
            label: round.number.to_string(),
            to: build_match_round_path(checksum, round.number),
            end: true,
        })
        .collect();

    Ok(RoundsNavigationBarView {
        overview_url,
        previous_round_url,
        next_round_url,
        round_links,
    })
}
