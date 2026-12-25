//! CS2 `env_cs_place` landing-position callout lookup and 10-player callout audit
//! generation (`PROJECT.md` ADR-6, Wave 6, Trap T-44).
//!
//! Uses external `Source2Viewer-CLI 21.2` (`-b DATA` on `default_ents.vents_c`
//! and `-b PHYS` on `maps/<map>/entities/*.vmdl_c`) to extract exact CS2 place
//! volumes (convex hulls + AABBs), falling back to the nearest volume within
//! 128 world units when a landing position sits just outside any region.

use crate::db::queries::upsert_callout_if_known_map;
use crate::domain::Vec3;
use crate::error::{AppError, AppResult};
use crate::replay2d::extract_radar::safe_map_name;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Maximum Euclidean distance (in CS2 world units) for nearest-place fallback
/// when a grenade lands outside all `env_cs_place` volumes (ADR-6).
pub const NEAREST_PLACE_FALLBACK_UNITS: f64 = 128.0;

/// Expected external VRF CLI version label (Trap T-44).
pub const EXPECTED_VRF_LABEL: &str = "Source2Viewer-CLI 21.2";

/// Standard competitive 5v5 player count required in full callout audits (ADR-6).
pub const STANDARD_MATCH_PLAYER_COUNT: usize = 10;

/// Schema identifier written to `callout-audit-*.json`.
pub const CALLOUT_AUDIT_SCHEMA: &str = "daily-cs-nades-callout-audit";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn contains(&self, p: Vec3) -> bool {
        const EPS: f64 = 1e-3;
        p.x >= self.min.x - EPS
            && p.x <= self.max.x + EPS
            && p.y >= self.min.y - EPS
            && p.y <= self.max.y + EPS
            && p.z >= self.min.z - EPS
            && p.z <= self.max.z + EPS
    }

    /// Exact 3D Euclidean distance from `p` to this axis-aligned box (`0.0` if inside).
    pub fn distance_to_point(&self, p: Vec3) -> f64 {
        let dx = if p.x < self.min.x {
            self.min.x - p.x
        } else if p.x > self.max.x {
            p.x - self.max.x
        } else {
            0.0
        };
        let dy = if p.y < self.min.y {
            self.min.y - p.y
        } else if p.y > self.max.y {
            p.y - self.max.y
        } else {
            0.0
        };
        let dz = if p.z < self.min.z {
            self.min.z - p.z
        } else if p.z > self.max.z {
            p.z - self.max.z
        } else {
            0.0
        };
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn volume(&self) -> f64 {
        let dx = (self.max.x - self.min.x).max(0.0);
        let dy = (self.max.y - self.min.y).max(0.0);
        let dz = (self.max.z - self.min.z).max(0.0);
        dx * dy * dz
    }

    pub fn union(&self, other: &Self) -> Self {
        Self {
            min: Vec3 {
                x: self.min.x.min(other.min.x),
                y: self.min.y.min(other.min.y),
                z: self.min.z.min(other.min.z),
            },
            max: Vec3 {
                x: self.max.x.max(other.max.x),
                y: self.max.y.max(other.max.y),
                z: self.max.z.max(other.max.z),
            },
        }
    }
}

/// Outward-facing half-space plane from a Source 2 `PHYS` `m_Planes` entry.
/// A point `p` in local entity space lies inside the half-space when
/// `nx * p.x + ny * p.y + nz * p.z <= dist`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HullPlane {
    pub nx: f64,
    pub ny: f64,
    pub nz: f64,
    pub dist: f64,
}

impl HullPlane {
    pub fn signed_distance(&self, p: Vec3) -> f64 {
        self.nx * p.x + self.ny * p.y + self.nz * p.z - self.dist
    }
}

/// Convex physics hull extracted from an `env_cs_place` entity model (`PHYS` block).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConvexHull {
    pub bounds: Aabb,
    #[serde(default)]
    pub planes: Vec<HullPlane>,
}

impl ConvexHull {
    pub fn contains(&self, local_point: Vec3) -> bool {
        const EPS: f64 = 1e-3;
        if !self.bounds.contains(local_point) {
            return false;
        }
        if self.planes.is_empty() {
            return true;
        }
        self.planes
            .iter()
            .all(|plane| plane.signed_distance(local_point) <= EPS)
    }

    /// Distance from `local_point` to this convex hull (`0.0` when contained).
    pub fn distance_to_point(&self, local_point: Vec3) -> f64 {
        if self.contains(local_point) {
            return 0.0;
        }
        let aabb_dist = self.bounds.distance_to_point(local_point);
        if self.planes.is_empty() {
            return aabb_dist;
        }
        let max_plane_excess = self
            .planes
            .iter()
            .map(|plane| plane.signed_distance(local_point))
            .fold(0.0_f64, f64::max);
        aabb_dist.max(max_plane_excess)
    }
}

/// Single `env_cs_place` trigger region parsed from a CS2 map VPK.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaceVolume {
    pub place_name: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broad_area: Option<String>,
    pub origin: Vec3,
    #[serde(default)]
    pub angles: [f64; 3],
    #[serde(default = "default_unit_scales")]
    pub scales: [f64; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_path: Option<String>,
    #[serde(default)]
    pub hulls: Vec<ConvexHull>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_bounds: Option<Aabb>,
}

fn default_unit_scales() -> [f64; 3] {
    [1.0, 1.0, 1.0]
}

impl PlaceVolume {
    /// Transforms a world coordinate into this entity's local space by applying
    /// inverse translation, inverse Source 2 QAngle `[pitch, yaw, roll]` rotation,
    /// and inverse scale.
    pub fn world_to_local(&self, world: Vec3) -> Vec3 {
        let translated = Vec3 {
            x: world.x - self.origin.x,
            y: world.y - self.origin.y,
            z: world.z - self.origin.z,
        };
        let [pitch_deg, yaw_deg, roll_deg] = self.angles;
        let rotated = if pitch_deg.abs() < 1e-6 && yaw_deg.abs() < 1e-6 && roll_deg.abs() < 1e-6 {
            translated
        } else {
            // Source 2 QAngle rotation matrix R = Rz(yaw) * Ry(pitch) * Rx(roll).
            // Its inverse is R^T = Rx(-roll) * Ry(-pitch) * Rz(-yaw).
            let (sp, cp) = pitch_deg.to_radians().sin_cos();
            let (sy, cy) = yaw_deg.to_radians().sin_cos();
            let (sr, cr) = roll_deg.to_radians().sin_cos();

            // Basis vectors of R (forward = +X, left = +Y, up = +Z):
            let r00 = cp * cy;
            let r01 = sr * sp * cy - cr * sy;
            let r02 = cr * sp * cy + sr * sy;
            let r10 = cp * sy;
            let r11 = sr * sp * sy + cr * cy;
            let r12 = cr * sp * sy - sr * cy;
            let r20 = -sp;
            let r21 = sr * cp;
            let r22 = cr * cp;

            // Apply R^T * translated
            Vec3 {
                x: r00 * translated.x + r10 * translated.y + r20 * translated.z,
                y: r01 * translated.x + r11 * translated.y + r21 * translated.z,
                z: r02 * translated.x + r12 * translated.y + r22 * translated.z,
            }
        };

        let sx = if self.scales[0].abs() > 1e-6 {
            self.scales[0]
        } else {
            1.0
        };
        let sy = if self.scales[1].abs() > 1e-6 {
            self.scales[1]
        } else {
            1.0
        };
        let sz = if self.scales[2].abs() > 1e-6 {
            self.scales[2]
        } else {
            1.0
        };
        Vec3 {
            x: rotated.x / sx,
            y: rotated.y / sy,
            z: rotated.z / sz,
        }
    }

    pub fn contains_world_point(&self, world: Vec3) -> bool {
        if !self.hulls.is_empty() {
            let local = self.world_to_local(world);
            return self.hulls.iter().any(|hull| hull.contains(local));
        }
        if let Some(bounds) = self.world_bounds {
            return bounds.contains(world);
        }
        false
    }

    pub fn distance_to_world_point(&self, world: Vec3) -> f64 {
        if !self.hulls.is_empty() {
            let local = self.world_to_local(world);
            let min_scale = self.scales[0]
                .abs()
                .min(self.scales[1].abs())
                .min(self.scales[2].abs())
                .max(1e-6);
            return self
                .hulls
                .iter()
                .map(|hull| hull.distance_to_point(local) * min_scale)
                .fold(f64::INFINITY, f64::min);
        }
        if let Some(bounds) = self.world_bounds {
            return bounds.distance_to_point(world);
        }
        let dx = world.x - self.origin.x;
        let dy = world.y - self.origin.y;
        let dz = world.z - self.origin.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    pub fn effective_volume(&self) -> f64 {
        if !self.hulls.is_empty() {
            let scale_vol = (self.scales[0] * self.scales[1] * self.scales[2]).abs();
            return self.hulls.iter().map(|h| h.bounds.volume()).sum::<f64>() * scale_vol;
        }
        self.world_bounds
            .map(|b| b.volume())
            .unwrap_or(f64::INFINITY)
    }

    /// Recomputes `world_bounds` from attached hulls and entity transform when
    /// entity angles are axis-aligned (or conservative rotated corners otherwise).
    pub fn refresh_world_bounds(&mut self) {
        if self.hulls.is_empty() {
            return;
        }
        let mut combined: Option<Aabb> = None;
        for hull in &self.hulls {
            let corners = [
                Vec3 {
                    x: hull.bounds.min.x,
                    y: hull.bounds.min.y,
                    z: hull.bounds.min.z,
                },
                Vec3 {
                    x: hull.bounds.max.x,
                    y: hull.bounds.min.y,
                    z: hull.bounds.min.z,
                },
                Vec3 {
                    x: hull.bounds.min.x,
                    y: hull.bounds.max.y,
                    z: hull.bounds.min.z,
                },
                Vec3 {
                    x: hull.bounds.max.x,
                    y: hull.bounds.max.y,
                    z: hull.bounds.min.z,
                },
                Vec3 {
                    x: hull.bounds.min.x,
                    y: hull.bounds.min.y,
                    z: hull.bounds.max.z,
                },
                Vec3 {
                    x: hull.bounds.max.x,
                    y: hull.bounds.min.y,
                    z: hull.bounds.max.z,
                },
                Vec3 {
                    x: hull.bounds.min.x,
                    y: hull.bounds.max.y,
                    z: hull.bounds.max.z,
                },
                Vec3 {
                    x: hull.bounds.max.x,
                    y: hull.bounds.max.y,
                    z: hull.bounds.max.z,
                },
            ];
            let [pitch_deg, yaw_deg, roll_deg] = self.angles;
            let (sp, cp) = pitch_deg.to_radians().sin_cos();
            let (sy, cy) = yaw_deg.to_radians().sin_cos();
            let (sr, cr) = roll_deg.to_radians().sin_cos();
            let r00 = cp * cy;
            let r01 = sr * sp * cy - cr * sy;
            let r02 = cr * sp * cy + sr * sy;
            let r10 = cp * sy;
            let r11 = sr * sp * sy + cr * cy;
            let r12 = cr * sp * sy - sr * cy;
            let r20 = -sp;
            let r21 = sr * cp;
            let r22 = cr * cp;

            let mut min = Vec3 {
                x: f64::INFINITY,
                y: f64::INFINITY,
                z: f64::INFINITY,
            };
            let mut max = Vec3 {
                x: f64::NEG_INFINITY,
                y: f64::NEG_INFINITY,
                z: f64::NEG_INFINITY,
            };
            for corner in corners {
                let sx = corner.x * self.scales[0];
                let sy_v = corner.y * self.scales[1];
                let sz = corner.z * self.scales[2];
                let wx = self.origin.x + r00 * sx + r01 * sy_v + r02 * sz;
                let wy = self.origin.y + r10 * sx + r11 * sy_v + r12 * sz;
                let wz = self.origin.z + r20 * sx + r21 * sy_v + r22 * sz;
                min.x = min.x.min(wx);
                min.y = min.y.min(wy);
                min.z = min.z.min(wz);
                max.x = max.x.max(wx);
                max.y = max.y.max(wy);
                max.z = max.z.max(wz);
            }
            let aabb = Aabb { min, max };
            combined = Some(match combined {
                Some(existing) => existing.union(&aabb),
                None => aabb,
            });
        }
        self.world_bounds = combined;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CalloutResolutionMethod {
    EnvCsPlaceExact,
    EnvCsPlaceNearest,
    LastPlaceName,
    Manual,
    Unresolved,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedCallout {
    pub place_name: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broad_area: Option<String>,
    pub method: CalloutResolutionMethod,
    pub distance_units: f64,
}

/// Extracted `env_cs_place` lookup index for a single CS2 map.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlaceIndex {
    pub map_id: String,
    pub extractor: String,
    pub places: Vec<PlaceVolume>,
}

impl MapPlaceIndex {
    /// Resolves a landing position using exact `env_cs_place` containment first,
    /// then the nearest region within `NEAREST_PLACE_FALLBACK_UNITS` (128 units).
    pub fn lookup_landing(&self, pos: Vec3) -> Option<ResolvedCallout> {
        self.lookup_landing_with_fallback(pos, NEAREST_PLACE_FALLBACK_UNITS)
    }

    pub fn lookup_landing_with_fallback(
        &self,
        pos: Vec3,
        max_fallback_units: f64,
    ) -> Option<ResolvedCallout> {
        if self.places.is_empty() {
            return None;
        }

        // 1. Exact containment: prefer the smallest (most specific) containing volume.
        let mut exact_matches: Vec<&PlaceVolume> = self
            .places
            .iter()
            .filter(|place| place.contains_world_point(pos))
            .collect();
        if !exact_matches.is_empty() {
            exact_matches.sort_by(|a, b| {
                a.effective_volume()
                    .total_cmp(&b.effective_volume())
                    .then_with(|| a.place_name.cmp(&b.place_name))
            });
            let winner = exact_matches[0];
            return Some(ResolvedCallout {
                place_name: winner.place_name.clone(),
                display_name: winner.display_name.clone(),
                broad_area: winner.broad_area.clone(),
                method: CalloutResolutionMethod::EnvCsPlaceExact,
                distance_units: 0.0,
            });
        }

        // 2. Nearest-place fallback within `max_fallback_units` (default 128 units).
        let mut best: Option<(&PlaceVolume, f64)> = None;
        for place in &self.places {
            let dist = place.distance_to_world_point(pos);
            if !dist.is_finite() {
                continue;
            }
            let is_better = match best {
                None => true,
                Some((best_place, best_dist)) => {
                    dist < best_dist - 1e-6
                        || ((dist - best_dist).abs() <= 1e-6
                            && place.place_name < best_place.place_name)
                }
            };
            if is_better {
                best = Some((place, dist));
            }
        }

        if let Some((winner, dist)) = best
            && dist <= max_fallback_units
        {
            return Some(ResolvedCallout {
                place_name: winner.place_name.clone(),
                display_name: winner.display_name.clone(),
                broad_area: winner.broad_area.clone(),
                method: CalloutResolutionMethod::EnvCsPlaceNearest,
                distance_units: (dist * 100.0).round() / 100.0,
            });
        }

        None
    }

    /// Resolves a throw position using `m_szLastPlaceName` when available, or
    /// falling back to the same `env_cs_place` lookup at `throw_pos`.
    pub fn lookup_throw(
        &self,
        last_place_name: Option<&str>,
        throw_pos: Vec3,
    ) -> Option<ResolvedCallout> {
        if let Some(raw) = last_place_name.map(str::trim).filter(|s| !s.is_empty()) {
            return Some(ResolvedCallout {
                place_name: raw.to_string(),
                display_name: format_place_display_name(raw),
                broad_area: infer_broad_area(raw),
                method: CalloutResolutionMethod::LastPlaceName,
                distance_units: 0.0,
            });
        }
        self.lookup_landing(throw_pos)
    }
}

/// Website-compatible slug function matching `build-catalog.mjs::slug`.
pub fn slugify_place(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut last_dash = false;
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !out.is_empty() {
            out.push('-');
            last_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// Canonical website callout ID (`<mapId>:<slug(placeName)>`).
pub fn callout_id(map_id: &str, place_name: &str) -> String {
    format!(
        "{}:{}",
        map_id.trim().to_ascii_lowercase(),
        slugify_place(place_name)
    )
}

/// Converts raw Valve `env_cs_place` identifiers (such as `BombsiteA`, `SecondMid`,
/// `TSpawn`, `CTSpawn`) into clean display names without inventing map lore.
pub fn format_place_display_name(place_name: &str) -> String {
    let trimmed = place_name.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    match trimmed {
        "BombsiteA" => return "A Site".to_string(),
        "BombsiteB" => return "B Site".to_string(),
        "TSpawn" => return "T Spawn".to_string(),
        "CTSpawn" => return "CT Spawn".to_string(),
        "BackofB" => return "Back of B".to_string(),
        "BackofA" => return "Back of A".to_string(),
        "TopofMid" => return "Top of Mid".to_string(),
        "TopofBanana" => return "Top of Banana".to_string(),
        _ => {}
    }
    if trimmed.contains(' ') {
        return trimmed.to_string();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut out = String::with_capacity(trimmed.len() + 4);
    for (idx, &ch) in chars.iter().enumerate() {
        if idx > 0 {
            let prev = chars[idx - 1];
            let next_is_lower = chars.get(idx + 1).is_some_and(|c| c.is_ascii_lowercase());
            let boundary = (prev.is_ascii_lowercase() && ch.is_ascii_uppercase())
                || (prev.is_ascii_uppercase() && ch.is_ascii_uppercase() && next_is_lower)
                || (prev.is_ascii_alphabetic() && ch.is_ascii_digit());
            if boundary {
                out.push(' ');
            }
        }
        out.push(ch);
    }
    out
}

/// Infers broad map zone (`A`, `B`, `Mid`, `Spawn`) only when unambiguously
/// indicated by Valve's `env_cs_place` name.
pub fn infer_broad_area(place_name: &str) -> Option<String> {
    let lower = place_name.trim().to_ascii_lowercase();
    if lower == "bombsitea" || lower == "asite" || lower == "a site" || lower.ends_with("ofa") {
        return Some("A".to_string());
    }
    if lower == "bombsiteb"
        || lower == "bsite"
        || lower == "b site"
        || lower == "bplatform"
        || lower.ends_with("ofb")
    {
        return Some("B".to_string());
    }
    if lower == "mid"
        || lower == "middle"
        || lower == "secondmid"
        || lower == "topofmid"
        || lower == "connector"
    {
        return Some("Mid".to_string());
    }
    if lower == "tspawn" || lower == "ctspawn" || lower == "t spawn" || lower == "ct spawn" {
        return Some("Spawn".to_string());
    }
    None
}

// ---------------------------------------------------------------------------
// Source2Viewer-CLI 21.2 extraction and KV3/PHYS parsers
// ---------------------------------------------------------------------------

/// Builds `Source2Viewer-CLI 21.2` arguments to print the KV3 `DATA` block of
/// `maps/<map>/entities/default_ents.vents_c`.
pub fn build_vrf_ents_args(map_vpk: &Path, map_name: &str) -> Vec<OsString> {
    let safe = safe_map_name(map_name);
    let resource = format!("maps/{safe}/entities/default_ents.vents_c");
    vec![
        OsString::from("-i"),
        map_vpk.as_os_str().to_os_string(),
        OsString::from("-b"),
        OsString::from("DATA"),
        OsString::from("-f"),
        OsString::from(resource),
    ]
}

/// Builds `Source2Viewer-CLI 21.2` arguments to print the `PHYS` blocks of all
/// compiled entity models (`maps/<map>/entities/*.vmdl_c`) in a single fast call.
pub fn build_vrf_entity_phys_args(map_vpk: &Path, map_name: &str) -> Vec<OsString> {
    let safe = safe_map_name(map_name);
    let prefix = format!("maps/{safe}/entities/");
    vec![
        OsString::from("-i"),
        map_vpk.as_os_str().to_os_string(),
        OsString::from("-b"),
        OsString::from("PHYS"),
        OsString::from("-f"),
        OsString::from(prefix),
        OsString::from("-e"),
        OsString::from("vmdl_c"),
    ]
}

fn normalize_model_key(raw: &str) -> String {
    let normalized = raw.trim().replace('\\', "/").to_ascii_lowercase();
    normalized
        .strip_suffix("_c")
        .unwrap_or(&normalized)
        .to_string()
}

fn parse_quoted_string(raw: &str) -> Option<String> {
    let start = raw.find('"')?;
    let rest = &raw[start + 1..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn parse_bracket_vec3(raw: &str) -> Option<[f64; 3]> {
    let start = raw.find('[')?;
    let rest = &raw[start + 1..];
    let end = rest.find(']')?;
    let inner = &rest[..end];
    let mut parts = inner
        .split([',', ' ', '\t'])
        .filter(|token| !token.is_empty());
    let x: f64 = parts.next()?.parse().ok()?;
    let y: f64 = parts.next()?.parse().ok()?;
    let z: f64 = parts.next()?.parse().ok()?;
    if x.is_finite() && y.is_finite() && z.is_finite() {
        Some([x, y, z])
    } else {
        None
    }
}

fn parse_entity_kv_line(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('{')
        || trimmed.starts_with('}')
        || trimmed.starts_with("====")
        || trimmed.starts_with("//")
    {
        return None;
    }
    if let Some((key, value)) = trimmed.split_once('=') {
        return Some((key.trim(), value.trim()));
    }
    let mut split = trimmed.splitn(2, char::is_whitespace);
    let key = split.next()?.trim();
    let value = split.next()?.trim();
    if key.is_empty() || value.is_empty() {
        return None;
    }
    Some((key, value))
}

#[derive(Default)]
struct PendingEntity {
    classname: Option<String>,
    place_name: Option<String>,
    origin: Option<[f64; 3]>,
    angles: Option<[f64; 3]>,
    scales: Option<[f64; 3]>,
    model_path: Option<String>,
}

impl PendingEntity {
    fn into_place_volume(self) -> Option<PlaceVolume> {
        if self.classname.as_deref() != Some("env_cs_place") {
            return None;
        }
        let place_name = self.place_name?.trim().to_string();
        if place_name.is_empty() {
            return None;
        }
        let origin_arr = self.origin?;
        let display_name = format_place_display_name(&place_name);
        let broad_area = infer_broad_area(&place_name);
        Some(PlaceVolume {
            place_name,
            display_name,
            broad_area,
            origin: Vec3 {
                x: origin_arr[0],
                y: origin_arr[1],
                z: origin_arr[2],
            },
            angles: self.angles.unwrap_or([0.0, 0.0, 0.0]),
            scales: self.scales.unwrap_or([1.0, 1.0, 1.0]),
            model_path: self.model_path.map(|m| normalize_model_key(&m)),
            hulls: Vec::new(),
            world_bounds: None,
        })
    }
}

/// Parses `env_cs_place` entities from Source2Viewer-CLI 21.2 output.
///
/// Supports both:
/// - `-b DATA` KV3 output (`values = { classname = "env_cs_place" ... }`)
/// - `-d` decompiled `default_ents.vents` blocks (`====303====\nclassname "env_cs_place" ...`)
pub fn parse_env_cs_places_from_vents(text: &str) -> Vec<PlaceVolume> {
    let mut places = Vec::new();
    let mut current = PendingEntity::default();

    let flush = |pending: &mut PendingEntity, out: &mut Vec<PlaceVolume>| {
        let taken = std::mem::take(pending);
        if let Some(volume) = taken.into_place_volume() {
            out.push(volume);
        }
    };

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if (trimmed.starts_with("====") && trimmed.ends_with("===="))
            || trimmed == "keyValues3Data ="
            || trimmed.starts_with("keyValues3Data =")
            || trimmed == "values ="
            || trimmed == "attributes ="
        {
            flush(&mut current, &mut places);
            continue;
        }
        if trimmed == "}" || trimmed == "}," {
            if current.classname.is_some() {
                flush(&mut current, &mut places);
            }
            continue;
        }

        let Some((key, value)) = parse_entity_kv_line(trimmed) else {
            continue;
        };
        match key {
            "classname" => current.classname = parse_quoted_string(value),
            "place_name" => current.place_name = parse_quoted_string(value),
            "origin" => current.origin = parse_bracket_vec3(value),
            "angles" => current.angles = parse_bracket_vec3(value),
            "scales" => current.scales = parse_bracket_vec3(value),
            "model" => current.model_path = parse_quoted_string(value),
            _ => {}
        }
    }
    flush(&mut current, &mut places);
    places
}

fn decode_hex_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for token in text.split_whitespace() {
        if token.len() == 2
            && let Ok(b) = u8::from_str_radix(token, 16)
        {
            bytes.push(b);
        }
    }
    bytes
}

fn decode_planes_from_hex_bytes(bytes: &[u8]) -> Vec<HullPlane> {
    let mut planes = Vec::with_capacity(bytes.len() / 16);
    for chunk in bytes.chunks_exact(16) {
        let nx = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as f64;
        let ny = f32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]) as f64;
        let nz = f32::from_le_bytes([chunk[8], chunk[9], chunk[10], chunk[11]]) as f64;
        let dist = f32::from_le_bytes([chunk[12], chunk[13], chunk[14], chunk[15]]) as f64;
        if nx.is_finite() && ny.is_finite() && nz.is_finite() && dist.is_finite() {
            planes.push(HullPlane { nx, ny, nz, dist });
        }
    }
    planes
}

/// Parses Source2Viewer-CLI 21.2 batch `-b PHYS` output into a map from normalized
/// model path (e.g. `maps/de_inferno/entities/unnamed_13103_4_101.vmdl`) to its
/// extracted convex hulls (`m_Bounds` + `m_Planes`).
pub fn parse_vmdl_phys_blocks(text: &str) -> BTreeMap<String, Vec<ConvexHull>> {
    let mut out: BTreeMap<String, Vec<ConvexHull>> = BTreeMap::new();
    let mut current_model: Option<String> = None;
    let mut pending_min: Option<[f64; 3]> = None;
    let mut pending_max: Option<[f64; 3]> = None;
    let mut pending_planes: Vec<HullPlane> = Vec::new();
    let mut reading_planes = false;
    let mut planes_hex_buf = String::new();

    let flush_hull = |model: &Option<String>,
                      min_opt: &mut Option<[f64; 3]>,
                      max_opt: &mut Option<[f64; 3]>,
                      planes: &mut Vec<HullPlane>,
                      map: &mut BTreeMap<String, Vec<ConvexHull>>| {
        if let (Some(model_key), Some(min_arr), Some(max_arr)) =
            (model.as_ref(), min_opt.take(), max_opt.take())
        {
            let taken_planes = std::mem::take(planes);
            map.entry(model_key.clone()).or_default().push(ConvexHull {
                bounds: Aabb {
                    min: Vec3 {
                        x: min_arr[0],
                        y: min_arr[1],
                        z: min_arr[2],
                    },
                    max: Vec3 {
                        x: max_arr[0],
                        y: max_arr[1],
                        z: max_arr[2],
                    },
                },
                planes: taken_planes,
            });
        } else {
            *min_opt = None;
            *max_opt = None;
            planes.clear();
        }
    };

    for raw_line in text.lines() {
        let trimmed = raw_line.trim();

        // Header line printed by Source2Viewer-CLI for each resource:
        // `[1/95] maps/de_inferno/entities/unnamed_13103_4_101.vmdl_c`
        if trimmed.starts_with('[')
            && let Some(close_bracket) = trimmed.find(']')
        {
            let tag = &trimmed[1..close_bracket];
            if tag.contains('/')
                && tag
                    .split('/')
                    .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
            {
                if reading_planes {
                    pending_planes =
                        decode_planes_from_hex_bytes(&decode_hex_bytes(&planes_hex_buf));
                    planes_hex_buf.clear();
                    reading_planes = false;
                }
                flush_hull(
                    &current_model,
                    &mut pending_min,
                    &mut pending_max,
                    &mut pending_planes,
                    &mut out,
                );
                let path_part = trimmed[close_bracket + 1..].trim();
                if !path_part.is_empty() {
                    current_model = Some(normalize_model_key(path_part));
                }
                continue;
            }
        }

        if reading_planes {
            if let Some(end_idx) = trimmed.find(']') {
                planes_hex_buf.push(' ');
                planes_hex_buf.push_str(&trimmed[..end_idx]);
                pending_planes = decode_planes_from_hex_bytes(&decode_hex_bytes(&planes_hex_buf));
                planes_hex_buf.clear();
                reading_planes = false;
                flush_hull(
                    &current_model,
                    &mut pending_min,
                    &mut pending_max,
                    &mut pending_planes,
                    &mut out,
                );
            } else {
                planes_hex_buf.push(' ');
                planes_hex_buf.push_str(trimmed.trim_start_matches("#["));
            }
            continue;
        }

        if trimmed.starts_with("m_Hull") {
            flush_hull(
                &current_model,
                &mut pending_min,
                &mut pending_max,
                &mut pending_planes,
                &mut out,
            );
            continue;
        }

        if let Some((key, value)) = parse_entity_kv_line(trimmed) {
            match key {
                "m_vMinBounds" => pending_min = parse_bracket_vec3(value),
                "m_vMaxBounds" => pending_max = parse_bracket_vec3(value),
                "m_Planes" => {
                    if let Some(after_open) = value.find("#[") {
                        let rest = &value[after_open + 2..];
                        if let Some(close_idx) = rest.find(']') {
                            pending_planes =
                                decode_planes_from_hex_bytes(&decode_hex_bytes(&rest[..close_idx]));
                            flush_hull(
                                &current_model,
                                &mut pending_min,
                                &mut pending_max,
                                &mut pending_planes,
                                &mut out,
                            );
                        } else {
                            planes_hex_buf.clear();
                            planes_hex_buf.push_str(rest);
                            reading_planes = true;
                        }
                    } else {
                        // Next line starts with `#[`
                        planes_hex_buf.clear();
                        reading_planes = true;
                    }
                }
                _ => {}
            }
        }
    }

    if reading_planes {
        pending_planes = decode_planes_from_hex_bytes(&decode_hex_bytes(&planes_hex_buf));
    }
    flush_hull(
        &current_model,
        &mut pending_min,
        &mut pending_max,
        &mut pending_planes,
        &mut out,
    );

    out
}

/// Attaches parsed `PHYS` convex hulls to matching `PlaceVolume` records and
/// computes their world-space bounding boxes.
pub fn attach_phys_hulls(
    places: &mut [PlaceVolume],
    hulls_by_model: &BTreeMap<String, Vec<ConvexHull>>,
) -> usize {
    let mut attached = 0usize;
    for place in places.iter_mut() {
        if let Some(model) = place.model_path.as_deref()
            && let Some(hulls) = hulls_by_model.get(&normalize_model_key(model))
        {
            place.hulls = hulls.clone();
            place.refresh_world_bounds();
            attached += 1;
        }
    }
    attached
}

/// Runs `Source2Viewer-CLI 21.2` against a map VPK (e.g. `de_inferno.vpk` or
/// `de_cbble.vpk`) to extract all `env_cs_place` entities and their `PHYS` hulls.
pub fn extract_map_places(
    vrf_cli: &Path,
    map_vpk: &Path,
    map_name: &str,
) -> AppResult<MapPlaceIndex> {
    let safe = safe_map_name(map_name);
    if safe.is_empty() || safe != map_name {
        return Err(AppError::Invalid(format!("invalid map name: {map_name}")));
    }
    if !vrf_cli.is_file() {
        return Err(AppError::Install(format!(
            "{EXPECTED_VRF_LABEL} not found at {}",
            vrf_cli.display()
        )));
    }
    if !map_vpk.is_file() {
        return Err(AppError::NotFound(format!(
            "CS2 map VPK not found at {}",
            map_vpk.display()
        )));
    }

    let ents_args = build_vrf_ents_args(map_vpk, &safe);
    let ents_out = Command::new(vrf_cli).args(&ents_args).output()?;
    if !ents_out.status.success() {
        let stderr = String::from_utf8_lossy(&ents_out.stderr);
        return Err(AppError::Install(format!(
            "Source2Viewer-CLI failed extracting entities for {safe}: {}",
            stderr.trim()
        )));
    }
    let ents_text = String::from_utf8_lossy(&ents_out.stdout);
    let mut places = parse_env_cs_places_from_vents(&ents_text);
    if places.is_empty() {
        return Err(AppError::NotFound(format!(
            "no env_cs_place entities found in {}",
            map_vpk.display()
        )));
    }

    let phys_args = build_vrf_entity_phys_args(map_vpk, &safe);
    let phys_out = Command::new(vrf_cli).args(&phys_args).output()?;
    if !phys_out.status.success() {
        let stderr = String::from_utf8_lossy(&phys_out.stderr);
        return Err(AppError::Install(format!(
            "Source2Viewer-CLI failed extracting PHYS hulls for {safe}: {}",
            stderr.trim()
        )));
    }
    let phys_text = String::from_utf8_lossy(&phys_out.stdout);
    let hulls_by_model = parse_vmdl_phys_blocks(&phys_text);
    attach_phys_hulls(&mut places, &hulls_by_model);

    Ok(MapPlaceIndex {
        map_id: safe,
        extractor: EXPECTED_VRF_LABEL.to_string(),
        places,
    })
}

/// Resolves `<cs2_root>/game/csgo/maps/<map>.vpk` and extracts its `MapPlaceIndex`.
pub fn extract_map_places_from_cs2(
    vrf_cli: &Path,
    cs2_root: &Path,
    map_name: &str,
) -> AppResult<MapPlaceIndex> {
    let safe = safe_map_name(map_name);
    if safe.is_empty() || safe != map_name {
        return Err(AppError::Invalid(format!("invalid map name: {map_name}")));
    }
    let map_vpk: PathBuf = cs2_root
        .join("game")
        .join("csgo")
        .join("maps")
        .join(format!("{safe}.vpk"));
    extract_map_places(vrf_cli, &map_vpk, &safe)
}

// ---------------------------------------------------------------------------
// Full 10-player callout audit generation (ADR-6)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalloutOverride {
    pub place_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub broad_area: Option<String>,
}

impl CalloutOverride {
    pub fn into_resolved(&self) -> ResolvedCallout {
        let place_name = self.place_name.trim().to_string();
        let display_name = self
            .display_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .unwrap_or_else(|| format_place_display_name(&place_name));
        let broad_area = self
            .broad_area
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .or_else(|| infer_broad_area(&place_name));
        ResolvedCallout {
            place_name,
            display_name,
            broad_area,
            method: CalloutResolutionMethod::Manual,
            distance_units: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalloutAuditPlayer {
    #[serde(rename = "steamId64")]
    pub steam_id_64: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub organization: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalloutAuditEvent {
    pub event_id: i64,
    pub round: i64,
    pub utility_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub throw_callout: Option<ResolvedCallout>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landing_callout: Option<ResolvedCallout>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalloutAuditSet {
    pub set_id: String,
    pub player: CalloutAuditPlayer,
    pub events: Vec<CalloutAuditEvent>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalloutAudit {
    pub schema: String,
    pub version: u32,
    pub match_id: i64,
    pub series_slug: String,
    pub match_slug: String,
    pub map_id: String,
    pub extractor: String,
    pub player_count: usize,
    pub resolved_event_count: usize,
    pub nearest_fallback_count: usize,
    pub unresolved_event_count: usize,
    #[serde(default)]
    pub unresolved_event_ids: Vec<i64>,
    #[serde(default)]
    pub missing_organization_steamids: Vec<String>,
    pub sets: Vec<CalloutAuditSet>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditGenerationOptions {
    pub series_slug: String,
    pub match_slug: String,
    pub map_order: u32,
    /// Verified `steamid -> organization display name` mapping for match players.
    #[serde(default)]
    pub player_organizations: BTreeMap<String, String>,
    /// Manual landing callout overrides for throws > 128 units from any `env_cs_place`.
    #[serde(default)]
    pub landing_overrides: BTreeMap<i64, CalloutOverride>,
    /// Optional manual throw callout overrides.
    #[serde(default)]
    pub throw_overrides: BTreeMap<i64, CalloutOverride>,
    /// Require all 10 match players to be present with verified organizations (ADR-6).
    #[serde(default = "default_true")]
    pub require_full_ten_players: bool,
    /// Require 100% of match events to have resolved landing callouts before export.
    #[serde(default = "default_true")]
    pub require_all_landings_resolved: bool,
}

fn default_true() -> bool {
    true
}

/// Computes the canonical relative path under `DCN_WORK_ROOT` (depth 1, well
/// within `build-catalog.mjs`'s depth <= 4 search limit; Trap T-22):
/// `<series_slug>/callout-audit-m<map_order>-<short_map>.json`.
pub fn audit_relative_path(series_slug: &str, map_order: u32, map_name: &str) -> String {
    let clean_series = slugify_place(series_slug);
    let short_map = short_map_slug(map_name);
    format!("{clean_series}/callout-audit-m{map_order}-{short_map}.json")
}

pub(crate) fn short_map_slug(map_name: &str) -> String {
    let lower = map_name.trim().to_ascii_lowercase();
    let stripped = lower
        .strip_prefix("de_")
        .or_else(|| lower.strip_prefix("cs_"))
        .or_else(|| lower.strip_prefix("ar_"))
        .unwrap_or(&lower);
    slugify_place(stripped)
}

struct DbEventRow {
    id: i64,
    round_number: i64,
    utility_type: String,
    thrower_steamid: String,
    throw_x: f64,
    throw_y: f64,
    throw_z: f64,
    detonate_x: Option<f64>,
    detonate_y: Option<f64>,
    detonate_z: Option<f64>,
    land_x: Option<f64>,
    land_y: Option<f64>,
    land_z: Option<f64>,
    throw_callout_place: Option<String>,
    throw_callout_display: Option<String>,
    throw_callout_area: Option<String>,
    landing_callout_place: Option<String>,
    landing_callout_display: Option<String>,
    landing_callout_area: Option<String>,
}

/// Generates a full match callout audit covering ALL players in `match_id`
/// (including players with 0 utility throws, per ADR-6) and resolving every
/// event's throw and landing callout.
pub fn generate_match_callout_audit(
    conn: &Connection,
    match_id: i64,
    places: Option<&MapPlaceIndex>,
    options: &AuditGenerationOptions,
) -> AppResult<CalloutAudit> {
    let map_id: String = conn
        .query_row(
            "SELECT map_name FROM matches WHERE id = ?1",
            params![match_id],
            |row| row.get(0),
        )
        .map_err(|err| match err {
            rusqlite::Error::QueryReturnedNoRows => AppError::NotFound(format!("match {match_id}")),
            other => AppError::Db(other),
        })?;

    // Load all players in the match alongside any verified `player_teams` / `teams` rows.
    let mut player_stmt = conn.prepare(
        "SELECT p.steamid, p.name, t.display_name
         FROM players p
         LEFT JOIN player_teams pt ON pt.match_id = p.match_id AND pt.steamid = p.steamid
         LEFT JOIN teams t ON t.id = pt.team_id
         WHERE p.match_id = ?1
         ORDER BY p.steamid",
    )?;
    let mut players: BTreeMap<String, (String, Option<String>)> = BTreeMap::new();
    let player_rows = player_stmt.query_map(params![match_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    for row in player_rows {
        let (steamid, name, db_org) = row?;
        let resolved_org = options
            .player_organizations
            .get(&steamid)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| db_org.filter(|s| !s.trim().is_empty()));
        players.insert(steamid, (name, resolved_org));
    }

    // Load all utility events for the match with any existing DB callout labels.
    let mut event_stmt = conn.prepare(
        "SELECT e.id, e.round_number, e.utility_type, e.thrower_steamid,
                e.throw_x, e.throw_y, e.throw_z,
                e.detonate_x, e.detonate_y, e.detonate_z,
                e.land_x, e.land_y, e.land_z,
                tc.place_name, tc.display_name, tc.broad_area,
                lc.place_name, lc.display_name, lc.broad_area
         FROM utility_events e
         LEFT JOIN callouts tc ON tc.id = e.throw_callout_id
         LEFT JOIN callouts lc ON lc.id = e.landing_callout_id
         WHERE e.match_id = ?1
         ORDER BY e.round_number, e.throw_tick, e.id",
    )?;
    let events: Vec<DbEventRow> = event_stmt
        .query_map(params![match_id], |row| {
            Ok(DbEventRow {
                id: row.get(0)?,
                round_number: row.get(1)?,
                utility_type: row.get(2)?,
                thrower_steamid: row.get(3)?,
                throw_x: row.get(4)?,
                throw_y: row.get(5)?,
                throw_z: row.get(6)?,
                detonate_x: row.get(7)?,
                detonate_y: row.get(8)?,
                detonate_z: row.get(9)?,
                land_x: row.get(10)?,
                land_y: row.get(11)?,
                land_z: row.get(12)?,
                throw_callout_place: row.get(13)?,
                throw_callout_display: row.get(14)?,
                throw_callout_area: row.get(15)?,
                landing_callout_place: row.get(16)?,
                landing_callout_display: row.get(17)?,
                landing_callout_area: row.get(18)?,
            })
        })?
        .collect::<Result<_, _>>()?;

    // Ensure every thrower in `utility_events` is present in `players` even if a
    // partial fixture omitted them from the `players` table.
    for ev in &events {
        players
            .entry(ev.thrower_steamid.clone())
            .or_insert_with(|| {
                let org = options
                    .player_organizations
                    .get(&ev.thrower_steamid)
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty());
                (ev.thrower_steamid.clone(), org)
            });
    }

    let mut events_by_player: BTreeMap<String, Vec<CalloutAuditEvent>> = BTreeMap::new();
    for steamid in players.keys() {
        events_by_player.insert(steamid.clone(), Vec::new());
    }

    let mut resolved_event_count = 0usize;
    let mut nearest_fallback_count = 0usize;
    let mut unresolved_event_ids = Vec::new();

    for ev in events {
        let throw_pos = Vec3 {
            x: ev.throw_x,
            y: ev.throw_y,
            z: ev.throw_z,
        };
        let throw_callout = if let Some(override_entry) = options.throw_overrides.get(&ev.id) {
            Some(override_entry.into_resolved())
        } else if let Some(place_name) = ev
            .throw_callout_place
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(ResolvedCallout {
                place_name: place_name.to_string(),
                display_name: ev
                    .throw_callout_display
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format_place_display_name(place_name)),
                broad_area: ev
                    .throw_callout_area
                    .clone()
                    .or_else(|| infer_broad_area(place_name)),
                method: CalloutResolutionMethod::LastPlaceName,
                distance_units: 0.0,
            })
        } else {
            places.and_then(|idx| idx.lookup_landing(throw_pos))
        };

        let landing_pos = match (ev.land_x, ev.land_y, ev.land_z) {
            (Some(x), Some(y), Some(z)) => Some(Vec3 { x, y, z }),
            _ => match (ev.detonate_x, ev.detonate_y, ev.detonate_z) {
                (Some(x), Some(y), Some(z)) => Some(Vec3 { x, y, z }),
                _ => None,
            },
        };

        let landing_callout = if let Some(override_entry) = options.landing_overrides.get(&ev.id) {
            Some(override_entry.into_resolved())
        } else if let Some(place_name) = ev
            .landing_callout_place
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(ResolvedCallout {
                place_name: place_name.to_string(),
                display_name: ev
                    .landing_callout_display
                    .clone()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| format_place_display_name(place_name)),
                broad_area: ev
                    .landing_callout_area
                    .clone()
                    .or_else(|| infer_broad_area(place_name)),
                method: CalloutResolutionMethod::EnvCsPlaceExact,
                distance_units: 0.0,
            })
        } else if let (Some(idx), Some(pos)) = (places, landing_pos) {
            idx.lookup_landing(pos)
        } else {
            None
        };

        match &landing_callout {
            Some(resolved) => {
                resolved_event_count += 1;
                if resolved.method == CalloutResolutionMethod::EnvCsPlaceNearest {
                    nearest_fallback_count += 1;
                }
            }
            None => {
                unresolved_event_ids.push(ev.id);
            }
        }

        events_by_player
            .entry(ev.thrower_steamid)
            .or_default()
            .push(CalloutAuditEvent {
                event_id: ev.id,
                round: ev.round_number,
                utility_type: ev.utility_type,
                throw_callout,
                landing_callout,
            });
    }

    let mut missing_organization_steamids = Vec::new();
    let mut sets = Vec::with_capacity(players.len());
    for (steamid, (display_name, organization)) in &players {
        if organization.is_none() {
            missing_organization_steamids.push(steamid.clone());
        }
        let player_events = events_by_player.remove(steamid).unwrap_or_default();
        sets.push(CalloutAuditSet {
            set_id: format!("match-{match_id}-player-{steamid}"),
            player: CalloutAuditPlayer {
                steam_id_64: steamid.clone(),
                display_name: display_name.clone(),
                organization: organization.clone(),
            },
            events: player_events,
        });
    }

    if options.require_full_ten_players {
        if players.len() < STANDARD_MATCH_PLAYER_COUNT {
            return Err(AppError::Invalid(format!(
                "callout audit for match {match_id} has only {} player(s); ADR-6 requires all {STANDARD_MATCH_PLAYER_COUNT} players (including players with 0 throws)",
                players.len()
            )));
        }
        if !missing_organization_steamids.is_empty() {
            return Err(AppError::Invalid(format!(
                "callout audit for match {match_id} is missing verified team organizations for {} player(s): {}",
                missing_organization_steamids.len(),
                missing_organization_steamids.join(", ")
            )));
        }
    }

    if options.require_all_landings_resolved && !unresolved_event_ids.is_empty() {
        let preview: Vec<String> = unresolved_event_ids
            .iter()
            .take(10)
            .map(ToString::to_string)
            .collect();
        return Err(AppError::Invalid(format!(
            "callout audit for match {match_id} has {} unresolved landing callout(s) (> {NEAREST_PLACE_FALLBACK_UNITS:.0} units from any env_cs_place; name them via landing_overrides before export): {}",
            unresolved_event_ids.len(),
            preview.join(", ")
        )));
    }

    let extractor = places
        .map(|idx| idx.extractor.clone())
        .unwrap_or_else(|| EXPECTED_VRF_LABEL.to_string());

    Ok(CalloutAudit {
        schema: CALLOUT_AUDIT_SCHEMA.to_string(),
        version: 1,
        match_id,
        series_slug: slugify_place(&options.series_slug),
        match_slug: slugify_place(&options.match_slug),
        map_id,
        extractor,
        player_count: sets.len(),
        resolved_event_count,
        nearest_fallback_count,
        unresolved_event_count: unresolved_event_ids.len(),
        unresolved_event_ids,
        missing_organization_steamids,
        sets,
    })
}

/// Persists resolved throw and landing callouts from an audit back into a SQLite
/// database (either live `demostrike.sqlite` or an export snapshot).
pub fn persist_resolved_callouts_to_db(
    conn: &Connection,
    map_name: &str,
    audit: &CalloutAudit,
) -> AppResult<usize> {
    let mut updated = 0usize;
    let mut updated_callouts: BTreeSet<String> = BTreeSet::new();

    for set in &audit.sets {
        for ev in &set.events {
            let mut throw_id: Option<String> = None;
            let mut landing_id: Option<String> = None;

            if let Some(throw_c) = &ev.throw_callout
                && let Some(cid) =
                    upsert_callout_if_known_map(conn, map_name, Some(&throw_c.place_name))?
            {
                if updated_callouts.insert(cid.clone()) {
                    conn.execute(
                        "UPDATE callouts SET display_name = ?2, broad_area = COALESCE(?3, broad_area) WHERE id = ?1",
                        params![cid, throw_c.display_name, throw_c.broad_area],
                    )?;
                }
                throw_id = Some(cid);
            }

            if let Some(land_c) = &ev.landing_callout
                && let Some(cid) =
                    upsert_callout_if_known_map(conn, map_name, Some(&land_c.place_name))?
            {
                if updated_callouts.insert(cid.clone()) {
                    conn.execute(
                        "UPDATE callouts SET display_name = ?2, broad_area = COALESCE(?3, broad_area) WHERE id = ?1",
                        params![cid, land_c.display_name, land_c.broad_area],
                    )?;
                }
                landing_id = Some(cid);
            }

            if throw_id.is_some() || landing_id.is_some() {
                conn.execute(
                    "UPDATE utility_events
                     SET throw_callout_id = COALESCE(?2, throw_callout_id),
                         landing_callout_id = COALESCE(?3, landing_callout_id)
                     WHERE id = ?1",
                    params![ev.event_id, throw_id, landing_id],
                )?;
                updated += 1;
            }
        }
    }

    Ok(updated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{AnalyzedEvent, AnalyzedMatch, AnalyzedRound};
    use crate::db::{open_in_memory, queries::insert_match};
    use crate::domain::UtilityType;
    use crate::parser::raw::RawPlayer;

    const SAMPLE_VENTS_KV3: &str = r#"
		{
			m_connections = [  ]
			m_keyValuesData = #[  ]
			keyValues3Data =
			{
				version = 1
				values =
				{
					place_name = "Bridge"
					targetname = ""
					classname = "env_cs_place"
					origin = [ -371.5, -154.0, 254.0 ]
					angles = [ 0.0, 0.0, 0.0 ]
					scales = [ 1.0, 1.0, 1.0 ]
					model = resource_name:"maps/de_inferno/entities/unnamed_13103_4_101.vmdl"
				}
			}
		},
		{
			m_connections = [  ]
			keyValues3Data =
			{
				version = 1
				values =
				{
					place_name = "BombsiteA"
					classname = "env_cs_place"
					origin = [ 2000.0, 400.0, 160.0 ]
					angles = [ 0.0, 0.0, 0.0 ]
					scales = [ 1.0, 1.0, 1.0 ]
					model = resource_name:"maps/de_inferno/entities/unnamed_13103_4_2011.vmdl"
				}
			}
		},
		{
			keyValues3Data =
			{
				values =
				{
					classname = "func_nav_markup"
					origin = [ 0.0, 0.0, 0.0 ]
				}
			}
		},
"#;

    const SAMPLE_PHYS_OUTPUT: &str = r#"
[1/2] maps/de_inferno/entities/unnamed_13103_4_101.vmdl_c
--- Data for block "PHYS" ---
{
	m_parts =
	[
		{
			m_rnShape =
			{
				m_hulls =
				[
					{
						m_Hull =
						{
							m_Bounds =
							{
								m_vMinBounds = [ -62.5, -125.0, -53.25 ]
								m_vMaxBounds = [ 62.5, 174.0, 53.25 ]
							}
							m_Planes =
							#[
								00 00 00 00 00 00 80 3F 00 00 00 00 00 00 2E 43
								00 00 00 00 00 00 00 00 00 00 80 BF 00 00 55 42
								00 00 00 00 00 00 80 BF 00 00 00 00 00 00 FA 42
								00 00 80 3F 00 00 00 00 00 00 00 00 00 00 7A 42
								00 00 00 00 00 00 00 00 00 00 80 3F 00 00 55 42
								00 00 80 BF 00 00 00 00 00 00 00 00 00 00 7A 42
							]
						}
					},
				]
			}
		},
	]
}

[2/2] maps/de_inferno/entities/unnamed_13103_4_2011.vmdl_c
--- Data for block "PHYS" ---
{
	m_parts =
	[
		{
			m_rnShape =
			{
				m_hulls =
				[
					{
						m_Hull =
						{
							m_Bounds =
							{
								m_vMinBounds = [ -200.0, -200.0, -100.0 ]
								m_vMaxBounds = [ 200.0, 200.0, 100.0 ]
							}
							m_Planes = #[  ]
						}
					},
				]
			}
		},
	]
}
"#;

    #[test]
    fn parses_kv3_and_decompiled_vents_env_cs_place_entities() {
        let mut places = parse_env_cs_places_from_vents(SAMPLE_VENTS_KV3);
        assert_eq!(places.len(), 2);
        assert_eq!(places[0].place_name, "Bridge");
        assert_eq!(places[1].place_name, "BombsiteA");
        assert_eq!(places[1].display_name, "A Site");
        assert_eq!(places[1].broad_area.as_deref(), Some("A"));

        let hulls = parse_vmdl_phys_blocks(SAMPLE_PHYS_OUTPUT);
        assert_eq!(hulls.len(), 2);
        let bridge_hulls = hulls
            .get("maps/de_inferno/entities/unnamed_13103_4_101.vmdl")
            .expect("bridge hull parsed");
        assert_eq!(bridge_hulls.len(), 1);
        assert_eq!(bridge_hulls[0].planes.len(), 6);

        let attached = attach_phys_hulls(&mut places, &hulls);
        assert_eq!(attached, 2);

        let index = MapPlaceIndex {
            map_id: "de_inferno".to_string(),
            extractor: EXPECTED_VRF_LABEL.to_string(),
            places,
        };

        // Exact containment inside Bridge: origin (-371.5, -154.0, 254.0), local x in [-62.5, 62.5]
        let inside = index
            .lookup_landing(Vec3 {
                x: -350.0,
                y: -100.0,
                z: 254.0,
            })
            .expect("exact bridge hit");
        assert_eq!(inside.place_name, "Bridge");
        assert_eq!(inside.method, CalloutResolutionMethod::EnvCsPlaceExact);
        assert_eq!(inside.distance_units, 0.0);

        // Nearest fallback within 128 units: max x of Bridge is -371.5 + 62.5 = -309.0.
        // Point at x = -209.0 is 100 units away -> must resolve as EnvCsPlaceNearest.
        let near = index
            .lookup_landing(Vec3 {
                x: -209.0,
                y: -154.0,
                z: 254.0,
            })
            .expect("within 128-unit fallback");
        assert_eq!(near.place_name, "Bridge");
        assert_eq!(near.method, CalloutResolutionMethod::EnvCsPlaceNearest);
        assert!((near.distance_units - 100.0).abs() < 1e-2);

        // Beyond 128 units: x = -150.0 is 159 units away -> must return None (unresolved).
        let far = index.lookup_landing(Vec3 {
            x: -150.0,
            y: -154.0,
            z: 254.0,
        });
        assert!(far.is_none());
    }

    #[test]
    fn parses_decompiled_vents_format_with_separator_headers() {
        let decompiled = r#"
====303====
place_name                     "SecondMid"
classname                      "env_cs_place"
origin                         [ 164.0, -119.5, 95.375 ]
angles                         [ 0.0, 0.0, 0.0 ]
scales                         [ 1.0, 1.0, 1.0 ]
model                          resource_name:"maps/de_inferno/entities/unnamed_13103_4_1995.vmdl"
====304====
classname                      "info_player_start"
origin                         [ 0.0, 0.0, 0.0 ]
"#;
        let places = parse_env_cs_places_from_vents(decompiled);
        assert_eq!(places.len(), 1);
        assert_eq!(places[0].place_name, "SecondMid");
        assert_eq!(places[0].display_name, "Second Mid");
        assert_eq!(places[0].broad_area.as_deref(), Some("Mid"));
    }

    #[test]
    fn builds_source2viewer_cli_21_2_arguments() {
        let ents = build_vrf_ents_args(Path::new("C:/maps/de_cbble.vpk"), "de_cbble");
        let ents_str: Vec<String> = ents
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            ents_str,
            vec![
                "-i",
                "C:/maps/de_cbble.vpk",
                "-b",
                "DATA",
                "-f",
                "maps/de_cbble/entities/default_ents.vents_c"
            ]
        );

        let phys = build_vrf_entity_phys_args(Path::new("C:/maps/de_cbble.vpk"), "de_cbble");
        let phys_str: Vec<String> = phys
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            phys_str,
            vec![
                "-i",
                "C:/maps/de_cbble.vpk",
                "-b",
                "PHYS",
                "-f",
                "maps/de_cbble/entities/",
                "-e",
                "vmdl_c"
            ]
        );
    }

    #[test]
    fn generates_full_ten_player_audit_including_players_without_throws() {
        let mut conn = open_in_memory().unwrap();
        let mut players = Vec::new();
        let mut orgs = BTreeMap::new();
        for i in 1..=10 {
            let sid = format!("765611980000000{:02}", i);
            players.push(RawPlayer {
                steamid: sid.clone(),
                name: format!("Player{i}"),
            });
            let org = if i <= 5 { "FURIA" } else { "FALCONS" };
            orgs.insert(sid, org.to_string());
        }

        let analyzed = AnalyzedMatch {
            map_name: "de_inferno".into(),
            tick_rate: 64.0,
            duration_ticks: 100_000,
            players,
            rounds: vec![AnalyzedRound {
                round_number: 1,
                start_tick: Some(1000),
                freeze_end_tick: Some(2000),
                end_tick: Some(8000),
                winner: Some("CT".into()),
                end_reason: Some("ct_win_elimination".into()),
                team_a_side: Some("CT".into()),
                team_b_side: Some("T".into()),
                team_a_score: None,
                team_b_score: None,
                team_a_economy_type: None,
                team_b_economy_type: None,
                ct_equip_value: None,
                t_equip_value: None,
            }],
            events: vec![AnalyzedEvent {
                round_number: 1,
                utility_type: UtilityType::Smoke,
                thrower_steamid: "76561198000000001".into(),
                thrower_name: "Player1".into(),
                thrower_team: "CT".into(),
                observer_slot: Some(1),
                throw_tick: 3000,
                throw_time: 15.0,
                throw_pos: Vec3 {
                    x: -350.0,
                    y: -100.0,
                    z: 254.0,
                },
                detonate_tick: Some(3200),
                detonate_pos: Some(Vec3 {
                    x: 2010.0,
                    y: 410.0,
                    z: 160.0,
                }),
                land_pos: Some(Vec3 {
                    x: 2010.0,
                    y: 410.0,
                    z: 160.0,
                }),
                throw_pitch: None,
                throw_yaw: None,
                throw_vel_x: None,
                throw_vel_y: None,
                throw_vel_z: None,
                throw_is_ducking: None,
                throw_is_airborne: None,
                last_place_name: Some("Bridge".into()),
                trajectory: vec![],
                bounces: vec![],
                projectile_entity_id: Some(42),
                blind_enemy_duration: 0.0,
                blind_team_duration: 0.0,
                enemies_blinded: 0,
                enemies_flashed_facing: None,
                teammates_blinded: 0,
                damage_enemy: 0,
                damage_team: 0,
                kills: 0,
                flash_assists: 0,
                blind_attribution_complete: true,
                damage_attribution_complete: true,
                kill_attribution_complete: true,
                assist_attribution_complete: true,
                nearby_players: vec![],
            }],
            effect_facts: vec![],
            player_round_combat: vec![],
            raw_combat_hurts: vec![],
            raw_combat_deaths: vec![],
            bomb_events: vec![],
            bomb_event_stream_available: false,
            position_stream_available: false,
            viewer_positions: vec![],
            viewer_trajectories: vec![],
            shots: vec![],
            grenade_buys: vec![],
            player_match_stats: vec![],
            score_ct: 13,
            score_t: 7,
        };

        let match_id = insert_match(&mut conn, "furia-vs-falcons-m3-inferno.dem", &analyzed)
            .expect("insert match");
        assert!(match_id >= 1001);

        let mut places = parse_env_cs_places_from_vents(SAMPLE_VENTS_KV3);
        let hulls = parse_vmdl_phys_blocks(SAMPLE_PHYS_OUTPUT);
        attach_phys_hulls(&mut places, &hulls);
        let index = MapPlaceIndex {
            map_id: "de_inferno".into(),
            extractor: EXPECTED_VRF_LABEL.into(),
            places,
        };

        let audit = generate_match_callout_audit(
            &conn,
            match_id,
            Some(&index),
            &AuditGenerationOptions {
                series_slug: "furia-vs-falcons".into(),
                match_slug: "furia-vs-falcons-m3-inferno".into(),
                map_order: 3,
                player_organizations: orgs,
                landing_overrides: BTreeMap::new(),
                throw_overrides: BTreeMap::new(),
                require_full_ten_players: true,
                require_all_landings_resolved: true,
            },
        )
        .expect("full 10-player audit succeeds");

        assert_eq!(audit.player_count, 10);
        assert_eq!(audit.sets.len(), 10);
        assert_eq!(audit.resolved_event_count, 1);
        assert_eq!(audit.unresolved_event_count, 0);
        assert!(audit.sets.iter().all(|s| s.player.organization.is_some()));
        // 9 players have 0 throws but still appear with their organization.
        let zero_throw_players = audit.sets.iter().filter(|s| s.events.is_empty()).count();
        assert_eq!(zero_throw_players, 9);

        let throw_ev = &audit.sets[0].events[0];
        assert_eq!(
            throw_ev.throw_callout.as_ref().unwrap().place_name,
            "Bridge"
        );
        assert_eq!(
            throw_ev.landing_callout.as_ref().unwrap().place_name,
            "BombsiteA"
        );
        assert_eq!(
            audit_relative_path("furia-vs-falcons", 3, "de_inferno"),
            "furia-vs-falcons/callout-audit-m3-inferno.json"
        );
    }
}
