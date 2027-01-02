// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/build-player-rounds.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-rounds.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-switcher.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-detail.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-summary.tsx

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::players_stats::{build_weapons_table, WeaponsTableView};
use super::types::{
    build_match_player_path, build_player_path, build_player_steam_profile_url, get_team_color,
    get_team_score_class_name, is_defuse_map_from_name, Clutch, CompetitiveRank,
    KeyboardEventInput, Kill, MatchData, MatchPlayer, PlayerColor, TeamNumber,
};

pub const PLAYER_ROUND_ICON_SIZE: u32 = 20;
pub const PLAYER_ROUND_KILL_SLOT_HEIGHT: u32 = 24;
pub const ROUND_SEARCH_PARAM: &str = "round";

// ---------------------------------------------------------------------------
// build-player-rounds.ts
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/build-player-rounds.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRound {
    pub number: i32,
    pub freezetime_end_tick: i64,
    pub side: TeamNumber,
    pub has_won: bool,
    pub kill_count: usize,
    pub headshot_kill_count: usize,
    pub has_died: bool,
    pub events: Vec<Kill>,
    pub damage: i32,
    pub is_opening_kill: bool,
    pub is_opening_death: bool,
    pub clutch: Option<Clutch>,
    pub has_planted_bomb: bool,
    pub has_defused_bomb: bool,
    pub has_rescued_hostage: bool,
}

pub fn build_player_rounds(match_data: &MatchData, player: &MatchPlayer) -> Vec<PlayerRound> {
    let is_team_a = player.team_name == match_data.team_a.name;
    let mut rounds: Vec<_> = match_data.rounds.iter().collect();
    rounds.sort_by_key(|r| r.number);

    rounds
        .into_iter()
        .map(|round| {
            let mut round_kills: Vec<&Kill> = match_data
                .kills
                .iter()
                .filter(|k| k.round_number == round.number)
                .collect();
            round_kills.sort_by_key(|k| k.tick);

            let kills: Vec<&&Kill> = round_kills
                .iter()
                .filter(|k| k.killer_steam_id.as_deref() == Some(player.steam_id.as_str()))
                .collect();
            let opening_kill = round_kills.first().copied();

            // Damage done to teammates is left out so that the value is consistent with ADR.
            let damage: i32 = match_data
                .damages
                .iter()
                .filter(|d| {
                    d.round_number == round.number
                        && d.attacker_steam_id == player.steam_id
                        && d.attacker_side != d.victim_side
                })
                .map(|d| d.health_damage)
                .sum();

            let events: Vec<Kill> = round_kills
                .iter()
                .filter(|k| {
                    k.killer_steam_id.as_deref() == Some(player.steam_id.as_str())
                        || k.victim_steam_id == player.steam_id
                })
                .map(|k| (*k).clone())
                .collect();

            PlayerRound {
                number: round.number,
                freezetime_end_tick: round.freezetime_end_tick,
                side: if is_team_a {
                    round.team_a_side
                } else {
                    round.team_b_side
                },
                has_won: round.winner_team_name == player.team_name,
                kill_count: kills.len(),
                headshot_kill_count: kills.iter().filter(|k| k.is_headshot).count(),
                has_died: round_kills
                    .iter()
                    .any(|k| k.victim_steam_id == player.steam_id),
                events,
                damage,
                is_opening_kill: opening_kill
                    .and_then(|k| k.killer_steam_id.as_deref())
                    == Some(player.steam_id.as_str()),
                is_opening_death: opening_kill.map(|k| k.victim_steam_id.as_str())
                    == Some(player.steam_id.as_str()),
                clutch: match_data
                    .clutches
                    .iter()
                    .find(|c| {
                        c.round_number == round.number && c.clutcher_steam_id == player.steam_id
                    })
                    .cloned(),
                has_planted_bomb: match_data.bombs_planted.iter().any(|b| {
                    b.round_number == round.number
                        && b.planter_steam_id == player.steam_id
                        && !b.is_planter_controlling_bot
                }),
                has_defused_bomb: match_data.bombs_defused.iter().any(|b| {
                    b.round_number == round.number
                        && b.defuser_steam_id == player.steam_id
                        && !b.is_defuser_controlling_bot
                }),
                has_rescued_hostage: match_data.hostages_rescued.iter().any(|h| {
                    h.round_number == round.number
                        && h.player_steam_id == player.steam_id
                        && !h.is_player_controlling_bot
                }),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// match-players-loader.tsx & match-players.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players-loader.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchPlayersLoaderOutcome {
    Empty { message: String },
    Navigate { path: String, replace: bool },
}

pub fn resolve_match_players_loader(match_data: &MatchData) -> MatchPlayersLoaderOutcome {
    match match_data.players.first() {
        None => MatchPlayersLoaderOutcome::Empty {
            message: "No players found.".to_string(),
        },
        Some(first) => MatchPlayersLoaderOutcome::Navigate {
            path: build_match_player_path(&match_data.checksum, &first.steam_id),
            replace: true,
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/match-players.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchPlayersViewOutcome {
    NotFound { message: String },
    Found { checksum: String, steam_id: String },
}

pub fn resolve_match_players_view(
    match_data: &MatchData,
    steam_id: Option<&str>,
) -> MatchPlayersViewOutcome {
    let Some(id) = steam_id else {
        return MatchPlayersViewOutcome::NotFound {
            message: "Player not found.".to_string(),
        };
    };
    if match_data.players.iter().any(|p| p.steam_id == id) {
        MatchPlayersViewOutcome::Found {
            checksum: match_data.checksum.clone(),
            steam_id: id.to_string(),
        }
    } else {
        MatchPlayersViewOutcome::NotFound {
            message: "Player not found.".to_string(),
        }
    }
}

// ---------------------------------------------------------------------------
// player-action-bar.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-action-bar.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerActionBarView {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub color: Option<PlayerColor>,
    pub rank: i32,
    pub is_premier_rank: bool,
    pub show_ban_indicator: bool,
    pub tag_ids: Vec<String>,
    pub global_stats_path: String,
    pub steam_profile_url: String,
    pub crosshair_share_code: Option<String>,
    pub switcher: PlayerSwitcherView,
}

pub fn build_player_action_bar(
    match_data: &MatchData,
    player: &MatchPlayer,
    search: &str,
) -> PlayerActionBarView {
    PlayerActionBarView {
        steam_id: player.steam_id.clone(),
        name: player.name.clone(),
        avatar: player.avatar.clone(),
        color: player.color,
        rank: player.rank,
        is_premier_rank: player.rank > CompetitiveRank::GlobalElite as i32,
        show_ban_indicator: player.last_ban_date.is_some(),
        tag_ids: player.tag_ids.clone(),
        global_stats_path: build_player_path(&player.steam_id),
        steam_profile_url: build_player_steam_profile_url(&player.steam_id),
        crosshair_share_code: player.crosshair_share_code.clone(),
        switcher: build_player_switcher(match_data, player, search),
    }
}

// ---------------------------------------------------------------------------
// player-switcher.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-switcher.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SwitcherPlayerItem {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub color: Option<PlayerColor>,
    pub kda_tooltip: String,
    pub path: String,
    pub search: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamPlayersGroup {
    pub name: String,
    pub score: i32,
    pub opposite_score: i32,
    pub score_class_name: String,
    pub is_second_team: bool,
    pub players: Vec<SwitcherPlayerItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSwitcherView {
    pub teams: Vec<TeamPlayersGroup>,
    pub ordered_steam_ids: Vec<String>,
    pub active_index: Option<usize>,
}

pub fn build_teams_for_switcher<'a>(
    match_data: &'a MatchData,
) -> Vec<(&'a str, i32, i32, Vec<&'a MatchPlayer>)> {
    [
        (&match_data.team_a, &match_data.team_b),
        (&match_data.team_b, &match_data.team_a),
    ]
    .into_iter()
    .map(|(team, opposite)| {
        let mut players: Vec<&MatchPlayer> = match_data
            .players
            .iter()
            .filter(|p| p.team_name == team.name)
            .collect();
        players.sort_by(|a, b| b.score.cmp(&a.score));
        (team.name.as_str(), team.score, opposite.score, players)
    })
    .collect()
}

pub fn build_player_switcher(
    match_data: &MatchData,
    active_player: &MatchPlayer,
    search: &str,
) -> PlayerSwitcherView {
    let raw_teams = build_teams_for_switcher(match_data);
    let mut ordered_steam_ids = Vec::new();
    let teams: Vec<TeamPlayersGroup> = raw_teams
        .into_iter()
        .enumerate()
        .map(|(idx, (name, score, opposite_score, players))| {
            let items = players
                .into_iter()
                .map(|p| {
                    ordered_steam_ids.push(p.steam_id.clone());
                    SwitcherPlayerItem {
                        steam_id: p.steam_id.clone(),
                        name: p.name.clone(),
                        avatar: p.avatar.clone(),
                        color: p.color,
                        kda_tooltip: format!(
                            "{} K / {} D / {} A",
                            p.kill_count, p.death_count, p.assist_count
                        ),
                        path: build_match_player_path(&match_data.checksum, &p.steam_id),
                        search: search.to_string(),
                        is_active: p.steam_id == active_player.steam_id,
                    }
                })
                .collect();
            TeamPlayersGroup {
                name: name.to_string(),
                score,
                opposite_score,
                score_class_name: get_team_score_class_name(score, opposite_score).to_string(),
                is_second_team: idx == 1,
                players: items,
            }
        })
        .collect();

    let active_index = ordered_steam_ids
        .iter()
        .position(|id| id == &active_player.steam_id);

    PlayerSwitcherView {
        teams,
        ordered_steam_ids,
        active_index,
    }
}

/// Computes the wrap-around player index for `offset` (`-1` or `+1`).
pub fn next_player_steam_id(
    switcher: &PlayerSwitcherView,
    offset: isize,
) -> Option<&str> {
    let len = switcher.ordered_steam_ids.len() as isize;
    if len == 0 {
        return None;
    }
    let idx = switcher.active_index? as isize;
    let next = (idx + offset).rem_euclid(len) as usize;
    switcher.ordered_steam_ids.get(next).map(String::as_str)
}

pub fn handle_player_switcher_keydown<'a>(
    event: KeyboardEventInput<'_>,
    switcher: &'a PlayerSwitcherView,
) -> Option<&'a str> {
    if event.has_modifier_key() || event.is_editable_target {
        return None;
    }
    match event.key {
        "ArrowLeft" => next_player_steam_id(switcher, -1),
        "ArrowRight" => next_player_steam_id(switcher, 1),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// round-summary.tsx & round-detail.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-summary.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundOutcomeView {
    pub side: TeamNumber,
    pub color: String,
    pub has_won: bool,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundChipView {
    pub label: String,
    pub has_clutch_action: bool,
}

pub fn build_round_outcome(round: &PlayerRound) -> RoundOutcomeView {
    RoundOutcomeView {
        side: round.side,
        color: get_team_color(round.side).to_string(),
        has_won: round.has_won,
        label: if round.has_won { "Won" } else { "Lost" }.to_string(),
    }
}

pub fn build_round_chips(round: &PlayerRound) -> Vec<RoundChipView> {
    let mut chips = Vec::new();
    if round.is_opening_kill {
        chips.push(RoundChipView {
            label: "Opening kill".to_string(),
            has_clutch_action: false,
        });
    }
    if round.is_opening_death {
        chips.push(RoundChipView {
            label: "Opening death".to_string(),
            has_clutch_action: false,
        });
    }
    if let Some(clutch) = &round.clutch {
        chips.push(RoundChipView {
            label: if clutch.won {
                format!("1v{} won", clutch.opponent_count)
            } else {
                format!("1v{} lost", clutch.opponent_count)
            },
            has_clutch_action: true,
        });
    }
    chips
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/round-detail.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundDetailKillAction {
    pub kill: Kill,
    pub watch_tick: i64,
    pub focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundDetailView {
    pub round_number: i32,
    pub outcome: RoundOutcomeView,
    pub chips: Vec<RoundChipView>,
    pub clutch_watch_tick: Option<i64>,
    pub clutch_focus_steam_id: Option<String>,
    pub kill_actions: Vec<RoundDetailKillAction>,
    pub empty_events_message: Option<String>,
    pub weapons_table: WeaponsTableView,
}

pub fn build_round_detail(
    match_data: &MatchData,
    player: &MatchPlayer,
    round: &PlayerRound,
) -> RoundDetailView {
    let pre_roll = (match_data.tickrate * 5.0) as i64;
    let clutch_watch_tick = round.clutch.as_ref().map(|c| c.tick - pre_roll);
    let clutch_focus_steam_id = round.clutch.as_ref().map(|_| player.steam_id.clone());
    let kill_actions: Vec<RoundDetailKillAction> = round
        .events
        .iter()
        .map(|kill| RoundDetailKillAction {
            kill: kill.clone(),
            watch_tick: kill.tick - pre_roll,
            focus_steam_id: kill.killer_steam_id.clone(),
        })
        .collect();
    let empty_events_message = kill_actions
        .is_empty()
        .then(|| "No kills or deaths".to_string());

    RoundDetailView {
        round_number: round.number,
        outcome: build_round_outcome(round),
        chips: build_round_chips(round),
        clutch_watch_tick,
        clutch_focus_steam_id,
        kill_actions,
        empty_events_message,
        weapons_table: build_weapons_table(match_data, player, Some(round.number)),
    }
}

// ---------------------------------------------------------------------------
// player-rounds.tsx
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-rounds.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundColumnView {
    pub round: PlayerRound,
    pub color: String,
    pub regular_kill_count: usize,
    pub damage_bar_height_pct: f64,
    pub is_selected: bool,
    pub is_side_switch_before: bool,
    pub aria_label: String,
    pub multi_kill_badge: Option<String>,
    pub clutch_badge: Option<String>,
    pub clutch_won: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundsView {
    pub is_defuse_map: bool,
    pub kill_slot_count: usize,
    pub max_damage: i32,
    pub columns: Vec<RoundColumnView>,
    pub selected_round_detail: Option<RoundDetailView>,
    pub legend_items: Vec<String>,
}

pub fn get_kill_slot_count(match_data: &MatchData) -> usize {
    let mut counts: HashMap<(i32, &str), usize> = HashMap::new();
    for kill in &match_data.kills {
        let killer = kill.killer_steam_id.as_deref().unwrap_or("");
        *counts.entry((kill.round_number, killer)).or_insert(0) += 1;
    }
    counts.into_values().fold(2usize, usize::max)
}

pub fn get_max_damage(match_data: &MatchData) -> i32 {
    let player_ids: HashSet<&str> = match_data
        .players
        .iter()
        .map(|p| p.steam_id.as_str())
        .collect();
    let mut damages: HashMap<(i32, &str), i32> = HashMap::new();
    for dmg in &match_data.damages {
        if dmg.attacker_side == dmg.victim_side || !player_ids.contains(dmg.attacker_steam_id.as_str())
        {
            continue;
        }
        *damages
            .entry((dmg.round_number, dmg.attacker_steam_id.as_str()))
            .or_insert(0) += dmg.health_damage;
    }
    damages.into_values().fold(1i32, i32::max)
}

pub fn format_round_aria_label(round: &PlayerRound) -> String {
    let mut parts = vec![
        if round.has_won {
            format!("Round {} won", round.number)
        } else {
            format!("Round {} lost", round.number)
        },
        if round.kill_count == 1 {
            "1 kill".to_string()
        } else {
            format!("{} kills", round.kill_count)
        },
        format!("{} damage", round.damage),
    ];
    if round.has_died {
        parts.push("Died".to_string());
    }
    if let Some(clutch) = &round.clutch {
        if clutch.won {
            parts.push(format!("1v{} clutch won", clutch.opponent_count));
        } else {
            parts.push(format!("1v{} clutch lost", clutch.opponent_count));
        }
    }
    if round.has_planted_bomb {
        parts.push("Bomb planted".to_string());
    }
    if round.has_defused_bomb {
        parts.push("Bomb defused".to_string());
    }
    if round.has_rescued_hostage {
        parts.push("Hostage rescued".to_string());
    }
    parts.join(", ")
}

pub fn build_player_rounds_view(
    match_data: &MatchData,
    player: &MatchPlayer,
    selected_round_number: Option<i32>,
) -> PlayerRoundsView {
    let rounds = build_player_rounds(match_data, player);
    let is_defuse_map = is_defuse_map_from_name(&match_data.map_name);
    let kill_slot_count = get_kill_slot_count(match_data);
    let max_damage = get_max_damage(match_data);

    let selected_index = selected_round_number
        .and_then(|rn| rounds.iter().position(|r| r.number == rn))
        .or_else(|| (!rounds.is_empty()).then_some(0));

    let columns: Vec<RoundColumnView> = rounds
        .iter()
        .enumerate()
        .map(|(index, round)| {
            let is_side_switch_before = index > 0 && rounds[index - 1].side != round.side;
            let is_selected = selected_index == Some(index);
            let multi_kill_badge = (round.kill_count >= 3).then(|| format!("{}K", round.kill_count));
            let clutch_badge = round
                .clutch
                .as_ref()
                .map(|c| format!("1v{}", c.opponent_count));
            let clutch_won = round.clutch.as_ref().map(|c| c.won);
            RoundColumnView {
                color: get_team_color(round.side).to_string(),
                regular_kill_count: round.kill_count.saturating_sub(round.headshot_kill_count),
                damage_bar_height_pct: (round.damage as f64 / max_damage as f64) * 100.0,
                is_selected,
                is_side_switch_before,
                aria_label: format_round_aria_label(round),
                multi_kill_badge,
                clutch_badge,
                clutch_won,
                round: round.clone(),
            }
        })
        .collect();

    let selected_round_detail = selected_index.map(|i| build_round_detail(match_data, player, &rounds[i]));

    let mut legend_items = vec![
        "Round won".to_string(),
        "Round lost".to_string(),
        "Kill".to_string(),
        "Headshot kill".to_string(),
        "Damage".to_string(),
        "Died".to_string(),
    ];
    if is_defuse_map {
        legend_items.push("Bomb planted".to_string());
        legend_items.push("Bomb defused".to_string());
    } else {
        legend_items.push("Hostage rescued".to_string());
    }

    PlayerRoundsView {
        is_defuse_map,
        kill_slot_count,
        max_damage,
        columns,
        selected_round_detail,
        legend_items,
    }
}

/// Handles `Shift+ArrowLeft` / `Shift+ArrowRight` round selection, clamped to bounds.
pub fn handle_player_round_keydown(
    event: KeyboardEventInput<'_>,
    rounds: &[PlayerRound],
    selected_round_number: i32,
) -> Option<i32> {
    let is_arrow = event.key == "ArrowLeft" || event.key == "ArrowRight";
    if !is_arrow || !event.shift_key || event.alt_key || event.ctrl_key || event.meta_key {
        return None;
    }
    if event.is_editable_target || rounds.is_empty() {
        return None;
    }
    let current_index = rounds.iter().position(|r| r.number == selected_round_number)?;
    let offset: isize = if event.key == "ArrowLeft" { -1 } else { 1 };
    let next_index = (current_index as isize + offset)
        .clamp(0, rounds.len() as isize - 1) as usize;
    Some(rounds[next_index].number)
}
