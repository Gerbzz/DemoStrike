//! Self-contained domain types, table descriptors, and pure helper utilities
//! shared by `players`, `analyses`, `ban`, and `logos` in `ui/rest/part_5`.

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, Utc};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use thiserror::Error;

/// Default `--table-row-height` from `ui/styles/variables.css`.
pub const DEFAULT_TABLE_ROW_HEIGHT: f64 = 36.0;

/// Documentation URL for demo analysis error codes.
pub const ANALYSIS_ERRORS_DOCS_URL: &str =
    "https://cs-demo-manager.com/docs/guides/demos-analysis#analysis-errors";

/// GitHub bug report template URL shown for analysis errors.
pub const GITHUB_BUG_REPORT_URL: &str =
    "https://github.com/akiver/cs-demo-manager/issues/new?assignees=&labels=&projects=&template=bug_report.yml";

/// Errors produced by `ui/rest/part_5` helpers and context guards.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum Part5Error {
    #[error("usePlayersTable must be used within a PlayersTableContext.Provider")]
    MissingPlayersTableContext,
    #[error("Array is empty")]
    EmptySelection,
    #[error("Invalid date string: {0}")]
    InvalidDate(String),
    #[error("Unknown analysis error code: {0}")]
    UnknownErrorCode(i32),
}

/// Async request status mirroring `csdm/common/types/status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Idle,
    #[default]
    Loading,
    Success,
    Error,
}

/// Steam ban filter values mirroring `csdm/common/types/ban-filter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BanFilter {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "vacBanned")]
    VacBanned,
    #[serde(rename = "gameBanned")]
    GameBanned,
    #[serde(rename = "communityBanned")]
    CommunityBanned,
}

/// Demo analysis lifecycle status mirroring `csdm/common/types/analysis-status`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnalysisStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "analyzing")]
    Analyzing,
    #[serde(rename = "analyze-error")]
    AnalyzeError,
    #[serde(rename = "analyze-success")]
    AnalyzeSuccess,
    #[serde(rename = "inserting-match")]
    Inserting,
    #[serde(rename = "insert-error")]
    InsertError,
    #[serde(rename = "insert-success")]
    InsertSuccess,
}

/// Counter-Strike game identifier matching `@akiver/cs-demo-analyzer`.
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

/// Demo source identifier matching `@akiver/cs-demo-analyzer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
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
    #[default]
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "xplay")]
    Xplay,
}

/// CS competitive rank integer enum (`0..=18`) matching `@akiver/cs-demo-analyzer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(i32)]
pub enum CompetitiveRank {
    Unknown = 0,
    SilverI = 1,
    SilverII = 2,
    SilverIII = 3,
    SilverIV = 4,
    SilverElite = 5,
    SilverEliteMaster = 6,
    GoldNovaI = 7,
    GoldNovaII = 8,
    GoldNovaIII = 9,
    GoldNovaMaster = 10,
    MasterGuardianI = 11,
    MasterGuardianII = 12,
    MasterGuardianElite = 13,
    DistinguishedMasterGuardian = 14,
    LegendaryEagle = 15,
    LegendaryEagleMaster = 16,
    SupremeMasterFirstClass = 17,
    GlobalElite = 18,
}

impl CompetitiveRank {
    /// All 19 competitive rank values in upstream `Object.values(CompetitiveRank)` order.
    pub const ALL: &'static [Self] = &[
        Self::Unknown,
        Self::SilverI,
        Self::SilverII,
        Self::SilverIII,
        Self::SilverIV,
        Self::SilverElite,
        Self::SilverEliteMaster,
        Self::GoldNovaI,
        Self::GoldNovaII,
        Self::GoldNovaIII,
        Self::GoldNovaMaster,
        Self::MasterGuardianI,
        Self::MasterGuardianII,
        Self::MasterGuardianElite,
        Self::DistinguishedMasterGuardian,
        Self::LegendaryEagle,
        Self::LegendaryEagleMaster,
        Self::SupremeMasterFirstClass,
        Self::GlobalElite,
    ];

    pub const fn as_i32(self) -> i32 {
        self as i32
    }

    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Unknown),
            1 => Some(Self::SilverI),
            2 => Some(Self::SilverII),
            3 => Some(Self::SilverIII),
            4 => Some(Self::SilverIV),
            5 => Some(Self::SilverElite),
            6 => Some(Self::SilverEliteMaster),
            7 => Some(Self::GoldNovaI),
            8 => Some(Self::GoldNovaII),
            9 => Some(Self::GoldNovaIII),
            10 => Some(Self::GoldNovaMaster),
            11 => Some(Self::MasterGuardianI),
            12 => Some(Self::MasterGuardianII),
            13 => Some(Self::MasterGuardianElite),
            14 => Some(Self::DistinguishedMasterGuardian),
            15 => Some(Self::LegendaryEagle),
            16 => Some(Self::LegendaryEagleMaster),
            17 => Some(Self::SupremeMasterFirstClass),
            18 => Some(Self::GlobalElite),
            _ => None,
        }
    }

    /// Display name matching `ui/hooks/use-get-rank-name.ts`.
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SilverI => "Silver I",
            Self::SilverII => "Silver II",
            Self::SilverIII => "Silver III",
            Self::SilverIV => "Silver IV",
            Self::SilverElite => "Silver Elite",
            Self::SilverEliteMaster => "Silver Elite Master",
            Self::GoldNovaI => "Gold Nova I",
            Self::GoldNovaII => "Gold Nova II",
            Self::GoldNovaIII => "Gold Nova III",
            Self::GoldNovaMaster => "Gold Nova Master",
            Self::MasterGuardianI => "Master Guardian I",
            Self::MasterGuardianII => "Master Guardian II",
            Self::MasterGuardianElite => "Master Guardian Elite",
            Self::DistinguishedMasterGuardian => "Distinguished Master Guardian",
            Self::LegendaryEagle => "Legendary Eagle",
            Self::LegendaryEagleMaster => "Legendary Eagle Master",
            Self::SupremeMasterFirstClass => "Supreme Master First Class",
            Self::GlobalElite => "The Global Elite",
            Self::Unknown => "Not ranked",
        }
    }
}

impl Serialize for CompetitiveRank {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_i32(self.as_i32())
    }
}

impl<'de> Deserialize<'de> for CompetitiveRank {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = i32::deserialize(deserializer)?;
        Self::from_i32(value)
            .ok_or_else(|| serde::de::Error::custom(format!("invalid CompetitiveRank value: {value}")))
    }
}

/// Either a `CompetitiveRank` (`0..=18`) or a CS2 Premier rating (`> 18`).
pub type Rank = i32;

/// CS2 Premier rating integer.
pub type PremierRank = i32;

/// Port of `ui/shared/get-premier-rank-tier.ts`.
pub fn get_premier_rank_tier(rank: PremierRank) -> i32 {
    let remapped = (rank as f64 / 1000.0 / 5.0).floor() as i32;
    remapped.clamp(0, 6)
}

/// Known numeric error codes from `csdm/common/error-code` relevant to analyses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(i32)]
pub enum ErrorCode {
    UnknownError = 1,
    NetworkError = 2,
    AnalyzeCorruptedDemo = 3200,
    InsertMatchDuplicatedChecksum = 3201,
    InsertRoundsError = 3210,
    Other(i32),
}

impl ErrorCode {
    pub const fn as_i32(self) -> i32 {
        match self {
            Self::UnknownError => 1,
            Self::NetworkError => 2,
            Self::AnalyzeCorruptedDemo => 3200,
            Self::InsertMatchDuplicatedChecksum => 3201,
            Self::InsertRoundsError => 3210,
            Self::Other(code) => code,
        }
    }

    pub const fn from_i32(code: i32) -> Self {
        match code {
            1 => Self::UnknownError,
            2 => Self::NetworkError,
            3200 => Self::AnalyzeCorruptedDemo,
            3201 => Self::InsertMatchDuplicatedChecksum,
            3210 => Self::InsertRoundsError,
            other => Self::Other(other),
        }
    }

    /// Maps known analysis error codes to the exact string keys shown in `analysis-logs.tsx`.
    pub const fn analysis_error_label(self) -> &'static str {
        match self {
            Self::InsertMatchDuplicatedChecksum => "INSERT_MATCH_DUPLICATED_CHECKSUM",
            Self::InsertRoundsError => "INSERT_ROUNDS_ERROR",
            _ => "UNKNOWN",
        }
    }
}

/// Port of `csdm/common/is-error-code` for recognized error codes.
pub fn is_error_code(error_code: Option<ErrorCode>) -> bool {
    matches!(
        error_code,
        Some(
            ErrorCode::UnknownError
                | ErrorCode::NetworkError
                | ErrorCode::AnalyzeCorruptedDemo
                | ErrorCode::InsertMatchDuplicatedChecksum
                | ErrorCode::InsertRoundsError
                | ErrorCode::Other(_)
        )
    )
}

/// Row model mirroring `csdm/common/types/player-table`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerTable {
    pub steam_id: String,
    pub name: String,
    pub game: Game,
    pub avatar: Option<String>,
    pub match_count: u32,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub mvp_count: i64,
    pub headshot_percentage: f64,
    pub utility_damage: f64,
    pub average_damage_per_round: f64,
    pub utility_damage_per_round: f64,
    pub rank: Rank,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub last_match_date: String,
    pub last_ban_date: Option<String>,
    pub is_community_banned: bool,
    pub is_vac_banned: bool,
    pub is_game_banned: bool,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub comment: String,
    pub tag_ids: Vec<String>,
}

/// Filter payload mirroring `csdm/node/database/players/players-table-filter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableFilter {
    pub bans: Vec<BanFilter>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Persisted players settings snapshot matching `defaultSettings.players`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersSettings {
    pub bans: Vec<BanFilter>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

/// Date range emitted by `PeriodFilter` (`from` / `to`).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DateRange {
    pub from: Option<String>,
    pub to: Option<String>,
}

/// Match filter payload optionally attached to per-player XLSX exports.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilters {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub games: Vec<Game>,
    pub tag_ids: Vec<String>,
}

/// Excel sheet names mirroring `csdm/node/xlsx/player-sheet-name`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlayerSheetName {
    General,
    Players,
    Clutch,
    Maps,
    Utility,
    Economy,
    Rounds,
}

impl PlayerSheetName {
    pub const fn as_key(self) -> &'static str {
        match self {
            Self::General => "general",
            Self::Players => "players",
            Self::Clutch => "clutch",
            Self::Maps => "maps",
            Self::Utility => "utility",
            Self::Economy => "economy",
            Self::Rounds => "rounds",
        }
    }

    pub const fn form_field_name(self) -> &'static str {
        match self {
            Self::General => "sheets.general",
            Self::Players => "sheets.players",
            Self::Clutch => "sheets.clutch",
            Self::Maps => "sheets.maps",
            Self::Utility => "sheets.utility",
            Self::Economy => "sheets.economy",
            Self::Rounds => "sheets.rounds",
        }
    }

    /// Translation label mirroring `ui/xlsx/xlsx-sheet-translations.ts`.
    pub const fn translation_label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Players => "Players",
            Self::Clutch => "Clutch",
            Self::Maps => "Maps",
            Self::Utility => "Utility",
            Self::Economy => "Economy",
            Self::Rounds => "Rounds",
        }
    }
}

/// Analysis queue row model mirroring `csdm/common/types/analysis`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Analysis {
    pub demo_path: String,
    pub demo_checksum: String,
    pub map_name: String,
    pub source: DemoSource,
    pub added_at: String,
    pub status: AnalysisStatus,
    pub output: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analyze_positions: Option<bool>,
}

/// Banned account model mirroring `csdm/common/types/banned-steam-account`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BannedSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: String,
    pub rank: Rank,
}

/// Ignored account model mirroring `csdm/common/types/ignored-steam-account`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IgnoredSteamAccount {
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub last_ban_date: Option<String>,
}

/// Minimal table persistence key enum for `players` and `analyses`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TableName {
    Players,
    Analyses,
}

/// Table sort direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    #[default]
    Desc,
}

/// Active sort state for a table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortedColumn {
    pub id: String,
    pub direction: SortDirection,
}

/// Horizontal text alignment for table columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextAlign {
    Left,
    Right,
    Center,
}

/// Pure-Rust table column descriptor mirroring `Column<DataType>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnDescriptor {
    pub id: String,
    pub accessor: String,
    pub header_text: String,
    pub header_tooltip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility_text: Option<String>,
    pub width: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_align: Option<TextAlign>,
    pub allow_resize: bool,
    pub allow_move: bool,
    pub allow_sort: bool,
    pub no_padding: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cell_kind: Option<String>,
}

impl ColumnDescriptor {
    pub fn default_column(id: &str, accessor: &str, header_text: &str, header_tooltip: &str, width: f64) -> Self {
        Self {
            id: id.to_string(),
            accessor: accessor.to_string(),
            header_text: header_text.to_string(),
            header_tooltip: header_tooltip.to_string(),
            visibility_text: None,
            width,
            max_width: None,
            text_align: None,
            allow_resize: true,
            allow_move: true,
            allow_sort: true,
            no_padding: false,
            cell_kind: None,
        }
    }
}

/// Toast severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
}

/// Toast notification descriptor emitted by dialog workflows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastDescriptor {
    pub id: String,
    pub content: String,
    pub toast_type: ToastType,
}

/// IPC message names sent by `players`, `analyses`, and `ban` screens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "name", content = "payload")]
pub enum RendererClientMessage {
    FetchPlayersTable(PlayersTableFilter),
    UpdatePlayersTags {
        steam_ids: Vec<String>,
        tag_ids: Vec<String>,
    },
    ExportPlayersToXlsx(ExportPlayersToXlsxPayload),
    RemoveDemosFromAnalyses(Vec<String>),
    FetchBanStats,
}

/// Output target selected in `ExportXlsxOptionsDialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportOutputType {
    File,
    Folder,
}

/// Export payload mirroring `ExportPlayersToXlsxPayload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlayersToXlsxPayload {
    pub steam_ids: Vec<String>,
    pub sheets: BTreeMap<PlayerSheetName, bool>,
    pub export_each_player_to_single_file: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_folder_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<MatchFilters>,
}

/// Navigation intents triggered by action bars and context menus.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NavigationTarget {
    Player { steam_id: String },
    Demo { demo_path: String },
    Match { checksum: String },
}

/// Returns `true` when both slices have the same length and contain the same values
/// (port of `csdm/common/array/are-arrays-values-the-same.ts`).
pub fn are_arrays_values_the_same<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    if a.len() != b.len() {
        return false;
    }

    a.iter().all(|value| b.contains(value))
}

/// Returns the last item of a slice or `Part5Error::EmptySelection`
/// (port of `csdm/common/array/last-array-item.ts`).
pub fn last_array_item<T>(items: &[T]) -> Result<&T, Part5Error> {
    items.last().ok_or(Part5Error::EmptySelection)
}

/// Rounds a floating-point number to `places` decimal places
/// (port of `csdm/common/math/round-number.ts`).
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

/// Formats millisecond timing values matching `use-format-time-to-damage.ts`.
pub fn format_time_to_damage(milliseconds: Option<f64>, show_unit: bool) -> String {
    match milliseconds {
        None => "-".to_string(),
        Some(ms) => {
            let rounded = ms.round() as i64;
            if show_unit {
                format!("{rounded} ms")
            } else {
                rounded.to_string()
            }
        }
    }
}

/// Parses an RFC3339 or naive ISO datetime/date string into `DateTime<Utc>`.
pub fn parse_iso_datetime_utc(input: &str) -> Option<DateTime<Utc>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(input) {
        return Some(dt.with_timezone(&Utc));
    }
    if let Ok(naive_dt) = NaiveDateTime::parse_from_str(input, "%Y-%m-%d %H:%M:%S") {
        return Some(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
    }
    if let Ok(naive_dt) = NaiveDateTime::parse_from_str(input, "%Y-%m-%dT%H:%M:%S") {
        return Some(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
    }
    if let Ok(date) = NaiveDate::parse_from_str(input, "%Y-%m-%d") {
        return date
            .and_hms_opt(0, 0, 0)
            .map(|naive_dt| DateTime::from_naive_utc_and_offset(naive_dt, Utc));
    }
    None
}

/// Compares optional date strings matching `dateSortFunction` (empty/missing values always last).
pub fn compare_date_strings(a: Option<&str>, b: Option<&str>, direction: SortDirection) -> Ordering {
    let a = a.filter(|s| !s.is_empty());
    let b = b.filter(|s| !s.is_empty());

    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(sa), Some(sb)) => {
            let ta = parse_iso_datetime_utc(sa).map(|d| d.timestamp_millis()).unwrap_or(0);
            let tb = parse_iso_datetime_utc(sb).map(|d| d.timestamp_millis()).unwrap_or(0);
            match direction {
                SortDirection::Asc => ta.cmp(&tb),
                SortDirection::Desc => tb.cmp(&ta),
            }
        }
    }
}

/// Compares optional numbers matching `nullableNumberSortFunction` (`None` always last).
pub fn compare_nullable_f64(a: Option<f64>, b: Option<f64>, direction: SortDirection) -> Ordering {
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(va), Some(vb)) => {
            let ord = va.partial_cmp(&vb).unwrap_or(Ordering::Equal);
            match direction {
                SortDirection::Asc => ord,
                SortDirection::Desc => ord.reverse(),
            }
        }
    }
}

/// Returns the first day of the given date's month (`getDateFirstDay`).
pub fn get_date_first_day(date: DateTime<Utc>) -> NaiveDate {
    NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap_or_else(|| date.date_naive())
}

/// Converts a UTC naive date at midnight to Unix timestamp in seconds (`dateToUnixTimestamp`).
pub fn date_to_unix_timestamp(date: NaiveDate) -> i64 {
    date.and_hms_opt(0, 0, 0)
        .map(|dt| DateTime::<Utc>::from_naive_utc_and_offset(dt, Utc).timestamp())
        .unwrap_or(0)
}

/// Formats an ISO date string into a canonical UTC date-time string.
pub fn format_date_utc(iso: &str) -> String {
    match parse_iso_datetime_utc(iso) {
        Some(dt) => dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        None => iso.to_string(),
    }
}

/// Formats an ISO date string into a date-only string (`YYYY-MM-DD`).
pub fn format_date_only(iso: &str) -> String {
    match parse_iso_datetime_utc(iso) {
        Some(dt) => dt.format("%Y-%m-%d").to_string(),
        None => iso.to_string(),
    }
}

/// Port of `buildPlayerPath` from `ui/routes-paths.ts`.
pub fn build_player_path(player_steam_id: &str) -> String {
    format!("/players/{player_steam_id}")
}

/// Simple pluralization helper matching Lingui `<Plural one="..." other="..." />`.
pub fn pluralize(count: usize, one: &str, other: &str) -> String {
    let template = if count == 1 { one } else { other };
    template.replace('#', &count.to_string())
}

/// Simple floating-point pluralization helper for durations such as years.
pub fn pluralize_f64(value: f64, one: &str, other: &str) -> String {
    let template = if (value - 1.0).abs() < f64::EPSILON {
        one
    } else {
        other
    };
    template.replace('#', &format!("{value}"))
}

/// Checks whether a candidate string contains a fuzzy/case-insensitive search query.
pub fn matches_fuzzy_query(haystack: &str, query: &str) -> bool {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    let h = haystack.to_lowercase();
    let q = trimmed.to_lowercase();
    if h.contains(&q) {
        return true;
    }
    // Subsequence match for fuzzy typing parity.
    let mut chars = h.chars();
    q.chars().all(|qc| chars.any(|hc| hc == qc))
}
