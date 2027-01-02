// Ported from: rust-candidate/ported/native-radar-src.ts
// Ported from: rust-candidate/ported/native-selected-radar.ts
// Ported from: rust-candidate/ported/native-map-thumbnail-src.ts
// Ported from: rust-candidate/ported/native-load-image.ts
// Ported from: rust-candidate/ported/native-original-viewer-radar.tsx

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RadarLevel {
    #[default]
    Upper,
    Lower,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibratedMapSpec {
    pub name: &'static str,
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    pub radar_size: u32,
    pub threshold_z: Option<f64>,
}

/// Canonical 11-map CS2 coordinate calibration shared with `src/replay2d/maps.rs`,
/// including corrected `de_cbble` (-3615, 2712, 4.724792) and 2-level Z thresholds.
pub const CALIBRATED_CS2_MAPS: &[CalibratedMapSpec] = &[
    CalibratedMapSpec { name: "de_ancient", pos_x: -2953.0, pos_y: 2164.0, scale: 5.0, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_anubis", pos_x: -2796.0, pos_y: 3328.0, scale: 5.22, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_cache", pos_x: -2000.0, pos_y: 3250.0, scale: 5.5, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_cbble", pos_x: -3615.0, pos_y: 2712.0, scale: 4.724792, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_dust2", pos_x: -2476.0, pos_y: 3239.0, scale: 4.4, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_inferno", pos_x: -2087.0, pos_y: 3870.0, scale: 4.9, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_mirage", pos_x: -3230.0, pos_y: 1713.0, scale: 5.0, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_nuke", pos_x: -3453.0, pos_y: 2887.0, scale: 7.0, radar_size: 1024, threshold_z: Some(-495.0) },
    CalibratedMapSpec { name: "de_overpass", pos_x: -4831.0, pos_y: 1781.0, scale: 5.2, radar_size: 1024, threshold_z: None },
    CalibratedMapSpec { name: "de_train", pos_x: -2308.0, pos_y: 2078.0, scale: 4.082077, radar_size: 1024, threshold_z: Some(-50.0) },
    CalibratedMapSpec { name: "de_vertigo", pos_x: -3168.0, pos_y: 1762.0, scale: 4.0, radar_size: 1024, threshold_z: Some(11700.0) },
];

pub fn lookup_calibrated_cs2_map(map_name: &str) -> Option<&'static CalibratedMapSpec> {
    CALIBRATED_CS2_MAPS.iter().find(|m| m.name == map_name)
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibratedMap {
    pub id: String,
    pub name: String,
    pub game: String,
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    pub radar_size: u32,
    pub threshold_z: Option<f64>,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

pub fn build_calibrated_map(map_name: &str) -> Option<CalibratedMap> {
    let spec = lookup_calibrated_cs2_map(map_name)?;
    Some(CalibratedMap {
        id: map_name.to_string(),
        name: map_name.to_string(),
        game: "CS2".to_string(),
        pos_x: spec.pos_x,
        pos_y: spec.pos_y,
        scale: spec.scale,
        radar_size: spec.radar_size,
        threshold_z: spec.threshold_z,
        radar_file_path: None,
        lower_radar_file_path: None,
        thumbnail_file_path: None,
    })
}

/// Converts Source 2 world X coordinate to radar pixel X (CSDM `getScaledCoordinateX`).
pub fn get_scaled_coordinate_x(map: &CalibratedMap, image_size: f64, x_world: f64) -> f64 {
    let x_offset = x_world - map.pos_x;
    let radar_size = f64::from(map.radar_size.max(1));
    (x_offset / map.scale) * (image_size / radar_size)
}

/// Converts Source 2 world Y coordinate to radar pixel Y (CSDM `getScaledCoordinateY`).
pub fn get_scaled_coordinate_y(map: &CalibratedMap, image_size: f64, y_world: f64) -> f64 {
    let y_offset = map.pos_y - y_world;
    let radar_size = f64::from(map.radar_size.max(1));
    (y_offset / map.scale) * (image_size / radar_size)
}

/// Generates the Spotify-Dark + PWDS Strike Orange 1024x1024 calibrated grid SVG.
pub fn tactical_grid_radar_svg(map_name: &str, radar_level: RadarLevel) -> String {
    let mut lines = String::new();
    for i in 0..=16 {
        let pos = i * 64;
        let major = i % 4 == 0;
        let stroke = if major { "#2e2e2e" } else { "#1d1d1d" };
        let width = if major { "3" } else { "1.5" };
        lines.push_str(&format!(
            r#"<line x1="{pos}" y1="0" x2="{pos}" y2="1024" stroke="{stroke}" stroke-width="{width}"/>"#
        ));
        lines.push_str(&format!(
            r#"<line x1="0" y1="{pos}" x2="1024" y2="{pos}" stroke="{stroke}" stroke-width="{width}"/>"#
        ));
    }
    let safe_label: String = map_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    let level_label = if radar_level == RadarLevel::Lower {
        " · LOWER"
    } else {
        ""
    };
    format!(
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">"##,
            r##"<defs><radialGradient id="g" cx="50%" cy="50%" r="65%"><stop offset="0%" stop-color="#1c1c1c"/><stop offset="100%" stop-color="#0a0a0a"/></radialGradient></defs>"##,
            r##"<rect width="1024" height="1024" fill="url(#g)"/>"##,
            "{lines}",
            r##"<rect x="176" y="192" width="240" height="224" rx="20" fill="#242424" fill-opacity="0.72" stroke="#404040" stroke-width="4"/>"##,
            r##"<rect x="608" y="560" width="256" height="240" rx="20" fill="#242424" fill-opacity="0.72" stroke="#404040" stroke-width="4"/>"##,
            r##"<rect x="448" y="320" width="128" height="360" rx="16" fill="#202020" fill-opacity="0.68" stroke="#363636" stroke-width="3"/>"##,
            r##"<line x1="416" y1="304" x2="608" y2="680" stroke="#f97316" stroke-opacity="0.5" stroke-width="5" stroke-dasharray="14 10"/>"##,
            r##"<circle cx="512" cy="512" r="96" fill="none" stroke="#4a4a4a" stroke-opacity="0.45" stroke-width="3"/>"##,
            r##"<line x1="472" y1="512" x2="552" y2="512" stroke="#f97316" stroke-width="4"/>"##,
            r##"<line x1="512" y1="472" x2="512" y2="552" stroke="#f97316" stroke-width="4"/>"##,
            r##"<circle cx="512" cy="512" r="10" fill="#f97316"/>"##,
            r##"<text x="272" y="322" fill="#b3b3b3" font-family="sans-serif" font-size="68" font-weight="700">B</text>"##,
            r##"<text x="712" y="704" fill="#b3b3b3" font-family="sans-serif" font-size="68" font-weight="700">A</text>"##,
            r##"<text x="28" y="54" fill="#d4d4d4" font-family="sans-serif" font-size="26" font-weight="600">{safe_label}{level_label} · 1024x1024 CALIBRATED</text>"##,
            r##"</svg>"##
        ),
        lines = lines,
        safe_label = safe_label,
        level_label = level_label
    )
}

pub fn is_web_safe_src(src: Option<&str>) -> bool {
    let Some(value) = src else {
        return false;
    };
    value.starts_with("data:")
        || value.starts_with("blob:")
        || value.starts_with("asset:")
        || value.starts_with("http://")
        || value.starts_with("https://")
}

// ---------------------------------------------------------------------------
// In-memory session radar file store (`native-selected-radar.ts`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedRadarEntry {
    pub map_name: String,
    pub file_name: String,
    pub object_url: String,
    pub size_bytes: u64,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectedRadarStore {
    selected: Option<SelectedRadarEntry>,
}

impl SelectedRadarStore {
    pub fn remember(&mut self, entry: SelectedRadarEntry) {
        self.selected = Some(entry);
    }

    pub fn for_map(&self, map_name: &str) -> Option<&SelectedRadarEntry> {
        self.selected.as_ref().filter(|e| e.map_name == map_name)
    }

    pub fn clear(&mut self) {
        self.selected = None;
    }
}

pub fn validate_local_radar_png(
    mime_type: &str,
    size_bytes: u64,
    width: u32,
    height: u32,
) -> Result<(), &'static str> {
    if mime_type != "image/png" || size_bytes > 8 * 1024 * 1024 {
        return Err("Choose a PNG radar smaller than 8 MB.");
    }
    if width != 1024 || height != 1024 {
        return Err("This calibrated view needs a 1024 x 1024 radar PNG.");
    }
    Ok(())
}

/// Ported from `native-radar-src.ts`: resolves radar source for map & level.
pub fn resolve_map_radar_src(
    map_name: Option<&str>,
    radar_level: RadarLevel,
    store: &SelectedRadarStore,
    custom_maps: &[CalibratedMap],
) -> Option<String> {
    let map_name = map_name?;
    if radar_level == RadarLevel::Upper
        && let Some(local) = store.for_map(map_name)
    {
        return Some(local.object_url.clone());
    }
    let existing = custom_maps.iter().find(|m| m.name == map_name);
    let candidate = match radar_level {
        RadarLevel::Lower => existing.and_then(|m| m.lower_radar_file_path.as_deref()),
        RadarLevel::Upper => existing.and_then(|m| m.radar_file_path.as_deref()),
    };
    if is_web_safe_src(candidate) {
        return candidate.map(ToString::to_string);
    }
    let calibrated = lookup_calibrated_cs2_map(map_name);
    if calibrated.is_some() || existing.is_some() {
        if radar_level == RadarLevel::Lower {
            let threshold = existing
                .and_then(|m| m.threshold_z)
                .or_else(|| calibrated.and_then(|c| c.threshold_z));
            if threshold.is_none() {
                return None;
            }
        }
        return Some(format!(
            "data:image/svg+xml;utf8,{}",
            tactical_grid_radar_svg(map_name, radar_level)
        ));
    }
    None
}

/// Ported from `native-map-thumbnail-src.ts`.
pub fn resolve_map_thumbnail_src(map_name: &str, store: &SelectedRadarStore) -> String {
    let safe_name = if map_name.trim().is_empty() {
        "unknown"
    } else {
        map_name.trim()
    };
    if let Some(local) = store.for_map(safe_name) {
        return local.object_url.clone();
    }
    format!(
        "data:image/svg+xml;utf8,{}",
        tactical_grid_radar_svg(safe_name, RadarLevel::Upper)
    )
}

/// Ported from `native-load-image.ts`.
pub fn resolve_image_src(image_path: &str, timestamp_ms: u64) -> String {
    if is_web_safe_src(Some(image_path)) {
        return image_path.to_string();
    }
    let src = if image_path.starts_with("file://") {
        image_path.to_string()
    } else {
        format!("file://{image_path}")
    };
    if src.contains('?') {
        src
    } else {
        format!("{src}?timestamp={timestamp_ms}")
    }
}

/// Ported from `native-original-viewer-radar.tsx`: draw primitives for radar canvas backdrop.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RadarDrawCommand {
    DrawImage {
        object_url: String,
        x: f64,
        y: f64,
        size: f64,
    },
    FillRect {
        x: f64,
        y: f64,
        size: f64,
        fill_style: &'static str,
    },
    GridLine {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        stroke_style: &'static str,
        line_width: f64,
    },
}

pub fn build_radar_draw_commands(
    origin_x: f64,
    origin_y: f64,
    scaled_size: f64,
    selected_bitmap_url: Option<&str>,
) -> Vec<RadarDrawCommand> {
    if let Some(url) = selected_bitmap_url {
        return vec![RadarDrawCommand::DrawImage {
            object_url: url.to_string(),
            x: origin_x,
            y: origin_y,
            size: scaled_size,
        }];
    }
    let mut cmds = Vec::with_capacity(1 + 17 * 2);
    cmds.push(RadarDrawCommand::FillRect {
        x: origin_x,
        y: origin_y,
        size: scaled_size,
        fill_style: "#000000",
    });
    for index in 0..=16 {
        let offset = scaled_size * (index as f64) / 16.0;
        cmds.push(RadarDrawCommand::GridLine {
            x1: origin_x + offset,
            y1: origin_y,
            x2: origin_x + offset,
            y2: origin_y + scaled_size,
            stroke_style: "#242424",
            line_width: 1.0,
        });
        cmds.push(RadarDrawCommand::GridLine {
            x1: origin_x,
            y1: origin_y + offset,
            x2: origin_x + scaled_size,
            y2: origin_y + offset,
            stroke_style: "#242424",
            line_width: 1.0,
        });
    }
    cmds
}
