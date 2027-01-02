//! Pure-Rust ports of `src/ui/left-bar/` (18 upstream files):
//! - `analyses-link.tsx`
//! - `bans-link.tsx`
//! - `demos-link.tsx`
//! - `downloads-link.tsx`
//! - `left-bar-badge.tsx`
//! - `left-bar-link.tsx`
//! - `left-bar-tooltip.tsx`
//! - `left-bar.tsx`
//! - `matches-link.tsx`
//! - `pending-analyses-badge.tsx`
//! - `pending-downloads-badge.tsx`
//! - `pending-videos-badge.tsx`
//! - `pinned-player-link.tsx`
//! - `players-link.tsx`
//! - `search-link.tsx`
//! - `settings-button.tsx`
//! - `teams-link.tsx`
//! - `video-queue-link.tsx`

use super::types::{
    AnalysisEntry, PlatformInfo, RoutePath, SharedServerMessageName, VideoEntry, VideoStatus,
    is_analysis_done_status, is_blank_string,
};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-tooltip.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TooltipPlacement {
    Top,
    Right,
    Bottom,
    Left,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftBarTooltipProps {
    pub content: String,
    pub placement: TooltipPlacement,
}

impl LeftBarTooltipProps {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            placement: TooltipPlacement::Right,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-badge.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftBarBadgeProps {
    pub number: usize,
    pub position_class: &'static str,
}

impl LeftBarBadgeProps {
    pub const fn new(number: usize) -> Self {
        Self {
            number,
            position_class: "absolute -top-8 -right-8",
        }
    }

    pub const fn is_visible(self) -> bool {
        self.number > 0
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar-link.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeftBarIcon {
    User,
    Calendar,
    DemFile,
    Player,
    Team,
    Download,
    Shield,
    DatabaseSearch,
    Pending,
    Video,
    Cogs,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftBarLinkModel {
    pub id: String,
    pub icon: LeftBarIcon,
    pub tooltip: LeftBarTooltipProps,
    pub url: String,
    pub badge: Option<usize>,
    pub is_active: bool,
    pub text_color_class: String,
}

impl LeftBarLinkModel {
    pub fn new(
        id: impl Into<String>,
        icon: LeftBarIcon,
        tooltip: impl Into<String>,
        url: impl Into<String>,
        badge: Option<usize>,
        current_pathname: &str,
    ) -> Self {
        let url = url.into();
        let is_active = is_route_active(current_pathname, &url);
        let text_color_class = if is_active {
            "text-gray-900"
        } else {
            "text-gray-500"
        }
        .to_string();
        Self {
            id: id.into(),
            icon,
            tooltip: LeftBarTooltipProps::new(tooltip),
            url,
            badge,
            is_active,
            text_color_class,
        }
    }
}

/// Active route matching mirroring `react-router` `NavLink` prefix semantics.
pub fn is_route_active(current_pathname: &str, link_url: &str) -> bool {
    if current_pathname == link_url {
        return true;
    }
    current_pathname
        .strip_prefix(link_url)
        .is_some_and(|rest| rest.starts_with('/'))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-analyses-badge.tsx
/// Preserves upstream filter verbatim (`isAnalysisDoneStatus(analysis.status)`).
pub fn pending_analyses_badge(analyses: &[AnalysisEntry]) -> LeftBarBadgeProps {
    let count = analyses
        .iter()
        .filter(|analysis| is_analysis_done_status(analysis.status))
        .count();
    LeftBarBadgeProps::new(count)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-downloads-badge.tsx
pub const fn pending_downloads_badge(pending_download_count: usize) -> LeftBarBadgeProps {
    LeftBarBadgeProps::new(pending_download_count)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pending-videos-badge.tsx
pub fn pending_videos_badge(videos: &[VideoEntry]) -> LeftBarBadgeProps {
    let count = videos
        .iter()
        .filter(|video| !matches!(video.status, VideoStatus::Success | VideoStatus::Error))
        .count();
    LeftBarBadgeProps::new(count)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/analyses-link.tsx
pub fn build_analyses_link(analyses: &[AnalysisEntry], current_pathname: &str) -> LeftBarLinkModel {
    let badge = pending_analyses_badge(analyses);
    LeftBarLinkModel::new(
        "analyses",
        LeftBarIcon::Pending,
        "Analyses",
        RoutePath::Analyses.as_str(),
        Some(badge.number),
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/bans-link.tsx
/// Stateful model for `BansLink`: listens for `NewBannedAccounts` and resets the badge
/// ONLY when navigating away from `/ban`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BansLinkState {
    pub count: usize,
    pub last_pathname: String,
    pub subscribed_event: SharedServerMessageName,
}

impl BansLinkState {
    pub fn new(initial_pathname: impl Into<String>) -> Self {
        Self {
            count: 0,
            last_pathname: initial_pathname.into(),
            subscribed_event: SharedServerMessageName::NewBannedAccounts,
        }
    }

    pub fn on_new_banned_accounts(&mut self, steam_ids: &[String]) {
        self.count = steam_ids.len();
    }

    /// Updates pathname and resets `count` only when leaving `RoutePath::Ban`.
    pub fn on_location_change(&mut self, current_pathname: &str) {
        if current_pathname == self.last_pathname {
            return;
        }
        let should_reset = self.last_pathname == RoutePath::Ban.as_str()
            && current_pathname != RoutePath::Ban.as_str();
        if should_reset {
            self.count = 0;
        }
        self.last_pathname = current_pathname.to_string();
    }

    pub fn badge(&self) -> LeftBarBadgeProps {
        LeftBarBadgeProps::new(self.count)
    }

    pub fn to_link_model(&self) -> LeftBarLinkModel {
        LeftBarLinkModel::new(
            "bans",
            LeftBarIcon::Shield,
            "VAC bans",
            RoutePath::Ban.as_str(),
            Some(self.count),
            &self.last_pathname,
        )
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/demos-link.tsx
pub fn build_demos_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "demos",
        LeftBarIcon::DemFile,
        "Demos",
        RoutePath::Demos.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/downloads-link.tsx
pub fn build_downloads_link(pending_download_count: usize, current_pathname: &str) -> LeftBarLinkModel {
    let badge = pending_downloads_badge(pending_download_count);
    LeftBarLinkModel::new(
        "downloads",
        LeftBarIcon::Download,
        "Downloads",
        RoutePath::Downloads.as_str(),
        Some(badge.number),
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/matches-link.tsx
pub fn build_matches_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "matches",
        LeftBarIcon::Calendar,
        "Matches",
        RoutePath::Matches.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/pinned-player-link.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PinnedPlayerContextMenu {
    pub steam_id: String,
    pub show_pin_player_item: bool,
}

/// Returns the context menu descriptor when `pinned_player_steam_id` is non-blank.
pub fn pinned_player_context_menu(pinned_player_steam_id: &str) -> Option<PinnedPlayerContextMenu> {
    if is_blank_string(pinned_player_steam_id) {
        return None;
    }
    Some(PinnedPlayerContextMenu {
        steam_id: pinned_player_steam_id.to_string(),
        show_pin_player_item: true,
    })
}

pub fn build_pinned_player_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "pinned-player",
        LeftBarIcon::User,
        "Pinned player",
        RoutePath::PinnedPlayer.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/players-link.tsx
pub fn build_players_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "players",
        LeftBarIcon::Player,
        "Players",
        RoutePath::Players.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/search-link.tsx
pub fn build_search_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "search",
        LeftBarIcon::DatabaseSearch,
        "Search",
        RoutePath::Search.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/settings-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsButtonModel {
    pub icon: LeftBarIcon,
    pub shortcut: String,
    pub tooltip: LeftBarTooltipProps,
}

pub fn build_settings_button(platform: PlatformInfo) -> SettingsButtonModel {
    let shortcut = format!("{}+,", platform.modifier_key());
    let tooltip = LeftBarTooltipProps::new(format!("Settings ({shortcut})"));
    SettingsButtonModel {
        icon: LeftBarIcon::Cogs,
        shortcut,
        tooltip,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/teams-link.tsx
pub fn build_teams_link(current_pathname: &str) -> LeftBarLinkModel {
    LeftBarLinkModel::new(
        "teams",
        LeftBarIcon::Team,
        "Teams",
        RoutePath::Teams.as_str(),
        None,
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/video-queue-link.tsx
pub fn build_video_queue_link(videos: &[VideoEntry], current_pathname: &str) -> LeftBarLinkModel {
    let badge = pending_videos_badge(videos);
    LeftBarLinkModel::new(
        "videos",
        LeftBarIcon::Video,
        "Videos",
        RoutePath::Videos.as_str(),
        Some(badge.number),
        current_pathname,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/left-bar/left-bar.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeftBarEntry {
    Link(LeftBarLinkModel),
    Separator,
    Settings(SettingsButtonModel),
}

/// Pure-Rust model of the fixed-width 60px `LeftBar` sidebar, its ordered navigation entries,
/// active route matching, badges, and pinned-player/settings interactions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftBarSnapshot {
    pub width_px: u16,
    pub entries: Vec<LeftBarEntry>,
}

/// Input snapshot used to render `LeftBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LeftBarInput<'a> {
    pub current_pathname: &'a str,
    pub pinned_player_steam_id: &'a str,
    pub pending_download_count: usize,
    pub analyses: &'a [AnalysisEntry],
    pub videos: &'a [VideoEntry],
    pub bans_state: &'a BansLinkState,
    pub platform: PlatformInfo,
}

/// Builds the full `LeftBar` entry sequence in exact upstream order.
pub fn build_left_bar(input: &LeftBarInput<'_>) -> LeftBarSnapshot {
    let p = input.current_pathname;
    let entries = vec![
        LeftBarEntry::Link(build_pinned_player_link(p)),
        LeftBarEntry::Separator,
        LeftBarEntry::Link(build_matches_link(p)),
        LeftBarEntry::Link(build_demos_link(p)),
        LeftBarEntry::Link(build_players_link(p)),
        LeftBarEntry::Link(build_teams_link(p)),
        LeftBarEntry::Link(build_downloads_link(input.pending_download_count, p)),
        LeftBarEntry::Link(input.bans_state.to_link_model()),
        LeftBarEntry::Link(build_search_link(p)),
        LeftBarEntry::Link(build_analyses_link(input.analyses, p)),
        LeftBarEntry::Link(build_video_queue_link(input.videos, p)),
        LeftBarEntry::Settings(build_settings_button(input.platform)),
    ];

    LeftBarSnapshot {
        width_px: 60,
        entries,
    }
}
