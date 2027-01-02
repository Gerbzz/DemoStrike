// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/economy.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/match-teams-economy-types-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-economy-advantage-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-economy-breakdown/get-economy-type-color.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-economy-breakdown/team-economy-breakdown-chart.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-economy-breakdown/team-economy-cards.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-economy-breakdown/use-translate-economy-type.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/economy/team-equipment-values-chart.tsx

//! Economy tab chart series builders, breakdown cards, and economy type helpers.

use serde::{Deserialize, Serialize};

use super::types::{
    ChartColors, EconomyType, MatchData, RoundEndReason, TeamEconomyStats, format_money_usd,
    get_team_color, round_number_percentage,
};

// ---------------------------------------------------------------------------
// team-economy-breakdown/get-economy-type-color.ts
// ---------------------------------------------------------------------------

pub const fn get_economy_type_color(economy_type: EconomyType) -> &'static str {
    match economy_type {
        EconomyType::Eco => "#9256d9",
        EconomyType::Pistol => "#4646c6",
        EconomyType::Semi => "#1b959a",
        EconomyType::ForceBuy => "#78350f",
        EconomyType::Full => "#14532d",
    }
}

// ---------------------------------------------------------------------------
// team-economy-breakdown/use-translate-economy-type.ts
// ---------------------------------------------------------------------------

pub const fn translate_economy_type(economy_type: EconomyType) -> &'static str {
    match economy_type {
        EconomyType::Pistol => "Pistol",
        EconomyType::Eco => "Eco",
        EconomyType::Semi => "Semi buy",
        EconomyType::ForceBuy => "Force buy",
        EconomyType::Full => "Full buy",
    }
}

// ---------------------------------------------------------------------------
// match-teams-economy-types-chart.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTeamsEconomyTypesChartProps {
    pub economy_stats: Vec<TeamEconomyStats>,
}

pub fn build_match_teams_economy_types_chart(
    match_data: &MatchData,
) -> MatchTeamsEconomyTypesChartProps {
    MatchTeamsEconomyTypesChartProps {
        economy_stats: match_data.teams_economy_stats.clone(),
    }
}

// ---------------------------------------------------------------------------
// team-economy-advantage-chart.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyBarSeries {
    pub name: String,
    pub series_type: String,
    pub stack: String,
    pub data: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyAdvantageChartOption {
    pub title: String,
    pub colors: Vec<String>,
    pub legend_names: Vec<String>,
    pub rounds_number: Vec<i32>,
    pub winners: Vec<String>,
    pub team_a_series: EconomyBarSeries,
    pub team_b_series: EconomyBarSeries,
    pub y_axis_name: String,
}

pub fn format_economy_advantage_y_label(value: i64) -> String {
    if value == 0 {
        "0".to_string()
    } else {
        format!("+{}", value.abs())
    }
}

pub fn format_economy_advantage_tooltip(
    team_name: &str,
    team_a_name: &str,
    team_b_name: &str,
    value: i64,
) -> String {
    let opposite_team = if team_name == team_b_name {
        team_a_name
    } else {
        team_b_name
    };
    let money = format_money_usd(value.abs());
    format!("{team_name} has +{money} more than {opposite_team}")
}

pub fn build_team_economy_advantage_chart(
    match_data: &MatchData,
    colors: &ChartColors,
) -> TeamEconomyAdvantageChartOption {
    let rounds_number: Vec<i32> = match_data.rounds.iter().map(|r| r.number).collect();
    let winners: Vec<String> = match_data
        .rounds
        .iter()
        .map(|r| r.winner_team_name.clone())
        .collect();
    let team_a_data: Vec<i64> = match_data
        .rounds
        .iter()
        .map(|r| {
            if r.team_a_start_money >= r.team_b_start_money {
                r.team_a_start_money - r.team_b_start_money
            } else {
                0
            }
        })
        .collect();
    let team_b_data: Vec<i64> = match_data
        .rounds
        .iter()
        .map(|r| {
            if r.team_b_start_money >= r.team_a_start_money {
                r.team_a_start_money - r.team_b_start_money
            } else {
                0
            }
        })
        .collect();

    TeamEconomyAdvantageChartOption {
        title: "Advantage".to_string(),
        colors: vec![colors.team_a.clone(), colors.team_b.clone()],
        legend_names: vec![match_data.team_a.name.clone(), match_data.team_b.name.clone()],
        rounds_number,
        winners,
        team_a_series: EconomyBarSeries {
            name: match_data.team_a.name.clone(),
            series_type: "bar".to_string(),
            stack: "two".to_string(),
            data: team_a_data,
        },
        team_b_series: EconomyBarSeries {
            name: match_data.team_b.name.clone(),
            series_type: "bar".to_string(),
            stack: "two".to_string(),
            data: team_b_data,
        },
        y_axis_name: "$".to_string(),
    }
}

// ---------------------------------------------------------------------------
// team-equipment-values-chart.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyLineSeries {
    pub name: String,
    pub series_type: String,
    pub stack: String,
    pub data: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEquipmentValuesChartOption {
    pub title: String,
    pub colors: Vec<String>,
    pub legend_names: Vec<String>,
    pub rounds_number: Vec<i32>,
    pub rounds_winner_name: Vec<String>,
    pub team_a_series: EconomyLineSeries,
    pub team_b_series: EconomyLineSeries,
    pub y_axis_name: String,
}

pub fn build_team_equipment_values_chart(
    match_data: &MatchData,
    colors: &ChartColors,
) -> TeamEquipmentValuesChartOption {
    let rounds_number = match_data.rounds.iter().map(|r| r.number).collect();
    let rounds_winner_name = match_data
        .rounds
        .iter()
        .map(|r| r.winner_team_name.clone())
        .collect();
    let team_a_start_moneys = match_data
        .rounds
        .iter()
        .map(|r| r.team_a_start_money)
        .collect();
    let team_b_start_moneys = match_data
        .rounds
        .iter()
        .map(|r| r.team_b_start_money)
        .collect();

    TeamEquipmentValuesChartOption {
        title: "Equipment value".to_string(),
        colors: vec![colors.team_a.clone(), colors.team_b.clone()],
        legend_names: vec![match_data.team_a.name.clone(), match_data.team_b.name.clone()],
        rounds_number,
        rounds_winner_name,
        team_a_series: EconomyLineSeries {
            name: match_data.team_a.name.clone(),
            series_type: "line".to_string(),
            stack: match_data.team_a.name.clone(),
            data: team_a_start_moneys,
        },
        team_b_series: EconomyLineSeries {
            name: match_data.team_b.name.clone(),
            series_type: "line".to_string(),
            stack: match_data.team_b.name.clone(),
            data: team_b_start_moneys,
        },
        y_axis_name: "$".to_string(),
    }
}

// ---------------------------------------------------------------------------
// team-economy-breakdown/team-economy-cards.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyStatCardItem {
    pub economy_type: EconomyType,
    pub percentage: f64,
    pub color: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamEconomyCardView {
    pub team_name: String,
    pub items: Vec<EconomyStatCardItem>,
}

fn make_stat_item(economy_type: EconomyType, count: i32, round_count: usize) -> EconomyStatCardItem {
    let ratio = if round_count > 0 {
        f64::from(count) / round_count as f64
    } else {
        0.0
    };
    EconomyStatCardItem {
        economy_type,
        percentage: round_number_percentage(ratio, None),
        color: get_economy_type_color(economy_type).to_string(),
        label: translate_economy_type(economy_type).to_string(),
    }
}

pub fn build_team_economy_card(
    economy_stats: &TeamEconomyStats,
    round_count: usize,
) -> TeamEconomyCardView {
    TeamEconomyCardView {
        team_name: economy_stats.team_name.clone(),
        items: vec![
            make_stat_item(EconomyType::Pistol, economy_stats.pistol_count, round_count),
            make_stat_item(EconomyType::Eco, economy_stats.eco_count, round_count),
            make_stat_item(EconomyType::Semi, economy_stats.semi_count, round_count),
            make_stat_item(
                EconomyType::ForceBuy,
                economy_stats.force_buy_count,
                round_count,
            ),
            make_stat_item(EconomyType::Full, economy_stats.full_count, round_count),
        ],
    }
}

pub fn build_team_economy_cards(
    match_data: &MatchData,
) -> Option<(TeamEconomyCardView, TeamEconomyCardView)> {
    let stats_a = match_data
        .teams_economy_stats
        .iter()
        .find(|s| s.team_name == match_data.team_a.name)?;
    let stats_b = match_data
        .teams_economy_stats
        .iter()
        .find(|s| s.team_name == match_data.team_b.name)?;
    let round_count = match_data.rounds.len();
    Some((
        build_team_economy_card(stats_a, round_count),
        build_team_economy_card(stats_b, round_count),
    ))
}

// ---------------------------------------------------------------------------
// team-economy-breakdown/team-economy-breakdown-chart.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyChartDatum {
    pub value: i64,
    pub economy_type: EconomyType,
    pub color: String,
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RoundOutcomeIcon {
    Elimination,
    Defuser,
    Bomb,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundOutcomeMarker {
    pub round_number: i32,
    pub winner_team_name: String,
    pub is_winner_team_a: bool,
    pub icon: RoundOutcomeIcon,
    pub icon_color: String,
    pub align: String,
    pub tooltip: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsEconomyBreakdownChartView {
    pub title: String,
    pub cards: Option<(TeamEconomyCardView, TeamEconomyCardView)>,
    pub rounds_number_reversed: Vec<i32>,
    pub team_a_name: String,
    pub team_a_data_reversed: Vec<EconomyChartDatum>,
    pub team_a_x_axis_inverse: bool,
    pub team_a_y_axis_position: String,
    pub team_b_name: String,
    pub team_b_data_reversed: Vec<EconomyChartDatum>,
    pub round_outcome_markers: Vec<RoundOutcomeMarker>,
    pub chart_height_px: usize,
    pub chart_min_width_px: usize,
}

pub fn format_equipment_k_label(equipment_value: i64) -> String {
    let money = equipment_value as f64 / 1000.0;
    format!("{money}K")
}

pub fn format_breakdown_tooltip(
    team_name: &str,
    round_number: i32,
    datum: &EconomyChartDatum,
) -> String {
    let economy_label = translate_economy_type(datum.economy_type);
    let money_value = format_money_usd(datum.value);
    format!(
        "{team_name}<br />Round: {round_number}<br />Type: {economy_label}<br />Equipment value: {money_value}"
    )
}

pub fn build_teams_economy_breakdown_chart(
    match_data: &MatchData,
) -> TeamsEconomyBreakdownChartView {
    let make_datum = |value: i64, economy_type: EconomyType| EconomyChartDatum {
        value,
        economy_type,
        color: get_economy_type_color(economy_type).to_string(),
        label: format_money_usd(value),
    };

    let rounds_number_reversed: Vec<i32> =
        match_data.rounds.iter().rev().map(|r| r.number).collect();
    let team_a_data_reversed: Vec<EconomyChartDatum> = match_data
        .rounds
        .iter()
        .rev()
        .map(|r| make_datum(r.team_a_equipment_value, r.team_a_economy_type))
        .collect();
    let team_b_data_reversed: Vec<EconomyChartDatum> = match_data
        .rounds
        .iter()
        .rev()
        .map(|r| make_datum(r.team_b_equipment_value, r.team_b_economy_type))
        .collect();

    let round_outcome_markers = match_data
        .rounds
        .iter()
        .map(|r| {
            let icon = match r.end_reason {
                RoundEndReason::BombDefused => RoundOutcomeIcon::Defuser,
                RoundEndReason::TargetBombed => RoundOutcomeIcon::Bomb,
                _ => RoundOutcomeIcon::Elimination,
            };
            let is_winner_team_a = r.winner_team_name == match_data.team_a.name;
            RoundOutcomeMarker {
                round_number: r.number,
                winner_team_name: r.winner_team_name.clone(),
                is_winner_team_a,
                icon,
                icon_color: get_team_color(r.winner_side).to_string(),
                align: if is_winner_team_a {
                    "flex-start".to_string()
                } else {
                    "flex-end".to_string()
                },
                tooltip: format!("{} won the round {}", r.winner_team_name, r.number),
            }
        })
        .collect();

    TeamsEconomyBreakdownChartView {
        title: "Breakdown".to_string(),
        cards: build_team_economy_cards(match_data),
        rounds_number_reversed,
        team_a_name: match_data.team_a.name.clone(),
        team_a_data_reversed,
        team_a_x_axis_inverse: true,
        team_a_y_axis_position: "right".to_string(),
        team_b_name: match_data.team_b.name.clone(),
        team_b_data_reversed,
        round_outcome_markers,
        chart_height_px: match_data.rounds.len() * 35,
        chart_min_width_px: 700,
    }
}

// ---------------------------------------------------------------------------
// economy.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EconomyViewModel {
    pub economy_types_chart: MatchTeamsEconomyTypesChartProps,
    pub equipment_values_chart: TeamEquipmentValuesChartOption,
    pub economy_advantage_chart: TeamEconomyAdvantageChartOption,
    pub breakdown_chart: TeamsEconomyBreakdownChartView,
}

pub fn build_economy_view(match_data: &MatchData, colors: &ChartColors) -> EconomyViewModel {
    EconomyViewModel {
        economy_types_chart: build_match_teams_economy_types_chart(match_data),
        equipment_values_chart: build_team_equipment_values_chart(match_data, colors),
        economy_advantage_chart: build_team_economy_advantage_chart(match_data, colors),
        breakdown_chart: build_teams_economy_breakdown_chart(match_data),
    }
}
