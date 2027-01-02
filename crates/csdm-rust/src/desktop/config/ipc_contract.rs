// Ported from: rust-candidate/src-tauri/src/ipc-contract.ts

//! Complete typed Tauri invoke contract (`DemoStrikeIpc` 68 commands + `Bridge` 13 commands)
//! and camelCase serde DTOs shared between the desktop shell and UI renderer.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::desktop::types::DesktopError;

/// All 68 Tauri invoke commands defined by `DemoStrikeIpc` in `ipc-contract.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoStrikeIpcCommand {
    ListMatches,
    GetMatchDetail,
    GetViewerRound,
    GetViewerFrames,
    GetUtilityFinder,
    CsdmExportEditHandoff,
    AssembleAndOpenFilmstrike,
    OpenInFilmstrike,
    CsdmImportDemo,
    CsdmChooseDemo,
    CsdmEnqueueDemo,
    CsdmListImportJobs,
    CsdmCancelImport,
    CsdmLoadSettings,
    CsdmSaveSettings,
    CsdmRequest,
    CsdmInitApplication,
    CsdmFetchMatchesTable,
    CsdmFetchMatchByChecksum,
    CsdmFetch2dViewerData,
    CsdmFetchMatchHeatmapPoints,
    CsdmFetchPlayerHeatmapPoints,
    CsdmFetchTeamHeatmapPoints,
    CsdmFetchMatchGrenadesThrow,
    CsdmFetchPlayersTable,
    CsdmFetchPlayerStats,
    CsdmFetchTeamsTable,
    CsdmFetchTeam,
    CsdmResolveSourceMatch,
    CsdmListUtilityEvents,
    CsdmListMatchUtilityEvents,
    CsdmGetUtilityEventDetail,
    CsdmSetUtilityFavorite,
    CsdmListUtilityTags,
    CsdmTagUtilityEvent,
    CsdmUntagUtilityEvent,
    CsdmListUtilityCollections,
    CsdmCreateUtilityCollection,
    CsdmDeleteUtilityCollection,
    CsdmAddToUtilityCollection,
    CsdmRemoveFromUtilityCollection,
    CsdmQueueUtilityForCapture,
    CsdmListUtilityCaptureJobs,
    CsdmWindowAction,
    CsdmChooseLibrary,
    CsdmChooseFile,
    CsdmChooseSaveFile,
    CsdmRevealPath,
    CsdmPathExists,
    CsdmGetLibraryInfo,
    CsdmExportDcnCatalogJson,
    CsdmExportHeatmapPng,
    CsdmListDemoFiles,
    CsdmChooseDemoFolder,
    CsdmCapturePreflight,
    CsdmLocateFilmstrike,
    CsdmExportDcnHandoff,
    CsdmRenderRadarPip,
    CsdmEnqueueCaptureBatch,
    CsdmListCaptureJobs,
    CsdmGetCaptureJob,
    CsdmPauseCaptureJob,
    CsdmResumeCaptureJob,
    CsdmCancelCaptureJob,
    CsdmRecoverCaptureQueue,
    CsdmUpgradeLegacyDemo,
    CsdmDiagnoseControlledFolderAccess,
    CsdmFallbackCapabilityNotice,
}

impl DemoStrikeIpcCommand {
    /// Complete registry of all 68 Tauri invoke commands.
    pub const ALL: &'static [DemoStrikeIpcCommand] = &[
        Self::ListMatches,
        Self::GetMatchDetail,
        Self::GetViewerRound,
        Self::GetViewerFrames,
        Self::GetUtilityFinder,
        Self::CsdmExportEditHandoff,
        Self::AssembleAndOpenFilmstrike,
        Self::OpenInFilmstrike,
        Self::CsdmImportDemo,
        Self::CsdmChooseDemo,
        Self::CsdmEnqueueDemo,
        Self::CsdmListImportJobs,
        Self::CsdmCancelImport,
        Self::CsdmLoadSettings,
        Self::CsdmSaveSettings,
        Self::CsdmRequest,
        Self::CsdmInitApplication,
        Self::CsdmFetchMatchesTable,
        Self::CsdmFetchMatchByChecksum,
        Self::CsdmFetch2dViewerData,
        Self::CsdmFetchMatchHeatmapPoints,
        Self::CsdmFetchPlayerHeatmapPoints,
        Self::CsdmFetchTeamHeatmapPoints,
        Self::CsdmFetchMatchGrenadesThrow,
        Self::CsdmFetchPlayersTable,
        Self::CsdmFetchPlayerStats,
        Self::CsdmFetchTeamsTable,
        Self::CsdmFetchTeam,
        Self::CsdmResolveSourceMatch,
        Self::CsdmListUtilityEvents,
        Self::CsdmListMatchUtilityEvents,
        Self::CsdmGetUtilityEventDetail,
        Self::CsdmSetUtilityFavorite,
        Self::CsdmListUtilityTags,
        Self::CsdmTagUtilityEvent,
        Self::CsdmUntagUtilityEvent,
        Self::CsdmListUtilityCollections,
        Self::CsdmCreateUtilityCollection,
        Self::CsdmDeleteUtilityCollection,
        Self::CsdmAddToUtilityCollection,
        Self::CsdmRemoveFromUtilityCollection,
        Self::CsdmQueueUtilityForCapture,
        Self::CsdmListUtilityCaptureJobs,
        Self::CsdmWindowAction,
        Self::CsdmChooseLibrary,
        Self::CsdmChooseFile,
        Self::CsdmChooseSaveFile,
        Self::CsdmRevealPath,
        Self::CsdmPathExists,
        Self::CsdmGetLibraryInfo,
        Self::CsdmExportDcnCatalogJson,
        Self::CsdmExportHeatmapPng,
        Self::CsdmListDemoFiles,
        Self::CsdmChooseDemoFolder,
        Self::CsdmCapturePreflight,
        Self::CsdmLocateFilmstrike,
        Self::CsdmExportDcnHandoff,
        Self::CsdmRenderRadarPip,
        Self::CsdmEnqueueCaptureBatch,
        Self::CsdmListCaptureJobs,
        Self::CsdmGetCaptureJob,
        Self::CsdmPauseCaptureJob,
        Self::CsdmResumeCaptureJob,
        Self::CsdmCancelCaptureJob,
        Self::CsdmRecoverCaptureQueue,
        Self::CsdmUpgradeLegacyDemo,
        Self::CsdmDiagnoseControlledFolderAccess,
        Self::CsdmFallbackCapabilityNotice,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ListMatches => "list_matches",
            Self::GetMatchDetail => "get_match_detail",
            Self::GetViewerRound => "get_viewer_round",
            Self::GetViewerFrames => "get_viewer_frames",
            Self::GetUtilityFinder => "get_utility_finder",
            Self::CsdmExportEditHandoff => "csdm_export_edit_handoff",
            Self::AssembleAndOpenFilmstrike => "assemble_and_open_filmstrike",
            Self::OpenInFilmstrike => "open_in_filmstrike",
            Self::CsdmImportDemo => "csdm_import_demo",
            Self::CsdmChooseDemo => "csdm_choose_demo",
            Self::CsdmEnqueueDemo => "csdm_enqueue_demo",
            Self::CsdmListImportJobs => "csdm_list_import_jobs",
            Self::CsdmCancelImport => "csdm_cancel_import",
            Self::CsdmLoadSettings => "csdm_load_settings",
            Self::CsdmSaveSettings => "csdm_save_settings",
            Self::CsdmRequest => "csdm_request",
            Self::CsdmInitApplication => "csdm_init_application",
            Self::CsdmFetchMatchesTable => "csdm_fetch_matches_table",
            Self::CsdmFetchMatchByChecksum => "csdm_fetch_match_by_checksum",
            Self::CsdmFetch2dViewerData => "csdm_fetch_2d_viewer_data",
            Self::CsdmFetchMatchHeatmapPoints => "csdm_fetch_match_heatmap_points",
            Self::CsdmFetchPlayerHeatmapPoints => "csdm_fetch_player_heatmap_points",
            Self::CsdmFetchTeamHeatmapPoints => "csdm_fetch_team_heatmap_points",
            Self::CsdmFetchMatchGrenadesThrow => "csdm_fetch_match_grenades_throw",
            Self::CsdmFetchPlayersTable => "csdm_fetch_players_table",
            Self::CsdmFetchPlayerStats => "csdm_fetch_player_stats",
            Self::CsdmFetchTeamsTable => "csdm_fetch_teams_table",
            Self::CsdmFetchTeam => "csdm_fetch_team",
            Self::CsdmResolveSourceMatch => "csdm_resolve_source_match",
            Self::CsdmListUtilityEvents => "csdm_list_utility_events",
            Self::CsdmListMatchUtilityEvents => "csdm_list_match_utility_events",
            Self::CsdmGetUtilityEventDetail => "csdm_get_utility_event_detail",
            Self::CsdmSetUtilityFavorite => "csdm_set_utility_favorite",
            Self::CsdmListUtilityTags => "csdm_list_utility_tags",
            Self::CsdmTagUtilityEvent => "csdm_tag_utility_event",
            Self::CsdmUntagUtilityEvent => "csdm_untag_utility_event",
            Self::CsdmListUtilityCollections => "csdm_list_utility_collections",
            Self::CsdmCreateUtilityCollection => "csdm_create_utility_collection",
            Self::CsdmDeleteUtilityCollection => "csdm_delete_utility_collection",
            Self::CsdmAddToUtilityCollection => "csdm_add_to_utility_collection",
            Self::CsdmRemoveFromUtilityCollection => "csdm_remove_from_utility_collection",
            Self::CsdmQueueUtilityForCapture => "csdm_queue_utility_for_capture",
            Self::CsdmListUtilityCaptureJobs => "csdm_list_utility_capture_jobs",
            Self::CsdmWindowAction => "csdm_window_action",
            Self::CsdmChooseLibrary => "csdm_choose_library",
            Self::CsdmChooseFile => "csdm_choose_file",
            Self::CsdmChooseSaveFile => "csdm_choose_save_file",
            Self::CsdmRevealPath => "csdm_reveal_path",
            Self::CsdmPathExists => "csdm_path_exists",
            Self::CsdmGetLibraryInfo => "csdm_get_library_info",
            Self::CsdmExportDcnCatalogJson => "csdm_export_dcn_catalog_json",
            Self::CsdmExportHeatmapPng => "csdm_export_heatmap_png",
            Self::CsdmListDemoFiles => "csdm_list_demo_files",
            Self::CsdmChooseDemoFolder => "csdm_choose_demo_folder",
            Self::CsdmCapturePreflight => "csdm_capture_preflight",
            Self::CsdmLocateFilmstrike => "csdm_locate_filmstrike",
            Self::CsdmExportDcnHandoff => "csdm_export_dcn_handoff",
            Self::CsdmRenderRadarPip => "csdm_render_radar_pip",
            Self::CsdmEnqueueCaptureBatch => "csdm_enqueue_capture_batch",
            Self::CsdmListCaptureJobs => "csdm_list_capture_jobs",
            Self::CsdmGetCaptureJob => "csdm_get_capture_job",
            Self::CsdmPauseCaptureJob => "csdm_pause_capture_job",
            Self::CsdmResumeCaptureJob => "csdm_resume_capture_job",
            Self::CsdmCancelCaptureJob => "csdm_cancel_capture_job",
            Self::CsdmRecoverCaptureQueue => "csdm_recover_capture_queue",
            Self::CsdmUpgradeLegacyDemo => "csdm_upgrade_legacy_demo",
            Self::CsdmDiagnoseControlledFolderAccess => "csdm_diagnose_controlled_folder_access",
            Self::CsdmFallbackCapabilityNotice => "csdm_fallback_capability_notice",
        }
    }

    pub fn from_command_name(name: &str) -> Result<Self, DesktopError> {
        Self::ALL
            .iter()
            .copied()
            .find(|cmd| cmd.as_str() == name)
            .ok_or_else(|| DesktopError::InvalidIpcChannel(name.to_string()))
    }

    pub fn is_valid_command(name: &str) -> bool {
        Self::from_command_name(name).is_ok()
    }
}

/// All 13 CSDM WebSocket-bridge command names routed through `csdm_request`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BridgeCommandName {
    ConnectDatabase,
    InitApplication,
    FetchMatchesTable,
    FetchMatchByChecksum,
    #[serde(rename = "fetch-2d-viewer-data")]
    Fetch2dViewerData,
    FetchMatchHeatmapPoints,
    FetchPlayerHeatmapPoints,
    FetchTeamHeatmapPoints,
    FetchMatchGrenadesThrow,
    FetchPlayersTable,
    FetchPlayerStats,
    FetchTeamsTable,
    FetchTeam,
}

impl BridgeCommandName {
    pub const ALL: &'static [BridgeCommandName] = &[
        Self::ConnectDatabase,
        Self::InitApplication,
        Self::FetchMatchesTable,
        Self::FetchMatchByChecksum,
        Self::Fetch2dViewerData,
        Self::FetchMatchHeatmapPoints,
        Self::FetchPlayerHeatmapPoints,
        Self::FetchTeamHeatmapPoints,
        Self::FetchMatchGrenadesThrow,
        Self::FetchPlayersTable,
        Self::FetchPlayerStats,
        Self::FetchTeamsTable,
        Self::FetchTeam,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ConnectDatabase => "connect-database",
            Self::InitApplication => "init-application",
            Self::FetchMatchesTable => "fetch-matches-table",
            Self::FetchMatchByChecksum => "fetch-match-by-checksum",
            Self::Fetch2dViewerData => "fetch-2d-viewer-data",
            Self::FetchMatchHeatmapPoints => "fetch-match-heatmap-points",
            Self::FetchPlayerHeatmapPoints => "fetch-player-heatmap-points",
            Self::FetchTeamHeatmapPoints => "fetch-team-heatmap-points",
            Self::FetchMatchGrenadesThrow => "fetch-match-grenades-throw",
            Self::FetchPlayersTable => "fetch-players-table",
            Self::FetchPlayerStats => "fetch-player-stats",
            Self::FetchTeamsTable => "fetch-teams-table",
            Self::FetchTeam => "fetch-team",
        }
    }

    pub fn from_bridge_name(name: &str) -> Result<Self, DesktopError> {
        Self::ALL
            .iter()
            .copied()
            .find(|cmd| cmd.as_str() == name)
            .ok_or_else(|| DesktopError::InvalidIpcChannel(name.to_string()))
    }
}

/// Outer arguments passed to `csdm_request`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeArgs {
    pub name: BridgeCommandName,
    pub library_path: Option<String>,
    pub payload: Option<Value>,
}

/// Action values accepted by `csdm_window_action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowActionKind {
    IsMaximized,
    Maximize,
    Unmaximize,
    Minimize,
    Close,
    StartDragging,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScoreRelation {
    Tied,
    Leading,
    Trailing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub path: String,
    pub matches: Vec<MatchSummary>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSummary {
    pub id: i64,
    pub file_name: String,
    pub demo_file_path: Option<String>,
    pub map_name: String,
    pub score_ct: i32,
    pub score_t: i32,
    pub score_ct_relation: ScoreRelation,
    pub score_t_relation: ScoreRelation,
    pub imported_at: String,
    pub parser_capability: String,
    pub source_sha256: Option<String>,
    pub tick_rate: Option<f64>,
    pub duration_ticks: Option<i64>,
    pub player_count: i32,
    pub round_count: i32,
    pub utility_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetail {
    pub summary: MatchSummary,
    pub rounds: Vec<RoundSummary>,
    pub players: Vec<PlayerSummary>,
    pub utility_events: Vec<UtilityEvent>,
    pub utility_breakdown: Vec<UtilityCount>,
    pub full_combat_coverage: bool,
    pub observed_duels: Option<Vec<ObservedDuelPair>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundSummary {
    pub round_number: i32,
    pub winner: Option<String>,
    pub start_tick: Option<i64>,
    pub freeze_end_tick: Option<i64>,
    pub end_tick: Option<i64>,
    pub end_reason: Option<String>,
    pub team_a_side: Option<String>,
    pub team_b_side: Option<String>,
    pub ct_equip_value: Option<i64>,
    pub t_equip_value: Option<i64>,
    pub combat: Option<RoundCombat>,
    pub deaths: Option<Vec<RoundDeath>>,
    pub hurts: Option<Vec<RoundHurt>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundCombat {
    pub ct_players: i32,
    pub t_players: i32,
    pub unassigned_players: i32,
    pub enemy_kills: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundDeath {
    pub source_index: i64,
    pub event_order: Option<i64>,
    pub tick: i64,
    pub weapon: Option<String>,
    pub attacker_steamid: Option<String>,
    pub attacker_side: Option<String>,
    pub victim_steamid: String,
    pub victim_side: Option<String>,
    pub assister_steamid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundHurt {
    pub source_index: i64,
    pub event_order: Option<i64>,
    pub tick: i64,
    pub weapon: Option<String>,
    pub attacker_steamid: Option<String>,
    pub attacker_side: Option<String>,
    pub victim_steamid: String,
    pub victim_side: Option<String>,
    pub raw_damage: i32,
    pub effective_damage: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSummary {
    pub steamid: String,
    pub name: String,
    pub combat: Option<PlayerCombat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCombat {
    pub stable_team: Option<String>,
    pub enemy_kills: Option<i32>,
    pub deaths: i32,
    pub enemy_assists: Option<i32>,
    pub enemy_health_damage: Option<i32>,
    pub effective_enemy_health_damage: Option<i32>,
    pub rounds: Vec<PlayerRoundCombat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundCombat {
    pub round_number: i32,
    pub side: Option<String>,
    pub stable_team: Option<String>,
    pub enemy_kills: Option<i32>,
    pub deaths: i32,
    pub enemy_assists: Option<i32>,
    pub enemy_health_damage: Option<i32>,
    pub effective_enemy_health_damage: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityEvent {
    pub id: i64,
    pub round_number: i32,
    pub utility_type: String,
    pub thrower_name: String,
    pub thrower_team: String,
    pub throw_tick: i64,
    pub enemies_blinded: Option<i32>,
    pub damage_enemy: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityCount {
    pub utility_type: String,
    pub count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedDuelPair {
    pub attacker_steamid: String,
    pub victim_steamid: String,
    pub events: Vec<ObservedDuelEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedDuelEvent {
    pub round_number: i32,
    pub death: RoundDeath,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerRoundMeta {
    pub round_number: i32,
    pub start_tick: Option<i64>,
    pub end_tick: Option<i64>,
    pub tick_rate: Option<f64>,
    pub map_name: String,
    pub positions_available: bool,
    pub player_sample_count: i64,
    pub grenade_sample_count: i64,
    pub utility_events: Vec<ViewerUtilityEvent>,
    pub bomb_events: Vec<ViewerBombEvent>,
    pub bomb_events_available: bool,
    pub observed_bomb_selection: Option<ObservedBombSelection>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerUtilityEvent {
    pub id: i64,
    pub utility_type: String,
    pub throw_tick: i64,
    pub detonate_tick: Option<i64>,
    pub detonate_x: Option<f64>,
    pub detonate_y: Option<f64>,
    pub detonate_z: Option<f64>,
    pub projectile_entity_id: Option<i64>,
    pub observed_trajectory_index: Option<i64>,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_side: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerBombEvent {
    pub source_index: i64,
    pub kind: String,
    pub tick: i64,
    pub actor_steamid: Option<String>,
    pub actor_name: Option<String>,
    pub site_id: Option<i32>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedBombSelection {
    pub plant_index: Option<i64>,
    pub explosion_index: Option<i64>,
    pub defusal_index: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerFrameChunk {
    pub start_tick: i64,
    pub end_tick: i64,
    pub players: Vec<ViewerPlayerFrame>,
    pub grenades: Vec<ViewerGrenadeFrame>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerPlayerFrame {
    pub tick: i64,
    pub steamid: String,
    pub name: String,
    pub side: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub is_alive: Option<bool>,
    pub health: Option<i32>,
    pub yaw: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerGrenadeFrame {
    pub tick: i64,
    pub trajectory_index: i64,
    pub entity_id: i64,
    pub grenade_type: Option<String>,
    pub thrower_steamid: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub type TrajPoint = [f64; 4];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderThrow {
    pub id: i64,
    pub round_number: i32,
    pub utility_type: String,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_side: String,
    pub throw_tick: i64,
    pub throw_position: [f64; 3],
    pub detonate_tick: Option<i64>,
    pub detonate_position: Option<[f64; 3]>,
    pub trajectory: Vec<TrajPoint>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedEditHandoff {
    pub directory: String,
    pub plan_path: String,
    pub project_path: String,
    pub request_path: String,
    pub filmcraft_project_path: Option<String>,
    pub event_id: i64,
    pub demo_sha256: String,
    pub throw_timeline_ms: i64,
    pub lineup_hold_ms: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditMediaBindings {
    pub pov: Option<String>,
    pub third: Option<String>,
    pub projectile: Option<String>,
    pub radar_pip: Option<String>,
    pub pov_wav: Option<String>,
    pub projectile_wav: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TitleMetadata {
    pub callout: Option<String>,
    pub player: Option<String>,
    pub team: Option<String>,
    pub throw_label: Option<String>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilmStrikeLocatorConfig {
    pub editor_path: Option<String>,
    pub cli_path: Option<String>,
    pub apps_dir: Option<String>,
    pub manifest_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenRequest {
    pub database_path: Option<String>,
    pub capture_job_id: Option<i64>,
    pub match_id: i64,
    pub event_id: i64,
    pub lineup_hold_ms: i64,
    pub hold_tick: Option<i64>,
    pub observed_start_ticks: Option<BTreeMap<String, i64>>,
    pub media_bindings: Option<EditMediaBindings>,
    pub lower_third_template: Option<String>,
    pub short_title_template: Option<String>,
    pub title: Option<TitleMetadata>,
    pub build_short: Option<bool>,
    pub run_export: Option<bool>,
    pub open_editor: Option<bool>,
    pub output_parent_dir: Option<String>,
    pub locator: Option<FilmStrikeLocatorConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembledProject {
    pub assembly_dir: String,
    pub project_path: String,
    pub audit_scripts: Vec<String>,
    pub throw_sequence_name: String,
    pub throw_sequence_item_id: i64,
    pub short_sequence_name: Option<String>,
    pub guide_mp4: Option<String>,
    pub short_mp4: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssembleAndOpenResult {
    pub assembled: AssembledProject,
    pub editor_path: String,
    pub editor_sha256: String,
    pub cli_path: String,
    pub cli_sha256: String,
    pub launched_pid: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFilmStrikeResult {
    pub project_path: String,
    pub editor_path: String,
    pub editor_sha256: String,
    pub launched_pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReceipt {
    pub path: String,
    pub match_id: i64,
    pub map_name: String,
    pub player_count: i32,
    pub round_count: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportJobState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportJob {
    pub id: i64,
    pub demo_path: String,
    pub state: ImportJobState,
    pub recovered: bool,
    pub receipt: Option<ImportReceipt>,
    pub error: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeApplicationResponse {
    pub match_checksums: Vec<String>,
    pub maps: Vec<CsdmMap>,
    pub cameras: Vec<Value>,
    pub tags: Vec<CsdmTag>,
    pub settings: Value,
    pub faceit_accounts: Vec<Value>,
    pub five_e_play_accounts: Vec<Value>,
    pub renown_accounts: Vec<Value>,
    pub ignored_steam_accounts: Vec<Value>,
    pub analyses: Vec<Value>,
    pub downloads: Vec<Value>,
    pub videos: Vec<Value>,
    pub is_video_queue_paused: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMap {
    pub id: String,
    pub name: String,
    pub game: String,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: i32,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchMatchesTablePayload {
    pub demo_sources: Option<Vec<String>>,
    pub games: Option<Vec<String>>,
    pub game_modes: Option<Vec<String>>,
    pub demo_types: Option<Vec<String>>,
    pub ranking: Option<String>,
    pub tag_ids: Option<Vec<String>>,
    pub max_rounds: Option<Vec<i32>>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub steam_id: Option<String>,
    pub team_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchTable {
    pub checksum: String,
    pub game: String,
    pub assist_count: i32,
    pub demo_file_path: String,
    pub kill_count: i32,
    pub death_count: i32,
    pub collateral_kill_count: i32,
    pub name: String,
    pub map_name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub demo_type: String,
    pub client_name: String,
    pub duration: f64,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub server_name: String,
    pub analyze_date: String,
    pub game_mode: String,
    pub is_ranked: bool,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub date: String,
    pub banned_player_count: i32,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub five_kill_count: i32,
    pub four_kill_count: i32,
    pub three_kill_count: i32,
    pub hltv_rating2: f64,
    pub players: Vec<CsdmMatchTablePlayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeBuySummary {
    pub round_number: i32,
    pub steam_id: String,
    pub player_name: String,
    pub utility_type: String,
    pub bought_count: i32,
    pub thrown_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeam {
    pub id: String,
    pub match_checksum: String,
    pub current_side: i32,
    pub name: String,
    pub letter: String,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetch2dViewerDataPayload {
    pub checksum: String,
    pub round_number: i32,
    pub demo_file_path: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchHeatmapFilter {
    pub checksum: Option<String>,
    pub event: Option<String>,
    pub rounds: Option<Vec<i32>>,
    pub sides: Option<Vec<i32>>,
    pub steam_ids: Option<Vec<String>>,
    pub team_names: Option<Vec<String>>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatmapPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub type Vec3 = Coordinates;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerHeatmapFilter {
    pub steam_id: Option<String>,
    pub event: Option<String>,
    pub map_name: Option<String>,
    pub sides: Option<Vec<i32>>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamHeatmapFilter {
    pub team_name: Option<String>,
    pub event: Option<String>,
    pub map_name: Option<String>,
    pub sides: Option<Vec<i32>>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeThrow {
    pub id: String,
    pub tick: i64,
    pub round_number: i32,
    pub projectile_id: String,
    pub grenade_name: String,
    pub positions: Vec<Coordinates>,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: i32,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersTableFilter {
    pub bans: Option<Vec<String>>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsTableFilter {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UtilityType {
    Smoke,
    Flash,
    He,
    Molotov,
    Incendiary,
    Decoy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ParserCapabilities {
    ReferenceRawFacts,
    GrenadeOnlyV1,
    NativeCombatFlashV1,
    NativeCombatFullV2,
    NativeFullV3,
    CsDemoAnalyzerV1,
    TestSyntheticCombatV1,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventFilter {
    pub match_ids: Option<Vec<i64>>,
    pub maps: Option<Vec<String>>,
    pub utility_types: Option<Vec<UtilityType>>,
    pub thrower_steamids: Option<Vec<String>>,
    pub player_steam_ids: Option<Vec<String>>,
    pub player_names: Option<Vec<String>>,
    pub teams: Option<Vec<String>>,
    pub sides: Option<Vec<String>>,
    pub rounds: Option<Vec<i32>>,
    pub tag_ids: Option<Vec<i64>>,
    pub favorites_only: Option<bool>,
    pub collection_id: Option<i64>,
    pub search: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityEventSummary {
    pub id: i64,
    pub match_id: i64,
    pub parser_capability: ParserCapabilities,
    pub map_name: String,
    pub round_number: i32,
    pub utility_type: UtilityType,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_team: String,
    pub throw_tick: i64,
    pub throw_time: f64,
    pub throw_pos: Vec3,
    pub detonate_pos: Option<Vec3>,
    pub blind_enemy_duration: Option<f64>,
    pub damage_enemy: Option<i32>,
    pub kills: Option<i32>,
    pub effect_attribution_status: String,
    pub favorite: bool,
    pub round_winner: Option<String>,
    pub has_trajectory: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NearbyPlayer {
    pub steamid: String,
    pub name: String,
    pub team: String,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub event_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedCaptureJobReceipt {
    pub job_id: i64,
    pub job_ids: Vec<i64>,
    pub event_ids: Vec<i64>,
    pub requested_event_ids: Vec<i64>,
    pub status: String,
    pub output_dir: String,
    pub writable_library: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderSettings {
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub lead_in: f64,
    pub lead_out: f64,
    pub renderer: String,
    pub group_utility_sets: bool,
    pub utility_set_window: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityCaptureJob {
    pub id: i64,
    pub status: String,
    pub progress: f64,
    pub event_ids: Vec<i64>,
    pub output_dir: String,
    pub error: Option<String>,
    pub created_at: String,
    pub legacy_render_job_id: Option<i64>,
    pub settings: Option<RenderSettings>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFile {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub modified_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureTools {
    pub cs2_exe: String,
    pub hlae_exe: String,
    pub ffmpeg_exe: String,
    pub ffprobe_exe: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tier", rename_all = "snake_case")]
pub enum RuntimeTierSelection {
    CurrentLive,
    HistoricalArchival { cs2_patch_version: Option<String> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PreflightState {
    Ready,
    Advisory,
    Blocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DemoCompatibilityTier {
    D1Direct,
    D1RequiresSupervisedTest,
    D2RequiresUpgrade,
    D3PinnedHistoricalRuntime,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowsServiceState {
    NotInstalled,
    Stopped,
    Running,
    OtherActive(u32),
    Unknown(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPreflightStatus {
    pub service_state: WindowsServiceState,
    pub driver_state: WindowsServiceState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightStatus {
    pub state: PreflightState,
    pub tools: CaptureTools,
    pub target_cs2_patch: String,
    pub target_hlae_version: String,
    pub event_id: Option<i64>,
    pub demo_sha256: Option<String>,
    pub cs2_patch_version: Option<String>,
    pub hlae_version: Option<String>,
    pub ffmpeg_version: Option<String>,
    pub ffmpeg_ini_target: Option<String>,
    pub demo_network_protocol: Option<i32>,
    pub demo_patch_hint: Option<String>,
    pub demo_compatibility_tier: Option<DemoCompatibilityTier>,
    pub demo_requires_supervised_test: bool,
    pub faceit_status: FaceitPreflightStatus,
    pub local_runtime_provenance: Option<String>,
    pub documented_pair_reference: Option<String>,
    pub offline_hlae_requires_insecure_launch_flag: bool,
    pub tool_paths_present: bool,
    pub no_conflicting_game_or_hlae_process: bool,
    pub warnings: Vec<String>,
    pub issues: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifiedBinary {
    pub path: String,
    pub sha256: String,
    pub manifest_path: String,
    pub manifest_commit: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocatedFilmStrike {
    pub editor: VerifiedBinary,
    pub cli: VerifiedBinary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CrosshairMode {
    ScreenStream,
    CleanBeforeUi,
    Overlay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThirdPersonPreset {
    BehindRight,
    BehindLeft,
    Front3q,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueJobStatus {
    Queued,
    Running,
    Paused,
    PartiallyCompleted,
    Completed,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueItemStatus {
    Pending,
    InProgress,
    Captured,
    QcPassed,
    Failed,
    Canceled,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadarRenderReport {
    pub output_path: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_frames: u32,
    pub hold_start_frame: u32,
    pub hold_end_frame: u32,
    pub release_frame: u32,
    pub detonate_frame: u32,
    pub used_radar_image: bool,
    pub used_lower_radar: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureJobRecord {
    pub id: i64,
    pub match_id: i64,
    pub demo_path: String,
    pub demo_sha256: String,
    pub thrower_steamid64: String,
    pub thrower_name: String,
    pub observer_slot_candidate: i32,
    pub runtime_tier: String,
    pub cs2_patch_target: Option<String>,
    pub hlae_version_target: Option<String>,
    pub crosshair_mode: CrosshairMode,
    pub third_person_preset: ThirdPersonPreset,
    pub job_root: String,
    pub status: QueueJobStatus,
    pub launch_count: i32,
    pub attempt_count: i32,
    pub keep_raw_on_crash: bool,
    pub timeout_seconds: i64,
    pub console_log_limit_bytes: i64,
    pub last_error: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub total_items: i32,
    pub finished_items: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchRecoveryReport {
    pub job_id: i64,
    pub status: QueueJobStatus,
    pub recovered_items: i32,
    pub preserved_partial_items: i32,
    pub remaining_pending_items: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlledFolderAccessMode {
    Disabled,
    Enabled,
    AuditMode,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CfaRiskLevel {
    Clear,
    Advisory,
    LikelyBlocked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaPathCheck {
    pub path: String,
    pub in_protected_folder: bool,
    pub matched_protected_folder: Option<String>,
    pub risk_level: CfaRiskLevel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaBlockedEvent {
    pub event_id: Option<i64>,
    pub process_name: Option<String>,
    pub target_path: Option<String>,
    pub raw_excerpt: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CfaDiagnosticReport {
    pub read_only_check: bool,
    pub mode: ControlledFolderAccessMode,
    pub raw_mode_value: Option<String>,
    pub protected_folders: Vec<String>,
    pub allowed_applications: Option<Vec<String>>,
    pub access_denied_reading_exclusions: bool,
    pub target_checks: Vec<CfaPathCheck>,
    pub blocked_events: Vec<CfaBlockedEvent>,
    pub suspected_cfa_interference: bool,
    pub summary: String,
    pub remediation_steps: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FallbackProviderCapabilities {
    pub provider_name: String,
    pub uses_hlae_injection: bool,
    pub single_pov_only: bool,
    pub player_pov: bool,
    pub third_person_camera: bool,
    pub projectile_camera: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub path: String,
    pub exists: bool,
    pub writable: bool,
    pub size_bytes: u64,
    pub journal_mode: String,
    pub match_count: i64,
    pub utility_event_count: i64,
    pub capture_job_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDcnCatalogFile {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedHeatmapPng {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PreflightGateReport {
    pub maps_count: i32,
    pub de_cbble_supported: bool,
    pub matches_count: i32,
    pub utility_events_count: i32,
    pub videos_count: i32,
    pub radar_points_checked: i32,
    pub blocked_brand_terms_found: i32,
    pub local_path_leaks_found: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportedMatchSummary {
    pub match_id: i64,
    pub map_id: String,
    pub canonical_file_name: String,
    pub match_slug: String,
    pub series_slug: String,
    pub player_count: i32,
    pub resolved_event_count: i32,
    pub nearest_fallback_count: i32,
    pub capture_manifest_path: String,
    pub callout_audit_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DcnHandoffReceipt {
    pub schema: String,
    pub version: i32,
    pub snapshot_db_path: String,
    pub publishing_catalog_path: String,
    pub public_catalog_path: String,
    pub path_b_baseline_used: bool,
    pub baseline_matches_preserved: i32,
    pub baseline_events_preserved: i32,
    pub baseline_videos_preserved: i32,
    pub appended_matches: i32,
    pub appended_events: i32,
    pub appended_videos: i32,
    pub matches: Vec<ExportedMatchSummary>,
    pub longform_project_paths: Vec<String>,
    pub gates: PreflightGateReport,
}
