//! Pure-Rust ports of navigation, focus, and outside-click hooks (8 upstream files):
//! - `src/ui/hooks/navigation/use-navigate-to-match-player.ts`
//! - `src/ui/hooks/use-block-navigation.ts`
//! - `src/ui/hooks/use-focus-last-active-element.ts`
//! - `src/ui/hooks/use-navigate-to-demo.ts`
//! - `src/ui/hooks/use-navigate-to-match.ts`
//! - `src/ui/hooks/use-navigate-to-player.ts`
//! - `src/ui/hooks/use-navigate-to-team.ts`
//! - `src/ui/hooks/use-outside-click.ts`

use super::types::{
    NavigateOptions, NavigationEvent, build_demo_path, build_match_path, build_match_player_path,
    build_player_path, build_team_path,
};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/navigation/use-navigate-to-match-player.ts
pub fn navigate_to_match_player(checksum: &str, steam_id: &str) -> NavigationEvent {
    NavigationEvent {
        path: build_match_player_path(checksum, steam_id),
        options: NavigateOptions::default(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-demo.ts
pub fn navigate_to_demo(demo_file_path: &str, options: Option<NavigateOptions>) -> NavigationEvent {
    NavigationEvent {
        path: build_demo_path(demo_file_path),
        options: options.unwrap_or_default(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-match.ts
pub fn navigate_to_match(checksum: &str, options: Option<NavigateOptions>) -> NavigationEvent {
    NavigationEvent {
        path: build_match_path(checksum),
        options: options.unwrap_or_default(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-player.ts
pub fn navigate_to_player(steam_id: &str) -> NavigationEvent {
    NavigationEvent {
        path: build_player_path(steam_id),
        options: NavigateOptions::default(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-navigate-to-team.ts
pub fn navigate_to_team(name: &str) -> NavigationEvent {
    NavigationEvent {
        path: build_team_path(name),
        options: NavigateOptions::default(),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-block-navigation.ts
/// React Router `useBlocker` state machine mirroring `useBlockNavigation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NavigationBlockerStatus {
    Unblocked,
    Blocked,
    Proceeding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationBlockerState {
    pub is_navigation_blocked: bool,
    pub status: NavigationBlockerStatus,
    pub pending_location: Option<String>,
}

impl NavigationBlockerState {
    pub fn new(is_navigation_blocked: bool) -> Self {
        Self {
            is_navigation_blocked,
            status: NavigationBlockerStatus::Unblocked,
            pending_location: None,
        }
    }

    pub fn set_blocked(&mut self, blocked: bool) {
        self.is_navigation_blocked = blocked;
        if !blocked {
            self.status = NavigationBlockerStatus::Unblocked;
            self.pending_location = None;
        }
    }

    /// Attempts navigation; returns `true` if allowed immediately, `false` if blocked.
    pub fn attempt_navigate(&mut self, target_location: &str) -> bool {
        if self.is_navigation_blocked {
            self.status = NavigationBlockerStatus::Blocked;
            self.pending_location = Some(target_location.to_string());
            false
        } else {
            self.status = NavigationBlockerStatus::Unblocked;
            self.pending_location = None;
            true
        }
    }

    /// Proceeds with the pending blocked navigation and returns the target URL if any.
    pub fn proceed(&mut self) -> Option<String> {
        if self.status != NavigationBlockerStatus::Blocked {
            return None;
        }
        self.status = NavigationBlockerStatus::Proceeding;
        let target = self.pending_location.take();
        self.status = NavigationBlockerStatus::Unblocked;
        target
    }

    pub fn reset(&mut self) {
        self.status = NavigationBlockerStatus::Unblocked;
        self.pending_location = None;
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-focus-last-active-element.ts
/// Tracks the previously focused element ID and restores it on demand (matching `requestIdleCallback`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusLastActiveElementState {
    pub last_active_element_id: Option<String>,
    pub pending_focus_element_id: Option<String>,
}

impl FocusLastActiveElementState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_element(&mut self, active_element_id: Option<String>) {
        self.last_active_element_id = active_element_id;
    }

    /// Schedules focus restoration for the saved element if one was recorded.
    pub fn focus_element(&mut self) -> bool {
        if self.last_active_element_id.is_some() {
            self.pending_focus_element_id = self.last_active_element_id.clone();
            true
        } else {
            false
        }
    }

    /// Executes the scheduled idle callback, returning the element ID to focus and clearing state.
    pub fn flush_idle_focus(&mut self) -> Option<String> {
        let target = self.pending_focus_element_id.take();
        if target.is_some() {
            self.last_active_element_id = None;
        }
        target
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-outside-click.ts
/// Tracks a container element and fires when a click event targets a node outside it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutsideClickState {
    pub container_id: Option<String>,
}

impl OutsideClickState {
    pub fn new(container_id: Option<String>) -> Self {
        Self { container_id }
    }

    /// Returns `true` when `callback` should fire according to `ref.current && !ref.current.contains(target)`.
    pub fn should_trigger<F>(&self, target_id: &str, contains: F) -> bool
    where
        F: FnOnce(&str, &str) -> bool,
    {
        match &self.container_id {
            Some(container_id) => !contains(container_id, target_id),
            None => false,
        }
    }

    pub fn handle_click<F, C>(&self, target_id: &str, contains: F, on_outside_click: C) -> bool
    where
        F: FnOnce(&str, &str) -> bool,
        C: FnOnce(&str),
    {
        if self.should_trigger(target_id, contains) {
            on_outside_click(target_id);
            true
        } else {
            false
        }
    }
}
