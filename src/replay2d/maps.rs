//! Radar calibration and altitude-split selection for CS2 2D replays.
//! Converts world coordinates `(x, y)` to radar-image coordinates (1024x1024 base).
//!
//! Includes corrected `de_cbble` transform (`-3615, 2712, 4.724792`, Trap T-04)
//! and 2-level map altitude splits read from CS2 `resource/overviews/*.txt`
//! (`de_nuke_lower`, `de_train_lower`, `de_vertigo_lower`).

pub const RADAR_SIZE: f64 = 1024.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapCalibration {
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    /// When `Some(z_split)`, world `z < z_split` selects `lower_radar_name`.
    pub threshold_z: Option<f64>,
    pub lower_radar_name: Option<&'static str>,
}

const fn single_level(pos_x: f64, pos_y: f64, scale: f64) -> MapCalibration {
    MapCalibration {
        pos_x,
        pos_y,
        scale,
        threshold_z: None,
        lower_radar_name: None,
    }
}

const fn two_level(
    pos_x: f64,
    pos_y: f64,
    scale: f64,
    threshold_z: f64,
    lower_radar_name: &'static str,
) -> MapCalibration {
    MapCalibration {
        pos_x,
        pos_y,
        scale,
        threshold_z: Some(threshold_z),
        lower_radar_name: Some(lower_radar_name),
    }
}

/// Calibrated CS2 map overview transforms.
const MAP_CALIBRATIONS: &[(&str, MapCalibration)] = &[
    ("de_ancient", single_level(-2953.0, 2164.0, 5.0)),
    ("de_anubis", single_level(-2796.0, 3328.0, 5.22)),
    ("de_cache", single_level(-2000.0, 3250.0, 5.5)),
    // Corrected CS2 de_cbble overview transform (Trap T-04; replaces stale -3840, 3072, 6.0).
    ("de_cbble", single_level(-3615.0, 2712.0, 4.724792)),
    ("de_dust2", single_level(-2476.0, 3239.0, 4.4)),
    ("de_inferno", single_level(-2087.0, 3870.0, 4.9)),
    ("de_mirage", single_level(-3230.0, 1713.0, 5.0)),
    (
        "de_nuke",
        two_level(-3453.0, 2887.0, 7.0, -495.0, "de_nuke_lower"),
    ),
    ("de_overpass", single_level(-4831.0, 1781.0, 5.2)),
    (
        "de_train",
        two_level(-2308.0, 2078.0, 4.082077, -50.0, "de_train_lower"),
    ),
    (
        "de_vertigo",
        two_level(-3168.0, 1762.0, 4.0, 11700.0, "de_vertigo_lower"),
    ),
];

/// Returns all built-in CS2 map calibrations.
pub fn all_calibrated_maps() -> &'static [(&'static str, MapCalibration)] {
    MAP_CALIBRATIONS
}

/// Returns the base map name if `map_name` ends with `_lower`.
pub fn base_map_name(map_name: &str) -> &str {
    map_name.strip_suffix("_lower").unwrap_or(map_name)
}

/// Looks up radar calibration for `map_name` (also accepts `*_lower` names).
pub fn calibration_for(map_name: &str) -> Option<MapCalibration> {
    let base = base_map_name(map_name);
    MAP_CALIBRATIONS
        .iter()
        .find(|(name, _)| *name == base)
        .map(|(_, cal)| *cal)
}

/// Returns `true` when world altitude `z` falls on the lower radar section.
pub fn is_lower_level(cal: &MapCalibration, z: f64) -> bool {
    match (cal.threshold_z, cal.lower_radar_name) {
        (Some(threshold), Some(_)) => z < threshold,
        _ => false,
    }
}

/// Selects the radar image name (`<map>` or `<map>_lower`) for world altitude `z`.
pub fn radar_variant_for_altitude(map_name: &str, z: f64) -> String {
    let base = base_map_name(map_name);
    if let Some(cal) = calibration_for(base) {
        if let Some(lower) = cal.lower_radar_name {
            if is_lower_level(&cal, z) {
                return lower.to_string();
            }
        }
    }
    base.to_string()
}

/// Returns all radar image names needed for `map_name` (base plus `*_lower` for 2-level maps).
pub fn radar_image_names_for(map_name: &str) -> Vec<String> {
    let base = base_map_name(map_name);
    let mut names = vec![base.to_string()];
    if let Some(cal) = calibration_for(base) {
        if let Some(lower) = cal.lower_radar_name {
            names.push(lower.to_string());
        }
    }
    names
}

/// World `(x, y)` -> radar pixel `(x, y)` in a `RADAR_SIZE` square.
pub fn world_to_radar(cal: &MapCalibration, x: f64, y: f64) -> (f64, f64) {
    ((x - cal.pos_x) / cal.scale, (cal.pos_y - y) / cal.scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_maps_load() {
        assert!(calibration_for("de_mirage").is_some());
        assert!(calibration_for("de_dust2").is_some());
        assert!(calibration_for("de_inferno").is_some());
        assert!(calibration_for("de_nuke_lower").is_some());
        assert!(calibration_for("not_a_map").is_none());
    }

    #[test]
    fn de_cbble_uses_corrected_cs2_transform() {
        let cal = calibration_for("de_cbble").expect("de_cbble calibration exists");
        assert_eq!(cal.pos_x, -3615.0);
        assert_eq!(cal.pos_y, 2712.0);
        assert_eq!(cal.scale, 4.724792);
        // Verify top-left corner projects to (0, 0), not stale (-3840, 3072, 6.0).
        let (px, py) = world_to_radar(&cal, -3615.0, 2712.0);
        assert!((px - 0.0).abs() < 1e-9);
        assert!((py - 0.0).abs() < 1e-9);
    }

    #[test]
    fn lower_level_selection_respects_altitude_splits() {
        assert_eq!(radar_variant_for_altitude("de_nuke", -495.0), "de_nuke");
        assert_eq!(
            radar_variant_for_altitude("de_nuke", -495.1),
            "de_nuke_lower"
        );
        assert_eq!(
            radar_variant_for_altitude("de_nuke", -640.0),
            "de_nuke_lower"
        );

        assert_eq!(radar_variant_for_altitude("de_train", -50.0), "de_train");
        assert_eq!(
            radar_variant_for_altitude("de_train", -50.5),
            "de_train_lower"
        );

        assert_eq!(
            radar_variant_for_altitude("de_vertigo", 11700.0),
            "de_vertigo"
        );
        assert_eq!(
            radar_variant_for_altitude("de_vertigo", 11699.0),
            "de_vertigo_lower"
        );

        // Single-level maps never switch to _lower.
        assert_eq!(
            radar_variant_for_altitude("de_mirage", -9999.0),
            "de_mirage"
        );
        assert_eq!(
            radar_image_names_for("de_nuke"),
            vec!["de_nuke", "de_nuke_lower"]
        );
        assert_eq!(
            radar_image_names_for("de_train"),
            vec!["de_train", "de_train_lower"]
        );
        assert_eq!(
            radar_image_names_for("de_vertigo"),
            vec!["de_vertigo", "de_vertigo_lower"]
        );
        assert_eq!(radar_image_names_for("de_cbble"), vec!["de_cbble"]);
    }

    #[test]
    fn projection_maps_origin_corner() {
        let cal = single_level(-1000.0, 1000.0, 2.0);
        let (px, py) = world_to_radar(&cal, -1000.0, 1000.0);
        assert_eq!((px, py), (0.0, 0.0));
        let (px, py) = world_to_radar(&cal, 0.0, 0.0);
        assert_eq!((px, py), (500.0, 500.0));
    }
}
