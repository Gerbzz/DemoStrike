// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/grenades-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/grenades-tabs.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/match-grenades.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/cell-text.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/fire-cells.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/flashbang-cells.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/grenade-buy-cells.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/he-grenade-cells.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/cells/smoke-cells.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/get-grenade-buy-stats.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/get-grenade-buy-stats.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/grenade-option.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/grenade-select.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/grenades-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/labels/fire-labels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/labels/flashbang-labels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/labels/grenade-buy-labels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/labels/he-grenade-labels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/labels/label.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/players-flashbang-matrix.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/players-stats-grid.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/stats/stats-label.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/grenades/use-grenades-state.ts

//! Grenades combined reducer, tabs, stats grids, buy usage math, labels, cells, and flashbang matrix.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::core::MatchState;
use super::grenades_finder::{GrenadesFinderAction, GrenadesFinderState, grenades_finder_reducer};
use super::types::{
    FlashbangMatrixRow, GrenadeBuy, GrenadeName, MatchData, MatchPlayer, Rgb, RoutePath,
    SelectOption, Shot, Status, TeamNumber, WeaponName, current_timestamp_millis,
    get_color_at_percentage, hex_to_rgb, round_number, round_number_percentage, sum_by,
};

pub const FLASHBANG_MATRIX_DEFAULT_START_HEX: &str = "#f1f3f5";
pub const FLASHBANG_MATRIX_END_COLOR_HEX: &str = "#095aba";

// ---------------------------------------------------------------------------
// grenades-reducer.ts & use-grenades-state.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesState {
    pub finder: GrenadesFinderState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "action")]
pub enum GrenadesAction {
    Finder(GrenadesFinderAction),
    ResetForNewMatch,
}

pub fn grenades_reducer(mut state: GrenadesState, action: &GrenadesAction) -> GrenadesState {
    match action {
        GrenadesAction::Finder(finder_action) => {
            state.finder = grenades_finder_reducer(state.finder, finder_action);
        }
        GrenadesAction::ResetForNewMatch => {
            state.finder = grenades_finder_reducer(state.finder, &GrenadesFinderAction::ResetForNewMatch);
        }
    }
    state
}

pub fn select_grenades_state(match_state: &MatchState) -> &GrenadesState {
    &match_state.grenades
}

// ---------------------------------------------------------------------------
// grenades-tabs.tsx & match-grenades.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesTabItem {
    pub url: String,
    pub label: String,
}

pub fn build_grenades_tabs() -> Vec<GrenadesTabItem> {
    vec![
        GrenadesTabItem {
            url: String::new(),
            label: "Stats".to_string(),
        },
        GrenadesTabItem {
            url: RoutePath::MATCH_GRENADES_FINDER.to_string(),
            label: "Finder".to_string(),
        },
    ]
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchGrenadesView {
    pub tabs: Vec<GrenadesTabItem>,
}

pub fn build_match_grenades_view() -> MatchGrenadesView {
    MatchGrenadesView {
        tabs: build_grenades_tabs(),
    }
}

// ---------------------------------------------------------------------------
// stats/grenade-option.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeOption {
    #[serde(rename = "flashbang")]
    Flashbang,
    #[serde(rename = "he")]
    HE,
    #[serde(rename = "fire")]
    Fire,
    #[serde(rename = "smoke")]
    Smoke,
}

pub fn get_grenade_option_names(grenade: GrenadeOption) -> Vec<GrenadeName> {
    match grenade {
        GrenadeOption::Flashbang => vec![GrenadeName::Flashbang],
        GrenadeOption::HE => vec![GrenadeName::HE],
        GrenadeOption::Fire => vec![GrenadeName::Molotov, GrenadeName::Incendiary],
        GrenadeOption::Smoke => vec![GrenadeName::Smoke],
    }
}

// ---------------------------------------------------------------------------
// stats/grenade-select.tsx
// ---------------------------------------------------------------------------

pub fn get_grenade_select_options() -> Vec<SelectOption<GrenadeOption>> {
    vec![
        SelectOption {
            label: "Flashbang".to_string(),
            value: GrenadeOption::Flashbang,
        },
        SelectOption {
            label: "HE Grenade".to_string(),
            value: GrenadeOption::HE,
        },
        SelectOption {
            label: "Fire".to_string(),
            value: GrenadeOption::Fire,
        },
        SelectOption {
            label: "Smoke".to_string(),
            value: GrenadeOption::Smoke,
        },
    ]
}

// ---------------------------------------------------------------------------
// stats/get-grenade-buy-stats.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeBuyStats {
    pub bought_count: usize,
    pub used_count: usize,
}

/// Counts bought grenades and how many were used (thrown by any player with matching weapon unique ID),
/// capping throws per weapon ID to the number of buys with that ID.
pub fn get_grenade_buy_stats(
    buys: &[GrenadeBuy],
    shots: &[Shot],
    player_steam_id: &str,
    weapon_names: &[WeaponName],
) -> GrenadeBuyStats {
    let mut buy_count_per_id: HashMap<&str, usize> = HashMap::new();
    for buy in buys {
        if buy.player_steam_id == player_steam_id && weapon_names.contains(&buy.weapon_name) {
            *buy_count_per_id
                .entry(buy.weapon_unique_id.as_str())
                .or_insert(0) += 1;
        }
    }

    let mut throw_count_per_id: HashMap<&str, usize> = HashMap::new();
    for shot in shots {
        if buy_count_per_id.contains_key(shot.weapon_id.as_str())
            && weapon_names.contains(&shot.weapon_name)
        {
            *throw_count_per_id.entry(shot.weapon_id.as_str()).or_insert(0) += 1;
        }
    }

    let mut bought_count = 0usize;
    let mut used_count = 0usize;
    for (weapon_id, buy_count) in buy_count_per_id {
        bought_count += buy_count;
        let throw_count = throw_count_per_id.get(weapon_id).copied().unwrap_or(0);
        used_count += buy_count.min(throw_count);
    }

    GrenadeBuyStats {
        bought_count,
        used_count,
    }
}

// ---------------------------------------------------------------------------
// stats/cells/cell.tsx, cell-text.tsx, labels/label.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatCellView {
    pub text: String,
}

impl StatCellView {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatLabelView {
    pub text: String,
    pub tooltip: Option<String>,
}

impl StatLabelView {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tooltip: None,
        }
    }

    pub fn with_tooltip(text: impl Into<String>, tooltip: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tooltip: Some(tooltip.into()),
        }
    }
}

// ---------------------------------------------------------------------------
// stats/cells/grenade-buy-cells.tsx
// ---------------------------------------------------------------------------

pub fn build_grenade_buy_cells(
    match_data: &MatchData,
    player_steam_id: &str,
    grenade: GrenadeOption,
) -> Vec<StatCellView> {
    if match_data.grenade_buys.is_empty() {
        return Vec::new();
    }
    let weapon_names: Vec<WeaponName> = get_grenade_option_names(grenade)
        .into_iter()
        .map(GrenadeName::as_weapon_name)
        .collect();
    let stats = get_grenade_buy_stats(
        &match_data.grenade_buys,
        &match_data.shots,
        player_steam_id,
        &weapon_names,
    );
    let usage = if stats.bought_count > 0 {
        format!(
            "{}%",
            round_number_percentage(stats.used_count as f64 / stats.bought_count as f64, None)
        )
    } else {
        "-".to_string()
    };
    vec![
        StatCellView::new(stats.bought_count.to_string()),
        StatCellView::new(usage),
    ]
}

// ---------------------------------------------------------------------------
// stats/cells/fire-cells.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FireStats {
    pub thrown_count: usize,
    pub total_damage: f64,
    pub damage_per_throw: f64,
    pub enemies_damaged_per_throw: f64,
    pub damage_per_round: f64,
}

pub fn compute_fire_stats(match_data: &MatchData, player_steam_id: &str) -> FireStats {
    let player_damages: Vec<_> = match_data
        .damages
        .iter()
        .filter(|d| {
            d.attacker_steam_id == player_steam_id
                && d.attacker_side != d.victim_side
                && matches!(d.weapon_name, WeaponName::Molotov | WeaponName::Incendiary)
                && !d.is_attacker_controlling_bot
        })
        .collect();
    let total_damage = sum_by(&player_damages, |d| d.health_damage as f64);

    let grenade_shots: Vec<_> = match_data
        .shots
        .iter()
        .filter(|s| {
            s.player_steam_id == player_steam_id
                && matches!(s.weapon_name, WeaponName::Molotov | WeaponName::Incendiary)
                && !s.is_player_controlling_bot
        })
        .collect();

    let mut enemies_damaged = 0usize;
    let mut damaged_per_throw: HashMap<&str, HashSet<&str>> = HashMap::new();
    for shot in &grenade_shots {
        for dmg in player_damages
            .iter()
            .filter(|d| d.weapon_unique_id == shot.weapon_id)
        {
            let set = damaged_per_throw
                .entry(dmg.weapon_unique_id.as_str())
                .or_default();
            if set.insert(dmg.victim_steam_id.as_str()) {
                enemies_damaged += 1;
            }
        }
    }

    let thrown_count = grenade_shots.len();
    let (damage_per_throw, enemies_damaged_per_throw) = if thrown_count > 0 {
        (
            round_number(total_damage / thrown_count as f64, Some(2)),
            round_number(enemies_damaged as f64 / thrown_count as f64, Some(2)),
        )
    } else {
        (0.0, 0.0)
    };

    // Preserves upstream fire-cells.tsx behavior (0 decimal places).
    let round_count = match_data.rounds.len();
    let damage_per_round = if round_count > 0 {
        round_number(total_damage / round_count as f64, None)
    } else {
        0.0
    };

    FireStats {
        thrown_count,
        total_damage,
        damage_per_throw,
        enemies_damaged_per_throw,
        damage_per_round,
    }
}

pub fn build_fire_cells(match_data: &MatchData, player_steam_id: &str) -> Vec<StatCellView> {
    let s = compute_fire_stats(match_data, player_steam_id);
    vec![
        StatCellView::new(s.thrown_count.to_string()),
        StatCellView::new(s.total_damage.to_string()),
        StatCellView::new(s.damage_per_throw.to_string()),
        StatCellView::new(s.enemies_damaged_per_throw.to_string()),
        StatCellView::new(s.damage_per_round.to_string()),
    ]
}

// ---------------------------------------------------------------------------
// stats/cells/flashbang-cells.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangStats {
    pub thrown_count: usize,
    pub total_duration: f64,
    pub players_flashed: usize,
    pub players_flashed_per_throw: f64,
    pub players_flashed_per_round: f64,
}

pub fn compute_flashbang_stats(match_data: &MatchData, player_steam_id: &str) -> FlashbangStats {
    let thrown_count = match_data
        .shots
        .iter()
        .filter(|s| {
            s.player_steam_id == player_steam_id
                && s.weapon_name == WeaponName::Flashbang
                && !s.is_player_controlling_bot
        })
        .count();

    let player_blinds: Vec<_> = match_data
        .blinds
        .iter()
        .filter(|b| {
            b.flasher_steam_id == player_steam_id
                && b.flashed_side != b.flasher_side
                && !b.is_flasher_controlling_bot
        })
        .collect();

    let total_duration = round_number(sum_by(&player_blinds, |b| b.duration), Some(2));
    let players_flashed = player_blinds.len();
    let players_flashed_per_throw = if thrown_count > 0 {
        round_number(players_flashed as f64 / thrown_count as f64, Some(2))
    } else {
        0.0
    };
    let round_count = match_data.rounds.len();
    let players_flashed_per_round = if round_count > 0 {
        round_number(players_flashed as f64 / round_count as f64, Some(2))
    } else {
        0.0
    };

    FlashbangStats {
        thrown_count,
        total_duration,
        players_flashed,
        players_flashed_per_throw,
        players_flashed_per_round,
    }
}

pub fn build_flashbang_cells(match_data: &MatchData, player_steam_id: &str) -> Vec<StatCellView> {
    let s = compute_flashbang_stats(match_data, player_steam_id);
    vec![
        StatCellView::new(s.thrown_count.to_string()),
        StatCellView::new(s.total_duration.to_string()),
        StatCellView::new(s.players_flashed.to_string()),
        StatCellView::new(s.players_flashed_per_throw.to_string()),
        StatCellView::new(s.players_flashed_per_round.to_string()),
    ]
}

// ---------------------------------------------------------------------------
// stats/cells/he-grenade-cells.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeGrenadeStats {
    pub thrown_count: usize,
    pub total_damage: f64,
    pub damage_per_throw: f64,
    pub enemies_damaged_per_throw: f64,
    pub damage_per_round: f64,
    pub kill_count: usize,
}

pub fn compute_he_grenade_stats(match_data: &MatchData, player_steam_id: &str) -> HeGrenadeStats {
    let player_damages: Vec<_> = match_data
        .damages
        .iter()
        .filter(|d| {
            d.attacker_steam_id == player_steam_id
                && d.attacker_side != d.victim_side
                && d.weapon_name == WeaponName::HEGrenade
                && !d.is_attacker_controlling_bot
        })
        .collect();
    let total_damage = sum_by(&player_damages, |d| d.health_damage as f64);

    let thrown_shots: Vec<_> = match_data
        .shots
        .iter()
        .filter(|s| {
            s.player_steam_id == player_steam_id
                && s.weapon_name == WeaponName::HEGrenade
                && !s.is_player_controlling_bot
        })
        .collect();

    let mut enemies_damaged = 0usize;
    let mut damaged_per_throw: HashMap<&str, HashSet<&str>> = HashMap::new();
    for shot in &thrown_shots {
        for dmg in player_damages
            .iter()
            .filter(|d| d.weapon_unique_id == shot.weapon_id)
        {
            let set = damaged_per_throw
                .entry(dmg.weapon_unique_id.as_str())
                .or_default();
            if set.insert(dmg.victim_steam_id.as_str()) {
                enemies_damaged += 1;
            }
        }
    }

    let thrown_count = thrown_shots.len();
    let (damage_per_throw, enemies_damaged_per_throw) = if thrown_count > 0 {
        (
            round_number(total_damage / thrown_count as f64, Some(2)),
            round_number(enemies_damaged as f64 / thrown_count as f64, Some(2)),
        )
    } else {
        (0.0, 0.0)
    };

    let kill_count = match_data
        .kills
        .iter()
        .filter(|k| {
            k.killer_steam_id == player_steam_id
                && k.weapon_name == WeaponName::HEGrenade
                && !k.is_killer_controlling_bot
                && k.killer_side != k.victim_side
        })
        .count();

    let round_count = match_data.rounds.len();
    let damage_per_round = if round_count > 0 {
        round_number(total_damage / round_count as f64, Some(2))
    } else {
        0.0
    };

    HeGrenadeStats {
        thrown_count,
        total_damage,
        damage_per_throw,
        enemies_damaged_per_throw,
        damage_per_round,
        kill_count,
    }
}

pub fn build_he_grenade_cells(match_data: &MatchData, player_steam_id: &str) -> Vec<StatCellView> {
    let s = compute_he_grenade_stats(match_data, player_steam_id);
    vec![
        StatCellView::new(s.thrown_count.to_string()),
        StatCellView::new(s.total_damage.to_string()),
        StatCellView::new(s.damage_per_throw.to_string()),
        StatCellView::new(s.enemies_damaged_per_throw.to_string()),
        StatCellView::new(s.damage_per_round.to_string()),
        StatCellView::new(s.kill_count.to_string()),
    ]
}

// ---------------------------------------------------------------------------
// stats/cells/smoke-cells.tsx
// ---------------------------------------------------------------------------

pub fn compute_smoke_thrown_count(match_data: &MatchData, player_steam_id: &str) -> usize {
    match_data
        .shots
        .iter()
        .filter(|s| {
            s.player_steam_id == player_steam_id
                && s.weapon_name == WeaponName::Smoke
                && !s.is_player_controlling_bot
        })
        .count()
}

pub fn build_smoke_cells(match_data: &MatchData, player_steam_id: &str) -> Vec<StatCellView> {
    vec![StatCellView::new(
        compute_smoke_thrown_count(match_data, player_steam_id).to_string(),
    )]
}

// ---------------------------------------------------------------------------
// stats/labels/* & stats/stats-label.tsx
// ---------------------------------------------------------------------------

pub fn get_fire_labels() -> Vec<StatLabelView> {
    vec![
        StatLabelView::new("Damage"),
        StatLabelView::new("Damage per throw"),
        StatLabelView::new("Enemies damaged per throw"),
        StatLabelView::new("Average damage per round"),
    ]
}

pub fn get_flashbang_labels() -> Vec<StatLabelView> {
    vec![
        StatLabelView::new("Duration"),
        StatLabelView::new("Players flashed"),
        StatLabelView::new("Player flashed per throw"),
        StatLabelView::new("Average player flashed per round"),
    ]
}

pub fn get_grenade_buy_labels(has_grenade_buys: bool) -> Vec<StatLabelView> {
    if !has_grenade_buys {
        return Vec::new();
    }
    vec![
        StatLabelView::new("Bought"),
        StatLabelView::with_tooltip(
            "Usage",
            "Percentage of bought grenades that have been thrown",
        ),
    ]
}

pub fn get_he_grenade_labels() -> Vec<StatLabelView> {
    vec![
        StatLabelView::new("Damage"),
        StatLabelView::new("Damage per throw"),
        StatLabelView::new("Enemies damaged per throw"),
        StatLabelView::new("Damage per round"),
        StatLabelView::new("Killed"),
    ]
}

pub fn build_stats_labels(grenade: GrenadeOption, has_grenade_buys: bool) -> Vec<StatLabelView> {
    let mut labels = get_grenade_buy_labels(has_grenade_buys);
    labels.push(StatLabelView::new("Thrown"));
    match grenade {
        GrenadeOption::Flashbang => labels.extend(get_flashbang_labels()),
        GrenadeOption::Fire => labels.extend(get_fire_labels()),
        GrenadeOption::HE => labels.extend(get_he_grenade_labels()),
        GrenadeOption::Smoke => {}
    }
    labels
}

// ---------------------------------------------------------------------------
// stats/players-stats-grid.tsx & stats/grenades-stats.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatsColumn {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub has_right_border: bool,
    pub cells: Vec<StatCellView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersStatsGridView {
    pub team_name: String,
    pub columns: Vec<PlayerStatsColumn>,
}

pub fn build_players_stats_grid(
    match_data: &MatchData,
    players: &[MatchPlayer],
    team_name: &str,
    grenade: GrenadeOption,
) -> PlayersStatsGridView {
    let len = players.len();
    let columns = players
        .iter()
        .enumerate()
        .map(|(idx, player)| {
            let mut cells = build_grenade_buy_cells(match_data, &player.steam_id, grenade);
            let grenade_cells = match grenade {
                GrenadeOption::Flashbang => build_flashbang_cells(match_data, &player.steam_id),
                GrenadeOption::Fire => build_fire_cells(match_data, &player.steam_id),
                GrenadeOption::HE => build_he_grenade_cells(match_data, &player.steam_id),
                GrenadeOption::Smoke => build_smoke_cells(match_data, &player.steam_id),
            };
            cells.extend(grenade_cells);
            PlayerStatsColumn {
                steam_id: player.steam_id.clone(),
                name: player.name.clone(),
                avatar: player.avatar.clone(),
                has_right_border: idx + 1 < len,
                cells,
            }
        })
        .collect();

    PlayersStatsGridView {
        team_name: team_name.to_string(),
        columns,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadesStatsView {
    pub selected_grenade: GrenadeOption,
    pub grenade_options: Vec<SelectOption<GrenadeOption>>,
    pub labels: Vec<StatLabelView>,
    pub team_a_grid: PlayersStatsGridView,
    pub team_b_grid: PlayersStatsGridView,
}

pub fn build_grenades_stats_view(
    match_data: &MatchData,
    selected_grenade: GrenadeOption,
) -> GrenadesStatsView {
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
    let has_buys = !match_data.grenade_buys.is_empty();

    GrenadesStatsView {
        selected_grenade,
        grenade_options: get_grenade_select_options(),
        labels: build_stats_labels(selected_grenade, has_buys),
        team_a_grid: build_players_stats_grid(
            match_data,
            &players_a,
            &match_data.team_a.name,
            selected_grenade,
        ),
        team_b_grid: build_players_stats_grid(
            match_data,
            &players_b,
            &match_data.team_b.name,
            selected_grenade,
        ),
    }
}

// ---------------------------------------------------------------------------
// stats/players-flashbang-matrix.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixCellView {
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub duration: f64,
    pub background_color: String,
    pub tooltip: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixPlayerRow {
    pub steam_id: String,
    pub name: String,
    pub team_number: TeamNumber,
    pub cells: Vec<FlashbangMatrixCellView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersFlashbangMatrixView {
    pub status: Status,
    pub max_duration: f64,
    pub players: Vec<FlashbangMatrixPlayerRow>,
    pub error_message: Option<String>,
}

pub fn flashbang_matrix_export_filename() -> String {
    format!("flashbang-matrix-{}", current_timestamp_millis())
}

pub fn build_players_flashbang_matrix_view(
    status: Status,
    rows: &[FlashbangMatrixRow],
    start_color_hex: Option<&str>,
) -> PlayersFlashbangMatrixView {
    if status != Status::Success {
        return PlayersFlashbangMatrixView {
            status,
            max_duration: 0.0,
            players: Vec::new(),
            error_message: (status == Status::Error).then(|| "An error occurred".to_string()),
        };
    }

    let start_color = hex_to_rgb(start_color_hex.unwrap_or(FLASHBANG_MATRIX_DEFAULT_START_HEX))
        .unwrap_or(Rgb(241, 243, 245));
    let end_color = hex_to_rgb(FLASHBANG_MATRIX_END_COLOR_HEX).unwrap_or(Rgb(9, 90, 186));

    let max_duration = rows
        .iter()
        .map(|r| r.duration)
        .fold(0.0_f64, |acc, d| acc.max(d));

    let mut seen = HashSet::new();
    let mut players = Vec::new();
    for row in rows {
        if !seen.insert(row.flasher_steam_id.clone()) {
            continue;
        }
        let cells = rows
            .iter()
            .filter(|r| r.flasher_steam_id == row.flasher_steam_id)
            .map(|r| {
                let pct = if max_duration > 0.0 {
                    (r.duration / max_duration) * 100.0
                } else {
                    0.0
                };
                FlashbangMatrixCellView {
                    flashed_steam_id: r.flashed_steam_id.clone(),
                    flashed_name: r.flashed_name.clone(),
                    duration: r.duration,
                    background_color: get_color_at_percentage(start_color, end_color, pct),
                    tooltip: format!(
                        "{} flashed {} around {}s",
                        row.flasher_name, r.flashed_name, r.duration
                    ),
                }
            })
            .collect();
        players.push(FlashbangMatrixPlayerRow {
            steam_id: row.flasher_steam_id.clone(),
            name: row.flasher_name.clone(),
            team_number: row.flasher_team_side,
            cells,
        });
    }

    PlayersFlashbangMatrixView {
        status,
        max_duration,
        players,
        error_message: None,
    }
}

// ---------------------------------------------------------------------------
// Ported unit tests from stats/get-grenade-buy-stats.test.ts
// ---------------------------------------------------------------------------

#[cfg(test)]
mod buy_stats_tests {
    use super::*;

    const PLAYER_STEAM_ID: &str = "1";
    const TEAMMATE_STEAM_ID: &str = "2";

    fn make_buy(weapon_name: WeaponName, weapon_unique_id: &str, steam_id: &str) -> GrenadeBuy {
        GrenadeBuy {
            player_steam_id: steam_id.to_string(),
            weapon_name,
            weapon_unique_id: weapon_unique_id.to_string(),
        }
    }

    fn make_shot(weapon_name: WeaponName, weapon_id: &str, steam_id: &str) -> Shot {
        Shot {
            id: weapon_id.to_string(),
            match_checksum: "chk".to_string(),
            tick: 1,
            round_number: 1,
            weapon_name,
            weapon_id: weapon_id.to_string(),
            projectile_id: String::new(),
            player_steam_id: steam_id.to_string(),
            is_player_controlling_bot: false,
        }
    }

    #[test]
    fn counts_bought_grenades_that_have_been_thrown() {
        let buys = vec![
            make_buy(WeaponName::Smoke, "a", PLAYER_STEAM_ID),
            make_buy(WeaponName::Smoke, "b", PLAYER_STEAM_ID),
            make_buy(WeaponName::Smoke, "c", PLAYER_STEAM_ID),
        ];
        let shots = vec![
            make_shot(WeaponName::Smoke, "a", PLAYER_STEAM_ID),
            make_shot(WeaponName::Smoke, "c", PLAYER_STEAM_ID),
        ];

        assert_eq!(
            get_grenade_buy_stats(&buys, &shots, PLAYER_STEAM_ID, &[WeaponName::Smoke]),
            GrenadeBuyStats {
                bought_count: 3,
                used_count: 2,
            }
        );
    }

    #[test]
    fn ignores_buys_of_other_players_and_other_grenades() {
        let buys = vec![
            make_buy(WeaponName::Smoke, "a", TEAMMATE_STEAM_ID),
            make_buy(WeaponName::HEGrenade, "b", PLAYER_STEAM_ID),
        ];
        let shots = vec![
            make_shot(WeaponName::Smoke, "a", TEAMMATE_STEAM_ID),
            make_shot(WeaponName::HEGrenade, "b", PLAYER_STEAM_ID),
        ];

        assert_eq!(
            get_grenade_buy_stats(&buys, &shots, PLAYER_STEAM_ID, &[WeaponName::Smoke]),
            GrenadeBuyStats {
                bought_count: 0,
                used_count: 0,
            }
        );
    }

    #[test]
    fn does_not_count_thrown_grenades_not_bought_by_player() {
        let buys = vec![make_buy(WeaponName::HEGrenade, "a", PLAYER_STEAM_ID)];
        let shots = vec![
            make_shot(WeaponName::HEGrenade, "picked-up", PLAYER_STEAM_ID),
            make_shot(WeaponName::HEGrenade, "from-previous-round", PLAYER_STEAM_ID),
        ];

        assert_eq!(
            get_grenade_buy_stats(&buys, &shots, PLAYER_STEAM_ID, &[WeaponName::HEGrenade]),
            GrenadeBuyStats {
                bought_count: 1,
                used_count: 0,
            }
        );
    }

    #[test]
    fn counts_bought_grenade_thrown_by_teammate() {
        let buys = vec![make_buy(WeaponName::Flashbang, "a", PLAYER_STEAM_ID)];
        let shots = vec![make_shot(WeaponName::Flashbang, "a", TEAMMATE_STEAM_ID)];

        assert_eq!(
            get_grenade_buy_stats(&buys, &shots, PLAYER_STEAM_ID, &[WeaponName::Flashbang]),
            GrenadeBuyStats {
                bought_count: 1,
                used_count: 1,
            }
        );
    }

    #[test]
    fn caps_throws_sharing_weapon_id_to_number_of_buys_with_that_id() {
        let buys = vec![
            make_buy(WeaponName::Flashbang, "a", PLAYER_STEAM_ID),
            make_buy(WeaponName::Flashbang, "b", PLAYER_STEAM_ID),
            make_buy(WeaponName::Flashbang, "b", PLAYER_STEAM_ID),
        ];
        let shots = vec![
            make_shot(WeaponName::Flashbang, "a", PLAYER_STEAM_ID),
            make_shot(WeaponName::Flashbang, "a", PLAYER_STEAM_ID),
            make_shot(WeaponName::Flashbang, "b", PLAYER_STEAM_ID),
        ];

        assert_eq!(
            get_grenade_buy_stats(&buys, &shots, PLAYER_STEAM_ID, &[WeaponName::Flashbang]),
            GrenadeBuyStats {
                bought_count: 3,
                used_count: 2,
            }
        );
    }

    #[test]
    fn combines_several_grenade_names() {
        let buys = vec![
            make_buy(WeaponName::Molotov, "a", PLAYER_STEAM_ID),
            make_buy(WeaponName::Incendiary, "b", PLAYER_STEAM_ID),
        ];
        let shots = vec![make_shot(WeaponName::Incendiary, "b", PLAYER_STEAM_ID)];

        assert_eq!(
            get_grenade_buy_stats(
                &buys,
                &shots,
                PLAYER_STEAM_ID,
                &[WeaponName::Molotov, WeaponName::Incendiary]
            ),
            GrenadeBuyStats {
                bought_count: 2,
                used_count: 1,
            }
        );
    }
}
