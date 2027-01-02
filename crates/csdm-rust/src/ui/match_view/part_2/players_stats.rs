// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/get-match-stat-averages.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/get-match-stat-averages.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/use-match-comparisons.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats-panels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/rating-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/weapons-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/sprays-section.tsx

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::types::{
    fires_bullets, format_time_to_damage, get_mean, round_number, round_number_percentage,
    sum_by_i32, Kill, MatchData, MatchPlayer, Shot, WeaponAverageSpray, WEAPON_KNIFE,
};

pub const EMPTY_WEAPON_VALUE: &str = "-";

// ---------------------------------------------------------------------------
// Match stat averages
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/get-match-stat-averages.ts
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatAverage {
    pub average: f64,
    pub best: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchStatAverages {
    pub kill_death_ratio: StatAverage,
    pub average_kills_per_round: StatAverage,
    pub hltv_rating2: StatAverage,
    pub kast: StatAverage,
    pub average_damage_per_round: StatAverage,
    pub utility_damage: StatAverage,
    pub headshot_percentage: StatAverage,
    pub average_deaths_per_round: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
}

fn max_or_zero(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(0.0_f64, f64::max)
}

fn get_stat_average(players: &[MatchPlayer], get_value: impl Fn(&MatchPlayer) -> f64) -> StatAverage {
    let values: Vec<f64> = players.iter().map(get_value).collect();
    StatAverage {
        average: get_mean(&values).unwrap_or(0.0),
        best: max_or_zero(values.into_iter()),
    }
}

pub fn get_match_stat_averages(players: &[MatchPlayer]) -> MatchStatAverages {
    let kill_count = sum_by_i32(players, |p| p.kill_count);
    let death_count = sum_by_i32(players, |p| p.death_count);
    let headshot_count = sum_by_i32(players, |p| p.headshot_count);

    let dpr_values: Vec<f64> = players.iter().map(|p| p.average_deaths_per_round).collect();
    let ttd_values: Vec<f64> = players
        .iter()
        .filter_map(|p| p.average_time_to_damage)
        .collect();
    let ttk_values: Vec<f64> = players
        .iter()
        .filter_map(|p| p.average_time_to_kill)
        .collect();

    MatchStatAverages {
        kill_death_ratio: StatAverage {
            // A mean of ratios would be pulled up by the highest ones, so use totals across all players.
            average: kill_count as f64 / death_count.max(1) as f64,
            best: max_or_zero(players.iter().map(|p| p.kill_death_ratio)),
        },
        average_deaths_per_round: get_mean(&dpr_values).unwrap_or(0.0),
        average_kills_per_round: get_stat_average(players, |p| p.average_kills_per_round),
        hltv_rating2: get_stat_average(players, |p| p.hltv_rating2),
        kast: get_stat_average(players, |p| p.kast),
        average_damage_per_round: get_stat_average(players, |p| p.average_damage_per_round),
        utility_damage: get_stat_average(players, |p| p.utility_damage as f64),
        headshot_percentage: StatAverage {
            // Use totals so a player with a single headshot kill doesn't weigh equally.
            average: if kill_count == 0 {
                0.0
            } else {
                (headshot_count as f64 / kill_count as f64) * 100.0
            },
            best: max_or_zero(players.iter().map(|p| p.headshot_percentage)),
        },
        average_time_to_damage: get_mean(&ttd_values),
        average_time_to_kill: get_mean(&ttk_values),
    }
}

// ---------------------------------------------------------------------------
// Match comparisons
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/use-match-comparisons.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DeltaTrend {
    Better,
    Worse,
    Same,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelDelta {
    pub text: String,
    pub trend: DeltaTrend,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComparisonBar {
    pub value: f64,
    pub reference: f64,
    pub best: f64,
    pub tooltip_lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelComparison {
    pub label: String,
    pub delta: Option<PanelDelta>,
    pub bar: Option<ComparisonBar>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchComparisons {
    pub kill_death_ratio: PanelComparison,
    pub average_kills_per_round: PanelComparison,
    pub average_deaths_per_round: PanelComparison,
    pub hltv_rating2: PanelComparison,
    pub kast: PanelComparison,
    pub average_damage_per_round: PanelComparison,
    pub utility_damage: PanelComparison,
    pub headshot_percentage: PanelComparison,
    pub average_time_to_damage: Option<PanelComparison>,
    pub average_time_to_kill: Option<PanelComparison>,
}

struct StatSpec<'a> {
    value: Option<f64>,
    average: f64,
    best: Option<f64>,
    is_lower_better: bool,
    round: &'a dyn Fn(f64) -> f64,
    format: &'a dyn Fn(f64) -> String,
}

fn build_delta(spec: &StatSpec<'_>) -> Option<PanelDelta> {
    let value = spec.value?;
    let difference = (spec.round)((spec.round)(value) - (spec.round)(spec.average));
    if difference == 0.0 {
        return Some(PanelDelta {
            text: (spec.format)(0.0),
            trend: DeltaTrend::Same,
        });
    }
    let is_better = if spec.is_lower_better {
        difference < 0.0
    } else {
        difference > 0.0
    };
    let sign = if difference > 0.0 { "+" } else { "−" };
    Some(PanelDelta {
        text: format!("{sign}{}", (spec.format)(difference.abs())),
        trend: if is_better {
            DeltaTrend::Better
        } else {
            DeltaTrend::Worse
        },
    })
}

fn compare_stat(spec: StatSpec<'_>) -> PanelComparison {
    let bar = match (spec.value, spec.best) {
        (Some(value), Some(best)) => Some(ComparisonBar {
            value,
            reference: spec.average,
            best,
            tooltip_lines: vec![
                "A full bar is the best value of the match.".to_string(),
                "The mark is the average of the match.".to_string(),
            ],
        }),
        _ => None,
    };
    PanelComparison {
        label: format!("Match avg {}", (spec.format)((spec.round)(spec.average))),
        delta: build_delta(&spec),
        bar,
    }
}

pub fn build_match_comparisons(match_data: &MatchData, player: &MatchPlayer) -> MatchComparisons {
    let averages = get_match_stat_averages(&match_data.players);

    let round_2 = |v: f64| round_number(v, 2);
    let fmt_2 = |v: f64| format!("{v:.2}");
    let round_1 = |v: f64| round_number(v, 1);
    let fmt_pct = |v: f64| format!("{v}%");
    let fmt_num = |v: f64| {
        if v.fract() == 0.0 {
            format!("{}", v as i64)
        } else {
            format!("{v}")
        }
    };
    let round_0 = |v: f64| round_number(v, 0);
    let round_js = |v: f64| (v + 0.5).floor();
    let fmt_time = |v: f64| format_time_to_damage(Some(v), true);

    let compare_time = |value: Option<f64>, average: Option<f64>| {
        average.map(|avg| {
            compare_stat(StatSpec {
                value,
                average: avg,
                best: None,
                is_lower_better: true,
                round: &round_js,
                format: &fmt_time,
            })
        })
    };

    MatchComparisons {
        kill_death_ratio: compare_stat(StatSpec {
            value: Some(player.kill_death_ratio),
            average: averages.kill_death_ratio.average,
            best: Some(averages.kill_death_ratio.best),
            is_lower_better: false,
            round: &round_2,
            format: &fmt_2,
        }),
        average_kills_per_round: compare_stat(StatSpec {
            value: Some(player.average_kills_per_round),
            average: averages.average_kills_per_round.average,
            best: Some(averages.average_kills_per_round.best),
            is_lower_better: false,
            round: &round_2,
            format: &fmt_2,
        }),
        average_deaths_per_round: compare_stat(StatSpec {
            value: Some(player.average_deaths_per_round),
            average: averages.average_deaths_per_round,
            best: None,
            is_lower_better: true,
            round: &round_2,
            format: &fmt_2,
        }),
        hltv_rating2: compare_stat(StatSpec {
            value: Some(player.hltv_rating2),
            average: averages.hltv_rating2.average,
            best: Some(averages.hltv_rating2.best),
            is_lower_better: false,
            round: &round_2,
            format: &fmt_2,
        }),
        kast: compare_stat(StatSpec {
            value: Some(player.kast),
            average: averages.kast.average,
            best: Some(averages.kast.best),
            is_lower_better: false,
            round: &round_1,
            format: &fmt_pct,
        }),
        average_damage_per_round: compare_stat(StatSpec {
            value: Some(player.average_damage_per_round),
            average: averages.average_damage_per_round.average,
            best: Some(averages.average_damage_per_round.best),
            is_lower_better: false,
            round: &round_1,
            format: &fmt_num,
        }),
        utility_damage: compare_stat(StatSpec {
            value: Some(player.utility_damage as f64),
            average: averages.utility_damage.average,
            best: Some(averages.utility_damage.best),
            is_lower_better: false,
            round: &round_0,
            format: &fmt_num,
        }),
        headshot_percentage: compare_stat(StatSpec {
            value: Some(player.headshot_percentage),
            average: averages.headshot_percentage.average,
            best: Some(averages.headshot_percentage.best),
            is_lower_better: false,
            round: &round_1,
            format: &fmt_pct,
        }),
        average_time_to_damage: compare_time(
            player.average_time_to_damage,
            averages.average_time_to_damage,
        ),
        average_time_to_kill: compare_time(
            player.average_time_to_kill,
            averages.average_time_to_kill,
        ),
    }
}

// ---------------------------------------------------------------------------
// Player stat panels & rating panel
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats-panels.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelRowView {
    pub label: String,
    pub tooltip: Option<String>,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatPanelView {
    pub title: String,
    pub tooltip: Option<String>,
    pub big_value: Option<String>,
    pub caption: Option<String>,
    pub comparison: Option<PanelComparison>,
    pub rows: Vec<PanelRowView>,
}

pub fn build_kills_deaths_panel(
    player: &MatchPlayer,
    comparison: Option<PanelComparison>,
) -> StatPanelView {
    StatPanelView {
        title: "K/D".to_string(),
        tooltip: None,
        big_value: Some(format!("{:.2}", round_number(player.kill_death_ratio, 2))),
        caption: Some(format!(
            "{} / {} / {}",
            player.kill_count, player.death_count, player.assist_count
        )),
        comparison,
        rows: Vec::new(),
    }
}

pub fn build_kills_per_round_panel(
    player: &MatchPlayer,
    comparison: Option<PanelComparison>,
) -> StatPanelView {
    StatPanelView {
        title: "KPR".to_string(),
        tooltip: Some("Average kills per round".to_string()),
        big_value: Some(format!("{:.2}", round_number(player.average_kills_per_round, 2))),
        caption: None,
        comparison,
        rows: Vec::new(),
    }
}

pub fn build_deaths_per_round_panel(
    player: &MatchPlayer,
    comparison: Option<PanelComparison>,
) -> StatPanelView {
    StatPanelView {
        title: "DPR".to_string(),
        tooltip: Some("Average deaths per round".to_string()),
        big_value: Some(format!(
            "{:.2}",
            round_number(player.average_deaths_per_round, 2)
        )),
        caption: None,
        comparison,
        rows: Vec::new(),
    }
}

pub fn build_headshots_panel(
    player: &MatchPlayer,
    comparison: Option<PanelComparison>,
) -> StatPanelView {
    let caption = if player.headshot_count == 1 {
        "1 headshot".to_string()
    } else {
        format!("{} headshots", player.headshot_count)
    };
    StatPanelView {
        title: "HS%".to_string(),
        tooltip: None,
        big_value: Some(format!("{}%", round_number(player.headshot_percentage, 1))),
        caption: Some(caption),
        comparison,
        rows: Vec::new(),
    }
}

pub fn build_opening_duels_panel(player: &MatchPlayer) -> StatPanelView {
    let duel_count = player.first_kill_count + player.first_death_count;
    let win_rate = if duel_count == 0 {
        "-".to_string()
    } else {
        format!(
            "{}%",
            round_number_percentage(player.first_kill_count as f64 / duel_count as f64)
        )
    };
    StatPanelView {
        title: "Opening duels".to_string(),
        tooltip: None,
        big_value: None,
        caption: None,
        comparison: None,
        rows: vec![
            PanelRowView {
                label: "First kills".to_string(),
                tooltip: None,
                value: player.first_kill_count.to_string(),
            },
            PanelRowView {
                label: "First deaths".to_string(),
                tooltip: None,
                value: player.first_death_count.to_string(),
            },
            PanelRowView {
                label: "Win rate".to_string(),
                tooltip: None,
                value: win_rate,
            },
        ],
    }
}

pub fn build_trades_panel(player: &MatchPlayer) -> StatPanelView {
    StatPanelView {
        title: "Trades".to_string(),
        tooltip: None,
        big_value: None,
        caption: None,
        comparison: None,
        rows: vec![
            PanelRowView {
                label: "Trade kills".to_string(),
                tooltip: Some(
                    "Kills that revenged a teammate who died within the last 5 seconds".to_string(),
                ),
                value: player.trade_kill_count.to_string(),
            },
            PanelRowView {
                label: "Trade deaths".to_string(),
                tooltip: Some("Deaths revenged by a teammate within 5 seconds".to_string()),
                value: player.trade_death_count.to_string(),
            },
            PanelRowView {
                label: "First trade kills".to_string(),
                tooltip: Some(
                    "Kills that revenged the first death of the round within 5 seconds".to_string(),
                ),
                value: player.first_trade_kill_count.to_string(),
            },
            PanelRowView {
                label: "First trade deaths".to_string(),
                tooltip: Some(
                    "Opening deaths revenged by a teammate within 5 seconds".to_string(),
                ),
                value: player.first_trade_death_count.to_string(),
            },
        ],
    }
}

pub fn build_utility_damage_panel(
    player: &MatchPlayer,
    comparison: Option<PanelComparison>,
) -> StatPanelView {
    let rounded_average = format!("{:.1}", player.average_utility_damage_per_round);
    StatPanelView {
        title: "Utility damage".to_string(),
        tooltip: Some("Damage done to enemies with grenades".to_string()),
        big_value: Some(player.utility_damage.to_string()),
        caption: Some(format!("{rounded_average}/round")),
        comparison,
        rows: Vec::new(),
    }
}

pub fn build_special_kills_panel(player: &MatchPlayer) -> StatPanelView {
    StatPanelView {
        title: "Special kills".to_string(),
        tooltip: None,
        big_value: None,
        caption: None,
        comparison: None,
        rows: vec![
            PanelRowView {
                label: "Wallbang kills".to_string(),
                tooltip: None,
                value: player.wallbang_kill_count.to_string(),
            },
            PanelRowView {
                label: "Collateral kills".to_string(),
                tooltip: None,
                value: player.collateral_kill_count.to_string(),
            },
            PanelRowView {
                label: "No-scope kills".to_string(),
                tooltip: None,
                value: player.no_scope_kill_count.to_string(),
            },
        ],
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/rating-panel.tsx
pub fn build_rating_panel(hltv_rating2: f64, comparison: PanelComparison) -> StatPanelView {
    StatPanelView {
        title: "HLTV 2.0".to_string(),
        tooltip: Some(
            "Rating from HLTV made of the KAST, kills, deaths, impact and damage per round, around 1.00 for an average performance"
                .to_string(),
        ),
        big_value: Some(format!("{:.2}", round_number(hltv_rating2, 2))),
        caption: None,
        comparison: Some(comparison),
        rows: Vec::new(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/player-stats.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHeadlineStatsView {
    pub kill_death_ratio: StatPanelView,
    pub kills_per_round: StatPanelView,
    pub deaths_per_round: StatPanelView,
    pub rating: StatPanelView,
    pub kast: StatPanelView,
    pub average_damage_per_round: StatPanelView,
    pub utility_damage: StatPanelView,
    pub headshots: StatPanelView,
    pub average_time_to_damage: StatPanelView,
    pub average_time_to_kill: StatPanelView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponInspectionsView {
    pub inspections_label: String,
    pub deaths_while_inspecting_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerStatsGroupView {
    pub opening_duels: StatPanelView,
    pub trades: StatPanelView,
    pub special_kills: StatPanelView,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerWeaponsSectionView {
    pub title: String,
    pub inspections: Option<WeaponInspectionsView>,
    pub table: WeaponsTableView,
}

pub fn build_player_headline_stats(
    match_data: &MatchData,
    player: &MatchPlayer,
) -> PlayerHeadlineStatsView {
    let comparisons = build_match_comparisons(match_data, player);
    PlayerHeadlineStatsView {
        kill_death_ratio: build_kills_deaths_panel(player, Some(comparisons.kill_death_ratio)),
        kills_per_round: build_kills_per_round_panel(
            player,
            Some(comparisons.average_kills_per_round),
        ),
        deaths_per_round: build_deaths_per_round_panel(
            player,
            Some(comparisons.average_deaths_per_round),
        ),
        rating: build_rating_panel(player.hltv_rating2, comparisons.hltv_rating2),
        kast: StatPanelView {
            title: "KAST".to_string(),
            tooltip: None,
            big_value: Some(format!("{}%", round_number(player.kast, 1))),
            caption: None,
            comparison: Some(comparisons.kast),
            rows: Vec::new(),
        },
        average_damage_per_round: StatPanelView {
            title: "ADR".to_string(),
            tooltip: None,
            big_value: Some(round_number(player.average_damage_per_round, 1).to_string()),
            caption: None,
            comparison: Some(comparisons.average_damage_per_round),
            rows: Vec::new(),
        },
        utility_damage: build_utility_damage_panel(player, Some(comparisons.utility_damage)),
        headshots: build_headshots_panel(player, Some(comparisons.headshot_percentage)),
        average_time_to_damage: StatPanelView {
            title: "TTD".to_string(),
            tooltip: None,
            big_value: Some(format_time_to_damage(player.average_time_to_damage, true)),
            caption: None,
            comparison: comparisons.average_time_to_damage,
            rows: Vec::new(),
        },
        average_time_to_kill: StatPanelView {
            title: "TTK".to_string(),
            tooltip: None,
            big_value: Some(format_time_to_damage(player.average_time_to_kill, true)),
            caption: None,
            comparison: comparisons.average_time_to_kill,
            rows: Vec::new(),
        },
    }
}

pub fn build_weapon_inspections_view(player: &MatchPlayer) -> Option<WeaponInspectionsView> {
    if player.inspect_weapon_count == 0 {
        return None;
    }
    let inspections_label = if player.inspect_weapon_count == 1 {
        "1 inspection".to_string()
    } else {
        format!("{} inspections", player.inspect_weapon_count)
    };
    let deaths_while_inspecting_label = if player.death_while_inspecting_weapon_count > 0 {
        Some(if player.death_while_inspecting_weapon_count == 1 {
            "1 death while inspecting".to_string()
        } else {
            format!(
                "{} deaths while inspecting",
                player.death_while_inspecting_weapon_count
            )
        })
    } else {
        None
    };
    Some(WeaponInspectionsView {
        inspections_label,
        deaths_while_inspecting_label,
    })
}

pub fn build_player_stats_group(player: &MatchPlayer) -> PlayerStatsGroupView {
    PlayerStatsGroupView {
        opening_duels: build_opening_duels_panel(player),
        trades: build_trades_panel(player),
        special_kills: build_special_kills_panel(player),
    }
}

pub fn build_player_weapons_section(
    match_data: &MatchData,
    player: &MatchPlayer,
) -> PlayerWeaponsSectionView {
    PlayerWeaponsSectionView {
        title: "Weapons".to_string(),
        inspections: build_weapon_inspections_view(player),
        table: build_weapons_table(match_data, player, None),
    }
}

// ---------------------------------------------------------------------------
// Weapons table
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/weapons-table.tsx
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub weapon_name: String,
    pub shot_count: Option<usize>,
    pub hit_count: Option<usize>,
    pub accuracy: Option<f64>,
    pub kill_count: usize,
    pub damage_count: i32,
    pub headshot_percentage: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponsTableTotalRow {
    pub kill_count: usize,
    pub headshot_percentage_text: String,
    pub damage_count: i32,
    pub shot_count: usize,
    pub hit_count: usize,
    pub accuracy_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponsTableView {
    pub rows: Vec<WeaponStats>,
    pub empty_message: Option<String>,
    pub total_row: Option<WeaponsTableTotalRow>,
}

pub fn build_weapons_stats(
    match_data: &MatchData,
    player: &MatchPlayer,
    round_number_filter: Option<i32>,
) -> Vec<WeaponStats> {
    let matches_round = |rn: i32| round_number_filter.is_none_or(|target| rn == target);

    let kills: Vec<_> = match_data
        .kills
        .iter()
        .filter(|k| k.killer_steam_id.as_deref() == Some(player.steam_id.as_str()) && matches_round(k.round_number))
        .collect();
    let shots: Vec<_> = match_data
        .shots
        .iter()
        .filter(|s| s.player_steam_id == player.steam_id && matches_round(s.round_number))
        .collect();
    let damages: Vec<_> = match_data
        .damages
        .iter()
        .filter(|d| {
            d.attacker_steam_id == player.steam_id
                && d.victim_steam_id != player.steam_id
                && matches_round(d.round_number)
        })
        .collect();

    let mut weapon_names = HashSet::new();
    for k in &kills {
        weapon_names.insert(k.weapon_name.clone());
    }
    for d in &damages {
        weapon_names.insert(d.weapon_name.clone());
    }
    for s in &shots {
        weapon_names.insert(s.weapon_name.clone());
    }

    let mut stats: Vec<WeaponStats> = Vec::with_capacity(weapon_names.len());
    for weapon_name in weapon_names {
        let is_knife = weapon_name == WEAPON_KNIFE;
        let shot_count = if is_knife {
            None
        } else {
            Some(shots.iter().filter(|s| s.weapon_name == weapon_name).count())
        };
        let weapon_damages: Vec<_> = damages
            .iter()
            .filter(|d| d.weapon_name == weapon_name)
            .collect();
        let damage_count: i32 = weapon_damages.iter().map(|d| d.health_damage).sum();
        let weapon_kills: Vec<_> = kills
            .iter()
            .filter(|k| k.weapon_name == weapon_name)
            .collect();
        let headshot_kill_count = weapon_kills.iter().filter(|k| k.is_headshot).count();
        let kill_count = weapon_kills.len();
        let headshot_percentage = if kill_count == 0 {
            None
        } else {
            Some(round_number_percentage(
                headshot_kill_count as f64 / kill_count as f64,
            ))
        };

        let (hit_count, accuracy) = match shot_count {
            Some(sc) if fires_bullets(&weapon_name) => {
                // Count unique ticks so multi-pellet shotgun hits cannot exceed 100% accuracy.
                let hit_ticks: HashSet<i64> = weapon_damages.iter().map(|d| d.tick).collect();
                let hc = hit_ticks.len();
                let acc = if sc == 0 {
                    0.0
                } else {
                    round_number_percentage(hc as f64 / sc as f64)
                };
                (Some(hc), Some(acc))
            }
            _ => (None, None),
        };

        stats.push(WeaponStats {
            weapon_name,
            shot_count,
            hit_count,
            accuracy,
            kill_count,
            damage_count,
            headshot_percentage,
        });
    }

    stats.sort_by(|a, b| {
        b.kill_count
            .cmp(&a.kill_count)
            .then_with(|| b.damage_count.cmp(&a.damage_count))
            .then_with(|| b.shot_count.unwrap_or(0).cmp(&a.shot_count.unwrap_or(0)))
            .then_with(|| a.weapon_name.cmp(&b.weapon_name))
    });
    stats
}

pub fn build_weapons_table(
    match_data: &MatchData,
    player: &MatchPlayer,
    round_number_filter: Option<i32>,
) -> WeaponsTableView {
    let rows = build_weapons_stats(match_data, player, round_number_filter);
    let empty_message = rows.is_empty().then(|| "No weapons used".to_string());
    let total_row = if round_number_filter.is_none() && rows.len() > 1 {
        let mut kill_count = 0usize;
        let mut damage_count = 0i32;
        let mut shot_count = 0usize;
        let mut bullet_shot_count = 0usize;
        let mut hit_count = 0usize;
        for stat in &rows {
            kill_count += stat.kill_count;
            damage_count += stat.damage_count;
            shot_count += stat.shot_count.unwrap_or(0);
            if let Some(hc) = stat.hit_count {
                bullet_shot_count += stat.shot_count.unwrap_or(0);
                hit_count += hc;
            }
        }
        Some(WeaponsTableTotalRow {
            kill_count,
            headshot_percentage_text: if kill_count == 0 {
                EMPTY_WEAPON_VALUE.to_string()
            } else {
                format!("{}%", round_number(player.headshot_percentage, 1))
            },
            damage_count,
            shot_count,
            hit_count,
            accuracy_text: if bullet_shot_count == 0 {
                EMPTY_WEAPON_VALUE.to_string()
            } else {
                format!("{}%", round_number_percentage(hit_count as f64 / bullet_shot_count as f64))
            },
        })
    } else {
        None
    };

    WeaponsTableView {
        rows,
        empty_message,
        total_row,
    }
}

// ---------------------------------------------------------------------------
// Sprays section
// ---------------------------------------------------------------------------

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/players/sprays-section.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoSpraysView {
    pub is_analysis_outdated: bool,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpraysSectionView {
    pub title: String,
    pub averages: Vec<WeaponAverageSpray>,
    pub empty_state: Option<NoSpraysView>,
}

/// Filters shots/kills for the player and delegates recoil analysis to the supplied kernel.
pub fn build_sprays_section(
    match_data: &MatchData,
    player: &MatchPlayer,
    analyze_and_average: impl FnOnce(&MatchData, &[&Shot], &[&Kill]) -> Vec<WeaponAverageSpray>,
) -> SpraysSectionView {
    let player_shots: Vec<&Shot> = match_data
        .shots
        .iter()
        .filter(|s| s.player_steam_id == player.steam_id && !s.is_player_controlling_bot)
        .collect();
    let player_kills: Vec<&Kill> = match_data
        .kills
        .iter()
        .filter(|k| k.killer_steam_id.as_deref() == Some(player.steam_id.as_str()))
        .collect();

    let averages = analyze_and_average(match_data, &player_shots, &player_kills);
    let empty_state = if averages.is_empty() {
        let is_analysis_outdated = !match_data.shots.is_empty()
            && match_data.shots.iter().all(|shot| shot.fire_mode == -1);
        let messages = if is_analysis_outdated {
            vec![
                "This demo was analyzed with a previous version, analyze it again to see the sprays."
                    .to_string(),
            ]
        } else {
            vec![
                "The player didn't spray enough with a weapon to tell how they control its recoil."
                    .to_string(),
                "It takes at least 3 sprays with the same weapon, each long enough to have 2 degrees of recoil."
                    .to_string(),
            ]
        };
        Some(NoSpraysView {
            is_analysis_outdated,
            messages,
        })
    } else {
        None
    };

    SpraysSectionView {
        title: "Sprays".to_string(),
        averages,
        empty_state,
    }
}
