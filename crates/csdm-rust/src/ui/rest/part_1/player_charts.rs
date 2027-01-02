//! Pure-Rust port of `ui/player/charts/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/average-damage-per-round-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/build-average-player-chart-data.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/clutch-won-percentage-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/competitive-rank-repartition-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/headshot-percentage-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/kill-death-ratio-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/match-count-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/player-charts.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/premier-rank-repartition-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/use-player-chart-options.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/charts/x-axis.tsx

use std::collections::BTreeMap;

use chrono::{Datelike, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use super::types::{
    CompetitiveRank, PlayerChartDataField, PlayerChartsData, date_to_unix_timestamp,
    get_date_first_day, get_date_first_month, get_date_timestamp_at_midnight,
    get_premier_rank_tier, parse_date_utc, round_number,
};

/// Time aggregation axis matching `Axis` in `x-axis.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Axis {
    #[default]
    #[serde(rename = "day")]
    Day,
    #[serde(rename = "month")]
    Month,
    #[serde(rename = "year")]
    Year,
    #[serde(rename = "match")]
    Match,
}

impl Axis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Month => "month",
            Self::Year => "year",
            Self::Match => "match",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Month => "Month",
            Self::Year => "Year",
            Self::Match => "Match",
        }
    }
}

/// Select option descriptor matching `useXAxisOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AxisSelectOption {
    pub label: &'static str,
    pub value: Axis,
}

pub fn x_axis_options() -> [AxisSelectOption; 4] {
    [
        AxisSelectOption {
            label: "Day",
            value: Axis::Day,
        },
        AxisSelectOption {
            label: "Month",
            value: Axis::Month,
        },
        AxisSelectOption {
            label: "Year",
            value: Axis::Year,
        },
        AxisSelectOption {
            label: "Match",
            value: Axis::Match,
        },
    ]
}

/// Formats an X-axis tick label matching `useGetTimeAxisLabel`.
pub fn format_time_axis_label(axis: Axis, timestamp: i64, axis_index: usize) -> String {
    if axis == Axis::Match {
        return (axis_index + 1).to_string();
    }
    let Some(dt) = Utc.timestamp_opt(timestamp, 0).single() else {
        return timestamp.to_string();
    };
    match axis {
        Axis::Year => format!("{}", dt.year()),
        Axis::Month => format!("{:04}-{:02}", dt.year(), dt.month()),
        Axis::Day => format!("{:04}-{:02}-{:02}", dt.year(), dt.month(), dt.day()),
        Axis::Match => (axis_index + 1).to_string(),
    }
}

fn bucket_timestamp(match_date: &str, axis: Axis) -> Option<i64> {
    let dt = parse_date_utc(match_date).ok()?;
    Some(match axis {
        Axis::Match => date_to_unix_timestamp(dt),
        Axis::Day => get_date_timestamp_at_midnight(dt),
        Axis::Month => date_to_unix_timestamp(get_date_first_day(dt)),
        Axis::Year => date_to_unix_timestamp(get_date_first_month(dt)),
    })
}

fn compute_values_average(a: f64, b: f64) -> f64 {
    round_number((a + b) / 2.0, Some(1))
}

/// Exact port of `buildAveragePlayerChartData` in `build-average-player-chart-data.ts`.
///
/// Computes the cumulative pairwise average rounded to 1 decimal place per timestamp bucket,
/// ordered by numeric timestamp key (mirroring JS object enumeration order for integer keys).
pub fn build_average_player_chart_data(
    field: PlayerChartDataField,
    charts_data: &[PlayerChartsData],
    axis: Axis,
) -> Vec<(String, f64)> {
    let mut value_per_timestamp: BTreeMap<i64, f64> = BTreeMap::new();
    let mut previous_timestamp: Option<i64> = None;

    for chart_data in charts_data {
        let Some(timestamp) = bucket_timestamp(&chart_data.match_date, axis) else {
            continue;
        };
        let value = chart_data.field_value(field);

        if value_per_timestamp.is_empty() || axis == Axis::Match {
            value_per_timestamp.insert(timestamp, round_number(value, Some(1)));
            previous_timestamp = Some(timestamp);
            continue;
        }

        let prev_ts = previous_timestamp.unwrap_or(timestamp);
        let base_value = if prev_ts == timestamp {
            value_per_timestamp.get(&timestamp).copied().unwrap_or(value)
        } else {
            value_per_timestamp.get(&prev_ts).copied().unwrap_or(value)
        };
        value_per_timestamp.insert(timestamp, compute_values_average(base_value, value));
        previous_timestamp = Some(timestamp);
    }

    value_per_timestamp
        .into_iter()
        .map(|(ts, val)| (ts.to_string(), val))
        .collect()
}

/// Builds match count per bucket matching `match-count-chart.tsx`.
pub fn build_match_count_chart_data(
    charts_data: &[PlayerChartsData],
    axis: Axis,
) -> Vec<(String, f64)> {
    let mut counts: BTreeMap<i64, u32> = BTreeMap::new();
    for chart_data in charts_data {
        let Some(timestamp) = bucket_timestamp(&chart_data.match_date, axis) else {
            continue;
        };
        *counts.entry(timestamp).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .map(|(ts, count)| (ts.to_string(), count as f64))
        .collect()
}

/// Theme colors for player charts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartColors {
    pub title_text_color: String,
    pub tooltip_background_color: String,
    pub tooltip_border_color: String,
    pub tooltip_text_color: String,
    pub axis_color: String,
    pub split_line_color: String,
    pub label_text_color: String,
    pub mark_line_color: String,
}

impl Default for ChartColors {
    fn default() -> Self {
        Self {
            title_text_color: "#111827".to_string(),
            tooltip_background_color: "#ffffff".to_string(),
            tooltip_border_color: "#d1d5db".to_string(),
            tooltip_text_color: "#111827".to_string(),
            axis_color: "#6b7280".to_string(),
            split_line_color: "#e5e7eb".to_string(),
            label_text_color: "#111827".to_string(),
            mark_line_color: "#9ca3af".to_string(),
        }
    }
}

/// Line chart descriptor matching `usePlayerChartOptions`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerLineChartOption {
    pub axis: Axis,
    pub x_axis_title: &'static str,
    pub title: &'static str,
    pub series_name: &'static str,
    pub color: &'static str,
    pub zoom_enabled: bool,
    pub grid_left: u32,
    pub grid_right: u32,
    pub min_value: f64,
    pub max_value: f64,
    pub mark_line_y: f64,
    pub data: Vec<(String, f64)>,
    pub colors: ChartColors,
}

pub fn build_player_chart_options(
    axis: Axis,
    title: &'static str,
    name: &'static str,
    min_value: f64,
    max_value: f64,
    y_line_parallel_to_x_axis_value: f64,
    data: Vec<(String, f64)>,
    colors: ChartColors,
) -> PlayerLineChartOption {
    PlayerLineChartOption {
        axis,
        x_axis_title: axis.title(),
        title,
        series_name: name,
        color: "#6767ec",
        zoom_enabled: true,
        grid_left: 40,
        grid_right: 40,
        min_value,
        max_value,
        mark_line_y: y_line_parallel_to_x_axis_value,
        data,
        colors,
    }
}

fn min_max(data: &[(String, f64)]) -> (f64, f64) {
    let first = data.first().map(|(_, v)| *v).unwrap_or(0.0);
    let mut min_v = first;
    let mut max_v = first;
    for (_, value) in data {
        if *value > max_v {
            max_v = *value;
        }
        if *value < min_v {
            min_v = *value;
        }
    }
    (min_v, max_v)
}

pub fn build_adr_chart(charts_data: &[PlayerChartsData], axis: Axis, colors: ChartColors) -> PlayerLineChartOption {
    let data = build_average_player_chart_data(
        PlayerChartDataField::AverageDamagePerRound,
        charts_data,
        axis,
    );
    let (min_v, max_v) = min_max(&data);
    build_player_chart_options(
        axis,
        "Damage Per Round over time",
        "ADR",
        round_number(min_v - 5.0, None).max(0.0),
        round_number(max_v + 5.0, None),
        (max_v + min_v) / 2.0,
        data,
        colors,
    )
}

pub fn build_headshot_percentage_chart(
    charts_data: &[PlayerChartsData],
    axis: Axis,
    colors: ChartColors,
) -> PlayerLineChartOption {
    let data = build_average_player_chart_data(
        PlayerChartDataField::HeadshotPercentage,
        charts_data,
        axis,
    );
    let (min_v, max_v) = min_max(&data);
    build_player_chart_options(
        axis,
        "Headshot percentage over time",
        "HS%",
        round_number(min_v - 1.0, None).max(0.0),
        round_number(max_v + 1.0, None),
        (max_v + min_v) / 2.0,
        data,
        colors,
    )
}

pub fn build_kill_death_ratio_chart(
    charts_data: &[PlayerChartsData],
    axis: Axis,
    colors: ChartColors,
) -> PlayerLineChartOption {
    let data =
        build_average_player_chart_data(PlayerChartDataField::KillDeathRatio, charts_data, axis);
    let (min_v, max_v) = min_max(&data);
    build_player_chart_options(
        axis,
        "Kill/death over time",
        "K/D",
        round_number(min_v - 0.1, Some(1)).max(0.0),
        round_number(max_v + 0.1, Some(1)),
        (max_v + min_v) / 2.0,
        data,
        colors,
    )
}

pub fn build_clutch_won_percentage_chart(
    charts_data: &[PlayerChartsData],
    axis: Axis,
    colors: ChartColors,
) -> PlayerLineChartOption {
    let data = build_average_player_chart_data(
        PlayerChartDataField::ClutchWonPercentage,
        charts_data,
        axis,
    );
    let (min_v, max_v) = min_max(&data);
    build_player_chart_options(
        axis,
        "Clutch won over time",
        "Won %",
        0.0,
        100.0,
        (max_v + min_v) / 2.0,
        data,
        colors,
    )
}

pub fn build_match_count_chart(
    charts_data: &[PlayerChartsData],
    axis: Axis,
    colors: ChartColors,
) -> PlayerLineChartOption {
    let data = build_match_count_chart_data(charts_data, axis);
    let (min_v, max_v) = min_max(&data);
    build_player_chart_options(
        axis,
        "Number of matches played over time",
        "Match",
        (min_v - 0.5).max(0.0),
        max_v + 0.5,
        (max_v + min_v) / 2.0,
        data,
        colors,
    )
}

/// Pie chart slice for `CompetitiveRankRepartitionChart`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompetitiveRankSlice {
    pub name: String,
    pub value: u32,
    pub rank: CompetitiveRank,
    pub color: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompetitiveRankRepartitionChartOption {
    pub title: &'static str,
    pub slices: Vec<CompetitiveRankSlice>,
    pub colors: ChartColors,
}

pub fn competitive_rank_color(rank: CompetitiveRank) -> &'static str {
    match rank {
        CompetitiveRank::Unknown => "#c7c7c7",
        CompetitiveRank::SilverI => "#F472B6",
        CompetitiveRank::SilverII => "#EC4899",
        CompetitiveRank::SilverIII => "#DB2777",
        CompetitiveRank::SilverIV => "#BE185D",
        CompetitiveRank::SilverElite => "#9D174D",
        CompetitiveRank::SilverEliteMaster => "#831843",
        CompetitiveRank::GoldNovaI => "#7C3AED",
        CompetitiveRank::GoldNovaII => "#6D28D9",
        CompetitiveRank::GoldNovaIII => "#5B21B6",
        CompetitiveRank::GoldNovaMaster => "#4C1D95",
        CompetitiveRank::MasterGuardianI => "#4338CA",
        CompetitiveRank::MasterGuardianII => "#3730A3",
        CompetitiveRank::MasterGuardianElite => "#312E81",
        CompetitiveRank::DistinguishedMasterGuardian => "#F59E0B",
        CompetitiveRank::LegendaryEagle => "#D97706",
        CompetitiveRank::LegendaryEagleMaster => "#B45309",
        CompetitiveRank::SupremeMasterFirstClass => "#92400E",
        CompetitiveRank::GlobalElite => "#78350F",
    }
}

pub fn build_competitive_rank_repartition_chart(
    enemy_count_per_rank: &BTreeMap<u32, u32>,
    colors: ChartColors,
) -> CompetitiveRankRepartitionChartOption {
    let mut slices = Vec::new();
    for (&rank_num, &enemy_count) in enemy_count_per_rank {
        if enemy_count == 0 || rank_num > CompetitiveRank::GlobalElite.as_u32() {
            continue;
        }
        if let Some(rank) = CompetitiveRank::from_u32(rank_num) {
            slices.push(CompetitiveRankSlice {
                name: format!("rank-{rank_num}"),
                value: enemy_count,
                rank,
                color: competitive_rank_color(rank),
            });
        }
    }
    slices.sort_by_key(|s| s.value);
    CompetitiveRankRepartitionChartOption {
        title: "Players competitive rank repartition",
        slices,
        colors,
    }
}

/// Pie chart slice for `PremierRankRepartitionChart`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PremierRankSlice {
    pub name: String,
    pub value: u32,
    pub tier: u32,
    pub css_var: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PremierRankRepartitionChartOption {
    pub title: &'static str,
    pub slices: Vec<PremierRankSlice>,
    pub colors: ChartColors,
}

pub fn build_premier_rank_repartition_chart(
    enemy_count_per_rank: &BTreeMap<u32, u32>,
    colors: ChartColors,
) -> PremierRankRepartitionChartOption {
    let mut counts_per_tier: BTreeMap<u32, u32> = BTreeMap::new();
    for (&rank_num, &enemy_count) in enemy_count_per_rank {
        if enemy_count == 0 || rank_num <= CompetitiveRank::GlobalElite.as_u32() {
            continue;
        }
        let tier = get_premier_rank_tier(rank_num);
        *counts_per_tier.entry(tier).or_insert(0) += enemy_count;
    }

    let mut slices: Vec<PremierRankSlice> = counts_per_tier
        .into_iter()
        .map(|(tier, value)| {
            let css_var = if tier == CompetitiveRank::Unknown.as_u32() {
                "--cs-rating-tier-unknown".to_string()
            } else {
                format!("--cs-rating-tier-{tier}")
            };
            PremierRankSlice {
                name: format!("tier-{tier}"),
                value,
                tier,
                css_var,
            }
        })
        .collect();
    slices.sort_by_key(|s| s.value);
    PremierRankRepartitionChartOption {
        title: "Players Premier rank repartition",
        slices,
        colors,
    }
}

/// Combined state & view descriptor matching `PlayerCharts`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerChartsView {
    pub selected_axis: Axis,
    pub axis_options: Vec<AxisSelectOption>,
    pub match_count: PlayerLineChartOption,
    pub headshot_percentage: PlayerLineChartOption,
    pub kill_death_ratio: PlayerLineChartOption,
    pub average_damage_per_round: PlayerLineChartOption,
    pub clutch_won_percentage: PlayerLineChartOption,
    pub competitive_rank_repartition: CompetitiveRankRepartitionChartOption,
    pub premier_rank_repartition: PremierRankRepartitionChartOption,
}

pub fn build_player_charts_view(
    selected_axis: Axis,
    charts_data: &[PlayerChartsData],
    enemy_count_per_rank: &BTreeMap<u32, u32>,
    colors: ChartColors,
) -> PlayerChartsView {
    PlayerChartsView {
        selected_axis,
        axis_options: x_axis_options().to_vec(),
        match_count: build_match_count_chart(charts_data, selected_axis, colors.clone()),
        headshot_percentage: build_headshot_percentage_chart(
            charts_data,
            selected_axis,
            colors.clone(),
        ),
        kill_death_ratio: build_kill_death_ratio_chart(
            charts_data,
            selected_axis,
            colors.clone(),
        ),
        average_damage_per_round: build_adr_chart(charts_data, selected_axis, colors.clone()),
        clutch_won_percentage: build_clutch_won_percentage_chart(
            charts_data,
            selected_axis,
            colors.clone(),
        ),
        competitive_rank_repartition: build_competitive_rank_repartition_chart(
            enemy_count_per_rank,
            colors.clone(),
        ),
        premier_rank_repartition: build_premier_rank_repartition_chart(
            enemy_count_per_rank,
            colors,
        ),
    }
}
