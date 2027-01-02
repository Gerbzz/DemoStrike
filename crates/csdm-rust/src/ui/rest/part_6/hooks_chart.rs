//! Pure-Rust ports of chart hooks (4 upstream files):
//! - `src/ui/hooks/use-chart.ts`
//! - `src/ui/hooks/use-charts-colors.ts`
//! - `src/ui/hooks/chart/use-match-result-pie.tsx`
//! - `src/ui/hooks/chart/use-team-side-pie.tsx`

use super::shared::get_css_variable_value;
use super::types::{CssVariableStore, Part6Error};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-chart.ts
/// Text style descriptor matching upstream `ChartTextStyle`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartTextStyle {
    pub width: Option<u32>,
    pub height: u32,
    pub background_image: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieDataItem {
    pub name: String,
    pub value: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieTooltipOption {
    pub trigger: String,
    pub background_color: String,
    pub border_color: String,
    pub text_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieLabelOption {
    pub color: String,
    pub font_size: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PieSeriesOption {
    pub series_type: String,
    pub percent_precision: u32,
    pub label: PieLabelOption,
    pub data: Vec<PieDataItem>,
}

/// Pure-Rust ECharts-compatible option envelope matching `ChartOption`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartOption {
    pub font_family: String,
    pub zoom_enabled: bool,
    pub zoom_lock: bool,
    pub tooltip: Option<PieTooltipOption>,
    pub series: Vec<PieSeriesOption>,
}

impl Default for ChartOption {
    fn default() -> Self {
        Self {
            font_family: "Inter var".to_string(),
            zoom_enabled: false,
            zoom_lock: true,
            tooltip: None,
            series: Vec::new(),
        }
    }
}

/// Lifecycle state machine for `useChart` (mount, option update, resize, shift zoom-lock, dispose).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartHookState {
    pub mounted: bool,
    pub disposed: bool,
    pub option: ChartOption,
    pub resize_count: usize,
}

impl ChartHookState {
    pub fn new(option: ChartOption) -> Self {
        Self {
            mounted: false,
            disposed: false,
            option,
            resize_count: 0,
        }
    }

    pub fn mount(&mut self) {
        self.mounted = true;
        self.disposed = false;
        self.option.font_family = "Inter var".to_string();
    }

    pub fn set_option(&mut self, mut option: ChartOption) {
        option.font_family = "Inter var".to_string();
        self.option = option;
    }

    pub fn handle_resize(&mut self) {
        if self.mounted && !self.disposed {
            self.resize_count += 1;
        }
    }

    /// Mirrors upstream ECharts issue #10079 workaround: unlock zoom while Shift is held.
    pub fn handle_key_down(&mut self, shift_key: bool) {
        if self.mounted && !self.disposed && self.option.zoom_enabled && shift_key {
            self.option.zoom_lock = false;
        }
    }

    pub fn handle_key_up(&mut self) {
        if self.mounted && !self.disposed && self.option.zoom_enabled {
            self.option.zoom_lock = true;
        }
    }

    pub fn dispose(&mut self) {
        self.mounted = false;
        self.disposed = true;
    }

    pub fn get_chart_instance(&self) -> Result<&ChartOption, Part6Error> {
        if !self.mounted || self.disposed {
            return Err(Part6Error::ChartInstanceNull);
        }
        Ok(&self.option)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-charts-colors.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartColors {
    pub label_text_color: String,
    pub legend_text_color: String,
    pub title_text_color: String,
    pub tooltip_background_color: String,
    pub tooltip_text_color: String,
    pub tooltip_border_color: String,
    pub series_background_color: String,
    pub axis_color: String,
    pub split_line_color: String,
    pub mark_line_color: String,
    pub red_color: String,
    pub green_color: String,
    pub team_a: String,
    pub team_b: String,
}

/// Resolves theme CSS variables for charts with upstream fixed Team A/B colors.
pub fn use_chart_colors(store: &CssVariableStore) -> ChartColors {
    let gray_800 = get_css_variable_value(store, "--gray-800");
    let gray_300 = get_css_variable_value(store, "--gray-300");
    ChartColors {
        label_text_color: gray_800.clone(),
        legend_text_color: gray_800.clone(),
        title_text_color: gray_800.clone(),
        tooltip_background_color: get_css_variable_value(store, "--gray-75"),
        tooltip_text_color: gray_800.clone(),
        tooltip_border_color: gray_300.clone(),
        series_background_color: gray_300.clone(),
        axis_color: gray_800,
        split_line_color: gray_300.clone(),
        mark_line_color: gray_300,
        red_color: get_css_variable_value(store, "--red-700"),
        green_color: get_css_variable_value(store, "--green-700"),
        team_a: "#dfbf00".to_string(),
        team_b: "#6767ec".to_string(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/chart/use-match-result-pie.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchResultKind {
    Won,
    Lost,
    Tie,
}

impl MatchResultKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Lost => "lost",
            Self::Tie => "tie",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Won => "Won",
            Self::Lost => "Lost",
            Self::Tie => "Tie",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MatchResultPieOptions {
    pub won: f64,
    pub lost: f64,
    pub tie: f64,
}

pub fn format_match_result_tooltip(result: MatchResultKind, value: f64, percent: f64) -> String {
    format!(
        "<div class=\"flex flex-col gap-y-4\"><p>{}</p><p class=\"text-center\"><span class=\"text-body-strong\">{}</span> ({}%)</p></div>",
        result.label(),
        value,
        percent
    )
}

pub fn format_match_result_label(result: MatchResultKind, percent: f64) -> String {
    format!("{}\n{}%", result.label(), percent)
}

/// Builds a match result pie chart sorted ascending by slice value (matching upstream).
pub fn use_match_result_pie(store: &CssVariableStore, options: MatchResultPieOptions) -> ChartHookState {
    let colors = use_chart_colors(store);
    let mut data = vec![
        PieDataItem {
            name: MatchResultKind::Won.as_str().to_string(),
            value: options.won,
            color: get_css_variable_value(store, "--color-green-500"),
        },
        PieDataItem {
            name: MatchResultKind::Lost.as_str().to_string(),
            value: options.lost,
            color: get_css_variable_value(store, "--color-red-500"),
        },
        PieDataItem {
            name: MatchResultKind::Tie.as_str().to_string(),
            value: options.tie,
            color: get_css_variable_value(store, "--color-orange-500"),
        },
    ];
    data.sort_by(|a, b| a.value.total_cmp(&b.value));

    let option = ChartOption {
        font_family: "Inter var".to_string(),
        zoom_enabled: false,
        zoom_lock: true,
        tooltip: Some(PieTooltipOption {
            trigger: "item".to_string(),
            background_color: colors.tooltip_background_color,
            border_color: colors.tooltip_border_color,
            text_color: colors.tooltip_text_color,
        }),
        series: vec![PieSeriesOption {
            series_type: "pie".to_string(),
            percent_precision: 0,
            label: PieLabelOption {
                color: colors.label_text_color,
                font_size: 16,
            },
            data,
        }],
    };
    ChartHookState::new(option)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/chart/use-team-side-pie.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TeamSideKey {
    Ct,
    T,
}

impl TeamSideKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ct => "ct",
            Self::T => "t",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ct => "CT",
            Self::T => "T",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamSidePieOptions {
    pub value_ct: f64,
    pub value_t: f64,
    pub tooltip_ct: String,
    pub tooltip_t: String,
}

pub fn format_team_side_tooltip(
    side: TeamSideKey,
    options: &TeamSidePieOptions,
    value: f64,
    percent: f64,
) -> String {
    let message = match side {
        TeamSideKey::Ct => &options.tooltip_ct,
        TeamSideKey::T => &options.tooltip_t,
    };
    format!(
        "<div class=\"flex flex-col gap-y-4\"><p>{message}</p><p class=\"text-center\"><span class=\"text-body-strong\">{value}</span> ({percent}%)</p></div>"
    )
}

pub fn format_team_side_label(side: TeamSideKey, percent: f64) -> String {
    format!("{}\n{}%", side.label(), percent)
}

/// Builds a CT vs T pie chart using `--color-ct` and `--color-terro`.
pub fn use_team_side_pie(store: &CssVariableStore, options: &TeamSidePieOptions) -> ChartHookState {
    let colors = use_chart_colors(store);
    let data = vec![
        PieDataItem {
            name: TeamSideKey::Ct.as_str().to_string(),
            value: options.value_ct,
            color: get_css_variable_value(store, "--color-ct"),
        },
        PieDataItem {
            name: TeamSideKey::T.as_str().to_string(),
            value: options.value_t,
            color: get_css_variable_value(store, "--color-terro"),
        },
    ];

    let option = ChartOption {
        font_family: "Inter var".to_string(),
        zoom_enabled: false,
        zoom_lock: true,
        tooltip: Some(PieTooltipOption {
            trigger: "item".to_string(),
            background_color: colors.tooltip_background_color,
            border_color: colors.tooltip_border_color,
            text_color: colors.tooltip_text_color,
        }),
        series: vec![PieSeriesOption {
            series_type: "pie".to_string(),
            percent_precision: 0,
            label: PieLabelOption {
                color: colors.label_text_color,
                font_size: 16,
            },
            data,
        }],
    };
    ChartHookState::new(option)
}
