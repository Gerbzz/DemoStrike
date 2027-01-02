//! Context menu container, provider state machine, items, separator, and submenu positioning.

use serde::{Deserialize, Serialize};

use super::types::ComponentError;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu.tsx
pub const CONTEXT_MENU_CLASS_NAME: &str =
    "rounded-8 bg-gray-100 p-4 shadow-[0_0_4px_0_var(--color-gray-500)]";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextMenuProps {
    pub item_count: usize,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/separator.tsx
pub const CONTEXT_MENU_SEPARATOR_CLASS_NAME: &str = "my-4 h-px bg-gray-500";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextMenuSeparator;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu-provider.tsx
/// Pointer or computed screen coordinates.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct MenuPosition {
    pub x: f64,
    pub y: f64,
}

/// Dimensions of a menu or viewport rectangle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct MenuSize {
    pub width: f64,
    pub height: f64,
}

/// Computes viewport-clamped top-left coordinates for the context menu wrapper.
/// Matches `useLayoutEffect` in `context-menu-provider.tsx`.
pub fn compute_clamped_menu_position(
    position: MenuPosition,
    menu_size: MenuSize,
    viewport: MenuSize,
) -> MenuPosition {
    let mut x = position.x;
    let mut y = position.y;

    if x + menu_size.width > viewport.width {
        x -= x + menu_size.width - viewport.width;
    }

    if y + menu_size.height > viewport.height {
        y -= y + menu_size.height - viewport.height;
    }

    MenuPosition { x, y }
}

/// State machine mirroring `ContextMenuProvider`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ContextMenuState<T> {
    pub position: MenuPosition,
    pub active_menu: Option<T>,
}

impl<T> ContextMenuState<T> {
    pub fn new() -> Self {
        Self {
            position: MenuPosition::default(),
            active_menu: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.active_menu.is_some()
    }

    /// Mirrors `showContextMenu(event, contextMenu)`.
    pub fn show(&mut self, position: MenuPosition, menu: T) {
        self.position = position;
        self.active_menu = Some(menu);
    }

    /// Mirrors `hideContextMenu()`.
    pub fn hide(&mut self) {
        self.active_menu = None;
    }

    /// Mirrors `window` click listener: returns `true` if `preventDefault` should be called.
    pub fn handle_window_click(&mut self, inside_wrapper: bool) -> bool {
        if self.active_menu.is_none() {
            return false;
        }
        if inside_wrapper {
            true
        } else {
            self.hide();
            false
        }
    }

    /// Mirrors `window` keydown listener: `Escape` hides the menu.
    pub fn handle_key_down(&mut self, key: &str) -> bool {
        if key == "Escape" && self.active_menu.is_some() {
            self.hide();
            true
        } else {
            false
        }
    }

    /// Mirrors `window.navigation` `navigate` listener.
    pub fn handle_navigate(&mut self) {
        self.hide();
    }

    /// Computes final CSS `left`/`top` position for the currently mounted wrapper.
    pub fn clamped_position(&self, menu_size: MenuSize, viewport: MenuSize) -> Option<MenuPosition> {
        self.active_menu
            .as_ref()
            .map(|_| compute_clamped_menu_position(self.position, menu_size, viewport))
    }
}

/// Default unmounted context behavior throwing the upstream errors.
#[derive(Debug, Clone, Copy, Default)]
pub struct UnmountedContextMenu;

impl UnmountedContextMenu {
    pub fn show(&self) -> Result<(), ComponentError> {
        Err(ComponentError::ShowContextMenuNotImplemented)
    }

    pub fn hide(&self) -> Result<(), ComponentError> {
        Err(ComponentError::HideContextMenuNotImplemented)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/use-context-menu.ts
/// Accesses the mounted context menu state or returns `ComponentError::ContextMenuNotMounted`.
pub fn use_context_menu_mut<T>(
    provider: Option<&mut ContextMenuState<T>>,
) -> Result<&mut ContextMenuState<T>, ComponentError> {
    provider.ok_or(ComponentError::ContextMenuNotMounted)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/context-menu-item.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextMenuItemProps {
    pub label: String,
    pub shortcut: Option<String>,
    pub is_disabled: bool,
}

impl ContextMenuItemProps {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            is_disabled: false,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn with_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    /// Mirrors `ContextMenuItem` click behavior: invokes action and hides the active menu.
    pub fn click<T>(&self, menu_state: &mut ContextMenuState<T>) -> bool {
        if self.is_disabled {
            return false;
        }
        menu_state.hide();
        true
    }

    pub fn pointer_class_name(&self) -> &'static str {
        if self.is_disabled {
            "pointer-events-none opacity-50"
        } else {
            "pointer-events-auto opacity-100 hover:text-gray-900"
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/context-menu/sub-context-menu.tsx
pub const SUB_CONTEXT_MENU_HIDE_DELAY_MS: u64 = 100;

/// Bounding rectangle metrics used to position nested submenus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct MenuItemRect {
    pub right: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
}

/// Computes submenu CSS offset relative to its parent menu item.
/// Matches `onMouseEnter` in `sub-context-menu.tsx`.
pub fn compute_submenu_position(
    menu_item_rect: MenuItemRect,
    sub_menu_size: MenuSize,
    viewport: MenuSize,
) -> MenuPosition {
    let mut x = menu_item_rect.width;
    let mut y = 0.0;

    if menu_item_rect.right + sub_menu_size.width > viewport.width {
        x = -sub_menu_size.width;
    }

    if viewport.height - menu_item_rect.bottom < sub_menu_size.height {
        y = -(sub_menu_size.height - menu_item_rect.height);
    }

    MenuPosition { x, y }
}

/// Hover/timeout state machine for `SubContextMenu`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SubContextMenuState {
    pub is_open: bool,
    pub offset: MenuPosition,
    pub pending_hide_ms: Option<u64>,
}

impl SubContextMenuState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn on_mouse_enter(
        &mut self,
        menu_item_rect: MenuItemRect,
        sub_menu_size: MenuSize,
        viewport: MenuSize,
    ) {
        self.pending_hide_ms = None;
        self.is_open = true;
        self.offset = compute_submenu_position(menu_item_rect, sub_menu_size, viewport);
    }

    pub fn on_mouse_leave(&mut self) {
        self.pending_hide_ms = Some(SUB_CONTEXT_MENU_HIDE_DELAY_MS);
    }

    /// Advances the deferred leave timeout by `elapsed_ms`; hides submenu once expired.
    pub fn advance_time(&mut self, elapsed_ms: u64) {
        if let Some(remaining) = self.pending_hide_ms {
            if elapsed_ms >= remaining {
                self.pending_hide_ms = None;
                self.is_open = false;
            } else {
                self.pending_hide_ms = Some(remaining - elapsed_ms);
            }
        }
    }
}
