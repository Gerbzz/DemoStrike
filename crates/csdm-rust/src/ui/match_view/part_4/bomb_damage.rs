//! 2D viewer bomb damage color bands, base64 map data decoder, shockwave estimator,
//! site resolver, and legacy radial Gaussian model.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/bomb-damage-colors.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/decode-map-bomb-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/estimate-bomb-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/estimate-bomb-damage.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/find-bomb-site-index.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/find-bomb-site-index.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/legacy-bomb-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/bomb-damage/legacy-bomb-damage.test.ts

use super::types::{
    BombPlanted, MapBombDamage, MapBombDamageGrid, MapBombDamageSite, RadarLevel, Vec3,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

// ---------------------------------------------------------------------------
// bomb-damage-colors.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDamageBand {
    pub min_damage: i32,
    pub color: [u8; 3],
    pub alpha: f64,
}

pub const BOMB_DAMAGE_BANDS: [BombDamageBand; 5] = [
    BombDamageBand {
        min_damage: 100,
        color: [255, 64, 160],
        alpha: 0.62,
    },
    BombDamageBand {
        min_damage: 75,
        color: [222, 72, 214],
        alpha: 0.5,
    },
    BombDamageBand {
        min_damage: 50,
        color: [176, 96, 235],
        alpha: 0.42,
    },
    BombDamageBand {
        min_damage: 25,
        color: [132, 118, 236],
        alpha: 0.34,
    },
    BombDamageBand {
        min_damage: 1,
        color: [150, 150, 230],
        alpha: 0.22,
    },
];

pub const BOMB_DAMAGE_LETHAL_BAND: BombDamageBand = BOMB_DAMAGE_BANDS[0];

pub fn get_bomb_damage_band(damage: i32) -> Option<BombDamageBand> {
    BOMB_DAMAGE_BANDS
        .iter()
        .copied()
        .find(|band| damage >= band.min_damage)
}

pub fn to_rgba(color: [u8; 3], alpha: f64) -> String {
    format!("rgba({}, {}, {}, {})", color[0], color[1], color[2], alpha)
}

// ---------------------------------------------------------------------------
// decode-map-bomb-damage.ts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BombDamageDecodeError {
    #[error("invalid base64 character at index {index}")]
    InvalidBase64Char { index: usize },
    #[error("invalid base64 length: {len}")]
    InvalidBase64Length { len: usize },
    #[error("expected even byte length for 16-bit array, got {byte_len}")]
    OddByteLength { byte_len: usize },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecodedMapBombDamageLayer {
    pub level: RadarLevel,
    pub floor_z: Vec<i16>,
    pub distances: Vec<Vec<u16>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecodedMapBombDamage {
    pub grid: MapBombDamageGrid,
    pub sites: Vec<MapBombDamageSite>,
    pub layers: Vec<DecodedMapBombDamageLayer>,
}

fn decode_base64_sextet(byte: u8) -> Option<u8> {
    match byte {
        b'A'..=b'Z' => Some(byte - b'A'),
        b'a'..=b'z' => Some(byte - b'a' + 26),
        b'0'..=b'9' => Some(byte - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

pub fn base64_to_bytes(input: &str) -> Result<Vec<u8>, BombDamageDecodeError> {
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !matches!(b, b' ' | b'\n' | b'\r' | b'\t'))
        .collect();
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }
    if !cleaned.len().is_multiple_of(4) {
        return Err(BombDamageDecodeError::InvalidBase64Length { len: cleaned.len() });
    }

    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for (chunk_idx, chunk) in cleaned.chunks_exact(4).enumerate() {
        let base_idx = chunk_idx * 4;
        let a = decode_base64_sextet(chunk[0])
            .ok_or(BombDamageDecodeError::InvalidBase64Char { index: base_idx })?;
        let b = decode_base64_sextet(chunk[1])
            .ok_or(BombDamageDecodeError::InvalidBase64Char { index: base_idx + 1 })?;
        let c_pad = chunk[2] == b'=';
        let d_pad = chunk[3] == b'=';
        if c_pad && !d_pad {
            return Err(BombDamageDecodeError::InvalidBase64Char { index: base_idx + 2 });
        }
        let c = if c_pad {
            0
        } else {
            decode_base64_sextet(chunk[2])
                .ok_or(BombDamageDecodeError::InvalidBase64Char { index: base_idx + 2 })?
        };
        let d = if d_pad {
            0
        } else {
            decode_base64_sextet(chunk[3])
                .ok_or(BombDamageDecodeError::InvalidBase64Char { index: base_idx + 3 })?
        };

        out.push((a << 2) | (b >> 4));
        if !c_pad {
            out.push((b << 4) | (c >> 2));
        }
        if !d_pad {
            out.push((c << 6) | d);
        }
    }
    Ok(out)
}

fn bytes_to_i16_le(bytes: &[u8]) -> Result<Vec<i16>, BombDamageDecodeError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(BombDamageDecodeError::OddByteLength {
            byte_len: bytes.len(),
        });
    }
    Ok(bytes
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect())
}

fn bytes_to_u16_le(bytes: &[u8]) -> Result<Vec<u16>, BombDamageDecodeError> {
    if !bytes.len().is_multiple_of(2) {
        return Err(BombDamageDecodeError::OddByteLength {
            byte_len: bytes.len(),
        });
    }
    Ok(bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect())
}

pub fn decode_map_bomb_damage(
    data: &MapBombDamage,
) -> Result<DecodedMapBombDamage, BombDamageDecodeError> {
    let mut layers = Vec::with_capacity(data.layers.len());
    for layer in &data.layers {
        let floor_z_bytes = base64_to_bytes(&layer.floor_z)?;
        let floor_z = bytes_to_i16_le(&floor_z_bytes)?;
        let mut distances = Vec::with_capacity(layer.distances.len());
        for encoded in &layer.distances {
            let bytes = base64_to_bytes(encoded)?;
            distances.push(bytes_to_u16_le(&bytes)?);
        }
        layers.push(DecodedMapBombDamageLayer {
            level: layer.level,
            floor_z,
            distances,
        });
    }

    Ok(DecodedMapBombDamage {
        grid: data.grid.clone(),
        sites: data.sites.clone(),
        layers,
    })
}

// ---------------------------------------------------------------------------
// estimate-bomb-damage.ts
// ---------------------------------------------------------------------------

/// The blast kills up to the lethal reach of the site, then damage decreases linearly by 100 HP
/// over 1800 units whatever the site, truncated to an integer.
pub const BOMB_DAMAGE_FALLOFF_DISTANCE: f64 = 1800.0;

pub fn estimate_bomb_damage(distance: f64, lethal_reach: f64) -> i32 {
    if distance <= lethal_reach {
        return 100;
    }

    let damage = 100.0 - (100.0 * (distance - lethal_reach)) / BOMB_DAMAGE_FALLOFF_DISTANCE;
    (damage.floor() as i32).max(0)
}

// ---------------------------------------------------------------------------
// find-bomb-site-index.ts
// ---------------------------------------------------------------------------

fn get_distance_to_site(site: &MapBombDamageSite, position: Vec3) -> f64 {
    let delta_x = (site.min.x - position.x).max(0.0).max(position.x - site.max.x);
    let delta_y = (site.min.y - position.y).max(0.0).max(position.y - site.max.y);
    let delta_z = (site.min.z - position.z).max(0.0).max(position.z - site.max.z);

    (delta_x * delta_x + delta_y * delta_y + delta_z * delta_z).sqrt()
}

pub fn find_bomb_site_index(sites: &[MapBombDamageSite], site_label: &str, position: Vec3) -> usize {
    let letter = site_label.trim().to_uppercase();
    if let Some(index) = sites.iter().position(|site| site.letter.as_str() == letter) {
        return index;
    }

    let mut closest_index = 0;
    let mut closest_distance = f64::INFINITY;
    for (index, site) in sites.iter().enumerate() {
        let distance = get_distance_to_site(site, position);
        if distance < closest_distance {
            closest_distance = distance;
            closest_index = index;
        }
    }
    closest_index
}

pub fn find_bomb_site_index_for_plant(sites: &[MapBombDamageSite], bomb: &BombPlanted) -> usize {
    find_bomb_site_index(
        sites,
        &bomb.site,
        Vec3 {
            x: bomb.x,
            y: bomb.y,
            z: bomb.z,
        },
    )
}

// ---------------------------------------------------------------------------
// legacy-bomb-damage.ts
// ---------------------------------------------------------------------------

pub const LEGACY_BOMB_DAMAGE: f64 = 500.0;
pub const LEGACY_BOMB_RADIUS: f64 = LEGACY_BOMB_DAMAGE * 3.5;
pub const LEGACY_BOMB_SIGMA: f64 = LEGACY_BOMB_RADIUS / 3.0;
pub const LEGACY_ARMOR_DAMAGE_RATIO: f64 = 0.5;

/// Distance from the bomb up to which the legacy Gaussian blast kills a player with `health`.
pub fn get_legacy_lethal_distance(health: f64, has_armor: bool) -> f64 {
    let max_damage = if has_armor {
        LEGACY_BOMB_DAMAGE * LEGACY_ARMOR_DAMAGE_RATIO
    } else {
        LEGACY_BOMB_DAMAGE
    };
    if health > max_damage || health <= 0.0 {
        return 0.0;
    }

    LEGACY_BOMB_SIGMA * (2.0 * (max_damage / health).ln()).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{BombSiteLetter, MapBombDamageLayer};

    fn make_site(
        letter: BombSiteLetter,
        min: [f64; 3],
        max: [f64; 3],
    ) -> MapBombDamageSite {
        MapBombDamageSite {
            letter,
            min: Vec3 {
                x: min[0],
                y: min[1],
                z: min[2],
            },
            max: Vec3 {
                x: max[0],
                y: max[1],
                z: max[2],
            },
            lethal_reach: 2000.0,
        }
    }

    // Mirrors estimate-bomb-damage.test.ts
    #[test]
    fn estimate_bomb_damage_matches_upstream() {
        let lethal_reach = 1795.0; // Mirage A site
        assert_eq!(estimate_bomb_damage(0.0, lethal_reach), 100);
        assert_eq!(estimate_bomb_damage(1000.0, lethal_reach), 100);
        assert_eq!(estimate_bomb_damage(lethal_reach, lethal_reach), 100);

        assert_eq!(estimate_bomb_damage(lethal_reach + 900.0, lethal_reach), 50);
        assert_eq!(estimate_bomb_damage(2228.0 + 900.0, 2228.0), 50); // Mirage B site
        assert_eq!(estimate_bomb_damage(lethal_reach + 1434.0, lethal_reach), 20);

        assert_eq!(estimate_bomb_damage(lethal_reach + 10.0, lethal_reach), 99);
        assert_eq!(estimate_bomb_damage(lethal_reach + 1660.0, lethal_reach), 7);

        assert_eq!(
            estimate_bomb_damage(lethal_reach + BOMB_DAMAGE_FALLOFF_DISTANCE, lethal_reach),
            0
        );
        assert_eq!(estimate_bomb_damage(10000.0, lethal_reach), 0);
    }

    // Mirrors find-bomb-site-index.test.ts
    #[test]
    fn find_bomb_site_index_matches_upstream() {
        let cache_sites = vec![
            make_site(BombSiteLetter::B, [-500.0, -1500.0, 1600.0], [100.0, -1000.0, 1700.0]),
            make_site(BombSiteLetter::A, [-300.0, 1600.0, 1600.0], [200.0, 2100.0, 1700.0]),
        ];
        assert_eq!(find_bomb_site_index(&cache_sites, "A", Vec3::default()), 1);
        assert_eq!(find_bomb_site_index(&cache_sites, "b", Vec3::default()), 0);
        assert_eq!(
            find_bomb_site_index(
                &cache_sites,
                "",
                Vec3 {
                    x: -78.0,
                    y: 1839.0,
                    z: 1684.0
                }
            ),
            1
        );
        assert_eq!(
            find_bomb_site_index(
                &cache_sites,
                "",
                Vec3 {
                    x: -170.0,
                    y: -1233.0,
                    z: 1660.0
                }
            ),
            0
        );

        let line_sites = vec![
            make_site(BombSiteLetter::A, [0.0, 0.0, 0.0], [100.0, 100.0, 10.0]),
            make_site(BombSiteLetter::B, [1000.0, 0.0, 0.0], [1100.0, 100.0, 10.0]),
        ];
        assert_eq!(
            find_bomb_site_index(&line_sites, "", Vec3 { x: 150.0, y: 50.0, z: 5.0 }),
            0
        );
        assert_eq!(
            find_bomb_site_index(&line_sites, "", Vec3 { x: 900.0, y: 50.0, z: 5.0 }),
            1
        );

        let nuke_sites = vec![
            make_site(BombSiteLetter::A, [0.0, 0.0, -400.0], [500.0, 500.0, -300.0]),
            make_site(BombSiteLetter::B, [0.0, 0.0, -800.0], [500.0, 500.0, -700.0]),
        ];
        assert_eq!(
            find_bomb_site_index(&nuke_sites, "", Vec3 { x: 250.0, y: 250.0, z: -380.0 }),
            0
        );
        assert_eq!(
            find_bomb_site_index(&nuke_sites, "", Vec3 { x: 250.0, y: 250.0, z: -760.0 }),
            1
        );
    }

    // Mirrors legacy-bomb-damage.test.ts
    #[test]
    fn legacy_bomb_damage_matches_upstream() {
        assert_eq!(get_legacy_lethal_distance(100.0, false).round() as i32, 1047);
        assert_eq!(get_legacy_lethal_distance(100.0, true).round() as i32, 790);
        assert!(get_legacy_lethal_distance(50.0, false) > get_legacy_lethal_distance(100.0, false));
        assert_eq!(get_legacy_lethal_distance(500.0, false), 0.0);
        assert_eq!(get_legacy_lethal_distance(300.0, true), 0.0);
    }

    #[test]
    fn bomb_damage_colors_and_base64_decode() {
        assert_eq!(get_bomb_damage_band(100), Some(BOMB_DAMAGE_LETHAL_BAND));
        assert_eq!(get_bomb_damage_band(80).map(|b| b.min_damage), Some(75));
        assert_eq!(get_bomb_damage_band(50).map(|b| b.min_damage), Some(50));
        assert_eq!(get_bomb_damage_band(25).map(|b| b.min_damage), Some(25));
        assert_eq!(get_bomb_damage_band(1).map(|b| b.min_damage), Some(1));
        assert_eq!(get_bomb_damage_band(0), None);
        assert_eq!(to_rgba([255, 64, 160], 0.62), "rgba(255, 64, 160, 0.62)");

        // Encode floorZ = [-100i16, 250i16] and distances = [1500u16, 0xffffu16]
        // -100i16 LE = [0x9c, 0xff], 250i16 LE = [0xfa, 0x00] => nP/6AA==
        // 1500u16 LE = [0xdc, 0x05], 65535u16 LE = [0xff, 0xff] => 3AX//w==
        let data = MapBombDamage {
            version: 1,
            source_sha256: "deadbeef".to_string(),
            min_network_protocol: 14000,
            grid: MapBombDamageGrid {
                origin_x: 0.0,
                origin_y: 0.0,
                cell_size: 32.0,
                columns: 2,
                rows: 1,
            },
            sites: vec![make_site(BombSiteLetter::A, [0.0, 0.0, 0.0], [10.0, 10.0, 10.0])],
            layers: vec![MapBombDamageLayer {
                level: RadarLevel::Upper,
                floor_z: "nP/6AA==".to_string(),
                distances: vec!["3AX//w==".to_string()],
            }],
        };

        let decoded = decode_map_bomb_damage(&data).unwrap();
        assert_eq!(decoded.layers[0].floor_z, vec![-100, 250]);
        assert_eq!(decoded.layers[0].distances[0], vec![1500, 0xffff]);
    }
}
