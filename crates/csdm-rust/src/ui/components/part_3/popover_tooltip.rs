// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/popover/popover.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/tooltip.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/term-tooltip.tsx
//! Popover and tooltip positioning/interaction state machines.

use serde::{Deserialize, Serialize};

use super::types::UiComponentError;

/// Mirrors `@floating-ui/react` `Placement` values used by popover & tooltip.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FloatingPlacement {
    Top,
    TopStart,
    TopEnd,
    Right,
    RightStart,
    RightEnd,
    Bottom,
    BottomStart,
    BottomEnd,
    Left,
    LeftStart,
    LeftEnd,
}

impl FloatingPlacement {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::TopStart => "top-start",
            Self::TopEnd => "top-end",
            Self::Right => "right",
            Self::RightStart => "right-start",
            Self::RightEnd => "right-end",
            Self::Bottom => "bottom",
            Self::BottomStart => "bottom-start",
            Self::BottomEnd => "bottom-end",
            Self::Left => "left",
            Self::LeftStart => "left-start",
            Self::LeftEnd => "left-end",
        }
    }

    pub fn has_alignment(self) -> bool {
        self.as_str().contains('-')
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TooltipPlacement {
    Top,
    Right,
    Bottom,
    Left,
}

impl TooltipPlacement {
    pub const fn arrow_class_name(self) -> &'static str {
        match self {
            Self::Right => "tooltip-right",
            Self::Left => "tooltip-left",
            Self::Top => "tooltip-top",
            Self::Bottom => "tooltip-bottom",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PositionStrategy {
    Absolute,
    Fixed,
}

// --- popover/popover.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopoverOptions {
    pub initial_open: bool,
    pub placement: FloatingPlacement,
    pub modal: bool,
    pub controlled_open: Option<bool>,
    pub open_on_hover: bool,
    pub open_delay_ms: u32,
    pub close_delay_ms: u32,
}

impl Default for PopoverOptions {
    fn default() -> Self {
        Self {
            initial_open: false,
            placement: FloatingPlacement::Top,
            modal: true,
            controlled_open: None,
            open_on_hover: false,
            open_delay_ms: 0,
            close_delay_ms: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopoverMiddlewareConfig {
    pub offset_px: i32,
    pub flip_cross_axis: bool,
    pub flip_padding_px: i32,
    pub flip_fallback_axis_side_direction: String,
    pub shift_padding_px: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PopoverState {
    options: PopoverOptions,
    uncontrolled_open: bool,
    label_id: Option<String>,
    description_id: Option<String>,
    pending_open_change: Option<bool>,
}

impl PopoverState {
    pub fn new(options: PopoverOptions) -> Self {
        let initial = options.initial_open;
        Self {
            options,
            uncontrolled_open: initial,
            label_id: None,
            description_id: None,
            pending_open_change: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.options.controlled_open.unwrap_or(self.uncontrolled_open)
    }

    pub fn is_modal(&self) -> bool {
        self.options.modal
    }

    pub fn click_enabled(&self) -> bool {
        self.options.controlled_open.is_none()
    }

    pub fn middleware(&self) -> PopoverMiddlewareConfig {
        PopoverMiddlewareConfig {
            offset_px: 4,
            flip_cross_axis: self.options.placement.has_alignment(),
            flip_padding_px: 8,
            flip_fallback_axis_side_direction: "end".to_string(),
            shift_padding_px: 4,
        }
    }

    pub fn set_open(&mut self, next_open: bool) {
        if self.options.controlled_open.is_some() {
            self.pending_open_change = Some(next_open);
        } else {
            self.uncontrolled_open = next_open;
            self.pending_open_change = Some(next_open);
        }
    }

    pub fn set_controlled_open(&mut self, controlled: Option<bool>) {
        self.options.controlled_open = controlled;
    }

    pub fn handle_trigger_click(&mut self) {
        if self.click_enabled() {
            self.set_open(!self.is_open());
        }
    }

    pub fn handle_dismiss(&mut self) {
        if self.is_open() {
            self.set_open(false);
        }
    }

    pub fn handle_hover_enter(&mut self) {
        if self.options.open_on_hover && !self.is_open() {
            self.set_open(true);
        }
    }

    pub fn handle_hover_leave(&mut self) {
        if self.options.open_on_hover && self.is_open() {
            self.set_open(false);
        }
    }

    pub fn take_pending_open_change(&mut self) -> Option<bool> {
        self.pending_open_change.take()
    }

    pub fn set_label_id(&mut self, id: Option<String>) {
        self.label_id = id;
    }

    pub fn label_id(&self) -> Option<&str> {
        self.label_id.as_deref()
    }

    pub fn set_description_id(&mut self, id: Option<String>) {
        self.description_id = id;
    }

    pub fn description_id(&self) -> Option<&str> {
        self.description_id.as_deref()
    }

    pub fn require_context(ctx: Option<&Self>) -> Result<&Self, UiComponentError> {
        ctx.ok_or(UiComponentError::MissingPopoverContext)
    }
}

// --- tooltip.tsx ---

pub const DEFAULT_TOOLTIP_DELAY_MS: u32 = 500;
pub const TOOLTIP_OFFSET_PX: i32 = 6;
pub const CLIENT_TOOLTIP_OFFSET_PX: i32 = 16;
pub const AUTO_ALLOWED_PLACEMENTS: &[TooltipPlacement] = &[
    TooltipPlacement::Bottom,
    TooltipPlacement::Left,
    TooltipPlacement::Right,
    TooltipPlacement::Top,
];

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ShiftMiddlewareData {
    pub x: f64,
    pub y: f64,
}

/// Mirrors `getArrowOffset(placement, middlewareData)` in `tooltip.tsx`.
pub fn get_arrow_offset(
    placement: TooltipPlacement,
    shift_data: Option<ShiftMiddlewareData>,
) -> f64 {
    let Some(shift) = shift_data else {
        return 0.0;
    };
    match placement {
        TooltipPlacement::Top | TooltipPlacement::Bottom => -shift.x,
        TooltipPlacement::Left | TooltipPlacement::Right => -shift.y,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TooltipProps {
    pub content: String,
    pub placement: Option<TooltipPlacement>,
    pub delay_ms: u32,
    pub render_in_portal: bool,
    pub is_enabled: bool,
    pub keep_open_on_hover: bool,
}

impl Default for TooltipProps {
    fn default() -> Self {
        Self {
            content: String::new(),
            placement: None,
            delay_ms: DEFAULT_TOOLTIP_DELAY_MS,
            render_in_portal: false,
            is_enabled: true,
            keep_open_on_hover: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TooltipWrapperModel {
    pub placement: TooltipPlacement,
    pub x: f64,
    pub y: f64,
    pub strategy: PositionStrategy,
    pub arrow_offset: f64,
    pub arrow_class_name: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TooltipState {
    pub props: TooltipProps,
    pub is_visible: bool,
}

impl TooltipState {
    pub fn new(props: TooltipProps) -> Self {
        Self {
            props,
            is_visible: false,
        }
    }

    pub fn show(&mut self) {
        if self.props.is_enabled {
            self.is_visible = true;
        }
    }

    pub fn hide(&mut self) {
        self.is_visible = false;
    }

    pub fn uses_auto_placement(&self) -> bool {
        self.props.placement.is_none()
    }

    pub fn build_wrapper(
        &self,
        resolved_placement: TooltipPlacement,
        x: f64,
        y: f64,
        strategy: PositionStrategy,
        shift_data: Option<ShiftMiddlewareData>,
    ) -> Option<TooltipWrapperModel> {
        if !self.props.is_enabled || !self.is_visible {
            return None;
        }
        Some(TooltipWrapperModel {
            placement: resolved_placement,
            x,
            y,
            strategy,
            arrow_offset: get_arrow_offset(resolved_placement, shift_data),
            arrow_class_name: resolved_placement.arrow_class_name().to_string(),
            content: self.props.content.clone(),
        })
    }
}

/// Mirrors `useTooltip` client-point tooltip helper (`offset(16)`, default `placement = 'top'`).
pub fn build_client_point_tooltip(
    content: impl Into<String>,
    is_visible: bool,
    placement: Option<TooltipPlacement>,
    x: f64,
    y: f64,
    shift_data: Option<ShiftMiddlewareData>,
) -> Option<TooltipWrapperModel> {
    if !is_visible {
        return None;
    }
    let placement = placement.unwrap_or(TooltipPlacement::Top);
    Some(TooltipWrapperModel {
        placement,
        x,
        y,
        strategy: PositionStrategy::Absolute,
        arrow_offset: get_arrow_offset(placement, shift_data),
        arrow_class_name: placement.arrow_class_name().to_string(),
        content: content.into(),
    })
}

// --- term-tooltip.tsx ---

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TermTooltipProps {
    pub term: String,
    pub tooltip: TooltipProps,
    pub tab_index: i32,
    pub class_name: String,
}

pub fn build_term_tooltip(term: impl Into<String>, tooltip: TooltipProps) -> TermTooltipProps {
    TermTooltipProps {
        term: term.into(),
        tooltip,
        tab_index: 0,
        class_name: "cursor-help underline decoration-gray-600 decoration-dotted underline-offset-4".to_string(),
    }
}
