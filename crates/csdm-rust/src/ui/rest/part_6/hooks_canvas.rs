//! Pure-Rust ports of canvas and drawing hooks (3 upstream files):
//! - `src/ui/hooks/drawing/use-draw-player-death.ts`
//! - `src/ui/hooks/use-interactive-map-canvas.ts`
//! - `src/ui/hooks/use-map-canvas.ts`

use super::shared::{LoadedImageHandle, load_image_from_file_path};
use super::types::{
    CanvasSize, Game, MapInfo, Part6Error, Point2D, RadarLevel, TeamNumber,
    get_scaled_coordinate_x, get_scaled_coordinate_y, get_team_color,
};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-interactive-map-canvas.ts
/// Computes the wheel zoom multiplier matching upstream `getScaleMultiplier`.
pub fn get_scale_multiplier(delta: f64) -> f64 {
    let sign = if delta > 0.0 {
        1.0
    } else if delta < 0.0 {
        -1.0
    } else {
        0.0
    };
    let delta_adjusted = (delta / 128.0).abs().min(0.25);
    1.0 - sign * delta_adjusted
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanvasMouseEventType {
    MouseMove,
    MouseDown,
    MouseUp,
    MouseOut,
}

/// Interactive zoom/pan radar coordinate state machine matching `useInteractiveMapCanvas`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InteractiveMapCanvasState {
    pub map: MapInfo,
    pub lower_radar_offset_x: f64,
    pub lower_radar_offset_y: f64,
    pub wrapper_width: f64,
    pub wrapper_height: f64,
    pub device_pixel_ratio: f64,
    pub canvas_left: f64,
    pub canvas_top: f64,
    pub world_origin_x: f64,
    pub world_origin_y: f64,
    pub screen_origin_pixel_x: f64,
    pub screen_origin_pixel_y: f64,
    pub mouse_world_x: f64,
    pub mouse_world_y: f64,
    pub mouse_pixel_x: f64,
    pub mouse_pixel_y: f64,
    pub canvas_size: CanvasSize,
    pub scale: f64,
    pub is_dragging: bool,
}

impl InteractiveMapCanvasState {
    pub fn new(map: MapInfo, lower_radar_offset_x: f64, lower_radar_offset_y: f64) -> Self {
        Self {
            map,
            lower_radar_offset_x,
            lower_radar_offset_y,
            wrapper_width: 0.0,
            wrapper_height: 0.0,
            device_pixel_ratio: 1.0,
            canvas_left: 0.0,
            canvas_top: 0.0,
            world_origin_x: 0.0,
            world_origin_y: 0.0,
            screen_origin_pixel_x: 0.0,
            screen_origin_pixel_y: 0.0,
            mouse_world_x: 0.0,
            mouse_world_y: 0.0,
            mouse_pixel_x: 0.0,
            mouse_pixel_y: 0.0,
            canvas_size: CanvasSize::default(),
            scale: 1.0,
            is_dragging: false,
        }
    }

    pub fn set_wrapper(&mut self, width: f64, height: f64, device_pixel_ratio: f64) {
        self.wrapper_width = width;
        self.wrapper_height = height;
        self.device_pixel_ratio = device_pixel_ratio.max(0.01);
        self.update_canvas_size();
    }

    pub fn update_canvas_size(&mut self) {
        if self.wrapper_width <= 0.0 && self.wrapper_height <= 0.0 {
            return;
        }
        let dpr = self.device_pixel_ratio.max(0.01);
        let height = self.wrapper_height * dpr;
        let width = self.wrapper_width * dpr;
        let radar_size = self.map.radar_size.max(1.0);
        self.scale = height / dpr / radar_size;
        self.screen_origin_pixel_x = (width / dpr - radar_size * self.scale) / 2.0;
        self.canvas_size = CanvasSize { width, height };
    }

    pub fn pixel_to_world_x(&self, x: f64) -> f64 {
        ((x - self.screen_origin_pixel_x) * (1.0 / self.scale) + self.world_origin_x).floor()
    }

    pub fn pixel_to_world_y(&self, y: f64) -> f64 {
        ((y - self.screen_origin_pixel_y) * (1.0 / self.scale) + self.world_origin_y).floor()
    }

    pub fn on_wheel(&mut self, delta_y: f64) {
        self.world_origin_x = self.mouse_world_x;
        self.world_origin_y = self.mouse_world_y;
        self.screen_origin_pixel_x = self.mouse_pixel_x;
        self.screen_origin_pixel_y = self.mouse_pixel_y;
        self.mouse_world_x = self.pixel_to_world_x(self.mouse_pixel_x);
        self.mouse_world_y = self.pixel_to_world_y(self.mouse_pixel_y);

        let multiplier = get_scale_multiplier(delta_y);
        let is_zoom_in = delta_y < 0.0;
        self.scale = if is_zoom_in {
            (self.scale * multiplier).min(5.0)
        } else {
            (self.scale * multiplier).max(0.1)
        };
    }

    pub fn on_mouse_event(&mut self, event_type: CanvasMouseEventType, client_x: f64, client_y: f64) {
        self.mouse_pixel_x = client_x - self.canvas_left;
        self.mouse_pixel_y = client_y - self.canvas_top;
        let last_mouse_world_x = self.mouse_world_x;
        let last_mouse_world_y = self.mouse_world_y;
        self.mouse_world_x = self.pixel_to_world_x(self.mouse_pixel_x);
        self.mouse_world_y = self.pixel_to_world_y(self.mouse_pixel_y);

        match event_type {
            CanvasMouseEventType::MouseDown => {
                self.is_dragging = true;
                self.mouse_world_x = self.pixel_to_world_x(self.mouse_pixel_x);
                self.mouse_world_y = self.pixel_to_world_y(self.mouse_pixel_y);
            }
            CanvasMouseEventType::MouseUp | CanvasMouseEventType::MouseOut => {
                self.is_dragging = false;
            }
            CanvasMouseEventType::MouseMove => {}
        }

        if self.is_dragging && event_type != CanvasMouseEventType::MouseDown {
            self.world_origin_x -= self.mouse_world_x - last_mouse_world_x;
            self.world_origin_y -= self.mouse_world_y - last_mouse_world_y;
            self.mouse_world_x = self.pixel_to_world_x(self.mouse_pixel_x);
            self.mouse_world_y = self.pixel_to_world_y(self.mouse_pixel_y);
        }
    }

    pub fn get_scaled_radar_size(&self) -> f64 {
        (self.map.radar_size * self.scale).floor()
    }

    /// Uses 1024px as the base size so 2048px CS2 radars scale elements consistently.
    pub fn zoomed_size(&self, size: f64) -> f64 {
        (size * self.scale * (self.map.radar_size / 1024.0)).floor()
    }

    pub fn zoomed_x(&self, x: f64) -> f64 {
        ((x - self.world_origin_x) * self.scale + self.screen_origin_pixel_x).floor()
    }

    pub fn zoomed_y(&self, y: f64) -> f64 {
        ((y - self.world_origin_y) * self.scale + self.screen_origin_pixel_y).floor()
    }

    pub fn zoomed_to_radar_x(&self, x: f64, z: f64) -> f64 {
        let mut scaled_x = self.zoomed_x(get_scaled_coordinate_x(&self.map, self.map.radar_size, x));
        let is_on_lower_level = z < self.map.threshold_z;
        if self.map.lower_radar_file_path.is_some() && is_on_lower_level {
            let radar_size = self.get_scaled_radar_size();
            let radar_x = self.zoomed_x(0.0);
            if radar_size != 0.0 {
                let relative_x = (scaled_x - radar_x) / radar_size;
                let scaled_offset_x = self.zoomed_size(self.lower_radar_offset_x);
                scaled_x = radar_x + scaled_offset_x + relative_x * radar_size;
            }
        }
        scaled_x
    }

    pub fn zoomed_to_radar_y(&self, y: f64, z: f64) -> f64 {
        let mut scaled_y = self.zoomed_y(get_scaled_coordinate_y(&self.map, self.map.radar_size, y));
        let is_on_lower_level = z < self.map.threshold_z;
        if self.map.lower_radar_file_path.is_some() && is_on_lower_level {
            let radar_size = self.get_scaled_radar_size();
            let radar_y = self.zoomed_y(0.0);
            if radar_size != 0.0 {
                let relative_y = (scaled_y - radar_y) / radar_size;
                let scaled_offset_y = self.zoomed_size(self.lower_radar_offset_y);
                scaled_y = radar_y + scaled_offset_y + radar_size + relative_y * radar_size;
            }
        }
        scaled_y
    }

    pub fn get_mouse_x(&self) -> f64 {
        self.mouse_pixel_x
    }

    pub fn get_mouse_y(&self) -> f64 {
        self.mouse_pixel_y
    }

    pub fn reset_zoom(&mut self) {
        self.world_origin_x = 0.0;
        self.world_origin_y = 0.0;
        self.screen_origin_pixel_x = 0.0;
        self.screen_origin_pixel_y = 0.0;
        self.update_canvas_size();
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/drawing/use-draw-player-death.ts
/// A stroked straight line segment approximating one `Path2D` diagonal of the death cross.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LineSegment2D {
    pub start: Point2D,
    pub end: Point2D,
}

/// Complete drawing command returned by `draw_player_death`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerDeathDrawCommand {
    pub stroke_style: String,
    pub line_width: f64,
    pub paths: [LineSegment2D; 2],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrawPlayerDeathParams {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub side: TeamNumber,
    pub color: Option<String>,
}

/// Computes the two diagonal `Path2D` strokes and styling matching `useDrawPlayerDeath`.
pub fn draw_player_death(
    interactive_canvas: &InteractiveMapCanvasState,
    params: &DrawPlayerDeathParams,
) -> PlayerDeathDrawCommand {
    let scaled_x = interactive_canvas.zoomed_to_radar_x(params.x, params.z);
    let scaled_y = interactive_canvas.zoomed_to_radar_y(params.y, params.z);
    let cross_size = interactive_canvas.zoomed_size(10.0);
    let cross_center = cross_size / 2.0;

    let stroke_style = params
        .color
        .clone()
        .unwrap_or_else(|| format!("{}7f", get_team_color(params.side)));
    let line_width = interactive_canvas.zoomed_size(4.0);

    let start_x = scaled_x - cross_center;
    let end_x = scaled_x + cross_center;
    let start_y = scaled_y - cross_center;
    let end_y = scaled_y + cross_center;

    PlayerDeathDrawCommand {
        stroke_style,
        line_width,
        paths: [
            LineSegment2D {
                start: Point2D {
                    x: start_x,
                    y: start_y,
                },
                end: Point2D { x: end_x, y: end_y },
            },
            LineSegment2D {
                start: Point2D {
                    x: end_x,
                    y: start_y,
                },
                end: Point2D {
                    x: start_x,
                    y: end_y,
                },
            },
        ],
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-map-canvas.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapCanvasMode {
    Upper,
    Lower,
    Both,
}

/// Recorded draw-image command produced on each animation frame of `MapCanvasState`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadarDrawCommand {
    pub level: RadarLevel,
    pub src: String,
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

/// Pure-Rust state machine for `useMapCanvas` (radar layer loading, RAF focus/blur gating,
/// drag-vs-click suppression, and context-menu dispatch).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapCanvasState {
    pub mode: MapCanvasMode,
    pub game: Game,
    pub upper_radar_image: Option<LoadedImageHandle>,
    pub lower_radar_image: Option<LoadedImageHandle>,
    pub interactive_canvas: InteractiveMapCanvasState,
    pub animation_running: bool,
    pub is_mouse_down: bool,
    pub is_dragging: bool,
    pub frame_count: u64,
}

impl MapCanvasState {
    pub fn new(map: MapInfo, game: Game, mode: MapCanvasMode) -> Self {
        Self {
            mode,
            game,
            upper_radar_image: None,
            lower_radar_image: None,
            interactive_canvas: InteractiveMapCanvasState::new(map, 0.0, 0.0),
            animation_running: false,
            is_mouse_down: false,
            is_dragging: false,
            frame_count: 0,
        }
    }

    pub fn load_radar_images<F>(
        &mut self,
        timestamp_ms: i64,
        mut get_radar_src: F,
    ) -> Result<(), Part6Error>
    where
        F: FnMut(&str, Game, RadarLevel) -> Option<String>,
    {
        let map_name = self.interactive_canvas.map.name.clone();
        if let Some(upper) = get_radar_src(&map_name, self.game, RadarLevel::Upper) {
            self.upper_radar_image = Some(load_image_from_file_path(&upper, timestamp_ms)?);
        }
        if let Some(lower) = get_radar_src(&map_name, self.game, RadarLevel::Lower) {
            self.lower_radar_image = Some(load_image_from_file_path(&lower, timestamp_ms)?);
        }
        Ok(())
    }

    pub fn start_animation(&mut self) {
        self.animation_running = true;
    }

    pub fn on_blur(&mut self) {
        self.animation_running = false;
    }

    pub fn on_focus(&mut self) {
        self.animation_running = true;
    }

    /// Computes radar draw commands for the current frame if the animation loop is active.
    pub fn render_frame(&mut self) -> Vec<RadarDrawCommand> {
        if !self.animation_running {
            return Vec::new();
        }
        self.frame_count += 1;
        let radar_size = self.interactive_canvas.get_scaled_radar_size();
        let x = self.interactive_canvas.zoomed_x(0.0);
        let y = self.interactive_canvas.zoomed_y(0.0);
        let mut commands = Vec::new();

        match self.mode {
            MapCanvasMode::Both => {
                if let Some(upper) = &self.upper_radar_image {
                    commands.push(RadarDrawCommand {
                        level: RadarLevel::Upper,
                        src: upper.src.clone(),
                        x,
                        y,
                        size: radar_size,
                    });
                }
                if let Some(lower) = &self.lower_radar_image {
                    commands.push(RadarDrawCommand {
                        level: RadarLevel::Lower,
                        src: lower.src.clone(),
                        x,
                        y: y + radar_size,
                        size: radar_size,
                    });
                }
            }
            MapCanvasMode::Upper => {
                if let Some(upper) = &self.upper_radar_image {
                    commands.push(RadarDrawCommand {
                        level: RadarLevel::Upper,
                        src: upper.src.clone(),
                        x,
                        y,
                        size: radar_size,
                    });
                }
            }
            MapCanvasMode::Lower => {
                if let Some(lower) = &self.lower_radar_image {
                    commands.push(RadarDrawCommand {
                        level: RadarLevel::Lower,
                        src: lower.src.clone(),
                        x,
                        y,
                        size: radar_size,
                    });
                }
            }
        }

        commands
    }

    pub fn on_mouse_down(&mut self) {
        self.is_mouse_down = true;
    }

    pub fn on_mouse_move(&mut self) {
        if self.is_mouse_down {
            self.is_dragging = true;
        }
    }

    /// Returns `true` when the mouse-up qualifies as a click (not the end of a drag).
    pub fn on_mouse_up(&mut self) -> bool {
        self.is_mouse_down = false;
        if self.is_dragging {
            self.is_dragging = false;
            return false;
        }
        true
    }
}
