// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/links/see-round-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/maps-stats.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/markdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/match/team-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/match/team-score.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/message.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/messages/hlae-error.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/number-badge.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/premier-rank.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/progress.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/section.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/spinner.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/team-text.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/time-to-kill.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/transitions/collapse-transition.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/unsupported-map.tsx
//! Display, link, badge, rank, transition, message, markdown, and maps-stats models.

use serde::{Deserialize, Serialize};

use super::helpers::{
    build_match_round_path, format_int_en_us, format_time_to_damage, get_premier_rank_tier,
    get_team_color, get_team_score_class_name, render_inline_markdown, round_number, safe_percent,
};
use super::types::{CompetitiveRank, MapStats, TeamNumber, UiComponentError};

// --- links/see-round-link.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeeRoundLinkProps {
    pub checksum: String,
    pub round_number: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeeRoundLinkModel {
    pub href: String,
    pub label: String,
}

pub fn build_see_round_link(props: &SeeRoundLinkProps) -> SeeRoundLinkModel {
    SeeRoundLinkModel {
        href: build_match_round_path(&props.checksum, props.round_number),
        label: "See round".to_string(),
    }
}

// --- maps-stats.tsx ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapEntryViewModel {
    pub map_name: String,
    pub match_count: u32,
    pub win_count: u32,
    pub lost_count: u32,
    pub tied_count: u32,
    pub match_win_rate: f64,
    pub round_count: u32,
    pub round_win_count: u32,
    pub round_lost_count: u32,
    pub round_win_rate: f64,
    pub ct_win_rate: f64,
    pub t_win_rate: f64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MapsStatsView {
    Empty { message: String },
    Entries(Vec<MapEntryViewModel>),
}

pub fn build_map_entry_view(map_stats: &MapStats) -> MapEntryViewModel {
    MapEntryViewModel {
        map_name: map_stats.map_name.clone(),
        match_count: map_stats.match_count,
        win_count: map_stats.win_count,
        lost_count: map_stats.lost_count,
        tied_count: map_stats.tied_count,
        match_win_rate: safe_percent(map_stats.win_count, map_stats.match_count, 1),
        round_count: map_stats.round_count,
        round_win_count: map_stats.round_win_count,
        round_lost_count: map_stats.round_lost_count,
        round_win_rate: safe_percent(map_stats.round_win_count, map_stats.round_count, 1),
        ct_win_rate: safe_percent(map_stats.round_win_count_as_ct, map_stats.round_count_as_ct, 1),
        t_win_rate: safe_percent(map_stats.round_win_count_as_t, map_stats.round_count_as_t, 1),
        kill_death_ratio: round_number(map_stats.kill_death_ratio, Some(2)),
        average_damages_per_round: round_number(map_stats.average_damages_per_round, Some(1)),
        kast: round_number(map_stats.kast, Some(1)),
        headshot_percentage: round_number(map_stats.headshot_percentage, Some(1)),
    }
}

pub fn build_maps_stats_view(maps_stats: &[MapStats]) -> MapsStatsView {
    if maps_stats.is_empty() {
        MapsStatsView::Empty {
            message: "No maps stats found.".to_string(),
        }
    } else {
        MapsStatsView::Entries(maps_stats.iter().map(build_map_entry_view).collect())
    }
}

// --- markdown.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownProps {
    pub markdown: String,
    #[serde(default)]
    pub allow_dangerous_html: bool,
}

/// Pure-Rust Markdown-to-HTML pipeline mirroring `remarkParse -> remarkRehype -> rehypeStringify`.
/// Defaults to safe escaping (`allow_dangerous_html = false`).
pub fn render_markdown(props: &MarkdownProps) -> String {
    let mut html = String::new();
    let mut in_code_block = false;
    let mut in_ul = false;
    let mut in_ol = false;
    let allow_raw = props.allow_dangerous_html;

    let close_lists = |html: &mut String, in_ul: &mut bool, in_ol: &mut bool| {
        if *in_ul {
            html.push_str("</ul>\n");
            *in_ul = false;
        }
        if *in_ol {
            html.push_str("</ol>\n");
            *in_ol = false;
        }
    };

    for line in props.markdown.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            if in_code_block {
                html.push_str("</code></pre>\n");
            } else {
                html.push_str("<pre><code>");
            }
            in_code_block = !in_code_block;
            continue;
        }

        if in_code_block {
            html.push_str(&super::helpers::escape_html(line));
            html.push('\n');
            continue;
        }

        if trimmed.is_empty() {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("# ") {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str(&format!(
                "<h1>{}</h1>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else if let Some(rest) = trimmed.strip_prefix("## ") {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str(&format!(
                "<h2>{}</h2>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else if let Some(rest) = trimmed.strip_prefix("### ") {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str(&format!(
                "<h3>{}</h3>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else if trimmed == "---" || trimmed == "***" {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str("<hr />\n");
        } else if let Some(rest) = trimmed.strip_prefix("> ") {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str(&format!(
                "<blockquote><p>{}</p></blockquote>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else if let Some(rest) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            if in_ol {
                html.push_str("</ol>\n");
                in_ol = false;
            }
            if !in_ul {
                html.push_str("<ul>\n");
                in_ul = true;
            }
            html.push_str(&format!(
                "<li>{}</li>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else if let Some(rest) = strip_ordered_list_prefix(trimmed) {
            if in_ul {
                html.push_str("</ul>\n");
                in_ul = false;
            }
            if !in_ol {
                html.push_str("<ol>\n");
                in_ol = true;
            }
            html.push_str(&format!(
                "<li>{}</li>\n",
                render_inline_markdown(rest, allow_raw)
            ));
        } else {
            close_lists(&mut html, &mut in_ul, &mut in_ol);
            html.push_str(&format!(
                "<p>{}</p>\n",
                render_inline_markdown(trimmed, allow_raw)
            ));
        }
    }

    close_lists(&mut html, &mut in_ul, &mut in_ol);
    if in_code_block {
        html.push_str("</code></pre>\n");
    }

    html.trim_end().to_string()
}

fn strip_ordered_list_prefix(line: &str) -> Option<&str> {
    let dot_idx = line.find(". ")?;
    if dot_idx == 0 {
        return None;
    }
    if line[..dot_idx].chars().all(|c| c.is_ascii_digit()) {
        Some(&line[dot_idx + 2..])
    } else {
        None
    }
}

// --- match/team-indicator.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamIndicatorProps {
    pub team_number: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamIndicatorModel {
    pub color: String,
    pub class_name: String,
}

pub fn build_team_indicator(props: TeamIndicatorProps) -> TeamIndicatorModel {
    TeamIndicatorModel {
        color: get_team_color(props.team_number).to_string(),
        class_name: "flex size-8 self-center rounded-full".to_string(),
    }
}

// --- match/team-score.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamScoreProps {
    pub team_name: String,
    pub team_score: i32,
    pub score_opposite_team: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamScoreModel {
    pub team_name: String,
    pub team_score: i32,
    pub score_class_name: String,
}

pub fn build_team_score(props: &TeamScoreProps) -> TeamScoreModel {
    TeamScoreModel {
        team_name: props.team_name.clone(),
        team_score: props.team_score,
        score_class_name: format!(
            "text-title {}",
            get_team_score_class_name(props.team_score, props.score_opposite_team)
        ),
    }
}

// --- message.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageProps {
    pub message: String,
}

pub fn build_message(message: impl Into<String>) -> MessageProps {
    MessageProps {
        message: message.into(),
    }
}

// --- messages/hlae-error.tsx ---

pub const HLAE_GITHUB_ISSUES_URL: &str =
    "https://github.com/advancedfx/advancedfx/issues?q=sort%3Aupdated-desc+is%3Aissue+is%3Aopen";
pub const HLAE_DISCORD_URL: &str = "https://discord.com/invite/NGp8qhN";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HlaeErrorModel {
    pub title: &'static str,
    pub guidance: &'static str,
    pub github_issues_url: &'static str,
    pub discord_url: &'static str,
}

pub const fn build_hlae_error() -> HlaeErrorModel {
    HlaeErrorModel {
        title: "HLAE returned an error.",
        guidance: "Make sure HLAE is up to date and compatible with the last CS2 version on GitHub or Discord.",
        github_issues_url: HLAE_GITHUB_ISSUES_URL,
        discord_url: HLAE_DISCORD_URL,
    }
}

// --- number-badge.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberBadgeProps {
    pub number: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NumberBadgeModel {
    pub number: i64,
    pub label: String,
    pub animate_duration_ms: u32,
}

/// Returns `None` when `number == 0`, matching upstream `NumberBadge`.
pub fn build_number_badge(number: i64) -> Option<NumberBadgeModel> {
    if number == 0 {
        return None;
    }
    Some(NumberBadgeModel {
        number,
        label: number.to_string(),
        animate_duration_ms: 500,
    })
}

// --- premier-rank.tsx ---

pub const PREMIER_GRADIENT_COUNT: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PremierRankView {
    Unknown {
        rank_id: i32,
    },
    Rated {
        rank: i32,
        tier: u8,
        color_css_var: String,
        gradient_id: String,
        major: String,
        minor: Option<String>,
        gradient_count: usize,
    },
}

pub fn build_premier_rank_view(rank: i32) -> PremierRankView {
    if rank == CompetitiveRank::Unknown as i32 {
        return PremierRankView::Unknown { rank_id: rank };
    }
    let tier = get_premier_rank_tier(rank);
    let formatted = format_int_en_us(i64::from(rank));
    let mut parts = formatted.splitn(2, ',');
    let raw_major = parts.next().unwrap_or("0");
    let major = if raw_major == "0" {
        "---".to_string()
    } else {
        raw_major.to_string()
    };
    let minor = parts.next().map(ToOwned::to_owned);
    PremierRankView::Rated {
        rank,
        tier,
        color_css_var: format!("var(--cs-rating-tier-{tier})"),
        gradient_id: format!("background-{tier}"),
        major,
        minor,
        gradient_count: PREMIER_GRADIENT_COUNT,
    }
}

// --- progress.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProgressProps {
    pub value: f64,
    #[serde(default = "default_progress_max")]
    pub max: f64,
}

const fn default_progress_max() -> f64 {
    100.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProgressModel {
    pub value: f64,
    pub max: f64,
    pub fallback_text: String,
    pub ratio: f64,
}

pub fn build_progress(props: ProgressProps) -> Result<ProgressModel, UiComponentError> {
    if !props.max.is_finite() || props.max <= 0.0 {
        return Err(UiComponentError::InvalidProgressMax(props.max));
    }
    let clamped_value = props.value.clamp(0.0, props.max);
    Ok(ProgressModel {
        value: props.value,
        max: props.max,
        fallback_text: format!("{}%", props.value),
        ratio: clamped_value / props.max,
    })
}

// --- section.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SectionModel {
    pub title: String,
    pub caption: Option<String>,
}

// --- spinner.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpinnerProps {
    pub size: u32,
}

impl SpinnerProps {
    pub fn width_px(self) -> String {
        format!("{}px", self.size)
    }

    pub fn height_px(self) -> String {
        format!("{}px", self.size)
    }
}

// --- team-text.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamTextProps {
    pub text: String,
    pub team_number: TeamNumber,
    pub class_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamTextModel {
    pub text: String,
    pub color: String,
    pub class_name: Option<String>,
}

pub fn build_team_text(props: &TeamTextProps) -> TeamTextModel {
    TeamTextModel {
        text: props.text.clone(),
        color: get_team_color(props.team_number).to_string(),
        class_name: props.class_name.clone(),
    }
}

// --- time-to-kill.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeToKillModel {
    pub formatted_time: String,
    pub label: String,
    pub tooltip: String,
}

pub fn build_time_to_kill(time_to_kill_ms: Option<f64>) -> Option<TimeToKillModel> {
    let ms = time_to_kill_ms?;
    let formatted_time = format_time_to_damage(Some(ms), true);
    Some(TimeToKillModel {
        label: format!("TTK {formatted_time}"),
        formatted_time,
        tooltip: "Time between the moment the killer saw the victim and the kill".to_string(),
    })
}

// --- transitions/collapse-transition.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollapseTransitionState {
    pub is_visible: bool,
}

impl CollapseTransitionState {
    pub const fn grid_template_rows(self) -> &'static str {
        if self.is_visible { "1fr" } else { "0fr" }
    }

    pub const fn opacity(self) -> u8 {
        if self.is_visible { 1 } else { 0 }
    }

    pub const fn duration_ms(self) -> u32 {
        200
    }
}

// --- unsupported-map.tsx ---

pub const CUSTOM_MAPS_DOCS_URL: &str = "https://cs-demo-manager.com/docs/guides/maps";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsupportedMapModel {
    pub title: &'static str,
    pub message: &'static str,
    pub documentation_url: &'static str,
}

pub const fn build_unsupported_map() -> UnsupportedMapModel {
    UnsupportedMapModel {
        title: "Map not supported.",
        message: "You can add custom maps from settings, please read the documentation for more details.",
        documentation_url: CUSTOM_MAPS_DOCS_URL,
    }
}
