// Ported from: rust-candidate/ported/player-overview.tsx
// Ported from: rust-candidate/ported/team-overview.tsx
// Ported from: rust-candidate/ported/player-charts.tsx
// Ported from: rust-candidate/ported/use-player-chart-options.ts
// Ported from: rust-candidate/ported/player-tabs.tsx
// Ported from: rust-candidate/ported/player-action-bar.tsx
// Ported from: rust-candidate/ported/player-context-menu.tsx
// Ported from: rust-candidate/ported/player-filter-dropdown.tsx
// Ported from: rust-candidate/ported/team-filter-dropdown.tsx
// Ported from: rust-candidate/ported/players-filter-dropdown.tsx
// Ported from: rust-candidate/ported/players-table-status-bar.tsx
// Ported from: rust-candidate/ported/use-players-columns.ts
// Ported from: rust-candidate/ported/player-matches-table.tsx
// Ported from: rust-candidate/ported/team-matches-table.tsx

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::theme::{ChartColors, ThemeMode};

// ---------------------------------------------------------------------------
// Player & Team Overview Models (`player-overview.tsx`, `team-overview.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MultiKillBucket {
    pub label: &'static str,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpeningDuelsSummary {
    pub success_percentage: f64,
    pub best_weapon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOverviewInput {
    pub steam_id: String,
    pub name: String,
    pub match_count: usize,
    pub won_match_count: usize,
    pub lost_match_count: usize,
    pub tied_match_count: usize,
    pub kill_death_ratio: f64,
    pub kill_count: usize,
    pub death_count: usize,
    pub assist_count: usize,
    pub kast: f64,
    pub hltv_rating_2: f64,
    pub headshot_count: usize,
    pub headshot_percentage: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_damage_per_round: f64,
    pub round_count: usize,
    pub round_count_as_ct: usize,
    pub round_count_as_t: usize,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub one_kill_count: usize,
    pub two_kill_count: usize,
    pub three_kill_count: usize,
    pub four_kill_count: usize,
    pub five_kill_count: usize,
    pub opening_duels_stats: OpeningDuelsSummary,
    pub bomb_planted_count: usize,
    pub bomb_defused_count: usize,
    pub clutch_count: usize,
    pub last_match_checksums: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerOverviewModel {
    pub win_ratio_pct: u8,
    pub kd_display: String,
    pub adr_display: String,
    pub show_rating_2: bool,
    pub show_kast: bool,
    pub avg_time_to_damage_ms: Option<i64>,
    pub avg_time_to_kill_ms: Option<i64>,
    pub multi_kills: [MultiKillBucket; 5],
    pub show_clutches: bool,
    pub has_best_opening_weapon: bool,
}

pub fn format_rate(value: f64) -> String {
    if value.is_finite() {
        format!("{value}")
    } else {
        "—".to_string()
    }
}

pub fn build_player_overview_model(input: &PlayerOverviewInput) -> PlayerOverviewModel {
    let win_ratio_pct = if input.match_count > 0 {
        (((input.won_match_count as f64) / (input.match_count as f64)) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8
    } else {
        0
    };
    let has_best_opening_weapon = input
        .opening_duels_stats
        .best_weapon
        .as_deref()
        .is_some_and(|w| !w.is_empty() && !w.eq_ignore_ascii_case("unknown"));

    PlayerOverviewModel {
        win_ratio_pct,
        kd_display: format_rate(input.kill_death_ratio),
        adr_display: format_rate(input.average_damage_per_round),
        show_rating_2: input.hltv_rating_2 > 0.0,
        show_kast: input.kast > 0.0,
        avg_time_to_damage_ms: input.average_time_to_damage.map(|v| v.round() as i64),
        avg_time_to_kill_ms: input.average_time_to_kill.map(|v| v.round() as i64),
        multi_kills: [
            MultiKillBucket { label: "5K", count: input.five_kill_count },
            MultiKillBucket { label: "4K", count: input.four_kill_count },
            MultiKillBucket { label: "3K", count: input.three_kill_count },
            MultiKillBucket { label: "2K", count: input.two_kill_count },
            MultiKillBucket { label: "1K", count: input.one_kill_count },
        ],
        show_clutches: input.clutch_count > 0,
        has_best_opening_weapon,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TeamOverviewInput {
    pub name: String,
    pub match_count: usize,
    pub won_match_count: usize,
    pub lost_match_count: usize,
    pub tied_match_count: usize,
    pub kill_death_ratio: f64,
    pub kill_count: usize,
    pub death_count: usize,
    pub assist_count: usize,
    pub kast: f64,
    pub hltv_rating_2: f64,
    pub headshot_count: usize,
    pub headshot_percentage: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_damage_per_round: f64,
    pub round_count: usize,
    pub round_count_as_ct: usize,
    pub round_count_as_t: usize,
    pub one_kill_count: usize,
    pub two_kill_count: usize,
    pub three_kill_count: usize,
    pub four_kill_count: usize,
    pub five_kill_count: usize,
    pub bomb_planted_count: usize,
    pub bomb_defused_count: usize,
    pub clutch_count: usize,
    pub last_match_checksums: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TeamOverviewModel {
    pub win_ratio_pct: u8,
    pub kd_display: String,
    pub adr_display: String,
    pub show_rating_2: bool,
    pub show_kast: bool,
    pub multi_kills: [MultiKillBucket; 5],
    pub show_clutches: bool,
}

pub fn build_team_overview_model(input: &TeamOverviewInput) -> TeamOverviewModel {
    let win_ratio_pct = if input.match_count > 0 {
        (((input.won_match_count as f64) / (input.match_count as f64)) * 100.0)
            .round()
            .clamp(0.0, 100.0) as u8
    } else {
        0
    };
    TeamOverviewModel {
        win_ratio_pct,
        kd_display: format_rate(input.kill_death_ratio),
        adr_display: format_rate(input.average_damage_per_round),
        show_rating_2: input.hltv_rating_2 > 0.0,
        show_kast: input.kast > 0.0,
        multi_kills: [
            MultiKillBucket { label: "5K", count: input.five_kill_count },
            MultiKillBucket { label: "4K", count: input.four_kill_count },
            MultiKillBucket { label: "3K", count: input.three_kill_count },
            MultiKillBucket { label: "2K", count: input.two_kill_count },
            MultiKillBucket { label: "1K", count: input.one_kill_count },
        ],
        show_clutches: input.clutch_count > 0,
    }
}

// ---------------------------------------------------------------------------
// Player Charts & ECharts Options (`player-charts.tsx`, `use-player-chart-options.ts`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ChartAxis {
    #[default]
    Day,
    Month,
    Year,
    Match,
}

impl ChartAxis {
    pub fn title(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Month => "Month",
            Self::Year => "Year",
            Self::Match => "Match",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayerChartKind {
    MatchCount,
    HeadshotPercentage,
    KillDeathRatio,
    AverageDamagePerRound,
    ClutchWonPercentage,
}

/// Offline-only Player Graphs (all 5 local SQLite charts; omits online Competitive/Premier rank charts).
pub const OFFLINE_PLAYER_CHARTS: &[PlayerChartKind] = &[
    PlayerChartKind::MatchCount,
    PlayerChartKind::HeadshotPercentage,
    PlayerChartKind::KillDeathRatio,
    PlayerChartKind::AverageDamagePerRound,
    PlayerChartKind::ClutchWonPercentage,
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerChartInput {
    pub axis: ChartAxis,
    pub title: String,
    pub min_value: f64,
    pub max_value: f64,
    pub data: Vec<(String, f64)>,
    pub name: String,
    pub y_line_parallel_to_x_axis_value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerChartOptions {
    pub animation_duration: u32,
    pub zoom_enabled: bool,
    pub grid_left: u16,
    pub grid_right: u16,
    pub series_color: String,
    pub title_text: String,
    pub title_color: String,
    pub x_axis_name: &'static str,
    pub y_axis_name: String,
    pub y_min: f64,
    pub y_max: f64,
    pub line_width: f32,
    pub symbol_size: [u16; 2],
    pub mark_line_y: f64,
    pub colors: ChartColors,
    pub formatted_labels: Vec<String>,
    pub values: Vec<f64>,
}

pub fn format_time_axis_label(axis: ChartAxis, timestamp_secs: i64, axis_index: usize) -> String {
    if axis == ChartAxis::Match {
        return (axis_index + 1).to_string();
    }
    let dt = DateTime::<Utc>::from_timestamp(timestamp_secs, 0).unwrap_or_default();
    match axis {
        ChartAxis::Year => dt.format("%Y").to_string(),
        ChartAxis::Month => dt.format("%Y-%m").to_string(),
        ChartAxis::Day => dt.format("%Y-%m-%d").to_string(),
        ChartAxis::Match => unreachable!(),
    }
}

pub fn build_player_chart_options(input: &PlayerChartInput, theme: ThemeMode) -> PlayerChartOptions {
    let colors = ChartColors::for_theme(theme);
    let series_color = if colors.accent_color.is_empty() {
        "#F97316".to_string()
    } else {
        colors.accent_color.clone()
    };
    let formatted_labels = input
        .data
        .iter()
        .enumerate()
        .map(|(idx, (ts, _))| {
            let parsed = ts.parse::<i64>().unwrap_or(0);
            format_time_axis_label(input.axis, parsed, idx)
        })
        .collect();
    let values = input.data.iter().map(|(_, v)| *v).collect();

    PlayerChartOptions {
        animation_duration: 200,
        zoom_enabled: true,
        grid_left: 40,
        grid_right: 40,
        series_color,
        title_text: input.title.clone(),
        title_color: colors.title_text_color.clone(),
        x_axis_name: input.axis.title(),
        y_axis_name: input.name.clone(),
        y_min: input.min_value,
        y_max: input.max_value,
        line_width: 2.5,
        symbol_size: [7, 7],
        mark_line_y: input.y_line_parallel_to_x_axis_value,
        colors,
        formatted_labels,
        values,
    }
}

// ---------------------------------------------------------------------------
// Player Tabs, Action Bar, Context Menu, Filters, Columns, Status Bar
// (`player-tabs.tsx`, `player-action-bar.tsx`, `player-context-menu.tsx`,
//  `player-filter-dropdown.tsx`, `team-filter-dropdown.tsx`,
//  `players-filter-dropdown.tsx`, `players-table-status-bar.tsx`,
//  `use-players-columns.ts`, `player-matches-table.tsx`, `team-matches-table.tsx`)
// ---------------------------------------------------------------------------

pub const PLAYER_TABS: &[(&str, &str)] = &[
    ("", "Overview"),
    ("charts", "Graphs"),
    ("maps", "Maps"),
    ("heatmap", "Heatmap"),
    ("matches", "Matches"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerActionBarModel {
    pub steam_id: Option<String>,
    pub name: Option<String>,
    pub has_active_filter: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerContextAction {
    NavigateToPlayer { steam_id: String },
    EditComment { steam_id: String },
    CopySteamIds { steam_ids: Vec<String> },
    OpenSteamProfiles { steam_ids: Vec<String> },
    PinPlayer { steam_id: String },
}

pub fn build_player_context_menu(selected_steam_ids: &[String]) -> Vec<PlayerContextAction> {
    let Some(last) = selected_steam_ids.last().cloned() else {
        return Vec::new();
    };
    let is_multiple = selected_steam_ids.len() > 1;
    let mut items = vec![PlayerContextAction::NavigateToPlayer {
        steam_id: last.clone(),
    }];
    if !is_multiple {
        items.push(PlayerContextAction::EditComment {
            steam_id: last.clone(),
        });
    }
    items.push(PlayerContextAction::CopySteamIds {
        steam_ids: selected_steam_ids.to_vec(),
    });
    items.push(PlayerContextAction::OpenSteamProfiles {
        steam_ids: selected_steam_ids.to_vec(),
    });
    items.push(PlayerContextAction::PinPlayer { steam_id: last });
    items
}

/// Shared offline profile filter for Player (`player-filter-dropdown.tsx`) and Team (`team-filter-dropdown.tsx`).
/// Removes empty TagsFilter and online-only RankingSelect.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileFilterState {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<String>,
    pub games: Vec<String>,
    pub game_modes: Vec<String>,
    pub max_rounds: Vec<u32>,
    pub demo_types: Vec<String>,
}

impl ProfileFilterState {
    pub fn has_active_filter(&self) -> bool {
        self.start_date.is_some()
            || self.end_date.is_some()
            || !self.demo_sources.is_empty()
            || !self.games.is_empty()
            || !self.game_modes.is_empty()
            || !self.max_rounds.is_empty()
            || !self.demo_types.is_empty()
    }
}

/// Offline Players directory filter (`players-filter-dropdown.tsx`): Date Period only.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersDirectoryFilterState {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

impl PlayersDirectoryFilterState {
    pub fn has_active_filter(&self) -> bool {
        self.start_date.is_some() || self.end_date.is_some()
    }
}

/// Offline Players status bar (`players-table-status-bar.tsx`): omits VAC/Game/Community bans.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayersTableStatusBarModel {
    pub total_player_count: usize,
    pub selected_player_count: usize,
}

/// Columns stripped from Players directory table in offline DemoStrike (`use-players-columns.ts`).
pub const OFFLINE_REMOVED_PLAYER_COLUMN_IDS: &[&str] = &[
    "tags",
    "rank",
    "bans",
    "last-ban-date",
];

pub fn filter_offline_player_columns<T: AsRef<str>>(column_ids: &[T]) -> Vec<String> {
    column_ids
        .iter()
        .map(|c| c.as_ref().to_string())
        .filter(|id| !OFFLINE_REMOVED_PLAYER_COLUMN_IDS.contains(&id.as_str()))
        .collect()
}

/// Offline context menu shared by `player-matches-table.tsx` and `team-matches-table.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchRowReference {
    pub checksum: String,
    pub demo_file_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfflineMatchContextAction {
    OpenMatch { checksum: String, sibling_checksums: Vec<String> },
    RevealDemoInExplorer { demo_file_path: String },
    CopyChecksums { text: String },
    CopyDemoPaths { text: String },
}

pub fn build_offline_match_context_menu(
    selected: &[MatchRowReference],
    sibling_checksums: &[String],
) -> Vec<OfflineMatchContextAction> {
    let Some(primary) = selected.first() else {
        return Vec::new();
    };
    let mut actions = vec![OfflineMatchContextAction::OpenMatch {
        checksum: primary.checksum.clone(),
        sibling_checksums: sibling_checksums.to_vec(),
    }];
    if let Some(ref path) = primary.demo_file_path
        && !path.is_empty()
    {
        actions.push(OfflineMatchContextAction::RevealDemoInExplorer {
            demo_file_path: path.clone(),
        });
    }
    let checksums_text = selected
        .iter()
        .map(|m| m.checksum.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    actions.push(OfflineMatchContextAction::CopyChecksums {
        text: checksums_text,
    });
    if primary
        .demo_file_path
        .as_deref()
        .is_some_and(|p| !p.is_empty())
    {
        let paths_text = selected
            .iter()
            .filter_map(|m| m.demo_file_path.as_deref())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        actions.push(OfflineMatchContextAction::CopyDemoPaths { text: paths_text });
    }
    actions
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MatchesTableFocus {
    Player { steam_id: String },
    Team { team_name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileMatchesTableState {
    pub focus: MatchesTableFocus,
    pub selected_checksums: Vec<String>,
    pub persist_state_key: &'static str,
}

impl ProfileMatchesTableState {
    pub fn for_player(steam_id: impl Into<String>) -> Self {
        Self {
            focus: MatchesTableFocus::Player {
                steam_id: steam_id.into(),
            },
            selected_checksums: Vec::new(),
            persist_state_key: "matches",
        }
    }

    pub fn for_team(team_name: impl Into<String>) -> Self {
        Self {
            focus: MatchesTableFocus::Team {
                team_name: team_name.into(),
            },
            selected_checksums: Vec::new(),
            persist_state_key: "matches",
        }
    }
}
