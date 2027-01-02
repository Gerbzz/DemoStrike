//! Pure-Rust Counter-Strike CS2 / CS:GO recoil physics and spray pattern model
//! matching `@akiver/cs-spray-patterns` used by `spray-weapons.ts`, `analyze-sprays.ts`,
//! and `average-sprays.ts`.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Where a bullet goes relative to the crosshair, in degrees.
/// `x` is yaw (positive = left), `y` is pitch (positive = up).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RecoilPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecoilModel {
    #[serde(rename = "cs2")]
    Cs2,
    #[serde(rename = "csgo")]
    Csgo,
}

/// `0` is primary mode, `1` is silencer on, burst fire, or scoped AUG/SG 553.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FireMode {
    Primary = 0,
    Secondary = 1,
}

impl FireMode {
    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Primary),
            1 => Some(Self::Secondary),
            _ => None,
        }
    }

    pub const fn as_usize(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WeaponInfo {
    pub index: u32,
    pub name: &'static str,
    pub display_name: &'static str,
    pub cycle_time: f64,
    pub clip_size: usize,
}

#[derive(Debug, Clone, Copy)]
struct ModeVal {
    primary: f64,
    secondary: f64,
}

impl ModeVal {
    const fn same(v: f64) -> Self {
        Self {
            primary: v,
            secondary: v,
        }
    }

    const fn pair(primary: f64, secondary: f64) -> Self {
        Self { primary, secondary }
    }

    const fn for_mode(self, mode: FireMode) -> f64 {
        match mode {
            FireMode::Primary => self.primary,
            FireMode::Secondary => self.secondary,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct WeaponParams {
    index: u32,
    name: &'static str,
    display_name: &'static str,
    seed: i32,
    angle: ModeVal,
    angle_var: ModeVal,
    mag: ModeVal,
    mag_var: ModeVal,
    cycle_time: f64,
    clip_size: usize,
    is_full_auto: bool,
    has_burst_mode: bool,
    has_detachable_silencer: bool,
}

const CS2_WEAPONS: &[WeaponParams] = &[
    WeaponParams {
        index: 1,
        name: "weapon_deagle",
        display_name: "Desert Eagle",
        seed: 1454,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(60.0),
        mag: ModeVal::same(48.200001),
        mag_var: ModeVal::same(18.0),
        cycle_time: 0.225,
        clip_size: 7,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 2,
        name: "weapon_elite",
        display_name: "Dual Berettas",
        seed: 24563,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::same(27.0),
        mag_var: ModeVal::same(4.0),
        cycle_time: 0.12,
        clip_size: 30,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 3,
        name: "weapon_fiveseven",
        display_name: "Five-SeveN",
        seed: 33244,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(5.0),
        mag: ModeVal::same(25.0),
        mag_var: ModeVal::same(4.0),
        cycle_time: 0.15,
        clip_size: 20,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 4,
        name: "weapon_glock",
        display_name: "Glock-18",
        seed: 4484,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::pair(18.0, 30.0),
        mag_var: ModeVal::pair(0.0, 5.0),
        cycle_time: 0.15,
        clip_size: 20,
        is_full_auto: false,
        has_burst_mode: true,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 7,
        name: "weapon_ak47",
        display_name: "AK-47",
        seed: 223,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(30.0),
        mag_var: ModeVal::same(0.0),
        cycle_time: 0.1,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 8,
        name: "weapon_aug",
        display_name: "AUG",
        seed: 24204,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(60.0),
        mag: ModeVal::pair(24.0, 16.0),
        mag_var: ModeVal::same(0.0),
        cycle_time: 0.1,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 9,
        name: "weapon_awp",
        display_name: "AWP",
        seed: 4100,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::pair(78.0, 25.0),
        mag_var: ModeVal::pair(15.0, 2.0),
        cycle_time: 1.455,
        clip_size: 5,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 10,
        name: "weapon_famas",
        display_name: "FAMAS",
        seed: 39623,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::pair(60.0, 50.0),
        mag: ModeVal::same(20.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.09,
        clip_size: 25,
        is_full_auto: true,
        has_burst_mode: true,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 11,
        name: "weapon_g3sg1",
        display_name: "G3SG1",
        seed: 29908,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(30.0),
        mag: ModeVal::same(30.0),
        mag_var: ModeVal::same(4.0),
        cycle_time: 0.25,
        clip_size: 20,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 13,
        name: "weapon_galilar",
        display_name: "Galil AR",
        seed: 51191,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(21.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.09,
        clip_size: 35,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 14,
        name: "weapon_m249",
        display_name: "M249",
        seed: 50310,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(50.0),
        mag: ModeVal::same(25.0),
        mag_var: ModeVal::same(2.0),
        cycle_time: 0.08,
        clip_size: 100,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 16,
        name: "weapon_m4a1",
        display_name: "M4A4",
        seed: 38965,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(23.0),
        mag_var: ModeVal::same(0.0),
        cycle_time: 0.09,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 17,
        name: "weapon_mac10",
        display_name: "MAC-10",
        seed: 34079,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(18.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.075,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 19,
        name: "weapon_p90",
        display_name: "P90",
        seed: 6213,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(16.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.07,
        clip_size: 50,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 23,
        name: "weapon_mp5sd",
        display_name: "MP5-SD",
        seed: 61649,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(16.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.08,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 24,
        name: "weapon_ump45",
        display_name: "UMP-45",
        seed: 59299,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(40.0),
        mag: ModeVal::same(23.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.09,
        clip_size: 25,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 25,
        name: "weapon_xm1014",
        display_name: "XM1014",
        seed: 24862,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::same(80.0),
        mag_var: ModeVal::same(20.0),
        cycle_time: 0.35,
        clip_size: 7,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 26,
        name: "weapon_bizon",
        display_name: "PP-Bizon",
        seed: 36387,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(18.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.08,
        clip_size: 64,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 27,
        name: "weapon_mag7",
        display_name: "MAG-7",
        seed: 12518,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::same(165.0),
        mag_var: ModeVal::same(25.0),
        cycle_time: 0.85,
        clip_size: 5,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 28,
        name: "weapon_negev",
        display_name: "Negev",
        seed: 57966,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(0.0),
        mag: ModeVal::same(20.0),
        mag_var: ModeVal::same(2.0),
        cycle_time: 0.075,
        clip_size: 150,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 29,
        name: "weapon_sawedoff",
        display_name: "Sawed-Off",
        seed: 1089,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::same(143.0),
        mag_var: ModeVal::same(22.0),
        cycle_time: 0.85,
        clip_size: 7,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 30,
        name: "weapon_tec9",
        display_name: "Tec-9",
        seed: 789,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(60.0),
        mag: ModeVal::same(23.0),
        mag_var: ModeVal::same(3.0),
        cycle_time: 0.12,
        clip_size: 18,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 32,
        name: "weapon_hkp2000",
        display_name: "P2000",
        seed: 5426,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(0.0),
        mag: ModeVal::same(26.0),
        mag_var: ModeVal::same(0.0),
        cycle_time: 0.17,
        clip_size: 13,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 33,
        name: "weapon_mp7",
        display_name: "MP7",
        seed: 61649,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(16.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.08,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 34,
        name: "weapon_mp9",
        display_name: "MP9",
        seed: 50729,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(70.0),
        mag: ModeVal::same(21.0),
        mag_var: ModeVal::same(1.0),
        cycle_time: 0.07,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 35,
        name: "weapon_nova",
        display_name: "Nova",
        seed: 7763,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::same(143.0),
        mag_var: ModeVal::same(22.0),
        cycle_time: 0.88,
        clip_size: 8,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 36,
        name: "weapon_p250",
        display_name: "P250",
        seed: 9788,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(10.0),
        mag: ModeVal::same(26.0),
        mag_var: ModeVal::same(3.0),
        cycle_time: 0.15,
        clip_size: 13,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 38,
        name: "weapon_scar20",
        display_name: "SCAR-20",
        seed: 19364,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(30.0),
        mag: ModeVal::same(31.0),
        mag_var: ModeVal::same(4.0),
        cycle_time: 0.25,
        clip_size: 20,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 39,
        name: "weapon_sg556",
        display_name: "SG 553",
        seed: 43500,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(60.0),
        mag: ModeVal::pair(28.0, 19.0),
        mag_var: ModeVal::same(2.0),
        cycle_time: 0.11,
        clip_size: 30,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 40,
        name: "weapon_ssg08",
        display_name: "SSG 08",
        seed: 1278,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(20.0),
        mag: ModeVal::pair(33.0, 25.0),
        mag_var: ModeVal::pair(15.0, 2.0),
        cycle_time: 1.25,
        clip_size: 10,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 60,
        name: "weapon_m4a1_silencer",
        display_name: "M4A1-S",
        seed: 38965,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(65.0),
        mag: ModeVal::pair(25.0, 21.0),
        mag_var: ModeVal::pair(3.0, 0.0),
        cycle_time: 0.1,
        clip_size: 20,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: true,
    },
    WeaponParams {
        index: 61,
        name: "weapon_usp_silencer",
        display_name: "USP-S",
        seed: 5426,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::same(0.0),
        mag: ModeVal::pair(29.0, 23.0),
        mag_var: ModeVal::same(0.0),
        cycle_time: 0.17,
        clip_size: 12,
        is_full_auto: false,
        has_burst_mode: false,
        has_detachable_silencer: true,
    },
    WeaponParams {
        index: 63,
        name: "weapon_cz75a",
        display_name: "CZ75-Auto",
        seed: 9788,
        angle: ModeVal::same(0.0),
        angle_var: ModeVal::pair(120.0, 180.0),
        mag: ModeVal::pair(31.0, 27.0),
        mag_var: ModeVal::pair(6.0, 12.0),
        cycle_time: 0.1,
        clip_size: 12,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
    WeaponParams {
        index: 64,
        name: "weapon_revolver",
        display_name: "R8 Revolver",
        seed: 12345,
        angle: ModeVal::pair(0.0, 3.0),
        angle_var: ModeVal::pair(40.0, 50.0),
        mag: ModeVal::pair(20.0, 45.0),
        mag_var: ModeVal::pair(0.0, 6.0),
        cycle_time: 0.5,
        clip_size: 8,
        is_full_auto: true,
        has_burst_mode: false,
        has_detachable_silencer: false,
    },
];

fn find_weapon_params(model: RecoilModel, entity_name: &str) -> Option<WeaponParams> {
    let mut params = CS2_WEAPONS.iter().copied().find(|w| w.name == entity_name)?;
    if model == RecoilModel::Csgo && params.name == "weapon_mp9" {
        params.mag = ModeVal::same(19.0);
    }
    Some(params)
}

pub fn get_weapons(model: RecoilModel) -> Vec<WeaponInfo> {
    CS2_WEAPONS
        .iter()
        .filter(|w| w.clip_size > 0 && (w.mag.primary != 0.0 || w.mag.secondary != 0.0))
        .map(|w| {
            let params = find_weapon_params(model, w.name).unwrap_or(*w);
            WeaponInfo {
                index: params.index,
                name: params.name,
                display_name: params.display_name,
                cycle_time: params.cycle_time,
                clip_size: params.clip_size,
            }
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct RecoilEntry {
    angle: f64,
    magnitude: f64,
}

#[inline]
fn f32_round(v: f64) -> f64 {
    (v as f32) as f64
}

const TABLE_SIZE: usize = 32;
const IA: i64 = 16807;
const IM: i64 = 2147483647;
const IQ: i64 = 127773;
const IR: i64 = 2836;
const NDIV: i64 = 67108864;
const AM: f64 = 1.0 / (IM as f64);
const RNMX: f64 = 1.0 - 1.2e-7;

struct UniformRandomStream {
    idum: i64,
    iy: i64,
    iv: [i64; TABLE_SIZE],
}

impl UniformRandomStream {
    fn new(seed: i32) -> Self {
        let mut s = Self {
            idum: 0,
            iy: 0,
            iv: [0; TABLE_SIZE],
        };
        s.set_seed(seed);
        s
    }

    fn set_seed(&mut self, seed: i32) {
        let seed = seed as i64;
        self.idum = if seed < 0 { seed } else { -seed };
        self.iy = 0;
    }

    fn generate(&mut self) -> i64 {
        if self.idum <= 0 || self.iy == 0 {
            self.idum = if -self.idum < 1 { 1 } else { -self.idum };
            for j in (0..=39).rev() {
                let k = self.idum / IQ;
                self.idum = IA * (self.idum - k * IQ) - IR * k;
                if self.idum < 0 {
                    self.idum += IM;
                }
                if j < TABLE_SIZE {
                    self.iv[j] = self.idum;
                }
            }
            self.iy = self.iv[0];
        }
        let k = self.idum / IQ;
        self.idum = IA * (self.idum - k * IQ) - IR * k;
        if self.idum < 0 {
            self.idum += IM;
        }
        let j = (self.iy / NDIV) as usize;
        self.iy = self.iv[j];
        self.iv[j] = self.idum;
        self.iy
    }

    fn random_float(&mut self, low: f64, high: f64) -> f64 {
        let low_f = f32_round(low);
        let high_f = f32_round(high);
        let mut value = f32_round(AM * (self.generate() as f64));
        if value > RNMX {
            value = f32_round(RNMX);
        }
        f32_round(f32_round(value * f32_round(high_f - low_f)) + low_f)
    }
}

const SMOOTHING: f64 = 0.55;
const RAMP_STEP: f64 = 0.25;
const RAMP_BASE: f64 = 0.75;
const RAMP_ENTRIES: usize = 4;

fn generate_recoil_table(weapon: WeaponParams, mode: FireMode) -> [RecoilEntry; 64] {
    let mut random = UniformRandomStream::new(weapon.seed);
    let angle_base = f32_round(weapon.angle.for_mode(mode));
    let angle_variance = f32_round(weapon.angle_var.for_mode(mode));
    let magnitude_base = f32_round(weapon.mag.for_mode(mode));
    let magnitude_variance = f32_round(weapon.mag_var.for_mode(mode));
    let smooth = weapon.is_full_auto;

    let mut table = [RecoilEntry {
        angle: 0.0,
        magnitude: 0.0,
    }; 64];
    let mut angle_acc = 0.0;
    let mut mag_acc = 0.0;

    for (i, slot) in table.iter_mut().enumerate() {
        let angle = f32_round(angle_base + random.random_float(-angle_variance, angle_variance));
        let magnitude =
            f32_round(magnitude_base + random.random_float(-magnitude_variance, magnitude_variance));

        if smooth && i > 0 {
            angle_acc = f32_round(angle_acc + f32_round(f32_round(angle - angle_acc) * SMOOTHING));
            mag_acc = f32_round(mag_acc + f32_round(f32_round(magnitude - mag_acc) * SMOOTHING));
        } else {
            angle_acc = angle;
            mag_acc = magnitude;
        }

        if smooth && i < RAMP_ENTRIES {
            let ramp = f32_round(f32_round(f32_round((i as f64) * RAMP_STEP) * RAMP_STEP) + RAMP_BASE);
            mag_acc = f32_round(mag_acc * ramp);
        }

        *slot = RecoilEntry {
            angle: angle_acc,
            magnitude: mag_acc,
        };
    }

    table
}

fn uses_recoil_index(weapon: WeaponParams, mode: FireMode) -> bool {
    let is_burst_mode = weapon.has_burst_mode && mode == FireMode::Secondary;
    weapon.is_full_auto && !is_burst_mode
}

fn is_constant(table: &[RecoilEntry; 64]) -> bool {
    let first = table[0];
    table
        .iter()
        .all(|entry| entry.angle == first.angle && entry.magnitude == first.magnitude)
}

fn has_fixed_pattern(weapon: WeaponParams, mode: FireMode, table: &[RecoilEntry; 64]) -> bool {
    uses_recoil_index(weapon, mode) || is_constant(table)
}

const fn default_mode(weapon: WeaponParams) -> FireMode {
    if weapon.has_detachable_silencer {
        FireMode::Secondary
    } else {
        FireMode::Primary
    }
}

fn table_entry_index(recoil_index: f64) -> usize {
    ((recoil_index.trunc() as i64) & 63) as usize
}

fn recoil_impulse(entry: RecoilEntry) -> [f64; 2] {
    let radians = entry.angle * (PI / 180.0);
    [-radians.cos() * entry.magnitude, -radians.sin() * entry.magnitude]
}

fn decay_punch(punch: [f64; 2], exp_scale: f64, linear_amount: f64) -> [f64; 2] {
    let pitch = punch[0] * exp_scale;
    let yaw = punch[1] * exp_scale;
    let length = pitch.hypot(yaw);
    if length <= linear_amount {
        return [0.0, 0.0];
    }
    let scale = 1.0 - linear_amount / length;
    [pitch * scale, yaw * scale]
}

fn to_point([pitch, yaw]: [f64; 2]) -> RecoilPoint {
    let x = 2.0 * yaw;
    let y = -2.0 * pitch;
    RecoilPoint {
        x: if x == 0.0 { 0.0 } else { x },
        y: if y == 0.0 { 0.0 } else { y },
    }
}

const TICK_INTERVAL: f64 = 1.0 / 64.0;
const SAMPLE_INTERVAL: f64 = 1.0 / 128.0;
const SAMPLES_CACHED: usize = 128;

fn velocity_after(velocity: [f64; 2], t: f64) -> [f64; 2] {
    let scale = (-4.5 * t.max(0.0)).exp();
    let decayed = [velocity[0] * scale, velocity[1] * scale];
    if decayed[0].hypot(decayed[1]) < 0.03125 {
        [0.0, 0.0]
    } else {
        decayed
    }
}

fn punch_after(punch: [f64; 2], velocity: [f64; 2], elapsed: f64) -> [f64; 2] {
    let position = elapsed.max(0.0) / SAMPLE_INTERVAL;
    let index = position.floor() as usize;
    let fraction = position - (index as f64);
    let exp_scale = (-8.0 * SAMPLE_INTERVAL).exp();
    let linear_amount = 18.0 * SAMPLE_INTERVAL;

    let cached_steps = (index + 1).min(SAMPLES_CACHED);
    let mut samples = Vec::with_capacity(cached_steps + 1);
    samples.push(punch);

    for i in 1..=cached_steps {
        let decayed = decay_punch(samples[i - 1], exp_scale, linear_amount);
        let start = velocity_after(velocity, ((i - 1) as f64) * SAMPLE_INTERVAL);
        let end = velocity_after(velocity, (i as f64) * SAMPLE_INTERVAL);
        samples.push([
            decayed[0] + (start[0] + end[0]) * SAMPLE_INTERVAL * 0.5,
            decayed[1] + (start[1] + end[1]) * SAMPLE_INTERVAL * 0.5,
        ]);
    }

    let sample_at = |i: usize| -> [f64; 2] {
        if i < samples.len() {
            return samples[i];
        }
        let last = *samples.last().unwrap();
        let scale = exp_scale.powi((i - samples.len() + 1) as i32);
        [last[0] * scale, last[1] * scale]
    };

    let a = sample_at(index);
    let b = sample_at(index + 1);
    let pitch = (a[0] + (b[0] - a[0]) * fraction).clamp(-89.0, 89.0);
    let yaw = (a[1] + (b[1] - a[1]) * fraction).clamp(-89.0, 89.0);
    if pitch.hypot(yaw) < 0.03125 {
        [0.0, 0.0]
    } else {
        [pitch, yaw]
    }
}

#[derive(Debug, Clone)]
struct Cs2Punch {
    punch: [f64; 2],
    velocity: [f64; 2],
    base_time: f64,
}

impl Cs2Punch {
    fn new() -> Self {
        Self {
            punch: [0.0, 0.0],
            velocity: [0.0, 0.0],
            base_time: 0.0,
        }
    }

    fn bullet_punch(&self, time: f64) -> [f64; 2] {
        punch_after(self.punch, self.velocity, time - self.base_time)
    }

    fn kick(&mut self, time: f64, entry: RecoilEntry) {
        let rebased_punch = punch_after(
            self.punch,
            self.velocity,
            time + TICK_INTERVAL - self.base_time,
        );
        let decayed_velocity = velocity_after(
            self.velocity,
            time + TICK_INTERVAL / 2.0 - self.base_time,
        );
        let impulse = recoil_impulse(entry);
        self.punch = rebased_punch;
        self.velocity = [
            decayed_velocity[0] + impulse[0],
            decayed_velocity[1] + impulse[1],
        ];
        self.base_time = time + TICK_INTERVAL / 2.0;
    }
}

#[derive(Debug, Clone)]
struct CsgoPunch {
    tick_interval: f64,
    exp_scale: f64,
    velocity_scale: f64,
    linear_amount: f64,
    punch: [f64; 2],
    velocity: [f64; 2],
    ticks: i64,
}

impl CsgoPunch {
    fn new(tickrate: f64) -> Self {
        let tick_interval = 1.0 / tickrate;
        Self {
            tick_interval,
            exp_scale: (-8.0 * tick_interval).exp(),
            velocity_scale: (-4.5 * tick_interval).exp(),
            linear_amount: 18.0 * tick_interval,
            punch: [0.0, 0.0],
            velocity: [0.0, 0.0],
            ticks: 0,
        }
    }

    fn step(&mut self) {
        let mut punch = decay_punch(self.punch, self.exp_scale, self.linear_amount);
        let mut velocity = self.velocity;
        punch = [
            punch[0] + velocity[0] * self.tick_interval * 0.5,
            punch[1] + velocity[1] * self.tick_interval * 0.5,
        ];
        velocity = [
            velocity[0] * self.velocity_scale,
            velocity[1] * self.velocity_scale,
        ];
        punch = [
            punch[0] + velocity[0] * self.tick_interval * 0.5,
            punch[1] + velocity[1] * self.tick_interval * 0.5,
        ];
        self.punch = punch;
        self.velocity = velocity;
    }

    fn advance_to(&mut self, time: f64) {
        let tick = (time / self.tick_interval - 1e-6).ceil() as i64;
        if self.punch[0] == 0.0
            && self.punch[1] == 0.0
            && self.velocity[0] == 0.0
            && self.velocity[1] == 0.0
        {
            self.ticks = self.ticks.max(tick + 1);
            return;
        }
        while self.ticks <= tick {
            self.step();
            self.ticks += 1;
        }
    }

    fn bullet_punch(&mut self, time: f64) -> [f64; 2] {
        self.advance_to(time);
        self.punch
    }

    fn kick(&mut self, time: f64, entry: RecoilEntry) {
        self.advance_to(time);
        let impulse = recoil_impulse(entry);
        self.velocity = [
            self.velocity[0] + impulse[0],
            self.velocity[1] + impulse[1],
        ];
    }
}

enum PunchEngine {
    Cs2(Cs2Punch),
    Csgo(CsgoPunch),
}

impl PunchEngine {
    fn bullet_punch(&mut self, time: f64) -> [f64; 2] {
        match self {
            Self::Cs2(p) => p.bullet_punch(time),
            Self::Csgo(p) => p.bullet_punch(time),
        }
    }

    fn kick(&mut self, time: f64, entry: RecoilEntry) {
        match self {
            Self::Cs2(p) => p.kick(time, entry),
            Self::Csgo(p) => p.kick(time, entry),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TrackerShot {
    pub time: f64,
    pub recoil_index: f64,
    pub mode: Option<FireMode>,
}

struct ModeTable {
    table: [RecoilEntry; 64],
    tracked: bool,
}

pub struct RecoilTracker {
    default_mode: FireMode,
    modes: [ModeTable; 2],
    punch: PunchEngine,
}

impl RecoilTracker {
    pub fn fire(&mut self, shot: TrackerShot) -> Option<RecoilPoint> {
        let mode = shot.mode.unwrap_or(self.default_mode);
        let mode_data = &self.modes[mode.as_usize()];
        if !mode_data.tracked {
            return None;
        }

        let point = to_point(self.punch.bullet_punch(shot.time));
        let entry = mode_data.table[table_entry_index(shot.recoil_index)];
        self.punch.kick(shot.time, entry);
        Some(point)
    }
}

pub fn create_recoil_tracker(
    model: RecoilModel,
    entity_name: &str,
    tickrate: Option<f64>,
) -> Option<RecoilTracker> {
    let params = find_weapon_params(model, entity_name)?;
    let has_recoil = params.mag.primary != 0.0 || params.mag.secondary != 0.0;
    let table0 = generate_recoil_table(params, FireMode::Primary);
    let table1 = generate_recoil_table(params, FireMode::Secondary);

    let tracked0 = has_recoil && has_fixed_pattern(params, FireMode::Primary, &table0);
    let tracked1 = has_recoil && has_fixed_pattern(params, FireMode::Secondary, &table1);

    let tickrate = tickrate.unwrap_or(64.0);
    if model == RecoilModel::Csgo && (!tickrate.is_finite() || tickrate <= 0.0) {
        return None;
    }

    let punch = match model {
        RecoilModel::Cs2 => PunchEngine::Cs2(Cs2Punch::new()),
        RecoilModel::Csgo => PunchEngine::Csgo(CsgoPunch::new(tickrate)),
    };

    Some(RecoilTracker {
        default_mode: default_mode(params),
        modes: [
            ModeTable {
                table: table0,
                tracked: tracked0,
            },
            ModeTable {
                table: table1,
                tracked: tracked1,
            },
        ],
        punch,
    })
}

const MIN_SPREAD: f64 = 0.25;

pub fn get_spray_pattern(model: RecoilModel, entity_name: &str) -> Option<Vec<RecoilPoint>> {
    let params = find_weapon_params(model, entity_name)?;
    if (params.mag.primary == 0.0 && params.mag.secondary == 0.0) || params.clip_size == 0 {
        return None;
    }

    let mode = default_mode(params);
    let table = generate_recoil_table(params, mode);
    if !has_fixed_pattern(params, mode, &table) {
        return None;
    }

    let mut punch = match model {
        RecoilModel::Cs2 => PunchEngine::Cs2(Cs2Punch::new()),
        RecoilModel::Csgo => PunchEngine::Csgo(CsgoPunch::new(64.0)),
    };

    let mut points = Vec::with_capacity(params.clip_size);
    for shot in 0..params.clip_size {
        let time = (shot as f64) * params.cycle_time;
        let bullet = to_point(punch.bullet_punch(time));
        punch.kick(time, table[shot % 64]);
        points.push(bullet);
    }

    if points.iter().all(|p| p.x.hypot(p.y) < MIN_SPREAD) {
        return None;
    }

    Some(points)
}
