//! Self-contained domain types, enums, errors, and pure formatting/math helpers
//! used across `ui::components::part_2`.

use chrono::{DateTime, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by component state machines and validation helpers in `part_2`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ComponentError {
    #[error("showDialog not implemented")]
    ShowDialogNotImplemented,
    #[error("hideDialog not implemented")]
    HideDialogNotImplemented,
    #[error("fetchPoints not implemented")]
    FetchPointsNotImplemented,
    #[error("Radar canvas is not initialized")]
    RadarCanvasNotInitialized,
    #[error("Heatmap canvas is not initialized")]
    HeatmapCanvasNotInitialized,
    #[error("Invalid name.")]
    InvalidDemoName,
    #[error("An error occurred.")]
    Unknown,
    #[error("Invalid color value: {0}")]
    InvalidColor(String),
    #[error("No non-transparent pixels found in canvas image")]
    EmptyCanvasImage,
    #[error("Invalid date string: {0}")]
    InvalidDate(String),
    #[error("Value {value} is out of range [{min}, {max}]")]
    OutOfRange { value: String, min: String, max: String },
}

/// Async UI lifecycle status matching `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Status {
    #[default]
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "success")]
    Success,
    #[serde(rename = "error")]
    Error,
}

/// Counter-Strike game variant matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Game {
    #[serde(rename = "CSGO")]
    Csgo,
    #[default]
    #[serde(rename = "CS2")]
    Cs2,
    #[serde(rename = "CS2 LT")]
    Cs2Lt,
}

impl Game {
    pub const ALL: &'static [Self] = &[Self::Csgo, Self::Cs2, Self::Cs2Lt];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csgo => "CSGO",
            Self::Cs2 => "CS2",
            Self::Cs2Lt => "CS2 LT",
        }
    }
}

/// Demo recording type matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoType {
    #[serde(rename = "GOTV")]
    Gotv,
    #[serde(rename = "POV")]
    Pov,
}

impl DemoType {
    pub const ALL: &'static [Self] = &[Self::Gotv, Self::Pov];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gotv => "GOTV",
            Self::Pov => "POV",
        }
    }
}

/// Demo source platform matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DemoSource {
    #[serde(rename = "cevo")]
    Cevo,
    #[serde(rename = "challengermode")]
    Challengermode,
    #[serde(rename = "ebot")]
    Ebot,
    #[serde(rename = "esea")]
    Esea,
    #[serde(rename = "esl")]
    Esl,
    #[serde(rename = "esplay")]
    Esplay,
    #[serde(rename = "esportal")]
    Esportal,
    #[serde(rename = "esportligaen")]
    Esportligaen,
    #[serde(rename = "faceit")]
    FaceIt,
    #[serde(rename = "fastcup")]
    Fastcup,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "gamersclub")]
    Gamersclub,
    #[serde(rename = "matchzy")]
    MatchZy,
    #[serde(rename = "perfectworld")]
    PerfectWorld,
    #[serde(rename = "popflash")]
    Popflash,
    #[serde(rename = "pracc")]
    Pracc,
    #[serde(rename = "renown")]
    Renown,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

/// Game mode matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameMode {
    #[serde(rename = "premier")]
    Premier,
    #[serde(rename = "competitive")]
    Competitive,
    #[serde(rename = "scrimcomp5v5")]
    Scrimmage5V5,
    #[serde(rename = "scrimcomp2v2")]
    Scrimmage2V2,
    #[serde(rename = "casual")]
    Casual,
    #[serde(rename = "deathmatch")]
    Deathmatch,
    #[serde(rename = "gungameprogressive")]
    GunGameProgressive,
    #[serde(rename = "gungametrbomb")]
    GunGameBomb,
    #[serde(rename = "custom")]
    Custom,
}

/// Numeric team identifier matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    CT = 3,
}

/// Weapon category matching `csdm/common/types/counter-strike`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponType {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "pistol")]
    Pistol,
    #[serde(rename = "smg")]
    Smg,
    #[serde(rename = "shotgun")]
    Shotgun,
    #[serde(rename = "rifle")]
    Rifle,
    #[serde(rename = "sniper")]
    Sniper,
    #[serde(rename = "machine_gun")]
    MachineGun,
    #[serde(rename = "grenade")]
    Grenade,
    #[serde(rename = "equipment")]
    Equipment,
    #[serde(rename = "melee")]
    Melee,
    #[serde(rename = "world")]
    World,
}

/// Weapon name string wrapper matching CS weapon names (e.g. `"AK-47"`, `"world"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeaponName(pub String);

impl WeaponName {
    pub const WORLD: &'static str = "world";

    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn world() -> Self {
        Self(Self::WORLD.to_owned())
    }

    pub fn is_world(&self) -> bool {
        self.0 == Self::WORLD
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Analysis status filter matching `csdm/common/types/analysis-status-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AnalysisStatusFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "not-in-database")]
    NotInDatabase,
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "in-progress")]
    InProgress,
    #[serde(rename = "in-database")]
    InDatabase,
    #[serde(rename = "error")]
    Error,
}

/// Match ranking filter matching `csdm/common/types/ranking-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RankingFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "ranked")]
    Ranked,
    #[serde(rename = "unranked")]
    Unranked,
}

/// Demo playback point of view matching `csdm/common/types/perspective`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Perspective {
    #[serde(rename = "player")]
    Player,
    #[serde(rename = "enemy")]
    Enemy,
}

impl Perspective {
    pub const ALL: &'static [Self] = &[Self::Player, Self::Enemy];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Enemy => "enemy",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "player" => Some(Self::Player),
            "enemy" => Some(Self::Enemy),
            _ => None,
        }
    }
}

/// Player action watch mode matching `csdm/common/types/watch-type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WatchType {
    #[serde(rename = "lowlights")]
    Lowlights,
    #[serde(rename = "highlights")]
    Highlights,
}

/// Bomb plant phase filter matching `csdm/common/types/bomb-plant-phase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BombPlantPhase {
    #[serde(rename = "pre-plant")]
    PrePlant,
    #[serde(rename = "post-plant")]
    PostPlant,
}

/// Heatmap event selector matching `csdm/common/types/heatmap-event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeatmapEvent {
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "deaths")]
    Deaths,
    #[serde(rename = "shots")]
    Shots,
    #[serde(rename = "positions")]
    Positions,
    #[serde(rename = "heGrenade")]
    HeGrenade,
    #[serde(rename = "flashbang")]
    Flashbang,
    #[serde(rename = "smoke")]
    Smoke,
    #[serde(rename = "molotov")]
    Molotov,
    #[serde(rename = "decoy")]
    Decoy,
}

impl HeatmapEvent {
    pub const ALL: &'static [Self] = &[
        Self::Kills,
        Self::Deaths,
        Self::Shots,
        Self::Positions,
        Self::HeGrenade,
        Self::Flashbang,
        Self::Smoke,
        Self::Molotov,
        Self::Decoy,
    ];
}

/// Tri-state radio filter matching `csdm/common/types/tri-state-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TriStateFilter {
    #[default]
    #[serde(rename = "all")]
    All,
    #[serde(rename = "yes")]
    Yes,
    #[serde(rename = "no")]
    No,
}

/// Opening duel result filter matching `csdm/common/types/opening-duel-result`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpeningDuelResult {
    #[serde(rename = "won")]
    Won,
    #[serde(rename = "lost")]
    Lost,
}

/// Radar elevation level matching `csdm/ui/maps/radar-level`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum RadarLevel {
    #[default]
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

impl RadarLevel {
    pub const fn as_mode_str(self) -> &'static str {
        match self {
            Self::Upper => "upper",
            Self::Lower => "lower",
        }
    }
}

/// Export worksheet identifier matching `csdm/node/xlsx/sheet-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SheetName {
    #[serde(rename = "general")]
    General,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "rounds")]
    Rounds,
    #[serde(rename = "kills")]
    Kills,
    #[serde(rename = "weapons")]
    Weapons,
    #[serde(rename = "clutches")]
    Clutches,
    #[serde(rename = "utility")]
    Utility,
    #[serde(rename = "players-flashbang-matrix")]
    PlayersFlashbangMatrix,
}

impl SheetName {
    pub const fn form_field_name(self) -> &'static str {
        match self {
            Self::General => "sheets.general",
            Self::Players => "sheets.players",
            Self::Rounds => "sheets.rounds",
            Self::Kills => "sheets.kills",
            Self::Weapons => "sheets.weapons",
            Self::Clutches => "sheets.clutches",
            Self::Utility => "sheets.utility",
            Self::PlayersFlashbangMatrix => "sheets.playersFlashbangMatrix",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Rounds => "rounds",
            Self::Kills => "kills",
            Self::Weapons => "weapons",
            Self::Clutches => "clutches",
            Self::Utility => "utility",
            Self::PlayersFlashbangMatrix => "players-flashbang-matrix",
        }
    }
}

/// Workbook output mode matching `csdm/node/xlsx/xlsx-output`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum XlsxOutputType {
    #[default]
    #[serde(rename = "single-file")]
    SingleFile,
    #[serde(rename = "multiple-files")]
    MultipleFiles,
}

/// Workbook output destination kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum XlsxOutputKind {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "folder")]
    Folder,
}

/// Completed XLSX export output path and kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XlsxOutput {
    #[serde(rename = "type")]
    pub output_type: XlsxOutputKind,
    pub path: String,
}

/// Relevant numeric error codes from `csdm/common/error-code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    UnknownError = 1,
    InvalidDemoName = 3100,
}

/// 2D point matching `csdm/common/types/point`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Map radar projection metadata matching `csdm/common/types/map`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapInfo {
    pub name: String,
    pub pos_x: f64,
    pub pos_y: f64,
    pub scale: f64,
    pub radar_size: f64,
}

/// Round time window in seconds relative to end of freezetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeatmapTimeRange {
    pub start_seconds: i64,
    pub end_seconds: Option<i64>,
}

/// Summary of a CS match for the `LastMatch` and `LastMatches` components.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LastMatch {
    pub checksum: String,
    pub game: Game,
    pub date: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}

/// Minimal round reference used by `RoundsSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundRef {
    pub number: u32,
}

/// Layout direction used by `FilterGroup` and `SideSelect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Direction {
    #[default]
    #[serde(rename = "vertical")]
    Vertical,
    #[serde(rename = "horizontal")]
    Horizontal,
}

/// Tooltip placement values used by `HelpTooltip`, `DocumentationLink`, and `RangeSlider`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TooltipPlacement {
    #[default]
    #[serde(rename = "top")]
    Top,
    #[serde(rename = "bottom")]
    Bottom,
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "right")]
    Right,
}

/// Platform identifier used for keyboard shortcut placeholders.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Platform {
    Darwin,
    #[default]
    Other,
}

/// Keyboard event snapshot used by navigation and input-filter helpers.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KeyboardEventInfo {
    pub key: String,
    pub ctrl_key: bool,
    pub meta_key: bool,
    pub shift_key: bool,
    pub alt_key: bool,
    pub repeat: bool,
    pub target_is_editable: bool,
}

/// Button visual variant matching `csdm/ui/components/buttons/button`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ButtonVariant {
    #[default]
    Default,
    Primary,
    Danger,
}

/// Toast notification severity matching `use-show-toast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToastType {
    Success,
    Error,
    Info,
    Warning,
}

/// File filter descriptor mirroring Electron `FileFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFilter {
    pub name: String,
    pub extensions: Vec<String>,
}

/// Returns `true` when `value` contains no non-whitespace characters (`!/\S/.test(value)`).
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|c| !c.is_whitespace())
}

/// Deduplicates `values` while preserving first-seen order.
pub fn unique_vec<T: Eq + std::hash::Hash + Clone>(values: &[T]) -> Vec<T> {
    let mut seen = std::collections::HashSet::with_capacity(values.len());
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        if seen.insert(value.clone()) {
            out.push(value.clone());
        }
    }
    out
}

/// Toggles membership of `item` in `selected` while preserving order.
pub fn toggle_item<T: Eq + Clone>(selected: &[T], item: T) -> Vec<T> {
    if selected.iter().any(|existing| existing == &item) {
        selected.iter().filter(|existing| *existing != &item).cloned().collect()
    } else {
        let mut next = selected.to_vec();
        next.push(item);
        next
    }
}

/// Transforms milliseconds to `MM:SS` matching `formatMillisecondsToTimer`.
pub fn format_milliseconds_to_timer(milliseconds: f64) -> String {
    if !milliseconds.is_finite() || milliseconds < 0.0 {
        return "00:00".to_owned();
    }
    let seconds = ((milliseconds / 1000.0) % 60.0).floor() as i64;
    let minutes = ((milliseconds / (1000.0 * 60.0)) % 60.0).floor() as i64;
    format!("{minutes:02}:{seconds:02}")
}

/// Computes elapsed `MM:SS` between two demo ticks at `tickrate`.
pub fn get_time_elapsed_between_ticks(tickrate: f64, start_tick: i64, end_tick: i64) -> String {
    if tickrate <= 0.0 || !tickrate.is_finite() {
        return "00:00".to_owned();
    }
    let elapsed_tick_count = (end_tick - start_tick) as f64;
    let milliseconds_elapsed = (elapsed_tick_count / tickrate) * 1000.0;
    format_milliseconds_to_timer(milliseconds_elapsed)
}

/// Formats `timestamp` as `YYYY_MM_DD_HH_MM_SS.<extension>`.
pub fn get_formatted_date_for_filename(timestamp: DateTime<Utc>, extension: &str) -> String {
    format!("{}.{extension}", timestamp.format("%Y_%m_%d_%H_%M_%S"))
}

/// Parses an RFC 3339 or ISO-like date string into UTC `DateTime<Utc>`.
pub fn parse_utc_datetime(raw: &str) -> Result<DateTime<Utc>, ComponentError> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S") {
        return Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S") {
        return Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc));
    }
    if let Ok(date) = chrono::NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        if let Some(naive) = date.and_hms_opt(0, 0, 0) {
            return Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc));
        }
    }
    Err(ComponentError::InvalidDate(raw.to_owned()))
}

/// Projects demo X coordinate onto radar image space (`getScaledCoordinateX`).
pub fn get_scaled_coordinate_x(map: &MapInfo, image_size: f64, x_from_demo: f64) -> f64 {
    let x_for_default = (x_from_demo - map.pos_x) / map.scale;
    (x_for_default * image_size) / map.radar_size
}

/// Projects demo Y coordinate onto radar image space (`getScaledCoordinateY`).
pub fn get_scaled_coordinate_y(map: &MapInfo, image_size: f64, y_from_demo: f64) -> f64 {
    let y_for_default = (map.pos_y - y_from_demo) / map.scale;
    (y_for_default * image_size) / map.radar_size
}

/// Checks whether a keyboard event holds the platform primary modifier (`Cmd` on macOS, `Ctrl` elsewhere).
pub fn is_ctrl_or_cmd_event(event: &KeyboardEventInfo, is_mac: bool) -> bool {
    (is_mac && event.meta_key) || (!is_mac && event.ctrl_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_string_and_unique_vec() {
        assert!(is_blank_string(""));
        assert!(is_blank_string("   \t\n"));
        assert!(!is_blank_string(" a "));
        assert_eq!(unique_vec(&["a", "b", "a", "c", "b"]), vec!["a", "b", "c"]);
    }

    #[test]
    fn timer_and_tick_formatting() {
        assert_eq!(format_milliseconds_to_timer(-5.0), "00:00");
        assert_eq!(format_milliseconds_to_timer(80_837.0), "01:20");
        assert_eq!(format_milliseconds_to_timer(46_500.0), "00:46");
        assert_eq!(get_time_elapsed_between_ticks(64.0, 0, 640), "00:10");
        assert_eq!(get_time_elapsed_between_ticks(0.0, 0, 640), "00:00");
    }

    #[test]
    fn scaled_coordinates_match_upstream_formula() {
        let map = MapInfo {
            name: "de_mirage".to_owned(),
            pos_x: -3230.0,
            pos_y: 1713.0,
            scale: 5.0,
            radar_size: 1024.0,
        };
        assert!((get_scaled_coordinate_x(&map, 1024.0, -3230.0)).abs() < 1e-9);
        assert!((get_scaled_coordinate_y(&map, 1024.0, 1713.0)).abs() < 1e-9);
        assert!((get_scaled_coordinate_x(&map, 512.0, -2230.0) - 100.0).abs() < 1e-9);
        assert!((get_scaled_coordinate_y(&map, 512.0, 713.0) - 100.0).abs() < 1e-9);
    }
}
