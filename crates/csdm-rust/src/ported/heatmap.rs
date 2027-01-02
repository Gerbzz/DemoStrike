// Ported from: rust-candidate/ported/match-heatmap.tsx
// Ported from: rust-candidate/ported/export-heatmap-button.tsx

use serde::{Deserialize, Serialize};

use super::radar::{
    CalibratedMap, RadarLevel, get_scaled_coordinate_x, get_scaled_coordinate_y,
};
use super::types::HeatmapPoint;

// ---------------------------------------------------------------------------
// Match Heatmap Filters & Spatial Bin Grid (`match-heatmap.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum HeatmapEventKey {
    #[default]
    Kills,
    Deaths,
    Shots,
    Smoke,
    Flashbang,
    HeGrenade,
    Molotov,
    Decoy,
}

pub const HEATMAP_EVENT_OPTIONS: &[(HeatmapEventKey, &str)] = &[
    (HeatmapEventKey::Kills, "Kills (attacker position)"),
    (HeatmapEventKey::Deaths, "Deaths (victim position)"),
    (HeatmapEventKey::Shots, "Shots fired"),
    (HeatmapEventKey::Smoke, "Smoke detonations"),
    (HeatmapEventKey::Flashbang, "Flashbang detonations"),
    (HeatmapEventKey::HeGrenade, "HE grenade detonations"),
    (HeatmapEventKey::Molotov, "Molotov / Incendiary"),
    (HeatmapEventKey::Decoy, "Decoy detonations"),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFilters {
    pub event: HeatmapEventKey,
    pub round: Option<i32>,
    pub side: Option<String>,
    pub team: Option<String>,
    pub player_steam_id: Option<String>,
    pub radar_level: RadarLevel,
    pub radius_px: u32,
    pub blur_px: u32,
    pub alpha: f64,
}

impl Default for MatchHeatmapFilters {
    fn default() -> Self {
        Self {
            event: HeatmapEventKey::Kills,
            round: None,
            side: None,
            team: None,
            player_steam_id: None,
            radar_level: RadarLevel::Upper,
            radius_px: 28,
            blur_px: 18,
            alpha: 0.85,
        }
    }
}

impl MatchHeatmapFilters {
    pub fn reset(&mut self) {
        self.round = None;
        self.side = None;
        self.team = None;
        self.player_steam_id = None;
        self.radar_level = RadarLevel::Upper;
        self.radius_px = 28;
        self.blur_px = 18;
        self.alpha = 0.85;
    }

    pub fn side_numbers(&self) -> Vec<i32> {
        match self.side.as_deref() {
            Some("CT") => vec![3],
            Some("T") => vec![2],
            _ => Vec::new(),
        }
    }
}

/// 2D spatial bin grid projected from world coordinates onto calibrated 1024x1024 radar space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatmapBinGrid {
    pub cols: usize,
    pub rows: usize,
    pub radar_size: f64,
    pub bins: Vec<u32>,
    pub total_points: usize,
    pub max_bin_count: u32,
}

impl HeatmapBinGrid {
    pub fn from_world_points(
        map: &CalibratedMap,
        points: &[HeatmapPoint],
        cols: usize,
        rows: usize,
    ) -> Self {
        let cols = cols.max(1);
        let rows = rows.max(1);
        let radar_size = f64::from(map.radar_size.max(1));
        let mut bins = vec![0u32; cols * rows];
        let mut total_points = 0usize;
        let mut max_bin_count = 0u32;

        for pt in points {
            if !pt.x.is_finite() || !pt.y.is_finite() {
                continue;
            }
            let px = get_scaled_coordinate_x(map, radar_size, pt.x);
            let py = get_scaled_coordinate_y(map, radar_size, pt.y);
            if !px.is_finite() || !py.is_finite() {
                continue;
            }
            let col = ((px / radar_size) * (cols as f64)).floor() as isize;
            let row = ((py / radar_size) * (rows as f64)).floor() as isize;
            if col >= 0 && (col as usize) < cols && row >= 0 && (row as usize) < rows {
                let idx = (row as usize) * cols + (col as usize);
                bins[idx] = bins[idx].saturating_add(1);
                max_bin_count = max_bin_count.max(bins[idx]);
                total_points += 1;
            }
        }

        Self {
            cols,
            rows,
            radar_size,
            bins,
            total_points,
            max_bin_count,
        }
    }

    pub fn bin_count(&self, col: usize, row: usize) -> u32 {
        if col < self.cols && row < self.rows {
            self.bins[row * self.cols + col]
        } else {
            0
        }
    }

    pub fn normalized_density(&self, col: usize, row: usize) -> f64 {
        if self.max_bin_count == 0 {
            0.0
        } else {
            f64::from(self.bin_count(col, row)) / f64::from(self.max_bin_count)
        }
    }
}

pub fn heatmap_empty_notice(
    event: HeatmapEventKey,
    shots_recorded: bool,
    positions_recorded: bool,
) -> &'static str {
    if event == HeatmapEventKey::Shots && !shots_recorded {
        "Weapon-fire coordinates were not recorded in this demo import."
    } else if matches!(event, HeatmapEventKey::Kills | HeatmapEventKey::Deaths)
        && !positions_recorded
    {
        "No player position samples were recorded at combat ticks for these filters."
    } else {
        "No recorded coordinates match the selected heatmap filters."
    }
}

// ---------------------------------------------------------------------------
// Export Heatmap Button & Safe Alpha Crop (`export-heatmap-button.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedHeatmapPng {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlphaCropRect {
    pub min_x: usize,
    pub min_y: usize,
    pub width: usize,
    pub height: usize,
}

/// Faithful Rust port of `cropCanvasSafely()` bounds detection from `export-heatmap-button.tsx`.
/// Scans an RGBA8 buffer (`rgba.len() == width * height * 4`) for non-zero alpha pixels.
pub fn compute_non_transparent_bounds(
    rgba: &[u8],
    width: usize,
    height: usize,
) -> Option<AlphaCropRect> {
    if width == 0 || height == 0 || rgba.len() < width * height * 4 {
        return None;
    }
    let mut min_x = width;
    let mut min_y = height;
    let mut max_x: Option<usize> = None;
    let mut max_y: Option<usize> = None;

    for y in 0..height {
        for x in 0..width {
            let alpha = rgba[(y * width + x) * 4 + 3];
            if alpha > 0 {
                if x < min_x {
                    min_x = x;
                }
                if y < min_y {
                    min_y = y;
                }
                max_x = Some(max_x.map_or(x, |m| m.max(x)));
                max_y = Some(max_y.map_or(y, |m| m.max(y)));
            }
        }
    }

    let (Some(mx), Some(my)) = (max_x, max_y) else {
        return None;
    };
    Some(AlphaCropRect {
        min_x,
        min_y,
        width: mx - min_x + 1,
        height: my - min_y + 1,
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportHeatmapState {
    pub point_count: usize,
    pub busy: bool,
    pub saved_path: String,
    pub error: String,
}

impl ExportHeatmapState {
    pub fn is_disabled(&self) -> bool {
        self.busy || self.point_count == 0
    }

    pub fn on_points_changed(&mut self, next_count: usize) {
        self.point_count = next_count;
        self.error.clear();
        self.saved_path.clear();
    }
}
