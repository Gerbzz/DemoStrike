// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/map-geometry/map-geometry-manifest.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/map-geometry/prepare-map-geometry.ts

use crate::node::cs_demo::crypto_hash::{sha256_file, sha256_hex};
use crate::node::cs_demo::types::Game;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use thiserror::Error;

/// Base GitLab raw URL for CS2 collision geometry `.tri` files (`map-geometry-manifest.ts`).
pub const MAP_GEOMETRY_BASE_URL: &str = "https://gitlab.com/akiver/cs2-map-geometry/-/raw/main";
pub const MANIFEST_FILE_NAME: &str = "manifest.json";
pub const MANIFEST_EXPIRATION_SECONDS: u64 = 24 * 3600;
pub const MANIFEST_FETCH_RETRY_DELAY_SECONDS: u64 = 30 * 60;
pub const SUPPORTED_MAP_GEOMETRY_FORMAT_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum MapGeometryError {
    #[error("Invalid map geometry manifest: {0}")]
    InvalidManifest(String),
    #[error("Map geometry verification failed for {map_name}: expected size={expected_size}, sha256={expected_sha256}; got size={actual_size}, sha256={actual_sha256}")]
    ChecksumMismatch {
        map_name: String,
        expected_size: u64,
        expected_sha256: String,
        actual_size: u64,
        actual_sha256: String,
    },
    #[error("Network/download error: {0}")]
    DownloadFailed(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Entry inside `manifest.json` (`map-geometry-manifest.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapGeometryManifestEntry {
    pub file: String,
    pub size: u64,
    pub sha256: String,
}

/// Manifest describing available CS2 `.tri` collision geometry files (`map-geometry-manifest.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapGeometryManifest {
    pub format_version: u32,
    pub maps: BTreeMap<String, MapGeometryManifestEntry>,
}

/// Validates and parses a JSON string into [`MapGeometryManifest`].
pub fn parse_map_geometry_manifest(json_str: &str) -> Result<MapGeometryManifest, MapGeometryError> {
    let manifest: MapGeometryManifest = serde_json::from_str(json_str)?;
    Ok(manifest)
}

/// Reads a cached `manifest.json` from disk, returning `None` if missing or invalid.
pub fn read_cached_manifest(manifest_path: &Path) -> Option<MapGeometryManifest> {
    let content = fs::read_to_string(manifest_path).ok()?;
    parse_map_geometry_manifest(&content).ok()
}

/// Atomically writes a manifest to `manifest_path` via a `.csdm-partial` temporary file.
pub fn write_cached_manifest_atomic(
    manifest_path: &Path,
    manifest: &MapGeometryManifest,
) -> Result<(), MapGeometryError> {
    if let Some(parent) = manifest_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let partial_path = PathBuf::from(format!("{}.csdm-partial", manifest_path.to_string_lossy()));
    let json = serde_json::to_string_pretty(manifest)?;
    fs::write(&partial_path, json)?;
    fs::rename(&partial_path, manifest_path)?;
    Ok(())
}

/// Returns `true` if `manifest_path` is missing or older than 24 hours.
pub fn is_cached_manifest_expired(manifest_path: &Path, now: SystemTime) -> bool {
    let Ok(meta) = fs::metadata(manifest_path) else {
        return true;
    };
    let Ok(mtime) = meta.modified() else {
        return true;
    };
    match now.duration_since(mtime) {
        Ok(elapsed) => elapsed >= Duration::from_secs(MANIFEST_EXPIRATION_SECONDS),
        Err(_) => false,
    }
}

/// Resolves a map's entry from a manifest (requires `format_version == 1`).
pub fn lookup_map_geometry_entry<'a>(
    manifest: &'a MapGeometryManifest,
    map_name: &str,
) -> Option<&'a MapGeometryManifestEntry> {
    if manifest.format_version != SUPPORTED_MAP_GEOMETRY_FORMAT_VERSION {
        return None;
    }
    manifest.maps.get(map_name)
}

/// Validates map names for geometry preparation: matches upstream `^[\w-]+$`
/// (ASCII letters, digits, underscores, hyphens).
pub fn is_valid_map_name_for_geometry(map_name: &str) -> bool {
    !map_name.is_empty()
        && map_name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Cached SHA-256 checksum entry keyed by `(mtime_ms, size)` (`prepare-map-geometry.ts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedFileChecksum {
    pub mtime_ms: u128,
    pub size: u64,
    pub sha256: String,
}

/// In-memory file SHA-256 cache avoiding repeated hashing of ~40 MB `.tri` geometry files.
#[derive(Debug, Default, Clone)]
pub struct FileChecksumCache {
    entries: BTreeMap<PathBuf, CachedFileChecksum>,
}

impl FileChecksumCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_or_compute_sha256(&mut self, file_path: &Path) -> Result<String, MapGeometryError> {
        let meta = fs::metadata(file_path)?;
        let size = meta.len();
        let mtime_ms = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_millis())
            .unwrap_or(0);

        if let Some(cached) = self.entries.get(file_path) {
            if cached.mtime_ms == mtime_ms && cached.size == size {
                return Ok(cached.sha256.clone());
            }
        }

        let sha256 = sha256_file(file_path)?;
        self.entries.insert(
            file_path.to_path_buf(),
            CachedFileChecksum {
                mtime_ms,
                size,
                sha256: sha256.clone(),
            },
        );
        Ok(sha256)
    }

    pub fn insert(&mut self, file_path: PathBuf, mtime_ms: u128, size: u64, sha256: String) {
        self.entries.insert(
            file_path,
            CachedFileChecksum {
                mtime_ms,
                size,
                sha256,
            },
        );
    }
}

/// Trait abstracting HTTP fetches for map geometry manifest and `.tri` files.
pub trait MapGeometryFetcher {
    fn fetch_manifest_json(&self, url: &str) -> Result<String, MapGeometryError>;
    fn fetch_geometry_bytes(&self, url: &str) -> Result<Vec<u8>, MapGeometryError>;
}

/// Verifies downloaded `.tri` bytes against `expected_size` and `expected_sha256`,
/// writing atomically via `.csdm-partial` and removing partial files on any error.
pub fn write_verified_geometry_bytes(
    map_name: &str,
    destination_path: &Path,
    bytes: &[u8],
    expected_size: u64,
    expected_sha256: &str,
) -> Result<String, MapGeometryError> {
    let actual_size = bytes.len() as u64;
    let actual_sha256 = sha256_hex(bytes);
    if actual_size != expected_size || actual_sha256 != expected_sha256 {
        return Err(MapGeometryError::ChecksumMismatch {
            map_name: map_name.to_string(),
            expected_size,
            expected_sha256: expected_sha256.to_string(),
            actual_size,
            actual_sha256,
        });
    }

    let partial_path = PathBuf::from(format!(
        "{}.csdm-partial",
        destination_path.to_string_lossy()
    ));
    let res: Result<(), MapGeometryError> = (|| {
        if let Some(parent) = destination_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&partial_path, bytes)?;
        fs::rename(&partial_path, destination_path)?;
        Ok(())
    })();

    if let Err(err) = res {
        let _ = fs::remove_file(&partial_path);
        return Err(err);
    }
    Ok(actual_sha256)
}

/// Prepares collision geometry for `map_name` inside `<app_folder>/map-geometry`, downloading and
/// verifying SHA-256 if needed. Never errors out (returns `Option<PathBuf>` matching `prepare-map-geometry.ts`).
pub fn prepare_map_geometry<F: MapGeometryFetcher>(
    app_folder_path: &Path,
    map_name: &str,
    fetcher: Option<&F>,
    cache: &mut FileChecksumCache,
    now: SystemTime,
) -> Option<PathBuf> {
    if !is_valid_map_name_for_geometry(map_name) {
        return None;
    }

    let folder_path = app_folder_path.join("map-geometry");
    if fs::create_dir_all(&folder_path).is_err() {
        return None;
    }

    let file_path = folder_path.join(format!("{map_name}.tri"));
    let file_exists = file_path.exists();

    let manifest_path = folder_path.join(MANIFEST_FILE_NAME);
    let manifest = if is_cached_manifest_expired(&manifest_path, now) {
        if let Some(f) = fetcher {
            let url = format!("{MAP_GEOMETRY_BASE_URL}/{MANIFEST_FILE_NAME}");
            match f
                .fetch_manifest_json(&url)
                .and_then(|json| parse_map_geometry_manifest(&json))
            {
                Ok(m) => {
                    let _ = write_cached_manifest_atomic(&manifest_path, &m);
                    Some(m)
                }
                Err(_) => read_cached_manifest(&manifest_path),
            }
        } else {
            read_cached_manifest(&manifest_path)
        }
    } else {
        read_cached_manifest(&manifest_path)
    };

    let Some(entry) = manifest
        .as_ref()
        .and_then(|m| lookup_map_geometry_entry(m, map_name))
    else {
        return if file_exists { Some(folder_path) } else { None };
    };

    if file_exists {
        if let Ok(current_sha) = cache.get_or_compute_sha256(&file_path) {
            if current_sha == entry.sha256 {
                return Some(folder_path);
            }
        }
    }

    let Some(f) = fetcher else {
        return if file_exists { Some(folder_path) } else { None };
    };

    let download_url = format!("{MAP_GEOMETRY_BASE_URL}/{}", entry.file);
    match f.fetch_geometry_bytes(&download_url).and_then(|bytes| {
        write_verified_geometry_bytes(map_name, &file_path, &bytes, entry.size, &entry.sha256)
    }) {
        Ok(sha) => {
            if let Ok(meta) = fs::metadata(&file_path) {
                let mtime_ms = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                cache.insert(file_path, mtime_ms, entry.size, sha);
            }
            Some(folder_path)
        }
        Err(_) => {
            // An outdated geometry file is better than nothing (upstream contract).
            if file_exists {
                Some(folder_path)
            } else {
                None
            }
        }
    }
}

// ============================================================================
// CS2 / CS:GO Map Radar Coordinate Projection (`getScaledCoordinateX/Y` + lower level Z split)
// ============================================================================

/// Radar floor level (upper vs lower, e.g., on `de_nuke` / `de_vertigo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarLevel {
    Upper,
    Lower,
}

/// 3D world-space position from a CS demo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WorldPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// 2D projected radar pixel coordinate with level classification.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RadarPoint {
    pub x: f64,
    pub y: f64,
    pub level: RadarLevel,
}

/// Map radar projection parameters (`common/types/map.ts` & `default-maps.mts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapRadarMeta {
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    pub threshold_z: f64,
    /// Radar image width/height in pixels (1024 standard, 2048 on post-May 2025 CS2 high-res radars).
    pub radar_size: f64,
    pub has_lower_radar: bool,
}

impl MapRadarMeta {
    pub fn new(
        name: impl Into<String>,
        game: Game,
        pos_x: f64,
        pos_y: f64,
        scale: f64,
        threshold_z: f64,
        radar_size: f64,
        has_lower_radar: bool,
    ) -> Self {
        Self {
            name: name.into(),
            game,
            pos_x,
            pos_y,
            scale,
            threshold_z,
            radar_size,
            has_lower_radar,
        }
    }

    /// Classifies whether world `z` sits on the lower radar layer (`z < threshold_z`).
    pub fn radar_level(&self, z: f64) -> RadarLevel {
        if self.has_lower_radar && z < self.threshold_z {
            RadarLevel::Lower
        } else {
            RadarLevel::Upper
        }
    }
}

/// Projects world X coordinate into radar image pixel X (`get-scaled-coordinate-x.ts`).
/// Formula: `((x - map.pos_x) / map.scale) * image_size / map.radar_size`
/// Note: When `image_size == map.radar_size`, simplifies cleanly to `(x - pos_x) / scale`.
pub fn get_scaled_coordinate_x(map: &MapRadarMeta, image_size: f64, x_from_demo: f64) -> f64 {
    let x_for_default_radar_width = (x_from_demo - map.pos_x) / map.scale;
    (x_for_default_radar_width * image_size) / map.radar_size
}

/// Projects world Y coordinate into radar image pixel Y (`get-scaled-coordinate-y.ts`).
/// Formula: `((map.pos_y - y) / map.scale) * image_size / map.radar_size`
pub fn get_scaled_coordinate_y(map: &MapRadarMeta, image_size: f64, y_from_demo: f64) -> f64 {
    let y_for_default_radar_height = (map.pos_y - y_from_demo) / map.scale;
    (y_for_default_radar_height * image_size) / map.radar_size
}

/// Projects a 3D world point `(x, y, z)` into 2D radar pixels for an image of size `image_size`.
pub fn world_to_radar(map: &MapRadarMeta, image_size: f64, world: WorldPoint) -> RadarPoint {
    RadarPoint {
        x: get_scaled_coordinate_x(map, image_size, world.x),
        y: get_scaled_coordinate_y(map, image_size, world.y),
        level: map.radar_level(world.z),
    }
}

/// Inverse projection: converts a 2D radar pixel `(radar_x, radar_y)` back to world `(x, y)` coordinates.
pub fn radar_to_world_xy(map: &MapRadarMeta, image_size: f64, radar_x: f64, radar_y: f64) -> (f64, f64) {
    let unscaled_x = (radar_x * map.radar_size) / image_size;
    let unscaled_y = (radar_y * map.radar_size) / image_size;
    let world_x = map.pos_x + unscaled_x * map.scale;
    let world_y = map.pos_y - unscaled_y * map.scale;
    (world_x, world_y)
}

/// Interactive canvas projection state mirroring `useInteractiveMapCanvas` (`zoomedToRadarX/Y`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadarViewportTransform {
    pub world_origin_x: f64,
    pub world_origin_y: f64,
    pub screen_origin_pixel_x: f64,
    pub screen_origin_pixel_y: f64,
    pub zoom_scale: f64,
    pub lower_radar_offset_x: f64,
    pub lower_radar_offset_y: f64,
}

impl Default for RadarViewportTransform {
    fn default() -> Self {
        Self {
            world_origin_x: 0.0,
            world_origin_y: 0.0,
            screen_origin_pixel_x: 0.0,
            screen_origin_pixel_y: 0.0,
            zoom_scale: 1.0,
            lower_radar_offset_x: 0.0,
            lower_radar_offset_y: 0.0,
        }
    }
}

impl RadarViewportTransform {
    pub fn zoomed_x(&self, x: f64) -> f64 {
        ((x - self.world_origin_x) * self.zoom_scale + self.screen_origin_pixel_x).floor()
    }

    pub fn zoomed_y(&self, y: f64) -> f64 {
        ((y - self.world_origin_y) * self.zoom_scale + self.screen_origin_pixel_y).floor()
    }

    pub fn scaled_radar_size(&self, map: &MapRadarMeta) -> f64 {
        (map.radar_size * self.zoom_scale).floor()
    }

    pub fn zoomed_size(&self, map: &MapRadarMeta, size: f64) -> f64 {
        (size * self.zoom_scale * (map.radar_size / 1024.0)).floor()
    }

    /// Projects a world `(x, y, z)` coordinate onto the interactive zoomed/panned 2D radar canvas,
    /// placing lower-level points onto the stacked lower radar image when `z < map.threshold_z`.
    pub fn world_to_canvas(&self, map: &MapRadarMeta, world: WorldPoint) -> (f64, f64) {
        let mut sx = self.zoomed_x(get_scaled_coordinate_x(map, map.radar_size, world.x));
        let mut sy = self.zoomed_y(get_scaled_coordinate_y(map, map.radar_size, world.y));

        if map.has_lower_radar && world.z < map.threshold_z {
            let radar_size = self.scaled_radar_size(map);
            let radar_x = self.zoomed_x(0.0);
            let radar_y = self.zoomed_y(0.0);
            let rel_x = (sx - radar_x) / radar_size;
            let rel_y = (sy - radar_y) / radar_size;
            let scaled_off_x = self.zoomed_size(map, self.lower_radar_offset_x);
            let scaled_off_y = self.zoomed_size(map, self.lower_radar_offset_y);
            sx = radar_x + scaled_off_x + rel_x * radar_size;
            sy = radar_y + scaled_off_y + radar_size + rel_y * radar_size;
        }

        (sx, sy)
    }
}

/// Returns built-in competitive CS2/CS:GO map radar projection definitions (`default-maps.mts`).
pub fn default_map_radar_metas() -> Vec<MapRadarMeta> {
    vec![
        MapRadarMeta::new("de_dust2", Game::Cs2, -2476.0, 3239.0, 4.4, 0.0, 1024.0, false),
        MapRadarMeta::new("de_mirage", Game::Cs2, -3230.0, 1713.0, 5.0, 0.0, 1024.0, false),
        MapRadarMeta::new("de_inferno", Game::Cs2, -2087.0, 3870.0, 4.9, 0.0, 1024.0, false),
        MapRadarMeta::new("de_nuke", Game::Cs2, -3453.0, 2887.0, 7.0, -495.0, 1024.0, true),
        MapRadarMeta::new("de_overpass", Game::Cs2, -4831.0, 1781.0, 5.2, 0.0, 1024.0, false),
        MapRadarMeta::new("de_ancient", Game::Cs2, -2953.0, 2164.0, 5.0, 0.0, 1024.0, false),
        MapRadarMeta::new("de_anubis", Game::Cs2, -2796.0, 3328.0, 5.22, 0.0, 1024.0, false),
        MapRadarMeta::new("de_vertigo", Game::Cs2, -3168.0, 1762.0, 4.0, 11700.0, 1024.0, true),
        MapRadarMeta::new("de_train", Game::Cs2, -2477.0, 2392.0, 4.7, 0.0, 1024.0, false),
        MapRadarMeta::new("de_cache", Game::Csgo, -2000.0, 3250.0, 5.5, 0.0, 1024.0, false),
    ]
}
