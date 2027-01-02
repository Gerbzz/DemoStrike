// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/timeline/timestamp-item.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/timeline/use-timeline.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/toasts-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/toasts-provider.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/toasts/use-show-toast.ts
//! Timeline layout/pan/zoom state machine and toast notification queue state machine.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::types::UiComponentError;

// --- timeline/timestamp-item.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimestampItemModel {
    pub minutes: u32,
    pub label: String,
    pub transform: String,
}

pub fn build_timestamp_item(minutes: u32) -> TimestampItemModel {
    TimestampItemModel {
        minutes,
        label: format!("{minutes} min"),
        transform: TIMELINE_SCALE_STYLE_TRANSFORM.to_string(),
    }
}

// --- timeline/use-timeline.tsx ---

pub const TIMELINE_SCALE_STYLE_TRANSFORM: &str = "scaleX(var(--scale-x))";
pub const TIMELINE_SECONDS_PER_PIXEL: f64 = 1.0;
pub const TIMELINE_BLOCK_DURATION_MINUTES: u32 = 2;
pub const TIMELINE_ZOOM_FACTOR: f64 = 1.2;
pub const TIMELINE_MIN_SCALE: f64 = 1.0;
pub const TIMELINE_MAX_SCALE: f64 = 20.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimelineDimension {
    Px(f64),
    Auto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineItem {
    pub start_tick: u64,
    pub end_tick: u64,
    pub width: TimelineDimension,
    pub height: TimelineDimension,
    pub x: f64,
    pub y: Option<f64>,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineGroup {
    pub id: String,
    pub label: Option<String>,
    pub items: Vec<TimelineItem>,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionedTimelineItem {
    pub key: String,
    pub left: f64,
    pub top: f64,
    pub width: TimelineDimension,
    pub height: TimelineDimension,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PositionedTimelineGroup {
    pub id: String,
    pub height: f64,
    pub items: Vec<PositionedTimelineItem>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimelineState {
    ticks_per_second: f64,
    tick_count: u64,
    pixels_per_tick: f64,
    block_duration_seconds: f64,
    block_width: f64,
    ticks_per_block: f64,
    block_count: u64,
    position_x: f64,
    pan_start_x: f64,
    pan_temp_position_x: f64,
    scale: f64,
    is_dragging: bool,
}

impl TimelineState {
    pub fn new(ticks_per_second: f64, tick_count: u64) -> Result<Self, UiComponentError> {
        if !ticks_per_second.is_finite() || ticks_per_second <= 0.0 {
            return Err(UiComponentError::InvalidTicksPerSecond(ticks_per_second));
        }
        let pixels_per_tick = 1.0 / (TIMELINE_SECONDS_PER_PIXEL * ticks_per_second);
        let block_duration_seconds = f64::from(TIMELINE_BLOCK_DURATION_MINUTES * 60);
        let block_width = block_duration_seconds / TIMELINE_SECONDS_PER_PIXEL;
        let ticks_per_block = block_duration_seconds * ticks_per_second;
        let block_count = if tick_count == 0 {
            0
        } else {
            (tick_count as f64 / ticks_per_block).ceil() as u64
        };
        Ok(Self {
            ticks_per_second,
            tick_count,
            pixels_per_tick,
            block_duration_seconds,
            block_width,
            ticks_per_block,
            block_count,
            position_x: 0.0,
            pan_start_x: 0.0,
            pan_temp_position_x: 0.0,
            scale: TIMELINE_MIN_SCALE,
            is_dragging: false,
        })
    }

    pub fn ticks_per_second(&self) -> f64 {
        self.ticks_per_second
    }

    pub fn pixels_per_tick(&self) -> f64 {
        self.pixels_per_tick
    }

    pub fn block_width(&self) -> f64 {
        self.block_width
    }

    pub fn block_count(&self) -> u64 {
        self.block_count
    }

    pub fn timeline_width(&self, wrapper_width: f64) -> f64 {
        (self.block_count as f64 * self.block_width).max(wrapper_width)
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn css_scale_x(&self) -> f64 {
        1.0 / self.scale
    }

    pub fn position_x(&self) -> f64 {
        self.position_x
    }

    pub fn is_dragging(&self) -> bool {
        self.is_dragging
    }

    pub fn transform_css(&self) -> String {
        format!("translateX({}px) scaleX({})", self.position_x, self.scale)
    }

    /// Mirrors the `onWheel` zoom handler in `use-timeline.tsx`.
    pub fn apply_wheel_zoom(
        &mut self,
        delta_y: f64,
        client_x: f64,
        timeline_rect_x: f64,
        wrapper_right: f64,
        unscaled_timeline_width: f64,
        wrapper_left: f64,
    ) -> bool {
        let delta = -delta_y;
        let next_scale = if delta > 0.0 {
            self.scale * TIMELINE_ZOOM_FACTOR
        } else {
            self.scale / TIMELINE_ZOOM_FACTOR
        }
        .max(TIMELINE_MIN_SCALE);

        if next_scale > TIMELINE_MAX_SCALE {
            return false;
        }

        let offset_x = (client_x - timeline_rect_x) / self.scale;
        let scale_diff = next_scale - self.scale;
        let mut next_position_x = (self.position_x - offset_x * scale_diff).min(0.0);

        let timeline_right = wrapper_left + next_position_x + unscaled_timeline_width * next_scale;
        let wrapper_right_offset = wrapper_right - timeline_right;
        if wrapper_right_offset > 0.0 {
            next_position_x = (next_position_x + wrapper_right_offset).min(0.0);
        }

        self.scale = next_scale;
        self.position_x = next_position_x;
        true
    }

    pub fn on_mouse_down(&mut self, button: u8, client_x: f64) -> bool {
        if button != 0 {
            return false;
        }
        self.is_dragging = true;
        self.pan_start_x = client_x;
        self.pan_temp_position_x = self.position_x;
        true
    }

    pub fn on_mouse_move(
        &mut self,
        client_x: f64,
        wrapper_width: f64,
        scaled_timeline_width: f64,
    ) -> bool {
        if !self.is_dragging {
            return false;
        }
        let offset_x = client_x - self.pan_start_x;
        let next_position_x = self.position_x + offset_x;
        let min_position_x = wrapper_width - scaled_timeline_width;
        if next_position_x > 0.0 || next_position_x < min_position_x {
            return false;
        }
        self.pan_temp_position_x = next_position_x;
        true
    }

    pub fn on_mouse_up(&mut self) {
        if self.is_dragging {
            self.position_x = self.pan_temp_position_x;
        }
        self.is_dragging = false;
    }

    /// Computes tick at `client_x` for `handleContextMenu`.
    pub fn tick_at_client_x(&mut self, client_x: f64, timeline_rect_x: f64) -> u64 {
        self.is_dragging = false;
        let pixels_from_start = (client_x - timeline_rect_x) / self.scale;
        if pixels_from_start <= 0.0 {
            return 0;
        }
        (pixels_from_start / self.pixels_per_tick).ceil() as u64
    }

    pub fn build_timestamps_group(&self) -> TimelineGroup {
        let mut items = Vec::new();
        let mut block_number: u32 = 0;
        let step = self.ticks_per_block.max(1.0) as u64;
        let mut tick = 0_u64;
        while tick < self.tick_count {
            let item_model = build_timestamp_item(block_number * TIMELINE_BLOCK_DURATION_MINUTES);
            items.push(TimelineItem {
                start_tick: tick,
                end_tick: tick,
                width: TimelineDimension::Auto,
                height: TimelineDimension::Auto,
                x: tick as f64 * self.pixels_per_tick,
                y: None,
                label: item_model.label,
            });
            block_number = block_number.saturating_add(1);
            tick = tick.saturating_add(step);
        }

        TimelineGroup {
            id: "timestamps".to_string(),
            label: None,
            items,
            height: 20.0,
        }
    }

    pub fn vertical_line_positions(&self) -> Vec<f64> {
        let count = self.build_timestamps_group().items.len();
        (0..=count)
            .map(|index| self.block_width * index as f64)
            .collect()
    }

    pub fn layout_groups(&self, groups: &[TimelineGroup]) -> Vec<PositionedTimelineGroup> {
        let mut current_y = 0.0;
        let mut out = Vec::with_capacity(groups.len());
        for group in groups {
            let items = group
                .items
                .iter()
                .enumerate()
                .map(|(index, item)| PositionedTimelineItem {
                    key: format!("{}-{}-{}-{}", group.id, item.start_tick, item.end_tick, index),
                    left: item.x,
                    top: item.y.map_or(current_y, |dy| current_y + dy),
                    width: item.width.clone(),
                    height: item.height.clone(),
                    label: item.label.clone(),
                })
                .collect();
            out.push(PositionedTimelineGroup {
                id: group.id.clone(),
                height: group.height,
                items,
            });
            current_y += group.height;
        }
        out
    }

    pub fn block_duration_seconds(&self) -> f64 {
        self.block_duration_seconds
    }
}

// --- toasts/toasts-context.ts, toasts-provider.tsx, use-show-toast.ts ---

pub const DEFAULT_TOAST_DURATION_MS: u64 = 5000;
pub const TOAST_TRANSITION_DURATION_MS: u32 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastType {
    Info,
    Success,
    Error,
    Warning,
}

impl ToastType {
    pub const fn icon_name(self) -> Option<&'static str> {
        match self {
            Self::Info => None,
            Self::Success => Some("check-circle"),
            Self::Error => Some("times-circle"),
            Self::Warning => Some("exclamation-triangle"),
        }
    }

    pub const fn color_class(self) -> Option<&'static str> {
        match self {
            Self::Info => None,
            Self::Success => Some("text-green-500"),
            Self::Error => Some("text-red-500"),
            Self::Warning => Some("text-orange-500"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Toast {
    pub id: String,
    pub content: String,
    pub toast_type: Option<ToastType>,
    pub has_on_click: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowToastOptions {
    pub id: Option<String>,
    pub content: String,
    pub toast_type: Option<ToastType>,
    #[serde(default)]
    pub has_on_click: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ToastTimer {
    started_at_ms: u64,
    ms_remaining: u64,
    paused: bool,
}

/// Queue and pause/resume timer state machine mirroring `ToastsProvider`.
#[derive(Debug, Clone, Default)]
pub struct ToastsManager {
    toasts: Vec<Toast>,
    timers: HashMap<String, ToastTimer>,
    next_auto_id: u64,
}

impl ToastsManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn toasts(&self) -> &[Toast] {
        &self.toasts
    }

    pub fn remaining_ms(&self, toast_id: &str) -> Option<u64> {
        self.timers.get(toast_id).map(|t| t.ms_remaining)
    }

    pub fn show_toast(&mut self, options: ShowToastOptions, now_ms: u64) -> String {
        let toast_id = options.id.unwrap_or_else(|| {
            self.next_auto_id += 1;
            format!("toast-{}", self.next_auto_id)
        });
        let existed = self.timers.contains_key(&toast_id)
            || self.toasts.iter().any(|t| t.id == toast_id);

        self.timers.insert(
            toast_id.clone(),
            ToastTimer {
                started_at_ms: now_ms,
                ms_remaining: DEFAULT_TOAST_DURATION_MS,
                paused: false,
            },
        );

        let toast = Toast {
            id: toast_id.clone(),
            content: options.content,
            toast_type: options.toast_type,
            has_on_click: options.has_on_click,
        };

        if existed {
            for existing in &mut self.toasts {
                if existing.id == toast_id {
                    *existing = toast.clone();
                }
            }
        } else {
            self.toasts.push(toast);
        }

        toast_id
    }

    pub fn remove_toast(&mut self, toast_id: &str) -> bool {
        self.timers.remove(toast_id);
        let before = self.toasts.len();
        self.toasts.retain(|t| t.id != toast_id);
        self.toasts.len() != before
    }

    pub fn pause_toast(&mut self, toast_id: &str, now_ms: u64) {
        if let Some(timer) = self.timers.get_mut(toast_id)
            && !timer.paused
        {
            let elapsed = now_ms.saturating_sub(timer.started_at_ms);
            timer.ms_remaining = timer.ms_remaining.saturating_sub(elapsed);
            timer.paused = true;
        }
    }

    pub fn resume_toast(&mut self, toast_id: &str, now_ms: u64) {
        if let Some(timer) = self.timers.get_mut(toast_id)
            && timer.paused
        {
            timer.started_at_ms = now_ms;
            timer.paused = false;
        }
    }

    /// Expires all unpaused toasts whose remaining duration elapsed at `now_ms`.
    pub fn tick(&mut self, now_ms: u64) -> Vec<String> {
        let expired: Vec<String> = self
            .timers
            .iter()
            .filter_map(|(id, timer)| {
                if timer.paused {
                    return None;
                }
                let elapsed = now_ms.saturating_sub(timer.started_at_ms);
                if elapsed >= timer.ms_remaining {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();

        for id in &expired {
            self.remove_toast(id);
        }
        expired
    }

    /// Mirrors toast click: returns whether `onClick` should fire, then removes the toast.
    pub fn click_toast(&mut self, toast_id: &str) -> bool {
        let should_invoke = self
            .toasts
            .iter()
            .find(|t| t.id == toast_id)
            .is_some_and(|t| t.has_on_click);
        self.remove_toast(toast_id);
        should_invoke
    }

    /// Mirrors default `ToastsContext` error before a provider is mounted.
    pub fn require_provider(manager: Option<&mut Self>) -> Result<&mut Self, UiComponentError> {
        manager.ok_or(UiComponentError::ToastNotImplemented)
    }
}
