//! Pure-Rust models, coordinate math, pixel cropping, and state machines for
//! `ui/components/heatmap/*`.

use serde::{Deserialize, Serialize};

use super::types::{
    get_scaled_coordinate_x, get_scaled_coordinate_y, BombPlantPhase, ButtonVariant,
    ComponentError, FileFilter, Game, HeatmapEvent, HeatmapTimeRange, MapInfo, Point, RadarLevel,
    TeamNumber,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/clamp-heatmap-time-range.ts

/// Keeps a time range inside the duration of the rounds it applies to.
/// An end reaching the longest round is stored as `None` (until the end of the round)
/// so that it follows the rounds selection.
pub fn clamp_heatmap_time_range(time_range: HeatmapTimeRange, max_seconds: i64) -> HeatmapTimeRange {
    let end_seconds = match time_range.end_seconds {
        Some(end) if end < max_seconds => Some(end),
        _ => None,
    };
    let upper = end_seconds.unwrap_or(max_seconds);
    let start_seconds = time_range.start_seconds.min(upper).max(0);
    HeatmapTimeRange {
        start_seconds,
        end_seconds,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-events.ts

/// DOM event name dispatched to reset heatmap zoom.
pub const RESET_HEATMAP_ZOOM_EVENT: &str = "heatmap-reset-zoom";

/// Event payload mirroring `ResetHeatmapZoom`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResetHeatmapZoomEvent;

impl ResetHeatmapZoomEvent {
    pub const NAME: &'static str = RESET_HEATMAP_ZOOM_EVENT;
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/reset-zoom-button.tsx

/// Button model that dispatches `ResetHeatmapZoomEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetZoomButtonModel {
    pub label: &'static str,
}

impl Default for ResetZoomButtonModel {
    fn default() -> Self {
        Self {
            label: "Reset zoom",
        }
    }
}

impl ResetZoomButtonModel {
    pub fn on_click(&self) -> ResetHeatmapZoomEvent {
        ResetHeatmapZoomEvent
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-filters.tsx

/// Sidebar container layout configuration for heatmap filter controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapFiltersLayout {
    pub width_px: u32,
    pub min_width_px: u32,
    pub margin_right_px: u32,
    pub gap_y_px: u32,
}

impl Default for HeatmapFiltersLayout {
    fn default() -> Self {
        Self {
            width_px: 400,
            min_width_px: 400,
            margin_right_px: 16,
            gap_y_px: 12,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-context.ts

/// Context state shared across heatmap controls and canvas renderer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatmapContextState {
    pub game: Game,
    pub radar_level: RadarLevel,
    pub map_name: String,
    pub alpha: f64,
    pub blur: f64,
    pub radius: f64,
    pub points: Vec<Point>,
    pub is_implemented: bool,
}

impl Default for HeatmapContextState {
    fn default() -> Self {
        Self {
            game: Game::Cs2,
            radar_level: RadarLevel::Upper,
            map_name: String::new(),
            alpha: 0.0,
            blur: 0.0,
            radius: 0.0,
            points: Vec::new(),
            is_implemented: false,
        }
    }
}

impl HeatmapContextState {
    pub fn fetch_points_stub(&self) -> Result<(), ComponentError> {
        if !self.is_implemented {
            return Err(ComponentError::FetchPointsNotImplemented);
        }
        Ok(())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-provider.tsx

/// Props for constructing a live `HeatmapContextState`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatmapProviderProps {
    pub map_name: String,
    pub game: Game,
    pub radar_level: RadarLevel,
    pub alpha: f64,
    pub blur: f64,
    pub radius: f64,
    pub points: Vec<Point>,
}

impl HeatmapProviderProps {
    pub fn into_context(self) -> HeatmapContextState {
        HeatmapContextState {
            game: self.game,
            radar_level: self.radar_level,
            map_name: self.map_name,
            alpha: self.alpha,
            blur: self.blur,
            radius: self.radius,
            points: self.points,
            is_implemented: true,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-input-opacity.tsx

/// Opacity control configuration bound to `HeatmapContextState.alpha`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatmapInputOpacityModel {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl HeatmapInputOpacityModel {
    pub fn from_context(context: &HeatmapContextState) -> Self {
        Self {
            value: context.alpha,
            min: 0.0,
            max: 1.0,
            step: 0.1,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/input-blur.tsx

/// Blur slider configuration (`min = 1, max = 50`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatmapInputBlurModel {
    pub label: &'static str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
}

impl HeatmapInputBlurModel {
    pub const MIN: f64 = 1.0;
    pub const MAX: f64 = 50.0;

    pub fn from_context(context: &HeatmapContextState) -> Self {
        Self {
            label: "Blur",
            value: context.blur,
            min: Self::MIN,
            max: Self::MAX,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/input-radius.tsx

/// Radius slider configuration (`min = 1, max = 50`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatmapInputRadiusModel {
    pub label: &'static str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
}

impl HeatmapInputRadiusModel {
    pub const MIN: f64 = 1.0;
    pub const MAX: f64 = 50.0;

    pub fn from_context(context: &HeatmapContextState) -> Self {
        Self {
            label: "Radius",
            value: context.radius,
            min: Self::MIN,
            max: Self::MAX,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-plant-phase-select.tsx

/// Option value sentinel for selecting the full round instead of a bomb phase.
pub const WHOLE_ROUND_VALUE: &str = "whole-round";

/// Select option descriptor for `HeatmapPlantPhaseSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlantPhaseOption {
    pub value: String,
    pub label: &'static str,
}

/// Returns all bomb plant phase selector options in upstream order.
pub fn heatmap_plant_phase_options() -> Vec<PlantPhaseOption> {
    vec![
        PlantPhaseOption {
            value: WHOLE_ROUND_VALUE.to_owned(),
            label: "Whole round",
        },
        PlantPhaseOption {
            value: "pre-plant".to_owned(),
            label: "Before the bomb plant",
        },
        PlantPhaseOption {
            value: "post-plant".to_owned(),
            label: "After the bomb plant",
        },
    ]
}

/// Encodes `Option<BombPlantPhase>` into the select control string value.
pub const fn encode_plant_phase(phase: Option<BombPlantPhase>) -> &'static str {
    match phase {
        None => WHOLE_ROUND_VALUE,
        Some(BombPlantPhase::PrePlant) => "pre-plant",
        Some(BombPlantPhase::PostPlant) => "post-plant",
    }
}

/// Decodes a select control string value back into `Option<BombPlantPhase>`.
pub fn decode_plant_phase(value: &str) -> Option<BombPlantPhase> {
    match value {
        "pre-plant" => Some(BombPlantPhase::PrePlant),
        "post-plant" => Some(BombPlantPhase::PostPlant),
        _ => None,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-select-event.tsx

/// Select option descriptor for `HeatmapSelectEvent`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapEventOption {
    pub value: HeatmapEvent,
    pub label: &'static str,
}

/// Returns the display label matching `heatmap-select-event.tsx`.
pub const fn heatmap_event_label(event: HeatmapEvent) -> &'static str {
    match event {
        HeatmapEvent::Kills => "Kills",
        HeatmapEvent::Deaths => "Deaths",
        HeatmapEvent::Shots => "Shots",
        HeatmapEvent::Positions => "Positions",
        HeatmapEvent::HeGrenade => "HE",
        HeatmapEvent::Flashbang => "Flashbang",
        HeatmapEvent::Smoke => "Smoke",
        HeatmapEvent::Molotov => "Molotov",
        HeatmapEvent::Decoy => "Decoy",
    }
}

/// Returns all 9 heatmap event selector options in upstream order.
pub fn heatmap_event_options() -> Vec<HeatmapEventOption> {
    HeatmapEvent::ALL
        .iter()
        .copied()
        .map(|value| HeatmapEventOption {
            value,
            label: heatmap_event_label(value),
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-select-map.tsx

/// Option descriptor for `HeatmapSelectMap`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapMapOption {
    pub value: String,
    pub label: String,
}

/// Builds map select options from `map_names`.
pub fn heatmap_map_options(map_names: &[String]) -> Vec<HeatmapMapOption> {
    map_names
        .iter()
        .map(|name| HeatmapMapOption {
            value: name.clone(),
            label: name.clone(),
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-side-select.tsx

/// Adapts single-side selection from `SideSelect` into the `Vec<TeamNumber>` used by heatmaps.
pub fn adapt_heatmap_side_selection(selected_side: Option<TeamNumber>) -> Vec<TeamNumber> {
    match selected_side {
        None => Vec::new(),
        Some(side) => vec![side],
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap-time-range-slider.tsx

/// Mark positioned on the heatmap time range slider (e.g. bomb plant time).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapSliderMark {
    pub value: i64,
    pub label: String,
}

/// Formats seconds as `M:SS` matching `formatSeconds` in `heatmap-time-range-slider.tsx`.
pub fn format_heatmap_seconds(seconds: i64) -> String {
    let clamped = seconds.max(0);
    let minutes = clamped / 60;
    let remaining = clamped % 60;
    format!("{minutes}:{remaining:02}")
}

/// Interactive state machine for `HeatmapTimeRangeSlider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapTimeRangeSliderState {
    pub time_range: HeatmapTimeRange,
    pub max_seconds: i64,
    pub bomb_plant_seconds: Option<i64>,
    pub draft_value: Option<[i64; 2]>,
}

impl HeatmapTimeRangeSliderState {
    pub fn new(time_range: HeatmapTimeRange, max_seconds: i64, bomb_plant_seconds: Option<i64>) -> Self {
        Self {
            time_range,
            max_seconds,
            bomb_plant_seconds,
            draft_value: None,
        }
    }

    pub fn displayed_value(&self) -> [i64; 2] {
        if let Some(draft) = self.draft_value {
            return draft;
        }
        let clamped = clamp_heatmap_time_range(self.time_range, self.max_seconds);
        [clamped.start_seconds, clamped.end_seconds.unwrap_or(self.max_seconds)]
    }

    pub fn marks(&self) -> Vec<HeatmapSliderMark> {
        let mut marks = Vec::new();
        if let Some(plant) = self.bomb_plant_seconds {
            if plant > 0 && plant < self.max_seconds {
                marks.push(HeatmapSliderMark {
                    value: plant,
                    label: format!("Bomb planted at {}", format_heatmap_seconds(plant)),
                });
            }
        }
        marks
    }

    pub fn on_value_change(&mut self, draft: [i64; 2]) {
        self.draft_value = Some(draft);
    }

    pub fn on_value_committed(&mut self, [start_seconds, end_seconds]: [i64; 2]) -> HeatmapTimeRange {
        self.draft_value = None;
        let committed = HeatmapTimeRange {
            start_seconds,
            end_seconds: if end_seconds >= self.max_seconds {
                None
            } else {
                Some(end_seconds)
            },
        };
        self.time_range = committed;
        committed
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/heatmap.tsx

/// Scaled heatmap point tuple `[x, y, intensity]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScaledHeatmapPoint {
    pub x: f64,
    pub y: f64,
    pub intensity: f64,
}

/// Resolved view state returned by `Heatmap`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HeatmapViewState {
    EmptyMap {
        message: &'static str,
    },
    UnsupportedMap,
    NoDataPoints {
        message: &'static str,
    },
    Ready {
        map: MapInfo,
        game: Game,
        radar_mode: &'static str,
        points: Vec<Point>,
        alpha: f64,
        blur: f64,
        radius: f64,
    },
}

/// Evaluates which view `Heatmap` should render for the given context and known maps.
pub fn resolve_heatmap_view(context: &HeatmapContextState, maps: &[MapInfo]) -> HeatmapViewState {
    if context.map_name.is_empty() {
        return HeatmapViewState::EmptyMap {
            message: "Select a map.",
        };
    }
    let Some(map) = maps.iter().find(|m| m.name == context.map_name) else {
        return HeatmapViewState::UnsupportedMap;
    };
    if context.points.is_empty() {
        return HeatmapViewState::NoDataPoints {
            message: "No data points were found for the current filters.",
        };
    }
    HeatmapViewState::Ready {
        map: map.clone(),
        game: context.game,
        radar_mode: context.radar_level.as_mode_str(),
        points: context.points.clone(),
        alpha: context.alpha,
        blur: context.blur,
        radius: context.radius,
    }
}

/// Projects world points onto zoomed radar canvas space (`[x, y, 1]`).
pub fn scale_heatmap_points(
    map: &MapInfo,
    points: &[Point],
    zoom_scale: f64,
    offset_x: f64,
    offset_y: f64,
) -> Vec<ScaledHeatmapPoint> {
    points
        .iter()
        .map(|point| {
            let base_x = get_scaled_coordinate_x(map, map.radar_size, point.x);
            let base_y = get_scaled_coordinate_y(map, map.radar_size, point.y);
            ScaledHeatmapPoint {
                x: base_x * zoom_scale + offset_x,
                y: base_y * zoom_scale + offset_y,
                intensity: 1.0,
            }
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/export-heatmap-button.tsx

/// Raw RGBA pixel buffer used to crop transparent margins before PNG export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RgbaImage {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>,
}

/// Inclusive pixel bounding box for non-transparent canvas regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CropBounds {
    pub min_x: usize,
    pub min_y: usize,
    pub max_x: usize,
    pub max_y: usize,
}

impl CropBounds {
    pub const fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }

    pub const fn height(self) -> usize {
        self.max_y - self.min_y + 1
    }
}

/// Finds the tight bounding box of pixels with `alpha > 0` and returns the cropped RGBA buffer.
pub fn crop_canvas_transparent_areas(image: &RgbaImage) -> Result<(CropBounds, RgbaImage), ComponentError> {
    let mut min_x = image.width;
    let mut min_y = image.height;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    let mut found = false;

    for y in 0..image.height {
        for x in 0..image.width {
            let idx = (y * image.width + x) * 4 + 3;
            let alpha = image.data.get(idx).copied().unwrap_or(0);
            if alpha > 0 {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    if !found {
        return Err(ComponentError::EmptyCanvasImage);
    }

    let bounds = CropBounds {
        min_x,
        min_y,
        max_x,
        max_y,
    };
    let cw = bounds.width();
    let ch = bounds.height();
    let mut cropped = vec![0u8; cw * ch * 4];
    for y in 0..ch {
        for x in 0..cw {
            let src = ((min_y + y) * image.width + (min_x + x)) * 4;
            let dst = (y * cw + x) * 4;
            cropped[dst..dst + 4].copy_from_slice(&image.data[src..src + 4]);
        }
    }

    Ok((
        bounds,
        RgbaImage {
            width: cw,
            height: ch,
            data: cropped,
        },
    ))
}

/// Save dialog configuration emitted by `ExportHeatmapButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapExportSaveOptions {
    pub default_path: String,
    pub title: String,
    pub filters: Vec<FileFilter>,
    pub button_variant: ButtonVariant,
}

/// Payload for writing exported heatmap base64 PNG bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WriteBase64FilePayload {
    pub file_path: String,
    pub data: String,
}

/// Builds save dialog options matching `ExportHeatmapButton`.
pub fn build_heatmap_export_save_options(timestamp_ms: u64) -> HeatmapExportSaveOptions {
    HeatmapExportSaveOptions {
        default_path: format!("heatmap-{timestamp_ms}.png"),
        title: "Export as PNG".to_owned(),
        filters: vec![FileFilter {
            name: "PNG".to_owned(),
            extensions: vec!["png".to_owned()],
        }],
        button_variant: ButtonVariant::Primary,
    }
}

/// Strips the `data:image/png;base64,` data-URL prefix if present.
pub fn strip_png_data_url_prefix(data_url: &str) -> &str {
    data_url
        .strip_prefix("data:image/png;base64,")
        .unwrap_or(data_url)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/heatmap/clamp-heatmap-time-range.test.ts

    #[test]
    fn clamp_keeps_range_inside_rounds_duration() {
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 10,
                    end_seconds: Some(40),
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 10,
                end_seconds: Some(40),
            }
        );
    }

    #[test]
    fn clamp_keeps_open_end() {
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 10,
                    end_seconds: None,
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 10,
                end_seconds: None,
            }
        );
    }

    #[test]
    fn clamp_opens_end_when_reaching_rounds_duration() {
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 10,
                    end_seconds: Some(60),
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 10,
                end_seconds: None,
            }
        );
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 10,
                    end_seconds: Some(90),
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 10,
                end_seconds: None,
            }
        );
    }

    #[test]
    fn clamp_clamps_start_to_end() {
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 100,
                    end_seconds: None,
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 60,
                end_seconds: None,
            }
        );
        assert_eq!(
            clamp_heatmap_time_range(
                HeatmapTimeRange {
                    start_seconds: 100,
                    end_seconds: Some(120),
                },
                60
            ),
            HeatmapTimeRange {
                start_seconds: 60,
                end_seconds: None,
            }
        );
    }

    #[test]
    fn slider_and_phase_and_event_options() {
        assert_eq!(format_heatmap_seconds(75), "1:15");
        assert_eq!(format_heatmap_seconds(5), "0:05");
        let mut slider = HeatmapTimeRangeSliderState::new(
            HeatmapTimeRange {
                start_seconds: 10,
                end_seconds: None,
            },
            115,
            Some(42),
        );
        assert_eq!(slider.displayed_value(), [10, 115]);
        assert_eq!(slider.marks()[0].label, "Bomb planted at 0:42");
        slider.on_value_change([20, 80]);
        assert_eq!(slider.displayed_value(), [20, 80]);
        let committed = slider.on_value_committed([20, 115]);
        assert_eq!(committed.end_seconds, None);
        assert_eq!(slider.draft_value, None);

        assert_eq!(encode_plant_phase(None), "whole-round");
        assert_eq!(decode_plant_phase("post-plant"), Some(BombPlantPhase::PostPlant));
        assert_eq!(decode_plant_phase("whole-round"), None);
        assert_eq!(heatmap_event_options().len(), 9);
        assert_eq!(adapt_heatmap_side_selection(Some(TeamNumber::CT)), vec![TeamNumber::CT]);
        assert!(adapt_heatmap_side_selection(None).is_empty());
    }

    #[test]
    fn crop_canvas_trims_transparent_margins() {
        let mut data = vec![0u8; 4 * 4 * 4];
        // Opaque pixel at (1, 1) and (2, 3)
        let p1 = (1 * 4 + 1) * 4;
        data[p1..p1 + 4].copy_from_slice(&[255, 0, 0, 255]);
        let p2 = (3 * 4 + 2) * 4;
        data[p2..p2 + 4].copy_from_slice(&[0, 255, 0, 128]);
        let img = RgbaImage {
            width: 4,
            height: 4,
            data,
        };
        let (bounds, cropped) = crop_canvas_transparent_areas(&img).unwrap();
        assert_eq!(bounds, CropBounds { min_x: 1, min_y: 1, max_x: 2, max_y: 3 });
        assert_eq!(cropped.width, 2);
        assert_eq!(cropped.height, 3);
        assert_eq!(&cropped.data[0..4], &[255, 0, 0, 255]);
        assert_eq!(strip_png_data_url_prefix("data:image/png;base64,AAAA"), "AAAA");
    }

    #[test]
    fn resolve_view_and_scale_points() {
        let mut ctx = HeatmapContextState::default();
        assert!(ctx.fetch_points_stub().is_err());
        assert!(matches!(resolve_heatmap_view(&ctx, &[]), HeatmapViewState::EmptyMap { .. }));

        let map = MapInfo {
            name: "de_inferno".to_owned(),
            pos_x: -2087.0,
            pos_y: 3870.0,
            scale: 4.9,
            radar_size: 1024.0,
        };
        ctx.map_name = "de_unknown".to_owned();
        assert_eq!(resolve_heatmap_view(&ctx, std::slice::from_ref(&map)), HeatmapViewState::UnsupportedMap);
        ctx.map_name = "de_inferno".to_owned();
        assert!(matches!(
            resolve_heatmap_view(&ctx, std::slice::from_ref(&map)),
            HeatmapViewState::NoDataPoints { .. }
        ));
        ctx.points.push(Point { x: -2087.0, y: 3870.0 });
        assert!(matches!(
            resolve_heatmap_view(&ctx, std::slice::from_ref(&map)),
            HeatmapViewState::Ready { .. }
        ));
        let scaled = scale_heatmap_points(&map, &ctx.points, 2.0, 10.0, 20.0);
        assert!((scaled[0].x - 10.0).abs() < 1e-9);
        assert!((scaled[0].y - 20.0).abs() < 1e-9);
        assert_eq!(scaled[0].intensity, 1.0);
    }
}
