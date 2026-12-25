//! Pure-Rust anti-aliased RGBA frame rasterization for 512x512 2D radar PiP clips.
//!
//! Ported and extended from CsThrowBack `src-tauri/src/render/frames.rs`
//! (ADR-7 rule 8): adds tactical calibrated grid fallback, bounce markers,
//! dark casing outlines for legibility, and 2-level altitude-split radar selection.
//!
//! Uses pure-Rust SDF anti-aliased RGBA rasterization plus the already-locked
//! `image` crate (`png` feature) for decoding locally extracted radar PNGs —
//! keeping `Cargo.lock` completely unchanged.

use crate::domain::{TrajPoint, UtilityType, Vec3};
use crate::error::{AppError, AppResult};
use crate::replay2d::maps::{MapCalibration, RADAR_SIZE, is_lower_level, world_to_radar};
use std::path::Path;

pub const RADAR_OUTPUT_SIZE: u32 = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Opaque straight-RGBA8 pixel buffer (`width * height * 4` bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    width: u32,
    height: u32,
    data: Vec<u8>,
}

impl Canvas {
    pub fn new(width: u32, height: u32) -> Option<Self> {
        let len = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        Some(Self {
            width,
            height,
            data: vec![0; len],
        })
    }

    pub fn from_rgba(width: u32, height: u32, data: Vec<u8>) -> AppResult<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px| px.checked_mul(4))
            .ok_or_else(|| AppError::Invalid("canvas dimensions overflow".into()))?;
        if data.len() != expected {
            return Err(AppError::Invalid(format!(
                "canvas buffer has {} bytes, expected {expected}",
                data.len()
            )));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }

    pub fn fill(&mut self, color: RgbaColor) {
        let px = [color.r, color.g, color.b, color.a];
        for chunk in self.data.chunks_exact_mut(4) {
            chunk.copy_from_slice(&px);
        }
    }

    #[inline]
    fn blend_pixel(&mut self, x: i32, y: i32, color: RgbaColor, alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0) * (color.a as f32 / 255.0);
        if a <= 0.001 {
            return;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        let inv = 1.0 - a;
        self.data[idx] = (color.r as f32 * a + self.data[idx] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.data[idx + 1] = (color.g as f32 * a + self.data[idx + 1] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.data[idx + 2] = (color.b as f32 * a + self.data[idx + 2] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        self.data[idx + 3] = 255;
    }

    /// Draws `src` scaled to fill this canvas using bilinear filtering.
    pub fn draw_scaled(&mut self, src: &Canvas, opacity: f32) {
        let dst_w = self.width;
        let dst_h = self.height;
        let src_w = src.width;
        let src_h = src.height;
        if dst_w == 0 || dst_h == 0 || src_w == 0 || src_h == 0 {
            return;
        }
        let op = opacity.clamp(0.0, 1.0);
        for dy in 0..dst_h {
            let sy = (dy as f32 + 0.5) * (src_h as f32 / dst_h as f32) - 0.5;
            let y0 = sy.floor().clamp(0.0, (src_h - 1) as f32) as u32;
            let y1 = (y0 + 1).min(src_h - 1);
            let fy = (sy - y0 as f32).clamp(0.0, 1.0);

            for dx in 0..dst_w {
                let sx = (dx as f32 + 0.5) * (src_w as f32 / dst_w as f32) - 0.5;
                let x0 = sx.floor().clamp(0.0, (src_w - 1) as f32) as u32;
                let x1 = (x0 + 1).min(src_w - 1);
                let fx = (sx - x0 as f32).clamp(0.0, 1.0);

                let sample = |x: u32, y: u32, c: usize| -> f32 {
                    src.data[((y * src_w + x) * 4) as usize + c] as f32
                };
                let bilerp = |c: usize| -> f32 {
                    let top = sample(x0, y0, c) * (1.0 - fx) + sample(x1, y0, c) * fx;
                    let bot = sample(x0, y1, c) * (1.0 - fx) + sample(x1, y1, c) * fx;
                    top * (1.0 - fy) + bot * fy
                };
                let r = bilerp(0).round().clamp(0.0, 255.0) as u8;
                let g = bilerp(1).round().clamp(0.0, 255.0) as u8;
                let b = bilerp(2).round().clamp(0.0, 255.0) as u8;
                let a = (bilerp(3) / 255.0) * op;
                self.blend_pixel(dx as i32, dy as i32, RgbaColor::rgba(r, g, b, 255), a);
            }
        }
    }

    pub fn draw_line_aa(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        width: f32,
        color: RgbaColor,
        alpha: f32,
    ) {
        let half = (width * 0.5).max(0.5);
        let pad = half + 1.5;
        let min_x = (x0.min(x1) - pad).floor().max(0.0) as i32;
        let max_x = (x0.max(x1) + pad).ceil().min((self.width.saturating_sub(1)) as f32) as i32;
        let min_y = (y0.min(y1) - pad).floor().max(0.0) as i32;
        let max_y = (y0.max(y1) + pad).ceil().min((self.height.saturating_sub(1)) as f32) as i32;

        for py in min_y..=max_y {
            for px in min_x..=max_x {
                let d = dist_to_segment(px as f32 + 0.5, py as f32 + 0.5, x0, y0, x1, y1);
                let cov = (half + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, color, alpha * cov);
                }
            }
        }
    }

    /// Strokes a connected polyline without double-blending at round joins.
    pub fn draw_polyline_aa(
        &mut self,
        pts: &[(f32, f32)],
        width: f32,
        color: RgbaColor,
        alpha: f32,
    ) {
        if pts.len() < 2 {
            return;
        }
        let half = (width * 0.5).max(0.5);
        let pad = half + 1.5;
        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for &(x, y) in pts {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let x0 = (min_x - pad).floor().max(0.0) as i32;
        let x1 = (max_x + pad).ceil().min((self.width.saturating_sub(1)) as f32) as i32;
        let y0 = (min_y - pad).floor().max(0.0) as i32;
        let y1 = (max_y + pad).ceil().min((self.height.saturating_sub(1)) as f32) as i32;

        for py in y0..=y1 {
            let cy = py as f32 + 0.5;
            for px in x0..=x1 {
                let cx = px as f32 + 0.5;
                let mut best = f32::INFINITY;
                for seg in pts.windows(2) {
                    let d = dist_to_segment(cx, cy, seg[0].0, seg[0].1, seg[1].0, seg[1].1);
                    if d < best {
                        best = d;
                    }
                }
                let cov = (half + 0.5 - best).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, color, alpha * cov);
                }
            }
        }
    }

    pub fn fill_circle_aa(&mut self, cx: f32, cy: f32, radius: f32, color: RgbaColor, alpha: f32) {
        let r = radius.max(0.5);
        let pad = r + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min((self.width.saturating_sub(1)) as f32) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min((self.height.saturating_sub(1)) as f32) as i32;

        for py in min_y..=max_y {
            let dy = py as f32 + 0.5 - cy;
            for px in min_x..=max_x {
                let dx = px as f32 + 0.5 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, color, alpha * cov);
                }
            }
        }
    }

    pub fn stroke_circle_aa(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_width: f32,
        color: RgbaColor,
        alpha: f32,
    ) {
        let r = radius.max(0.5);
        let half = (stroke_width * 0.5).max(0.5);
        let pad = r + half + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min((self.width.saturating_sub(1)) as f32) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min((self.height.saturating_sub(1)) as f32) as i32;

        for py in min_y..=max_y {
            let dy = py as f32 + 0.5 - cy;
            for px in min_x..=max_x {
                let dx = px as f32 + 0.5 - cx;
                let d = ((dx * dx + dy * dy).sqrt() - r).abs();
                let cov = (half + 0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, color, alpha * cov);
                }
            }
        }
    }

    pub fn fill_diamond_aa(&mut self, cx: f32, cy: f32, radius: f32, color: RgbaColor, alpha: f32) {
        let r = radius.max(0.5);
        let pad = r + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min((self.width.saturating_sub(1)) as f32) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min((self.height.saturating_sub(1)) as f32) as i32;

        for py in min_y..=max_y {
            let dy = (py as f32 + 0.5 - cy).abs();
            for px in min_x..=max_x {
                let dx = (px as f32 + 0.5 - cx).abs();
                // L1 distance scaled to perpendicular Euclidean distance.
                let d = (dx + dy - r) * std::f32::consts::FRAC_1_SQRT_2;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend_pixel(px, py, color, alpha * cov);
                }
            }
        }
    }

    pub fn stroke_diamond_aa(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        stroke_width: f32,
        color: RgbaColor,
        alpha: f32,
    ) {
        let pts = [
            (cx, cy - radius),
            (cx + radius, cy),
            (cx, cy + radius),
            (cx - radius, cy),
            (cx, cy - radius),
        ];
        self.draw_polyline_aa(&pts, stroke_width, color, alpha);
    }

    pub fn stroke_rect_border(
        &mut self,
        inset: f32,
        stroke_width: f32,
        color: RgbaColor,
        alpha: f32,
    ) {
        let w = self.width as f32;
        let h = self.height as f32;
        let pts = [
            (inset, inset),
            (w - inset, inset),
            (w - inset, h - inset),
            (inset, h - inset),
            (inset, inset),
        ];
        self.draw_polyline_aa(&pts, stroke_width, color, alpha);
    }
}

#[inline]
fn dist_to_segment(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let vx = x1 - x0;
    let vy = y1 - y0;
    let len_sq = vx * vx + vy * vy;
    if len_sq <= 1e-6 {
        let dx = px - x0;
        let dy = py - y0;
        return (dx * dx + dy * dy).sqrt();
    }
    let t = (((px - x0) * vx + (py - y0) * vy) / len_sq).clamp(0.0, 1.0);
    let proj_x = x0 + vx * t;
    let proj_y = y0 + vy * t;
    let dx = px - proj_x;
    let dy = py - proj_y;
    (dx * dx + dy * dy).sqrt()
}

pub struct FrameScene<'a> {
    pub map_name: &'a str,
    pub calibration: MapCalibration,
    pub radar_upper: Option<&'a Canvas>,
    pub radar_lower: Option<&'a Canvas>,
    pub trajectory: &'a [TrajPoint],
    pub bounces: &'a [TrajPoint],
    pub throw_pos: Vec3,
    pub detonate_pos: Option<Vec3>,
    pub detonate_tick: Option<i64>,
    pub utility: UtilityType,
    pub tick_rate: f64,
}

pub fn utility_color(utility: UtilityType) -> RgbaColor {
    match utility {
        UtilityType::Smoke => RgbaColor::rgba(148, 163, 184, 255),
        UtilityType::Flash => RgbaColor::rgba(250, 204, 21, 255),
        UtilityType::He => RgbaColor::rgba(248, 113, 113, 255),
        UtilityType::Molotov => RgbaColor::rgba(251, 146, 60, 255),
        UtilityType::Incendiary => RgbaColor::rgba(251, 146, 60, 255),
        UtilityType::Decoy => RgbaColor::rgba(167, 139, 250, 255),
    }
}

/// Loads an extracted radar PNG file into a `Canvas` using the locked `image` crate.
pub fn load_radar_canvas(path: &Path) -> AppResult<Canvas> {
    let img = image::open(path).map_err(|err| {
        AppError::Render(format!(
            "failed to load radar PNG {}: {err}",
            path.display()
        ))
    })?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    Canvas::from_rgba(w, h, rgba.into_raw())
}

/// Interpolates the projectile's 3D world position at `tick`.
pub fn position_at_tick_3d(trajectory: &[TrajPoint], tick: f64) -> Option<Vec3> {
    if trajectory.is_empty() {
        return None;
    }
    if tick <= trajectory[0][0] {
        return Some(Vec3 {
            x: trajectory[0][1],
            y: trajectory[0][2],
            z: trajectory[0][3],
        });
    }
    let last = trajectory[trajectory.len() - 1];
    if tick >= last[0] {
        return Some(Vec3 {
            x: last[1],
            y: last[2],
            z: last[3],
        });
    }
    for w in trajectory.windows(2) {
        let (a, b) = (w[0], w[1]);
        if tick >= a[0] && tick <= b[0] {
            let span = b[0] - a[0];
            let t = if span <= 0.0 {
                0.0
            } else {
                (tick - a[0]) / span
            };
            return Some(Vec3 {
                x: a[1] + (b[1] - a[1]) * t,
                y: a[2] + (b[2] - a[2]) * t,
                z: a[3] + (b[3] - a[3]) * t,
            });
        }
    }
    Some(Vec3 {
        x: last[1],
        y: last[2],
        z: last[3],
    })
}

/// Position of the projectile `(x, y)` at `tick`, linearly interpolated along the trajectory.
pub fn position_at_tick(trajectory: &[TrajPoint], tick: f64) -> Option<(f64, f64)> {
    position_at_tick_3d(trajectory, tick).map(|p| (p.x, p.y))
}

/// Chooses lower or upper radar image based on world altitude `z`.
pub fn select_radar_canvas<'a>(scene: &FrameScene<'a>, z: f64) -> Option<&'a Canvas> {
    if is_lower_level(&scene.calibration, z) {
        scene.radar_lower.or(scene.radar_upper)
    } else {
        scene.radar_upper
    }
}

/// Draws a clean tactical calibrated coordinate grid fallback when no radar PNG is available.
pub fn draw_tactical_grid_fallback(canvas: &mut Canvas, calibration: &MapCalibration) {
    let w = canvas.width() as f32;
    let h = canvas.height() as f32;
    let px_scale = w as f64 / RADAR_SIZE;

    // Deep slate tactical canvas (always opaque).
    canvas.fill(RgbaColor::rgba(13, 17, 23, 255));

    let world_min_x = calibration.pos_x;
    let world_max_x = calibration.pos_x + RADAR_SIZE * calibration.scale;
    let world_max_y = calibration.pos_y;
    let world_min_y = calibration.pos_y - RADAR_SIZE * calibration.scale;

    let minor_step = 512.0_f64;
    let major_step = 1024.0_f64;

    let minor_color = RgbaColor::rgba(42, 54, 72, 255);
    let major_color = RgbaColor::rgba(71, 85, 105, 255);
    let axis_color = RgbaColor::rgba(56, 189, 248, 255);

    let mut wx = (world_min_x / minor_step).ceil() * minor_step;
    while wx <= world_max_x {
        let (rx, _) = world_to_radar(calibration, wx, world_max_y);
        let px = (rx * px_scale) as f32;
        if px >= 0.0 && px <= w {
            let (color, alpha, lw) = if wx.abs() < 1e-6 {
                (axis_color, 0.35, 1.25)
            } else if (wx / major_step).round() * major_step == wx {
                (major_color, 0.72, 1.2)
            } else {
                (minor_color, 0.42, 1.0)
            };
            canvas.draw_line_aa(px, 0.0, px, h, lw, color, alpha);
        }
        wx += minor_step;
    }

    let mut wy = (world_min_y / minor_step).ceil() * minor_step;
    while wy <= world_max_y {
        let (_, ry) = world_to_radar(calibration, world_min_x, wy);
        let py = (ry * px_scale) as f32;
        if py >= 0.0 && py <= h {
            let (color, alpha, lw) = if wy.abs() < 1e-6 {
                (axis_color, 0.35, 1.25)
            } else if (wy / major_step).round() * major_step == wy {
                (major_color, 0.72, 1.2)
            } else {
                (minor_color, 0.42, 1.0)
            };
            canvas.draw_line_aa(0.0, py, w, py, lw, color, alpha);
        }
        wy += minor_step;
    }

    canvas.stroke_rect_border(1.5, 2.0, major_color, 0.7);
}

/// Draws one opaque 2D radar frame at absolute demo `tick` into `canvas`.
pub fn draw_frame(canvas: &mut Canvas, scene: &FrameScene<'_>, tick: f64) {
    let w = canvas.width() as f64;
    let px_scale = w / RADAR_SIZE;
    let proj = |x: f64, y: f64| -> (f32, f32) {
        let (rx, ry) = world_to_radar(&scene.calibration, x, y);
        ((rx * px_scale) as f32, (ry * px_scale) as f32)
    };

    let detonated = scene
        .detonate_tick
        .map(|dt| tick >= dt as f64)
        .unwrap_or(false);

    let current_z = if detonated {
        scene
            .detonate_pos
            .map(|p| p.z)
            .or_else(|| position_at_tick_3d(scene.trajectory, tick).map(|p| p.z))
            .unwrap_or(scene.throw_pos.z)
    } else {
        position_at_tick_3d(scene.trajectory, tick)
            .map(|p| p.z)
            .unwrap_or(scene.throw_pos.z)
    };

    // Background: calibrated radar PNG (upper or lower) or tactical grid fallback.
    if let Some(radar) = select_radar_canvas(scene, current_z) {
        canvas.fill(RgbaColor::rgba(13, 17, 23, 255));
        canvas.draw_scaled(radar, 0.9);
    } else {
        draw_tactical_grid_fallback(canvas, &scene.calibration);
    }

    let color = utility_color(scene.utility);
    let dark = RgbaColor::rgba(13, 17, 23, 255);
    let white = RgbaColor::rgba(255, 255, 255, 255);

    // Trajectory traveled so far (dark casing + utility-colored polyline).
    let mut traveled: Vec<(f32, f32)> = scene
        .trajectory
        .iter()
        .filter(|p| p[0] <= tick)
        .map(|p| proj(p[1], p[2]))
        .collect();

    if !detonated {
        if let Some(cur) = position_at_tick_3d(scene.trajectory, tick) {
            let cur_px = proj(cur.x, cur.y);
            let needs_append = traveled
                .last()
                .map(|last| (last.0 - cur_px.0).abs() > 0.1 || (last.1 - cur_px.1).abs() > 0.1)
                .unwrap_or(false);
            if needs_append {
                traveled.push(cur_px);
            }
        }
    }

    if traveled.len() >= 2 {
        canvas.draw_polyline_aa(&traveled, (6.0 * px_scale as f32).max(3.5), dark, 0.75);
        canvas.draw_polyline_aa(&traveled, (3.5 * px_scale as f32).max(2.0), color, 0.92);
    }

    // Bounce markers for all bounces reached by `tick`.
    for bounce in scene.bounces.iter().filter(|b| b[0] <= tick) {
        let (bx, by) = proj(bounce[1], bounce[2]);
        let r = (5.0 * px_scale as f32).max(3.0);
        canvas.fill_diamond_aa(bx, by, r, RgbaColor::rgba(248, 250, 252, 255), 0.95);
        canvas.stroke_diamond_aa(bx, by, r, (2.0 * px_scale as f32).max(1.25), color, 1.0);
    }

    // Player throw origin marker (dark ring + white core).
    let (tx, ty) = proj(scene.throw_pos.x, scene.throw_pos.y);
    canvas.fill_circle_aa(tx, ty, (8.0 * px_scale as f32).max(4.5), dark, 0.85);
    canvas.fill_circle_aa(tx, ty, (5.5 * px_scale as f32).max(3.0), white, 0.96);

    if detonated {
        if let Some(det) = scene.detonate_pos {
            let (dx, dy) = proj(det.x, det.y);
            let det_tick = scene.detonate_tick.unwrap() as f64;
            let since = ((tick - det_tick) / scene.tick_rate.max(1.0)).max(0.0);
            let (radius_units, fade_secs) = match scene.utility {
                UtilityType::Smoke => (144.0, 18.0),
                UtilityType::Flash => (120.0, 1.2),
                UtilityType::He => (180.0, 0.8),
                UtilityType::Molotov | UtilityType::Incendiary => (150.0, 7.0),
                UtilityType::Decoy => (60.0, 10.0),
            };
            let grow = (since / 0.35).clamp(0.18, 1.0);
            let fade = (1.0 - since / fade_secs).clamp(0.0, 1.0) as f32;
            let radius = (radius_units / scene.calibration.scale * px_scale * grow).max(3.0) as f32;

            canvas.fill_circle_aa(dx, dy, radius, color, 0.36 * fade);
            canvas.stroke_circle_aa(
                dx,
                dy,
                radius,
                (2.5 * px_scale as f32).max(1.8),
                color,
                0.9 * fade,
            );

            // Expanding initial detonation pulse wave (first 0.5 s).
            if since <= 0.5 {
                let pulse_t = (since / 0.5).clamp(0.0, 1.0) as f32;
                let pulse_r = radius * (1.0 + 0.65 * pulse_t);
                let pulse_alpha = (1.0 - pulse_t) * 0.85;
                canvas.stroke_circle_aa(
                    dx,
                    dy,
                    pulse_r,
                    (2.2 * px_scale as f32).max(1.5),
                    white,
                    pulse_alpha,
                );
            }

            // Center impact pip.
            canvas.fill_circle_aa(dx, dy, (3.5 * px_scale as f32).max(2.0), white, 0.95 * fade);
        }
    } else if let Some(pos) = position_at_tick_3d(scene.trajectory, tick) {
        // In-flight projectile marker with outer halo and bright core.
        let (fx, fy) = proj(pos.x, pos.y);
        canvas.fill_circle_aa(fx, fy, (8.0 * px_scale as f32).max(4.5), color, 0.35);
        canvas.fill_circle_aa(fx, fy, (5.0 * px_scale as f32).max(3.0), color, 1.0);
        canvas.fill_circle_aa(fx, fy, (2.2 * px_scale as f32).max(1.5), white, 0.95);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay2d::maps::calibration_for;

    #[test]
    fn interpolation_midpoint() {
        let traj: Vec<TrajPoint> = vec![[0.0, 0.0, 0.0, 10.0], [100.0, 200.0, 400.0, 50.0]];
        let p = position_at_tick_3d(&traj, 50.0).unwrap();
        assert!((p.x - 100.0).abs() < 1e-9);
        assert!((p.y - 200.0).abs() < 1e-9);
        assert!((p.z - 30.0).abs() < 1e-9);
    }

    #[test]
    fn interpolation_clamps_to_ends() {
        let traj: Vec<TrajPoint> = vec![[10.0, 1.0, 2.0, 3.0], [20.0, 3.0, 4.0, 5.0]];
        assert_eq!(position_at_tick(&traj, 0.0), Some((1.0, 2.0)));
        assert_eq!(position_at_tick(&traj, 99.0), Some((3.0, 4.0)));
        assert_eq!(position_at_tick(&[], 5.0), None);
    }

    #[test]
    fn selects_lower_radar_below_altitude_split() {
        let mut upper = Canvas::new(16, 16).unwrap();
        upper.fill(RgbaColor::rgba(0, 255, 0, 255));
        let mut lower = Canvas::new(16, 16).unwrap();
        lower.fill(RgbaColor::rgba(0, 0, 255, 255));

        let cal = calibration_for("de_nuke").unwrap();
        let scene = FrameScene {
            map_name: "de_nuke",
            calibration: cal,
            radar_upper: Some(&upper),
            radar_lower: Some(&lower),
            trajectory: &[
                [100.0, -1000.0, 500.0, -400.0],
                [200.0, -800.0, 400.0, -650.0],
            ],
            bounces: &[],
            throw_pos: Vec3 {
                x: -1000.0,
                y: 500.0,
                z: -400.0,
            },
            detonate_pos: Some(Vec3 {
                x: -800.0,
                y: 400.0,
                z: -650.0,
            }),
            detonate_tick: Some(200),
            utility: UtilityType::Smoke,
            tick_rate: 64.0,
        };

        assert_eq!(select_radar_canvas(&scene, -400.0).unwrap().data()[1], 255);
        assert_eq!(select_radar_canvas(&scene, -650.0).unwrap().data()[2], 255);
    }

    #[test]
    fn draw_frame_renders_flight_bounces_and_detonation_pulse() {
        let mut canvas = Canvas::new(RADAR_OUTPUT_SIZE, RADAR_OUTPUT_SIZE).unwrap();
        let scene = FrameScene {
            map_name: "de_mirage",
            calibration: calibration_for("de_mirage").unwrap(),
            radar_upper: None,
            radar_lower: None,
            trajectory: &[
                [100.0, -1500.0, 200.0, 0.0],
                [150.0, -1000.0, 0.0, 100.0],
                [200.0, -500.0, -200.0, 0.0],
            ],
            bounces: &[[150.0, -1000.0, 0.0, 100.0]],
            throw_pos: Vec3 {
                x: -1500.0,
                y: 200.0,
                z: 0.0,
            },
            detonate_pos: Some(Vec3 {
                x: -500.0,
                y: -200.0,
                z: 0.0,
            }),
            detonate_tick: Some(200),
            utility: UtilityType::Smoke,
            tick_rate: 64.0,
        };

        draw_frame(&mut canvas, &scene, 125.0);
        let in_flight = canvas.data().to_vec();
        assert!(in_flight.chunks_exact(4).all(|px| px[3] == 255));

        draw_frame(&mut canvas, &scene, 200.0);
        let at_detonate = canvas.data().to_vec();
        assert_ne!(in_flight, at_detonate);
    }
}
