// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-damages-per-round-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-deaths-per-round-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/average-kills-per-round-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/clutches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/headshot-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/hltv-rating-2-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/hltv-rating-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kast-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kill-death-ratio-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/kills-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/multi-kills-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/objectives-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/rounds-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/time-to-damage-panels.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/weapon-inspections-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/win-rate-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/panels/win-rate.tsx
//! Panel primitives, comparison bars, deltas, and all 17 stat panel builders.

use serde::{Deserialize, Serialize};

use super::helpers::{
    format_int_en_us, format_time_to_damage, round_number, round_number_percentage, safe_percent,
    sum_by_u32,
};
use super::types::Clutch;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PanelDeltaTrend {
    Better,
    Worse,
    Same,
}

impl PanelDeltaTrend {
    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Better => "text-green-700",
            Self::Worse => "text-red-600",
            Self::Same => "text-gray-700",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelDeltaProps {
    pub text: String,
    pub trend: PanelDeltaTrend,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComparisonBarProps {
    pub value: f64,
    pub reference: f64,
    pub best: f64,
    pub tooltip: String,
}

impl ComparisonBarProps {
    pub fn to_percentage(&self, val: f64) -> f64 {
        if self.best <= 0.0 {
            return 0.0;
        }
        ((val / self.best) * 100.0).clamp(0.0, 100.0)
    }

    pub fn value_percent(&self) -> f64 {
        self.to_percentage(self.value)
    }

    pub fn reference_percent(&self) -> f64 {
        self.to_percentage(self.reference)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelComparisonProps {
    pub label: String,
    pub delta: Option<PanelDeltaProps>,
    pub bar: Option<ComparisonBarProps>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelRowModel {
    pub label: String,
    pub value: String,
    pub is_empty: bool,
}

impl PanelRowModel {
    pub fn from_text(label: impl Into<String>, value: impl Into<String>) -> Self {
        let value = value.into();
        let is_empty = value == "-" || value == "0";
        Self {
            label: label.into(),
            value,
            is_empty,
        }
    }

    pub fn from_count(label: impl Into<String>, value: u32) -> Self {
        let is_empty = value == 0;
        Self {
            label: label.into(),
            value: value.to_string(),
            is_empty,
        }
    }

    pub fn from_formatted_count(label: impl Into<String>, value: u32) -> Self {
        let is_empty = value == 0;
        Self {
            label: label.into(),
            value: format_int_en_us(i64::from(value)),
            is_empty,
        }
    }

    pub const fn value_class_name(&self) -> &'static str {
        if self.is_empty {
            "text-gray-700"
        } else {
            "text-gray-900"
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelModel {
    pub title: String,
    pub title_tooltip: Option<String>,
    pub big_value: Option<String>,
    pub big_value_is_dash: bool,
    pub caption: Option<String>,
    pub caption_tooltip: Option<String>,
    pub comparison: Option<PanelComparisonProps>,
    pub rows: Vec<PanelRowModel>,
    pub fit_height: bool,
    pub min_width: Option<u32>,
    pub overflow_x: bool,
}

impl PanelModel {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            title_tooltip: None,
            big_value: None,
            big_value_is_dash: false,
            caption: None,
            caption_tooltip: None,
            comparison: None,
            rows: Vec::new(),
            fit_height: false,
            min_width: None,
            overflow_x: true,
        }
    }

    pub fn with_big_value(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.big_value_is_dash = value == "-";
        self.big_value = Some(value);
        self
    }

    pub const fn big_value_class_name(&self) -> &'static str {
        if self.big_value_is_dash {
            "text-gray-700"
        } else {
            "text-gray-900"
        }
    }
}

// --- panels/win-rate.tsx ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WinRateModel {
    pub title: String,
    pub value: f64,
    pub formatted_value: String,
    pub bar_class_name: String,
    pub width_style: String,
}

pub fn build_win_rate(
    title: Option<&str>,
    value: f64,
    bar_class_name: Option<&str>,
) -> WinRateModel {
    WinRateModel {
        title: title.unwrap_or("Win rate").to_string(),
        value,
        formatted_value: format!("{value}%"),
        bar_class_name: bar_class_name.unwrap_or("bg-gray-800").to_string(),
        width_style: format!("{value}%"),
    }
}

// --- panels/average-damages-per-round-panel.tsx ---

pub fn build_average_damages_per_round_panel(
    average_damage_per_round: f64,
    comparison: Option<PanelComparisonProps>,
) -> PanelModel {
    let mut panel = PanelModel::new("ADR")
        .with_big_value(round_number(average_damage_per_round, Some(1)).to_string());
    panel.title_tooltip = Some("Average damage done to enemies per round".to_string());
    panel.comparison = comparison;
    panel
}

// --- panels/average-deaths-per-round-panel.tsx ---

pub fn build_average_deaths_per_round_panel(average_deaths_per_round: f64) -> PanelModel {
    let mut panel = PanelModel::new("Average deaths/round")
        .with_big_value(round_number(average_deaths_per_round, Some(2)).to_string());
    panel.fit_height = true;
    panel
}

// --- panels/average-kills-per-round-panel.tsx ---

pub fn build_average_kills_per_round_panel(average_kills_per_round: f64) -> PanelModel {
    let mut panel = PanelModel::new("Average kills/round")
        .with_big_value(round_number(average_kills_per_round, Some(2)).to_string());
    panel.fit_height = true;
    panel
}

// --- panels/clutches.tsx ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClutchPanelModel {
    pub title: String,
    pub opponent_count: u32,
    pub total: u32,
    pub won: u32,
    pub lost: u32,
    pub average_kill: f64,
    pub win_rate: WinRateModel,
    pub save_rate: WinRateModel,
}

pub fn build_clutch_panel(title: &str, opponent_count: u32, all_clutches: &[Clutch]) -> ClutchPanelModel {
    let clutches: Vec<&Clutch> = if opponent_count > 0 {
        all_clutches
            .iter()
            .filter(|clutch| clutch.opponent_count == opponent_count)
            .collect()
    } else {
        all_clutches.iter().collect()
    };

    let total = clutches.len() as u32;
    let won = clutches.iter().filter(|c| c.won).count() as u32;
    let lost_clutches: Vec<&&Clutch> = clutches.iter().filter(|c| !c.won).collect();
    let lost = lost_clutches.len() as u32;
    let win_rate_val = safe_percent(won, total, 1);
    let save_count = lost_clutches
        .iter()
        .filter(|c| c.has_clutcher_survived)
        .count() as u32;
    let save_rate_val = safe_percent(save_count, lost, 1);
    let owned: Vec<Clutch> = clutches.iter().map(|c| (*c).clone()).collect();
    let kill_count = sum_by_u32(&owned, |c| c.clutcher_kill_count);
    let average_kill = if total == 0 {
        0.0
    } else {
        round_number(f64::from(kill_count) / f64::from(total), Some(1))
    };

    ClutchPanelModel {
        title: title.to_string(),
        opponent_count,
        total,
        won,
        lost,
        average_kill,
        win_rate: build_win_rate(None, win_rate_val, Some("bg-green-700")),
        save_rate: build_win_rate(Some("Save rate"), save_rate_val, Some("bg-orange-700")),
    }
}

pub fn build_clutches_section(clutches: &[Clutch]) -> Vec<ClutchPanelModel> {
    vec![
        build_clutch_panel("Overall", 0, clutches),
        build_clutch_panel("1v1", 1, clutches),
        build_clutch_panel("1v2", 2, clutches),
        build_clutch_panel("1v3", 3, clutches),
        build_clutch_panel("1v4", 4, clutches),
        build_clutch_panel("1v5", 5, clutches),
    ]
}

// --- panels/headshot-panel.tsx ---

pub fn build_headshot_panel(
    headshot_percentage: f64,
    headshot_count: u32,
    kill_count: u32,
    death_count: u32,
    assist_count: u32,
) -> PanelModel {
    let mut panel = PanelModel::new("HS%")
        .with_big_value(format!("{}%", round_number(headshot_percentage, Some(1))));
    panel.rows = vec![
        PanelRowModel::from_count("Kills", kill_count),
        PanelRowModel::from_formatted_count("Deaths", death_count),
        PanelRowModel::from_formatted_count("Assists", assist_count),
        PanelRowModel::from_count("Headshots", headshot_count),
    ];
    panel
}

// --- panels/hltv-rating-2-panel.tsx ---

pub fn build_hltv_rating_2_panel(hltv_rating_2: f64) -> PanelModel {
    let mut panel = PanelModel::new("HLTV 2.0")
        .with_big_value(round_number(hltv_rating_2, Some(2)).to_string());
    panel.fit_height = true;
    panel
}

// --- panels/hltv-rating-panel.tsx ---

pub fn build_hltv_rating_panel(hltv_rating: f64) -> PanelModel {
    let mut panel = PanelModel::new("HLTV 1.0")
        .with_big_value(round_number(hltv_rating, Some(2)).to_string());
    panel.fit_height = true;
    panel
}

// --- panels/kast-panel.tsx ---

pub fn build_kast_panel(kast: f64, comparison: Option<PanelComparisonProps>) -> PanelModel {
    let mut panel =
        PanelModel::new("KAST").with_big_value(format!("{}%", round_number(kast, Some(1))));
    panel.title_tooltip = Some(
        "Percentage of rounds in which the player got a kill, an assist, survived or was traded"
            .to_string(),
    );
    panel.comparison = comparison;
    panel
}

// --- panels/kill-death-ratio-panel.tsx ---

pub fn build_kill_death_ratio_panel(kill_death_ratio: f64) -> PanelModel {
    let mut panel = PanelModel::new("K/D")
        .with_big_value(round_number(kill_death_ratio, Some(2)).to_string());
    panel.fit_height = true;
    panel
}

// --- panels/kills-panel.tsx ---

pub fn build_kills_panel(collateral_kill_count: u32, wallbang_kill_count: u32) -> PanelModel {
    let mut panel = PanelModel::new("Kills");
    panel.rows = vec![
        PanelRowModel::from_formatted_count("Wallbang kills", wallbang_kill_count),
        PanelRowModel::from_formatted_count("Collateral kills", collateral_kill_count),
    ];
    panel
}

// --- panels/multi-kills-panel.tsx ---

pub fn build_multi_kills_panel(
    one_kill_count: u32,
    two_kill_count: u32,
    three_kill_count: u32,
    four_kill_count: u32,
    five_kill_count: u32,
) -> PanelModel {
    let mut panel = PanelModel::new("Multi kills");
    panel.rows = vec![
        PanelRowModel::from_count("5K", five_kill_count),
        PanelRowModel::from_count("4K", four_kill_count),
        PanelRowModel::from_count("3K", three_kill_count),
        PanelRowModel::from_count("2K", two_kill_count),
        PanelRowModel::from_count("1K", one_kill_count),
    ];
    panel
}

// --- panels/objectives-panel.tsx ---

pub fn build_objectives_panel(
    bomb_defused_count: u32,
    bomb_planted_count: u32,
    hostage_rescued_count: u32,
) -> PanelModel {
    let mut panel = PanelModel::new("Objectives");
    panel.min_width = Some(200);
    panel.rows = vec![
        PanelRowModel::from_count("Bomb planted", bomb_planted_count),
        PanelRowModel::from_count("Bomb defused", bomb_defused_count),
        PanelRowModel::from_count("Hostage rescued", hostage_rescued_count),
    ];
    panel
}

// --- panels/rounds-panel.tsx ---

pub fn build_rounds_panel(
    round_count: u32,
    round_count_as_ct: u32,
    round_count_as_t: u32,
) -> PanelModel {
    let mut panel = PanelModel::new("Rounds");
    panel.rows = vec![
        PanelRowModel::from_formatted_count("Total", round_count),
        PanelRowModel::from_formatted_count("CT", round_count_as_ct),
        PanelRowModel::from_formatted_count("T", round_count_as_t),
    ];
    panel
}

// --- panels/time-to-damage-panels.tsx ---

const TTD_UNAVAILABLE_TOOLTIP: &str = "Only available for CS2 demos analyzed with the map geometry, analyze the demos again if they were analyzed with a previous version.";

fn build_time_to_damage_panel(
    title: &str,
    description: &str,
    milliseconds: Option<f64>,
    comparison: Option<PanelComparisonProps>,
) -> PanelModel {
    let mut panel = PanelModel::new(title).with_big_value(format_time_to_damage(milliseconds, true));
    panel.title_tooltip = Some(description.to_string());
    panel.comparison = comparison;
    if milliseconds.is_none() {
        panel.caption = Some("Not available".to_string());
        panel.caption_tooltip = Some(TTD_UNAVAILABLE_TOOLTIP.to_string());
    }
    panel
}

pub fn build_average_time_to_damage_panel(
    milliseconds: Option<f64>,
    comparison: Option<PanelComparisonProps>,
) -> PanelModel {
    build_time_to_damage_panel(
        "Avg time to damage",
        "Average time between the moment the player saw an enemy and the moment they damaged them.",
        milliseconds,
        comparison,
    )
}

pub fn build_average_time_to_kill_panel(
    milliseconds: Option<f64>,
    comparison: Option<PanelComparisonProps>,
) -> PanelModel {
    build_time_to_damage_panel(
        "Avg time to kill",
        "Average time between the moment the player saw an enemy and the moment they killed them.",
        milliseconds,
        comparison,
    )
}

// --- panels/weapon-inspections-panel.tsx ---

pub fn build_weapon_inspections_panel(
    inspection_count: u32,
    death_while_inspecting_count: u32,
) -> PanelModel {
    let mut panel = PanelModel::new("Weapon inspections");
    panel.rows = vec![
        PanelRowModel::from_count("Total inspections", inspection_count),
        PanelRowModel::from_count("Deaths while inspecting", death_while_inspecting_count),
    ];
    panel
}

// --- panels/win-rate-panel.tsx ---

pub fn build_win_rate_panel(
    match_count: u32,
    won_match_count: u32,
    lost_match_count: u32,
    tied_match_count: u32,
) -> PanelModel {
    let win_rate_percent = if match_count > 0 {
        round_number_percentage(f64::from(won_match_count) / f64::from(match_count), None)
    } else {
        0.0
    };
    let mut panel = PanelModel::new("Win ratio").with_big_value(format!("{win_rate_percent}%"));
    panel.rows = vec![
        PanelRowModel::from_count("Matches played", match_count),
        PanelRowModel::from_count("Wins", won_match_count),
        PanelRowModel::from_count("Ties", tied_match_count),
        PanelRowModel::from_count("Defeats", lost_match_count),
    ];
    panel
}
