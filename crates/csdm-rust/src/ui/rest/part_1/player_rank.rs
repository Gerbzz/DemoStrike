//! Pure-Rust port of `ui/player/rank/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-competitive-rank-history.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-premier-rank-history.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/player-rank.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/rank/use-get-win-count-translation.ts

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::player_charts::ChartColors;
use super::types::{CompetitiveRank, CompetitiveRankHistory, PremierRank, PremierRankHistory};

/// Premier rank tick thresholds matching `player-premier-rank-history.tsx`.
pub const PREMIER_RANK_TICKS: [PremierRank; 7] = [0, 5_000, 10_000, 15_000, 20_000, 25_000, 30_000];

/// Exact port of `useGetWinCountTranslation`.
pub fn format_win_count(win_count: u32) -> String {
    format!("Win count: {win_count}")
}

/// Rich axis label sizing metadata matching ECharts `richConfig`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RankRichLabelStyle {
    pub height: u32,
    pub width: u32,
    pub tier_or_rank: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompetitiveRankHistoryPoint {
    pub match_date: String,
    pub rank: CompetitiveRank,
    pub old_rank: CompetitiveRank,
    pub win_count: u32,
    pub win_count_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CompetitiveRankHistoryChartOption {
    pub title: &'static str,
    pub color: &'static str,
    pub x_axis_name: &'static str,
    pub y_axis_name: &'static str,
    pub y_axis_ranks: Vec<CompetitiveRank>,
    pub rich_labels: BTreeMap<u32, RankRichLabelStyle>,
    pub data: Vec<CompetitiveRankHistoryPoint>,
    pub colors: ChartColors,
    pub min_height_px: u32,
}

pub fn build_competitive_rank_history_chart(
    history: &[CompetitiveRankHistory],
    colors: ChartColors,
) -> CompetitiveRankHistoryChartOption {
    let mut rich_labels = BTreeMap::new();
    for rank in CompetitiveRank::KNOWN {
        rich_labels.insert(
            rank.as_u32(),
            RankRichLabelStyle {
                height: 30,
                width: 70,
                tier_or_rank: rank.as_u32(),
            },
        );
    }
    let data = history
        .iter()
        .map(|entry| CompetitiveRankHistoryPoint {
            match_date: entry.match_date.clone(),
            rank: entry.rank,
            old_rank: entry.old_rank,
            win_count: entry.win_count,
            win_count_label: format_win_count(entry.win_count),
        })
        .collect();

    CompetitiveRankHistoryChartOption {
        title: "Competitive matchmaking rank history",
        color: "#5ba7fe",
        x_axis_name: "Date",
        y_axis_name: "Rank",
        y_axis_ranks: CompetitiveRank::KNOWN.to_vec(),
        rich_labels,
        data,
        colors,
        min_height_px: 800,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PremierRankHistoryPoint {
    pub match_date: String,
    pub rank: PremierRank,
    pub win_count: u32,
    pub win_count_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PremierRankHistoryChartOption {
    pub title: &'static str,
    pub color: &'static str,
    pub smooth: bool,
    pub x_axis_name: &'static str,
    pub y_axis_name: &'static str,
    pub rich_labels: BTreeMap<u32, RankRichLabelStyle>,
    pub data: Vec<PremierRankHistoryPoint>,
    pub colors: ChartColors,
    pub min_height_px: u32,
}

/// Formats a premier Y-axis label matching `player-premier-rank-history.tsx`.
pub fn format_premier_rank_axis_label(value: PremierRank) -> String {
    if PREMIER_RANK_TICKS.contains(&value) {
        format!("{{{value}| }}")
    } else {
        value.to_string()
    }
}

pub fn build_premier_rank_history_chart(
    history: &[PremierRankHistory],
    colors: ChartColors,
) -> PremierRankHistoryChartOption {
    let mut rich_labels = BTreeMap::new();
    for rank in PREMIER_RANK_TICKS {
        rich_labels.insert(
            rank,
            RankRichLabelStyle {
                height: 30,
                width: 70,
                tier_or_rank: rank,
            },
        );
    }
    let data = history
        .iter()
        .map(|entry| PremierRankHistoryPoint {
            match_date: entry.match_date.clone(),
            rank: entry.rank,
            win_count: entry.win_count,
            win_count_label: format_win_count(entry.win_count),
        })
        .collect();

    PremierRankHistoryChartOption {
        title: "Premier mode rank history",
        color: "#5ba7fe",
        smooth: true,
        x_axis_name: "Date",
        y_axis_name: "Rank",
        rich_labels,
        data,
        colors,
        min_height_px: 600,
    }
}

/// Combined view model matching `PlayerRank`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerRankView {
    pub premier_history: PremierRankHistoryChartOption,
    pub competitive_history: CompetitiveRankHistoryChartOption,
}

pub fn build_player_rank_view(
    premier_history: &[PremierRankHistory],
    competitive_history: &[CompetitiveRankHistory],
    colors: ChartColors,
) -> PlayerRankView {
    PlayerRankView {
        premier_history: build_premier_rank_history_chart(premier_history, colors.clone()),
        competitive_history: build_competitive_rank_history_chart(competitive_history, colors),
    }
}
