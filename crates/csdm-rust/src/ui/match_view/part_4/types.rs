//! Shared self-contained domain types, enums, and pure helper math for `ui::match_view::part_4`.
//!
//! Keeps `part_4` completely self-contained using only `std`, `serde`, `serde_json`, `thiserror`,
//! and `chrono`, while preserving exact upstream CS Demo Manager wire values and semantics.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

pub const VIRTUALDUB_VERSION: &str = "1.10.4";
pub const MAX_FLASH_DURATION_SECONDS: f64 = 5.25;
pub const BOMB_PLANT_DURATION_SECONDS: f64 = 3.2;
pub const DEFUSE_DURATION_WITH_KIT_SECONDS: f64 = 5.0;
pub const DEFUSE_DURATION_NO_KIT_SECONDS: f64 = 10.0;
pub const HOSTAGE_UNTIE_WITH_KIT_SECONDS: f64 = 1.0;
pub const HOSTAGE_UNTIE_NO_KIT_SECONDS: f64 = 4.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[serde(rename = "CS2")]
    #[default]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum DemoSource {
    Cevo,
    Challengermode,
    Ebot,
    Esea,
    Esl,
    Esplay,
    Esportal,
    Esportligaen,
    Faceit,
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    Gamersclub,
    MatchZy,
    PerfectWorld,
    Popflash,
    Pracc,
    Renown,
    #[default]
    Unknown,
    Valve,
    Xplay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[repr(i32)]
pub enum TeamNumber {
    #[default]
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    CT = 3,
}

impl TeamNumber {
    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Unassigned),
            1 => Some(Self::Spectator),
            2 => Some(Self::T),
            3 => Some(Self::CT),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GrenadeName {
    #[serde(rename = "HE Grenade")]
    He,
    #[serde(rename = "Smoke Grenade")]
    Smoke,
    #[serde(rename = "Flashbang")]
    Flashbang,
    #[serde(rename = "Incendiary Grenade")]
    Incendiary,
    #[serde(rename = "Molotov")]
    Molotov,
    #[serde(rename = "Decoy Grenade")]
    Decoy,
}

impl GrenadeName {
    pub const ALL: &'static [Self] = &[
        Self::He,
        Self::Smoke,
        Self::Flashbang,
        Self::Incendiary,
        Self::Molotov,
        Self::Decoy,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::He => "HE Grenade",
            Self::Smoke => "Smoke Grenade",
            Self::Flashbang => "Flashbang",
            Self::Incendiary => "Incendiary Grenade",
            Self::Molotov => "Molotov",
            Self::Decoy => "Decoy Grenade",
        }
    }

    pub fn from_weapon_name(name: &str) -> Option<Self> {
        match name {
            "HE Grenade" => Some(Self::He),
            "Smoke Grenade" => Some(Self::Smoke),
            "Flashbang" => Some(Self::Flashbang),
            "Incendiary Grenade" => Some(Self::Incendiary),
            "Molotov" => Some(Self::Molotov),
            "Decoy Grenade" => Some(Self::Decoy),
            _ => None,
        }
    }
}

pub const WEAPON_NAME_KNIFE: &str = "Knife";
pub const WEAPON_NAME_DEFUSE_KIT: &str = "Defuse Kit";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponType {
    Pistol,
    Smg,
    Heavy,
    Rifle,
    Sniper,
    MachineGun,
    Equipment,
    Grenade,
    Melee,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum HitGroup {
    Generic = 0,
    Head = 1,
    Chest = 2,
    Stomach = 3,
    LeftArm = 4,
    RightArm = 5,
    LeftLeg = 6,
    RightLeg = 7,
    Neck = 8,
    Gear = 10,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum HostageState {
    Idle = 0,
    BeingUntied = 1,
    GettingPickedUp = 2,
    BeingCarried = 3,
    Following = 4,
    GettingDropped = 5,
    Rescued = 6,
    Dead = 7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum EncoderSoftware {
    #[serde(rename = "VirtualDub")]
    VirtualDub,
    #[serde(rename = "FFmpeg")]
    #[default]
    FFmpeg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum RecordingOutput {
    #[serde(rename = "images")]
    Images,
    #[serde(rename = "images-and-video")]
    ImagesAndVideo,
    #[serde(rename = "video")]
    #[default]
    Video,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum RecordingSystem {
    #[serde(rename = "CS")]
    CounterStrike,
    #[serde(rename = "HLAE")]
    #[default]
    Hlae,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Success,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    UnknownError,
    DemoNotFound,
    CounterStrikeExecutableNotFound,
    CustomCounterStrikeExecutableNotFound,
    InvalidJson,
    InvalidFileExtension,
    RoundNotFound,
    CsVoiceExtractorDecodingError,
    CsVoiceExtractorNoVoiceDataFound,
    CsVoiceExtractorParsingError,
    CsVoiceExtractorUnsupportedAudioCodec,
    CsVoiceExtractorCreateAudioFileError,
    CsVoiceExtractorInvalidArgs,
    CsVoiceExtractorLoadCsgoLibError,
    CsVoiceExtractorOpenDemoError,
    CsVoiceExtractorMissingLibraryFiles,
    CsVoiceExtractorUnsupportedDemoFormat,
    BadCpuType,
}

impl ErrorCode {
    pub const fn as_u32(self) -> u32 {
        self as u32
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct Part4Error(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BombSiteLetter {
    A,
    B,
}

impl BombSiteLetter {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageSite {
    pub letter: BombSiteLetter,
    pub min: Vec3,
    pub max: Vec3,
    pub lethal_reach: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarLevel {
    Upper,
    Lower,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageGrid {
    pub origin_x: f64,
    pub origin_y: f64,
    pub cell_size: f64,
    pub columns: usize,
    pub rows: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamageLayer {
    pub level: RadarLevel,
    pub floor_z: String,
    pub distances: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapBombDamage {
    pub version: u32,
    pub source_sha256: String,
    pub min_network_protocol: u32,
    pub grid: MapBombDamageGrid,
    pub sites: Vec<MapBombDamageSite>,
    pub layers: Vec<MapBombDamageLayer>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Viewer2DSettings {
    pub show_player_names: bool,
    pub show_chickens: bool,
    pub show_deaths: bool,
    pub show_shots: bool,
    pub show_kills_feed: bool,
    pub is_bomb_damage_visible: bool,
    pub bomb_damage_opacity: f64,
}

impl Default for Viewer2DSettings {
    fn default() -> Self {
        Self {
            show_player_names: true,
            show_chickens: true,
            show_deaths: true,
            show_shots: true,
            show_kills_feed: true,
            is_bomb_damage_visible: true,
            bomb_damage_opacity: 0.8,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Viewer2DSettingsPatch {
    pub show_player_names: Option<bool>,
    pub show_chickens: Option<bool>,
    pub show_deaths: Option<bool>,
    pub show_shots: Option<bool>,
    pub show_kills_feed: Option<bool>,
    pub is_bomb_damage_visible: Option<bool>,
    pub bomb_damage_opacity: Option<f64>,
}

impl Viewer2DSettings {
    pub fn apply_patch(&mut self, patch: &Viewer2DSettingsPatch) {
        if let Some(v) = patch.show_player_names {
            self.show_player_names = v;
        }
        if let Some(v) = patch.show_chickens {
            self.show_chickens = v;
        }
        if let Some(v) = patch.show_deaths {
            self.show_deaths = v;
        }
        if let Some(v) = patch.show_shots {
            self.show_shots = v;
        }
        if let Some(v) = patch.show_kills_feed {
            self.show_kills_feed = v;
        }
        if let Some(v) = patch.is_bomb_damage_visible {
            self.is_bomb_damage_visible = v;
        }
        if let Some(v) = patch.bomb_damage_opacity {
            self.bomb_damage_opacity = v;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    pub number: u32,
    pub start_tick: i32,
    pub freezetime_end_tick: i32,
    pub end_officially_tick: i32,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub team_a_score: u32,
    pub team_b_score: u32,
    pub winner_side: Option<TeamNumber>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Kill {
    pub id: i64,
    pub tick: i32,
    pub round_number: u32,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_team_name: String,
    pub killer_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    pub tick: i32,
    pub round_number: u32,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: TeamNumber,
    pub player_yaw: f64,
    pub weapon_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Damage {
    pub round_number: u32,
    pub attacker_steam_id: String,
    pub attacker_team_name: String,
    pub attacker_side: TeamNumber,
    pub weapon_name: String,
    pub weapon_type: WeaponType,
    pub hitgroup: HitGroup,
    pub health_damage: i32,
    pub victim_new_health: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapInfo {
    pub name: String,
    pub threshold_z: f64,
    pub radar_size: f64,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePosition {
    pub tick: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMovement {
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub flash_duration_remaining: f64,
    pub is_ducking: bool,
    pub is_airborne: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub is_alive: bool,
    pub side: TeamNumber,
    pub money: i32,
    pub health: i32,
    pub armor: i32,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub has_defuse_kit: bool,
    pub is_scoping: bool,
    pub is_defusing: bool,
    pub is_planting: bool,
    pub is_grabbing_hostage: bool,
    pub active_weapon_name: String,
    pub equipments: String,
    pub grenades: String,
    pub pistols: String,
    pub smgs: String,
    pub rifles: String,
    pub heavy: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerPosition {
    pub tick: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub flash_duration_remaining: f64,
    pub is_ducking: bool,
    pub is_airborne: bool,
    pub is_alive: bool,
    pub side: TeamNumber,
    pub money: i32,
    pub health: i32,
    pub armor: i32,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub has_defuse_kit: bool,
    pub is_scoping: bool,
    pub is_defusing: bool,
    pub is_planting: bool,
    pub is_grabbing_hostage: bool,
    pub active_weapon_name: String,
    pub equipments: String,
    pub grenades: String,
    pub pistols: String,
    pub smgs: String,
    pub rifles: String,
    pub heavy: String,
}

impl PlayerPosition {
    pub fn merge(state: &PlayerState, movement: &PlayerMovement) -> Self {
        Self {
            tick: movement.tick,
            player_steam_id: movement.player_steam_id.clone(),
            player_name: movement.player_name.clone(),
            x: movement.x,
            y: movement.y,
            z: movement.z,
            yaw: movement.yaw,
            flash_duration_remaining: movement.flash_duration_remaining,
            is_ducking: movement.is_ducking,
            is_airborne: movement.is_airborne,
            is_alive: state.is_alive,
            side: state.side,
            money: state.money,
            health: state.health,
            armor: state.armor,
            has_helmet: state.has_helmet,
            has_bomb: state.has_bomb,
            has_defuse_kit: state.has_defuse_kit,
            is_scoping: state.is_scoping,
            is_defusing: state.is_defusing,
            is_planting: state.is_planting,
            is_grabbing_hostage: state.is_grabbing_hostage,
            active_weapon_name: state.active_weapon_name.clone(),
            equipments: state.equipments.clone(),
            grenades: state.grenades.clone(),
            pistols: state.pistols.clone(),
            smgs: state.smgs.clone(),
            rifles: state.rifles.clone(),
            heavy: state.heavy.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTimeline {
    pub movements: Vec<PlayerMovement>,
    pub states: Vec<PlayerState>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeTimeline {
    pub projectile_id: i64,
    pub grenade_name: GrenadeName,
    pub positions: Vec<TimelinePosition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoHull {
    pub tick: i32,
    pub points: Vec<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfernoTimeline {
    pub z: f64,
    pub convex_hulls: Vec<InfernoHull>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageStateEntry {
    pub tick: i32,
    pub state: HostageState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostageTimeline {
    pub positions: Vec<TimelinePosition>,
    pub states: Vec<HostageStateEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChickenTimeline {
    pub positions: Vec<TimelinePosition>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlanted {
    pub id: i64,
    pub tick: i32,
    pub site: String,
    pub planter_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefused {
    pub id: i64,
    pub tick: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombExploded {
    pub id: i64,
    pub tick: i32,
    pub site: String,
    pub planter_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombPlantStart {
    pub tick: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombDefuseStart {
    pub tick: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostagePickUpStart {
    pub tick: i32,
    pub hostage_entity_id: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostagePickedUp {
    pub tick: i32,
    pub hostage_entity_id: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeGrenadeExplode {
    pub projectile_id: i64,
    pub tick: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangExplode {
    pub tick: i32,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SmokeStart {
    pub projectile_id: i64,
    pub tick: i32,
    pub thrower_side: TeamNumber,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DecoyStart {
    pub projectile_id: i64,
    pub tick: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamInfo {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSnapshot {
    pub checksum: String,
    pub demo_file_path: String,
    pub map_name: String,
    pub game: Game,
    pub source: DemoSource,
    pub tickrate: f64,
    pub network_protocol: u32,
    pub team_a: TeamInfo,
    pub team_b: TeamInfo,
    pub rounds: Vec<Round>,
    pub kills: Vec<Kill>,
    pub shots: Vec<Shot>,
    pub damages: Vec<Damage>,
}

/// Abstracted coordinate-transform surface matching `InteractiveCanvas` from
/// `csdm/ui/hooks/use-interactive-map-canvas`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct InteractiveCanvasTransform {
    pub canvas_width: f64,
    pub canvas_height: f64,
    pub radar_size: f64,
    pub scale: f64,
    pub offset_x: f64,
    pub offset_y: f64,
    pub pos_x: f64,
    pub pos_y: f64,
    pub map_scale: f64,
    pub threshold_z: f64,
    pub lower_radar_offset_x: f64,
    pub lower_radar_offset_y: f64,
}

impl Default for InteractiveCanvasTransform {
    fn default() -> Self {
        Self {
            canvas_width: 1024.0,
            canvas_height: 1024.0,
            radar_size: 1024.0,
            scale: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            pos_x: -3230.0,
            pos_y: 1713.0,
            map_scale: 5.0,
            threshold_z: -1000.0,
            lower_radar_offset_x: 0.0,
            lower_radar_offset_y: 0.0,
        }
    }
}

impl InteractiveCanvasTransform {
    pub fn zoomed_x(&self, x: f64) -> f64 {
        x * self.scale + self.offset_x
    }

    pub fn zoomed_y(&self, y: f64) -> f64 {
        y * self.scale + self.offset_y
    }

    pub fn zoomed_size(&self, size: f64) -> f64 {
        size * self.scale
    }

    pub fn get_scaled_radar_size(&self) -> f64 {
        self.radar_size * self.scale
    }

    pub fn pixel_to_world_x(&self, canvas_x: f64) -> f64 {
        (canvas_x - self.offset_x) / self.scale
    }

    pub fn pixel_to_world_y(&self, canvas_y: f64) -> f64 {
        (canvas_y - self.offset_y) / self.scale
    }

    pub fn zoomed_to_radar_x(&self, world_x: f64, world_z: f64) -> f64 {
        let base_x = (world_x - self.pos_x) / self.map_scale;
        let offset = if world_z < self.threshold_z {
            self.lower_radar_offset_x
        } else {
            0.0
        };
        self.zoomed_x(base_x + offset)
    }

    pub fn zoomed_to_radar_y(&self, world_y: f64, world_z: f64) -> f64 {
        let base_y = (self.pos_y - world_y) / self.map_scale;
        let offset = if world_z < self.threshold_z {
            self.radar_size + self.lower_radar_offset_y
        } else {
            0.0
        };
        self.zoomed_y(base_y + offset)
    }
}

/// Simple in-memory key-value storage abstraction replacing browser `window.localStorage`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalStorageMap {
    entries: BTreeMap<String, String>,
}

impl LocalStorageMap {
    pub fn get_item(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    pub fn set_item(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.entries.insert(key.into(), value.into());
    }

    pub fn remove_item(&mut self, key: &str) {
        self.entries.remove(key);
    }
}

/// Shortest rotation in degrees from `from` to `to`, in `[-180, 180)`.
/// Matches `csdm/common/math/get-angle-delta.ts`.
pub fn get_angle_delta(from: f64, to: f64) -> f64 {
    ((((to - from) % 360.0) + 540.0) % 360.0) - 180.0
}

/// Binary search for the last item whose tick is `<= tick`. Items must be sorted by tick.
/// Matches `csdm/common/array/find-last-index-at-or-before-tick.ts`.
pub fn find_last_index_at_or_before_tick<T, F>(items: &[T], tick: i32, get_tick: F) -> Option<usize>
where
    F: Fn(&T) -> i32,
{
    if items.is_empty() {
        return None;
    }
    let mut low: usize = 0;
    let mut high: usize = items.len() - 1;
    let mut found: Option<usize> = None;
    while low <= high {
        let middle = (low + high) / 2;
        if get_tick(&items[middle]) <= tick {
            found = Some(middle);
            low = middle + 1;
        } else if middle == 0 {
            break;
        } else {
            high = middle - 1;
        }
    }
    found
}

/// Matches `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<u32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }
    match places {
        None | Some(0) => number.round(),
        Some(p) => {
            let precision = 10_f64.powi(p as i32);
            ((number + f64::EPSILON) * precision).round() / precision
        }
    }
}

/// Matches `csdm/common/math/sum-by.ts`.
pub fn sum_by<T, F>(items: &[T], get_value: F) -> i32
where
    F: Fn(&T) -> i32,
{
    items.iter().map(get_value).sum()
}

/// Matches `csdm/common/counter-strike/is-defuse-map-from-name.ts`.
pub fn is_defuse_map_from_name(map_name: &str) -> bool {
    map_name.starts_with("de_")
}

/// Matches `csdm/ui/styles/get-team-color.ts`.
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::CT => "#378ef0",
        _ => "#f29423",
    }
}

/// Transforms milliseconds to `MM:SS`. Matches `csdm/ui/shared/format-milliseconds-to-timer.ts`.
pub fn format_milliseconds_to_timer(milliseconds: f64) -> String {
    if milliseconds < 0.0 || !milliseconds.is_finite() {
        return "00:00".to_string();
    }
    let seconds = ((milliseconds / 1000.0) % 60.0).floor() as u64;
    let minutes = ((milliseconds / (1000.0 * 60.0)) % 60.0).floor() as u64;
    format!("{minutes:02}:{seconds:02}")
}

/// Matches `csdm/ui/match/get-time-elapsed-between-ticks.ts`.
pub fn get_time_elapsed_between_ticks(tickrate: f64, start_tick: i32, end_tick: i32) -> String {
    if tickrate <= 0.0 {
        return "00:00".to_string();
    }
    let elapsed_tick_count = (end_tick - start_tick) as f64;
    let milliseconds_elapsed = (elapsed_tick_count / tickrate) * 1000.0;
    format_milliseconds_to_timer(milliseconds_elapsed)
}
