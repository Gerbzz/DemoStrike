//! Pure-Rust models, formatting helpers, and state machines for the remaining
//! `ui/components/*` files (donate, dropdown, errors, links, kebab menu, kill feed, last matches).

use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::types::{
    get_time_elapsed_between_ticks, parse_utc_datetime, ComponentError, KeyboardEventInfo,
    LastMatch, TeamNumber, TooltipPlacement, WeaponName,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/donate.tsx

/// Static content model for `Donate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DonateModel {
    pub title: &'static str,
    pub donation_url: &'static str,
    pub paragraphs: Vec<&'static str>,
}

impl Default for DonateModel {
    fn default() -> Self {
        Self {
            title: "Donate",
            donation_url: "https://cs-demo-manager.com/download",
            paragraphs: vec![
                "CS Demo Manager is a project that I started during college in 2014 and maintained as much as I can since then.",
                "It's not backed by any corporate entity and is a free and open-source software that I hope you enjoy using.",
                "Your donation is greatly appreciated and motivates me to continue working on CS Demo Manager. Thank you!",
            ],
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dropdown.tsx

/// State machine mirroring `Dropdown` (toggle, disabled guard, outside click propagation stop).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DropdownState {
    pub is_opened: bool,
    pub is_disabled: bool,
}

impl DropdownState {
    pub fn new(is_disabled: bool) -> Self {
        Self {
            is_opened: false,
            is_disabled,
        }
    }

    pub fn toggle(&mut self) {
        if self.is_disabled {
            return;
        }
        self.is_opened = !self.is_opened;
    }

    /// Returns `true` when the click event propagation should be stopped.
    pub fn on_outside_click(&mut self) -> bool {
        if !self.is_opened {
            return false;
        }
        self.is_opened = false;
        true
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/error-message.tsx

/// Props model for `ErrorMessage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorMessageProps {
    pub message: String,
    pub icon_size_px: u32,
}

impl ErrorMessageProps {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            icon_size_px: 20,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/external-link.tsx

/// Props model for `ExternalLink` (`target="_blank"`, `rel="noopener noreferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExternalLinkProps {
    pub href: String,
    pub label: String,
    pub target: &'static str,
    pub rel: &'static str,
}

impl ExternalLinkProps {
    pub fn new(href: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            label: label.into(),
            target: "_blank",
            rel: "noopener noreferrer",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/form/field-error.tsx

/// Props model for `FieldError` (renders `None` when absent or empty).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FieldErrorProps {
    pub error: Option<String>,
}

impl FieldErrorProps {
    pub fn visible_message(&self) -> Option<&str> {
        self.error.as_deref().filter(|s| !s.is_empty())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/help-tooltip.tsx

/// Props model for `HelpTooltip`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpTooltipProps {
    pub content: String,
    pub placement: TooltipPlacement,
    pub tab_index: i32,
}

impl HelpTooltipProps {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            placement: TooltipPlacement::Top,
            tab_index: 0,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/kebab-menu.tsx

/// Menu arrow anchor side matching `BaseMenu.Arrow` CSS side rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuSide {
    Top,
    Bottom,
    Left,
    Right,
}

/// Arrow rotation angle in degrees matching `kebab-menu.tsx`.
pub const fn kebab_arrow_rotation_deg(side: MenuSide) -> i32 {
    match side {
        MenuSide::Bottom => 0,
        MenuSide::Left => 90,
        MenuSide::Right => -90,
        MenuSide::Top => 180,
    }
}

/// Item descriptor in `KebabMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KebabMenuItemModel {
    pub id: String,
    pub label: String,
    pub is_disabled: bool,
}

/// State machine for `KebabMenu` (open/close, disabled-skipping highlight movement, trigger).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KebabMenuState {
    pub label: String,
    pub side_offset_px: u32,
    pub is_open: bool,
    pub items: Vec<KebabMenuItemModel>,
    pub highlighted_index: Option<usize>,
}

impl KebabMenuState {
    pub const DEFAULT_SIDE_OFFSET_PX: u32 = 8;

    pub fn new(label: impl Into<String>, items: Vec<KebabMenuItemModel>) -> Self {
        Self {
            label: label.into(),
            side_offset_px: Self::DEFAULT_SIDE_OFFSET_PX,
            is_open: false,
            items,
            highlighted_index: None,
        }
    }

    pub fn toggle(&mut self) {
        self.is_open = !self.is_open;
        if !self.is_open {
            self.highlighted_index = None;
        }
    }

    pub fn move_highlight(&mut self, delta: isize) {
        if !self.is_open || self.items.is_empty() {
            return;
        }
        let len = self.items.len() as isize;
        let start = self.highlighted_index.map(|i| i as isize).unwrap_or(if delta >= 0 { -1 } else { 0 });
        for step in 1..=len {
            let idx = ((start + delta * step).rem_euclid(len)) as usize;
            if !self.items[idx].is_disabled {
                self.highlighted_index = Some(idx);
                return;
            }
        }
        self.highlighted_index = None;
    }

    pub fn activate_highlighted(&mut self) -> Option<String> {
        let idx = self.highlighted_index?;
        let item = self.items.get(idx)?;
        if item.is_disabled {
            return None;
        }
        let id = item.id.clone();
        self.is_open = false;
        self.highlighted_index = None;
        Some(id)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/keyboard-keys.tsx

/// Props model for `KeyboardKey` and `KeyboardKeys`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardKeysModel {
    pub keys: Vec<String>,
}

impl KeyboardKeysModel {
    pub fn new<I, S>(keys: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            keys: keys.into_iter().map(Into::into).collect(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/kill-feed-entry.tsx

/// Minimal kill record fields consumed by `KillFeedEntry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillRecord {
    pub tick: i64,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub assister_name: String,
    pub assister_side: TeamNumber,
    pub is_assisted_flash: bool,
    pub is_headshot: bool,
    pub penetrated_objects: u32,
    pub is_trade_kill: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub weapon_name: WeaponName,
}

/// Optional elapsed round-time formatting configuration for `KillFeedEntry`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TimeElapsedOption {
    pub round_freezetime_end_tick: i64,
    pub tickrate: f64,
}

/// Rendered kill-feed weapon icon variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum KillWeaponIcon {
    World,
    Explosion,
    Weapon(WeaponName),
}

/// Colored player label rendered in the kill feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillActorLabel {
    pub name: String,
    pub side: TeamNumber,
}

/// Structured view model produced by `build_kill_feed_entry_view`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillFeedEntryView {
    pub time_elapsed: Option<String>,
    pub show_trade_kill_icon: bool,
    pub show_blind_kill_icon: bool,
    pub killer: Option<KillActorLabel>,
    pub assister: Option<KillActorLabel>,
    pub show_flashbang_assist_icon: bool,
    pub show_airborne_icon: bool,
    pub weapon_icon: KillWeaponIcon,
    pub show_no_scope_icon: bool,
    pub show_through_smoke_icon: bool,
    pub show_penetrate_icon: bool,
    pub show_headshot_icon: bool,
    pub victim: KillActorLabel,
}

/// Mirrors `isBombDeathKill`: unassigned killer named `"world"`.
pub fn is_bomb_death_kill(kill: &KillRecord) -> bool {
    kill.killer_side == TeamNumber::Unassigned && kill.killer_name == WeaponName::WORLD
}

/// Mirrors `isSuicideKill`: killer `"world"` and weapon `"world"`.
pub fn is_suicide_kill(kill: &KillRecord) -> bool {
    kill.killer_name == WeaponName::WORLD && kill.weapon_name.is_world()
}

/// Computes the full `KillFeedEntry` view representation from a `KillRecord`.
pub fn build_kill_feed_entry_view(
    kill: &KillRecord,
    time_elapsed_option: Option<TimeElapsedOption>,
) -> KillFeedEntryView {
    let bomb = is_bomb_death_kill(kill);
    let suicide = is_suicide_kill(kill);

    let killer = if bomb {
        None
    } else if suicide {
        Some(KillActorLabel {
            name: kill.victim_name.clone(),
            side: kill.victim_side,
        })
    } else {
        Some(KillActorLabel {
            name: kill.killer_name.clone(),
            side: kill.killer_side,
        })
    };

    let has_assister = !kill.assister_name.is_empty() && kill.assister_side != TeamNumber::Unassigned;
    let assister = if has_assister {
        Some(KillActorLabel {
            name: kill.assister_name.clone(),
            side: kill.assister_side,
        })
    } else {
        None
    };

    let weapon_icon = if suicide {
        KillWeaponIcon::World
    } else if bomb {
        KillWeaponIcon::Explosion
    } else {
        KillWeaponIcon::Weapon(kill.weapon_name.clone())
    };

    let time_elapsed = time_elapsed_option.map(|opt| {
        get_time_elapsed_between_ticks(opt.tickrate, opt.round_freezetime_end_tick, kill.tick)
    });

    KillFeedEntryView {
        time_elapsed,
        show_trade_kill_icon: kill.is_trade_kill,
        show_blind_kill_icon: kill.is_killer_blinded,
        killer,
        assister,
        show_flashbang_assist_icon: has_assister && kill.is_assisted_flash,
        show_airborne_icon: kill.is_killer_airborne,
        weapon_icon,
        show_no_scope_icon: kill.is_no_scope,
        show_through_smoke_icon: kill.is_through_smoke,
        show_penetrate_icon: kill.penetrated_objects > 0,
        show_headshot_icon: kill.is_headshot,
        victim: KillActorLabel {
            name: kill.victim_name.clone(),
            side: kill.victim_side,
        },
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/last-match.tsx

/// Match outcome tone matching `LastMatch` CSS classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LastMatchOutcome {
    Tie,
    Win,
    Loss,
}

impl LastMatchOutcome {
    pub const fn color_class(self) -> &'static str {
        match self {
            Self::Tie => "text-blue-400",
            Self::Win => "text-green-400",
            Self::Loss => "text-red-400",
        }
    }
}

/// View model computed for a single `LastMatch` card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastMatchView {
    pub checksum: String,
    pub formatted_date_utc: String,
    pub map_name: String,
    pub score_display: String,
    pub outcome: LastMatchOutcome,
    pub outcome_color_class: &'static str,
}

/// Computes `LastMatchOutcome` matching `isTieGame` / `hasPlayerWon`.
pub fn classify_last_match(m: &LastMatch) -> LastMatchOutcome {
    if m.winner_name.is_empty() {
        LastMatchOutcome::Tie
    } else if m.winner_name == m.focus_team_name {
        LastMatchOutcome::Win
    } else {
        LastMatchOutcome::Loss
    }
}

/// Builds a `LastMatchView` with UTC date formatting (`YYYY-MM-DD`).
pub fn build_last_match_view(m: &LastMatch) -> Result<LastMatchView, ComponentError> {
    let dt = parse_utc_datetime(&m.date)?;
    let utc = dt.with_timezone(&Utc);
    let outcome = classify_last_match(m);
    Ok(LastMatchView {
        checksum: m.checksum.clone(),
        formatted_date_utc: utc.format("%Y-%m-%d").to_string(),
        map_name: m.map_name.clone(),
        score_display: format!("{}:{}", m.score_team_a, m.score_team_b),
        outcome,
        outcome_color_class: outcome.color_class(),
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/last-matches.tsx

/// Panel view returned by `LastMatches`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LastMatchesView {
    Empty {
        title: &'static str,
        message: &'static str,
    },
    Items {
        title: &'static str,
        matches: Vec<LastMatchView>,
    },
}

/// Builds the `LastMatches` panel view.
pub fn build_last_matches_view(matches: &[LastMatch]) -> Result<LastMatchesView, ComponentError> {
    if matches.is_empty() {
        return Ok(LastMatchesView::Empty {
            title: "Last matches",
            message: "No matches.",
        });
    }
    let mut views = Vec::with_capacity(matches.len());
    for m in matches {
        views.push(build_last_match_view(m)?);
    }
    Ok(LastMatchesView::Items {
        title: "Last matches",
        matches: views,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/links.tsx

/// Navigation direction for `PreviousLink` / `NextLink`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NavigationDirection {
    Left,
    Right,
}

impl NavigationDirection {
    pub const fn arrow_key(self) -> &'static str {
        match self {
            Self::Left => "ArrowLeft",
            Self::Right => "ArrowRight",
        }
    }
}

/// Evaluates whether a keyboard event triggers link navigation (`⌘` on macOS, `Ctrl` elsewhere).
pub fn is_navigation_event(event: &KeyboardEventInfo, is_mac: bool) -> bool {
    if event.shift_key || event.alt_key || event.repeat || event.target_is_editable {
        return false;
    }
    if is_mac {
        event.meta_key && !event.ctrl_key
    } else {
        event.ctrl_key && !event.meta_key
    }
}

/// Props/state model for `PreviousLink` and `NextLink`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationLinkModel {
    pub to: String,
    pub tooltip: String,
    pub direction: NavigationDirection,
}

impl NavigationLinkModel {
    pub fn is_disabled(&self) -> bool {
        self.to.is_empty()
    }

    pub fn shows_tooltip(&self) -> bool {
        !self.is_disabled()
    }

    pub fn should_navigate(&self, event: &KeyboardEventInfo, is_mac: bool) -> bool {
        !self.is_disabled()
            && is_navigation_event(event, is_mac)
            && event.key == self.direction.arrow_key()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/links/documentation-link.tsx

/// Props model for `DocumentationLink` (`placement = "left"`, `rel = "noreferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentationLinkProps {
    pub url: String,
    pub tooltip: &'static str,
    pub placement: TooltipPlacement,
    pub target: &'static str,
    pub rel: &'static str,
}

impl DocumentationLinkProps {
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            tooltip: "Documentation",
            placement: TooltipPlacement::Left,
            target: "_blank",
            rel: "noreferrer",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/links/link.tsx

/// Props model for styled router `Link`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouterLinkProps {
    pub to: String,
    pub label: String,
    pub is_disabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::Game;

    #[test]
    fn dropdown_and_kebab_menu_state_machines() {
        let mut dd = DropdownState::new(false);
        dd.toggle();
        assert!(dd.is_opened);
        assert!(dd.on_outside_click());
        assert!(!dd.is_opened);
        assert!(!dd.on_outside_click());

        let mut menu = KebabMenuState::new(
            "Actions",
            vec![
                KebabMenuItemModel {
                    id: "open".to_owned(),
                    label: "Open".to_owned(),
                    is_disabled: false,
                },
                KebabMenuItemModel {
                    id: "locked".to_owned(),
                    label: "Locked".to_owned(),
                    is_disabled: true,
                },
                KebabMenuItemModel {
                    id: "delete".to_owned(),
                    label: "Delete".to_owned(),
                    is_disabled: false,
                },
            ],
        );
        menu.toggle();
        menu.move_highlight(1);
        assert_eq!(menu.highlighted_index, Some(0));
        menu.move_highlight(1);
        assert_eq!(menu.highlighted_index, Some(2));
        assert_eq!(menu.activate_highlighted().as_deref(), Some("delete"));
        assert!(!menu.is_open);
        assert_eq!(kebab_arrow_rotation_deg(MenuSide::Top), 180);
    }

    #[test]
    fn kill_feed_entry_normal_suicide_and_bomb_death() {
        let normal = KillRecord {
            tick: 640,
            killer_name: "A".to_owned(),
            killer_side: TeamNumber::CT,
            is_killer_airborne: true,
            is_killer_blinded: true,
            victim_name: "B".to_owned(),
            victim_side: TeamNumber::T,
            assister_name: "C".to_owned(),
            assister_side: TeamNumber::CT,
            is_assisted_flash: true,
            is_headshot: true,
            penetrated_objects: 2,
            is_trade_kill: true,
            is_through_smoke: true,
            is_no_scope: false,
            weapon_name: WeaponName::new("AK-47"),
        };
        let view = build_kill_feed_entry_view(
            &normal,
            Some(TimeElapsedOption {
                round_freezetime_end_tick: 0,
                tickrate: 64.0,
            }),
        );
        assert_eq!(view.time_elapsed.as_deref(), Some("00:10"));
        assert!(view.show_flashbang_assist_icon);
        assert!(view.show_penetrate_icon);
        assert_eq!(view.killer.unwrap().name, "A");

        let suicide = KillRecord {
            killer_name: "world".to_owned(),
            killer_side: TeamNumber::T,
            weapon_name: WeaponName::world(),
            assister_name: String::new(),
            assister_side: TeamNumber::Unassigned,
            ..normal.clone()
        };
        let suicide_view = build_kill_feed_entry_view(&suicide, None);
        assert_eq!(suicide_view.weapon_icon, KillWeaponIcon::World);
        assert_eq!(suicide_view.killer.unwrap().name, "B");

        let unassigned_world_suicide = KillRecord {
            killer_name: "world".to_owned(),
            killer_side: TeamNumber::Unassigned,
            weapon_name: WeaponName::world(),
            assister_name: String::new(),
            assister_side: TeamNumber::Unassigned,
            ..normal.clone()
        };
        let unassigned_world_view = build_kill_feed_entry_view(&unassigned_world_suicide, None);
        assert_eq!(unassigned_world_view.weapon_icon, KillWeaponIcon::World);
        assert!(unassigned_world_view.killer.is_none());

        let bomb = KillRecord {
            killer_name: "world".to_owned(),
            killer_side: TeamNumber::Unassigned,
            weapon_name: WeaponName::new("C4"),
            assister_name: String::new(),
            assister_side: TeamNumber::Unassigned,
            ..normal
        };
        let bomb_view = build_kill_feed_entry_view(&bomb, None);
        assert_eq!(bomb_view.weapon_icon, KillWeaponIcon::Explosion);
        assert!(bomb_view.killer.is_none());
    }

    #[test]
    fn last_matches_and_navigation_links() {
        assert!(matches!(build_last_matches_view(&[]).unwrap(), LastMatchesView::Empty { .. }));
        let m = LastMatch {
            checksum: "chk1".to_owned(),
            game: Game::Cs2,
            date: "2026-04-10T18:00:00Z".to_owned(),
            score_team_a: 13,
            score_team_b: 9,
            map_name: "de_mirage".to_owned(),
            winner_name: "NAVI".to_owned(),
            focus_team_name: "NAVI".to_owned(),
        };
        let view = build_last_match_view(&m).unwrap();
        assert_eq!(view.outcome, LastMatchOutcome::Win);
        assert_eq!(view.outcome_color_class, "text-green-400");
        assert_eq!(view.score_display, "13:9");
        assert_eq!(view.formatted_date_utc, "2026-04-10");

        let nav = NavigationLinkModel {
            to: "/next".to_owned(),
            tooltip: "Next".to_owned(),
            direction: NavigationDirection::Right,
        };
        let ev = KeyboardEventInfo {
            key: "ArrowRight".to_owned(),
            ctrl_key: true,
            ..KeyboardEventInfo::default()
        };
        assert!(nav.should_navigate(&ev, false));
        assert!(!nav.should_navigate(&ev, true));
        assert!(FieldErrorProps::default().visible_message().is_none());
        assert_eq!(DonateModel::default().donation_url, "https://cs-demo-manager.com/download");
    }
}
