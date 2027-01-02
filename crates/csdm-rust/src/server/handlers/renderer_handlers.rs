// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-handlers-mapping.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::error::{HandlerError, HandlerResult};
use super::renderer_app_and_accounts::{
    abort_current_task_handler, add_5eplay_account_handler, add_faceit_account_handler,
    add_ignored_steam_account_handler, add_renown_account_handler, delete_5eplay_account_handler,
    delete_faceit_account_handler, delete_ignored_steam_account_handler,
    delete_renown_account_handler, fetch_ban_stats_handler, fetch_last_5eplay_matches_handler,
    fetch_last_faceit_matches_handler, fetch_last_renown_matches_handler,
    initialize_application_handler, navigate_to_demo_or_match_handler,
    update_current_5eplay_account_handler, update_current_faceit_account_handler,
    update_current_renown_account_handler, update_steam_account_name_handler,
    write_base64_file_handler, UpdateSteamAccountNamePayload, WriteBase64FilePayload,
};
use super::renderer_cameras_and_maps::{
    add_camera_handler, add_map_handler, delete_camera_handler, delete_map_handler,
    reset_maps_handler, update_camera_handler, update_map_handler, CameraPayload, MapPayload,
    UpdateCameraPayload,
};
use super::renderer_counter_strike::{
    capture_player_view_handler, is_counter_strike_running_handler,
    is_cs2_connected_to_server_handler, start_counter_strike_handler, watch_demo_handler,
    watch_player_as_suspect_handler, watch_player_highlights_handler,
    watch_player_lowlights_handler, watch_player_rounds_handler, StartCounterStrikePayload,
    WatchDemoPayload, WatchPlayerAsSuspectPayload, WatchPlayerHighlightsPayload,
    WatchPlayerLowlightsPayload, WatchPlayerRoundsPayload,
};
use super::renderer_database_and_migrations::{
    connect_database_handler, delete_embedded_database_data_handler,
    disconnect_database_connection_handler, fetch_migrations_handler,
    fetch_postgresql_version_handler, get_database_size_handler, import_data_from_v2_backup_handler,
    optimize_database_handler, reset_database_handler, OptimizeDatabasePayload,
};
use super::renderer_demos_and_downloads::{
    abort_download_handler, abort_downloads_handler, add_demos_to_analyses_handler,
    add_download_from_share_code_handler, add_download_handler, add_downloads_handler,
    delete_demos_handler, export_demo_players_voice_handler, fetch_demos_table_handler,
    fetch_last_valve_matches_handler, load_demo_handler, remove_demos_from_analyses_handler,
    rename_demo_handler, update_demos_source_handler, update_demos_type_handler,
    ExportDemoPlayersVoicePayload, RenameDemoPayload, UpdateDemosSourcePayload,
    UpdateDemosTypePayload,
};
use super::renderer_matches_and_rounds::{
    delete_matches_handler, export_match_chat_messages_handler,
    export_matches_chat_messages_handler, export_matches_to_json_handler,
    export_matches_to_xlsx_handler, fetch_2d_viewer_data_handler, fetch_map_bomb_damage_handler,
    fetch_match_by_checksum_handler, fetch_match_duels_matrix_rows_handler,
    fetch_match_flashbang_matrix_rows_handler, fetch_match_grenades_throw_handler,
    fetch_match_heatmap_points_handler, fetch_matches_table_handler,
    generate_match_positions_handler, update_comment_handler, update_match_demo_location_handler,
    update_matches_team_names_handler, update_matches_type_handler, update_round_comment_handler,
    ExportChatMessagesPayload, ExportMatchesChatMessagesPayload, ExportMatchesToJsonPayload,
    ExportMatchesToXlsxPayload, Fetch2dViewerDataPayload, FetchMapBombDamagePayload,
    FetchMatchesTablePayload, GenerateMatchPositionsPayload, UpdateCommentPayload,
    UpdateMatchDemoLocationPayload, UpdateMatchesTeamNamesPayload, UpdateMatchesTypePayload,
    UpdateRoundCommentPayload,
};
use super::renderer_players_teams_search_tags::{
    delete_tag_handler, export_players_to_xlsx_handler, fetch_player_handler,
    fetch_player_heatmap_points_handler, fetch_player_sprays_handler, fetch_players_handler,
    fetch_team_handler, fetch_team_heatmap_points_handler, fetch_teams_table_handler,
    insert_tag_handler, search_handler, search_map_names_handler, search_players_handler,
    update_checksums_tags_handler, update_player_comment_handler, update_players_tags_handler,
    update_round_tags_handler, update_tag_handler, ExportPlayersToXlsxPayload, FetchPlayerPayload,
    SearchPayload, UpdateChecksumsTagsPayload, UpdatePlayerCommentPayload,
    UpdatePlayersTagsPayload, UpdateRoundTagsPayload,
};
use super::renderer_settings_and_video::{
    add_video_to_queue_handler, disable_ffmpeg_custom_location_handler,
    disable_hlae_custom_location_handler, enable_ffmpeg_custom_location_handler,
    enable_hlae_custom_location_handler, initialize_video_handler, install_ffmpeg_handler,
    install_hlae_handler, install_virtual_dub_handler, pause_video_queue_handler,
    remove_videos_from_queue_handler, reset_tables_state_handler, resume_video_queue_handler,
    update_ffmpeg_handler, update_hlae_handler, watch_video_sequences_handler,
    InitializeVideoPayload,
};
use super::runtime::HandlerRuntime;
use super::types::{
    AddVideoPayload, DatabaseSettings, Demo, DemosTableFilter, Download, Game,
    ImportV2BackupOptions, InsertTagPayload, Map, MapNamesFilter, MatchHeatmapFilter,
    PlayerHeatmapFilter, PlayersFilter, PlayersTableFilter, Tag, TeamFilters, TeamHeatmapFilter,
    TeamsTableFilter, WatchVideoSequencesPayload,
};

/// All 113 message names sent from the Electron renderer process to the WebSocket server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RendererClientMessageName {
    #[serde(rename = "init-application")]
    InitializeApplication,
    #[serde(rename = "is-cs2-connected-to-server")]
    IsCs2ConnectedToServer,
    #[serde(rename = "abort-current-task")]
    AbortCurrentTask,
    #[serde(rename = "get-database-size")]
    GetDatabaseSize,
    #[serde(rename = "reset-database")]
    ResetDatabase,
    #[serde(rename = "delete-embedded-database-data")]
    DeleteEmbeddedDatabaseData,
    #[serde(rename = "optimize-database")]
    OptimizeDatabase,
    #[serde(rename = "fetch-matches-table")]
    FetchMatchesTable,
    #[serde(rename = "fetch-match-by-checksum")]
    FetchMatchByChecksum,
    #[serde(rename = "fetch-match-grenades-throw")]
    FetchMatchGrenadesThrow,
    #[serde(rename = "fetch-match-flashbang-matrix-rows")]
    FetchMatchFlashbangMatrixRows,
    #[serde(rename = "fetch-match-duels-matrix-rows")]
    FetchMatchDuelsMatrixRows,
    #[serde(rename = "fetch-match-heatmap-points")]
    FetchMatchHeatmapPoints,
    #[serde(rename = "fetch-2d-viewer-data")]
    Fetch2DViewerData,
    #[serde(rename = "fetch-map-bomb-damage")]
    FetchMapBombDamage,
    #[serde(rename = "update-match-comment")]
    UpdateComment,
    #[serde(rename = "update-player-comment")]
    UpdatePlayerComment,
    #[serde(rename = "update-round-comment")]
    UpdateRoundComment,
    #[serde(rename = "update-match-demo-location")]
    UpdateMatchDemoLocation,
    #[serde(rename = "initialize-video")]
    InitializeVideo,
    #[serde(rename = "export-match-chat-messages")]
    ExportMatchChatMessages,
    #[serde(rename = "export-matches-chat-messages")]
    ExportMatchesChatMessages,
    #[serde(rename = "fetch-demos-table")]
    FetchDemosTable,
    #[serde(rename = "load-demo-by-path")]
    LoadDemoByPath,
    #[serde(rename = "navigate-to-demo-or-match")]
    NavigateToDemoOrMatch,
    #[serde(rename = "fetch-players-table")]
    FetchPlayersTable,
    #[serde(rename = "fetch-player-stats")]
    FetchPlayerStats,
    #[serde(rename = "fetch-teams-table")]
    FetchTeamsTable,
    #[serde(rename = "fetch-team")]
    FetchTeam,
    #[serde(rename = "fetch-team-heatmap-points")]
    FetchTeamHeatmapPoints,
    #[serde(rename = "fetch-player-heatmap-points")]
    FetchPlayerHeatmapPoints,
    #[serde(rename = "fetch-player-sprays")]
    FetchPlayerSprays,
    #[serde(rename = "add-demos-to-analyses")]
    AddDemosToAnalyses,
    #[serde(rename = "remove-demos-from-analyses")]
    RemoveDemosFromAnalyses,
    #[serde(rename = "generate-match-positions")]
    GenerateMatchPositions,
    #[serde(rename = "rename-demo")]
    RenameDemo,
    #[serde(rename = "delete-matches")]
    DeleteMatches,
    #[serde(rename = "fetch-ban-stats")]
    FetchBanStats,
    #[serde(rename = "add-ignored-steam-account")]
    AddIgnoredSteamAccount,
    #[serde(rename = "delete-ignored-steam-account")]
    DeleteIgnoredSteamAccount,
    #[serde(rename = "fetch-last-valve-matches")]
    FetchLastValveMatches,
    #[serde(rename = "add-download")]
    AddDownload,
    #[serde(rename = "add-downloads")]
    AddDownloads,
    #[serde(rename = "abort-download")]
    AbortDownload,
    #[serde(rename = "abort-downloads")]
    AbortDownloads,
    #[serde(rename = "add-download-from-share-code")]
    AddDownloadFromShareCode,
    #[serde(rename = "delete-demos")]
    DeleteDemos,
    #[serde(rename = "update-demos-source")]
    UpdateDemosSource,
    #[serde(rename = "update-demos-type")]
    UpdateDemosType,
    #[serde(rename = "export-demo-players-voice")]
    ExportDemoPlayersVoice,
    #[serde(rename = "update-matches-type")]
    UpdateMatchesType,
    #[serde(rename = "update-matches-team-names")]
    UpdateMatchesTeamNames,
    #[serde(rename = "update-steam-account-name")]
    UpdateSteamAccountName,
    #[serde(rename = "export-matches-to-xslx")]
    ExportMatchesToXlsx,
    #[serde(rename = "export-matches-to-json")]
    ExportMatchesToJson,
    #[serde(rename = "export-players-to-xslx")]
    ExportPlayersToXlsx,
    #[serde(rename = "add-map")]
    AddMap,
    #[serde(rename = "update-map")]
    UpdateMap,
    #[serde(rename = "delete-map")]
    DeleteMap,
    #[serde(rename = "reset-maps")]
    ResetMaps,
    #[serde(rename = "add-camera")]
    AddCamera,
    #[serde(rename = "update-camera")]
    UpdateCamera,
    #[serde(rename = "delete-camera")]
    DeleteCamera,
    #[serde(rename = "watch-demo")]
    WatchDemo,
    #[serde(rename = "start-counter-strike")]
    StartCounterStrike,
    #[serde(rename = "watch-player-rounds")]
    WatchPlayerRounds,
    #[serde(rename = "watch-player-highlights")]
    WatchPlayerHighlights,
    #[serde(rename = "watch-player-lowlights")]
    WatchPlayerLowlights,
    #[serde(rename = "watch-player-as-suspect")]
    WatchPlayerAsSuspect,
    #[serde(rename = "disconnect-database")]
    DisconnectDatabase,
    #[serde(rename = "connect-database")]
    ConnectDatabase,
    #[serde(rename = "add-video-to-queue")]
    AddVideoToQueue,
    #[serde(rename = "resume-video-queue")]
    ResumeVideoQueue,
    #[serde(rename = "pause-video-queue")]
    PauseVideoQueue,
    #[serde(rename = "watch-video-sequences")]
    WatchVideoSequences,
    #[serde(rename = "install-hlae")]
    InstallHlae,
    #[serde(rename = "update-hlae")]
    UpdateHlae,
    #[serde(rename = "enable-hlae-custom-location")]
    EnableHlaeCustomLocation,
    #[serde(rename = "disable-hlae-custom-location")]
    DisableHlaeCustomLocation,
    #[serde(rename = "install-virtual-dub")]
    InstallVirtualDub,
    #[serde(rename = "install-ffmpeg")]
    InstallFfmpeg,
    #[serde(rename = "update-ffmpeg")]
    UpdateFfmpeg,
    #[serde(rename = "enable-ffmpeg-custom-location")]
    EnableFfmpegCustomLocation,
    #[serde(rename = "disable-ffmpeg-custom-location")]
    DisableFfmpegCustomLocation,
    #[serde(rename = "remove-videos-from-queue")]
    RemoveVideosFromQueue,
    #[serde(rename = "write-base64-file")]
    WriteBase64File,
    #[serde(rename = "insert-tag")]
    InsertTag,
    #[serde(rename = "update-tag")]
    UpdateTag,
    #[serde(rename = "delete-tag")]
    DeleteTag,
    #[serde(rename = "update-checksums-tags")]
    UpdateChecksumTags,
    #[serde(rename = "update-players-tags")]
    UpdatePlayersTags,
    #[serde(rename = "update-round-tags")]
    UpdateRoundTags,
    #[serde(rename = "is-cs-running")]
    IsCsRunning,
    #[serde(rename = "reset-tables-state")]
    ResetTablesState,
    #[serde(rename = "fetch-last-faceit-matches")]
    FetchLastFaceitMatches,
    #[serde(rename = "add-faceit-account")]
    AddFaceitAccount,
    #[serde(rename = "update-current-faceit-account")]
    UpdateCurrentFaceitAccount,
    #[serde(rename = "delete-faceit-account")]
    DeleteFaceitAccount,
    #[serde(rename = "fetch-last-5eplay-matches")]
    FetchLast5EPlayMatches,
    #[serde(rename = "add-5eplay-account")]
    Add5EPlayAccount,
    #[serde(rename = "delete-5eplay-account")]
    Delete5EPlayAccount,
    #[serde(rename = "update-current-5eplay-account")]
    UpdateCurrent5EPlayAccount,
    #[serde(rename = "fetch-last-renown-matches")]
    FetchLastRenownMatches,
    #[serde(rename = "add-renown-account")]
    AddRenownAccount,
    #[serde(rename = "delete-renown-account")]
    DeleteRenownAccount,
    #[serde(rename = "update-current-renown-account")]
    UpdateCurrentRenownAccount,
    #[serde(rename = "search-event")]
    SearchEvent,
    #[serde(rename = "search-players")]
    SearchPlayers,
    #[serde(rename = "search-maps")]
    SearchMaps,
    #[serde(rename = "fetch-last-migrations")]
    FetchLastMigrations,
    #[serde(rename = "fetch-postgresql-version")]
    FetchPostgreSqlVersion,
    #[serde(rename = "import-data-from-v2-backup")]
    ImportDataFromV2Backup,
    #[serde(rename = "capture-player-view")]
    CapturePlayerView,
}

impl RendererClientMessageName {
    pub const ALL: &'static [RendererClientMessageName] = &[
        Self::InitializeApplication,
        Self::IsCs2ConnectedToServer,
        Self::AbortCurrentTask,
        Self::GetDatabaseSize,
        Self::ResetDatabase,
        Self::DeleteEmbeddedDatabaseData,
        Self::OptimizeDatabase,
        Self::FetchMatchesTable,
        Self::FetchMatchByChecksum,
        Self::FetchMatchGrenadesThrow,
        Self::FetchMatchFlashbangMatrixRows,
        Self::FetchMatchDuelsMatrixRows,
        Self::FetchMatchHeatmapPoints,
        Self::Fetch2DViewerData,
        Self::FetchMapBombDamage,
        Self::UpdateComment,
        Self::UpdatePlayerComment,
        Self::UpdateRoundComment,
        Self::UpdateMatchDemoLocation,
        Self::InitializeVideo,
        Self::ExportMatchChatMessages,
        Self::ExportMatchesChatMessages,
        Self::FetchDemosTable,
        Self::LoadDemoByPath,
        Self::NavigateToDemoOrMatch,
        Self::FetchPlayersTable,
        Self::FetchPlayerStats,
        Self::FetchTeamsTable,
        Self::FetchTeam,
        Self::FetchTeamHeatmapPoints,
        Self::FetchPlayerHeatmapPoints,
        Self::FetchPlayerSprays,
        Self::AddDemosToAnalyses,
        Self::RemoveDemosFromAnalyses,
        Self::GenerateMatchPositions,
        Self::RenameDemo,
        Self::DeleteMatches,
        Self::FetchBanStats,
        Self::AddIgnoredSteamAccount,
        Self::DeleteIgnoredSteamAccount,
        Self::FetchLastValveMatches,
        Self::AddDownload,
        Self::AddDownloads,
        Self::AbortDownload,
        Self::AbortDownloads,
        Self::AddDownloadFromShareCode,
        Self::DeleteDemos,
        Self::UpdateDemosSource,
        Self::UpdateDemosType,
        Self::ExportDemoPlayersVoice,
        Self::UpdateMatchesType,
        Self::UpdateMatchesTeamNames,
        Self::UpdateSteamAccountName,
        Self::ExportMatchesToXlsx,
        Self::ExportMatchesToJson,
        Self::ExportPlayersToXlsx,
        Self::AddMap,
        Self::UpdateMap,
        Self::DeleteMap,
        Self::ResetMaps,
        Self::AddCamera,
        Self::UpdateCamera,
        Self::DeleteCamera,
        Self::WatchDemo,
        Self::StartCounterStrike,
        Self::WatchPlayerRounds,
        Self::WatchPlayerHighlights,
        Self::WatchPlayerLowlights,
        Self::WatchPlayerAsSuspect,
        Self::DisconnectDatabase,
        Self::ConnectDatabase,
        Self::AddVideoToQueue,
        Self::ResumeVideoQueue,
        Self::PauseVideoQueue,
        Self::WatchVideoSequences,
        Self::InstallHlae,
        Self::UpdateHlae,
        Self::EnableHlaeCustomLocation,
        Self::DisableHlaeCustomLocation,
        Self::InstallVirtualDub,
        Self::InstallFfmpeg,
        Self::UpdateFfmpeg,
        Self::EnableFfmpegCustomLocation,
        Self::DisableFfmpegCustomLocation,
        Self::RemoveVideosFromQueue,
        Self::WriteBase64File,
        Self::InsertTag,
        Self::UpdateTag,
        Self::DeleteTag,
        Self::UpdateChecksumTags,
        Self::UpdatePlayersTags,
        Self::UpdateRoundTags,
        Self::IsCsRunning,
        Self::ResetTablesState,
        Self::FetchLastFaceitMatches,
        Self::AddFaceitAccount,
        Self::UpdateCurrentFaceitAccount,
        Self::DeleteFaceitAccount,
        Self::FetchLast5EPlayMatches,
        Self::Add5EPlayAccount,
        Self::Delete5EPlayAccount,
        Self::UpdateCurrent5EPlayAccount,
        Self::FetchLastRenownMatches,
        Self::AddRenownAccount,
        Self::DeleteRenownAccount,
        Self::UpdateCurrentRenownAccount,
        Self::SearchEvent,
        Self::SearchPlayers,
        Self::SearchMaps,
        Self::FetchLastMigrations,
        Self::FetchPostgreSqlVersion,
        Self::ImportDataFromV2Backup,
        Self::CapturePlayerView,
    ];

    pub fn from_wire_name(name: &str) -> Option<Self> {
        serde_json::from_value(Value::String(name.to_string())).ok()
    }

    pub fn as_wire_name(self) -> &'static str {
        match self {
            Self::InitializeApplication => "init-application",
            Self::IsCs2ConnectedToServer => "is-cs2-connected-to-server",
            Self::AbortCurrentTask => "abort-current-task",
            Self::GetDatabaseSize => "get-database-size",
            Self::ResetDatabase => "reset-database",
            Self::DeleteEmbeddedDatabaseData => "delete-embedded-database-data",
            Self::OptimizeDatabase => "optimize-database",
            Self::FetchMatchesTable => "fetch-matches-table",
            Self::FetchMatchByChecksum => "fetch-match-by-checksum",
            Self::FetchMatchGrenadesThrow => "fetch-match-grenades-throw",
            Self::FetchMatchFlashbangMatrixRows => "fetch-match-flashbang-matrix-rows",
            Self::FetchMatchDuelsMatrixRows => "fetch-match-duels-matrix-rows",
            Self::FetchMatchHeatmapPoints => "fetch-match-heatmap-points",
            Self::Fetch2DViewerData => "fetch-2d-viewer-data",
            Self::FetchMapBombDamage => "fetch-map-bomb-damage",
            Self::UpdateComment => "update-match-comment",
            Self::UpdatePlayerComment => "update-player-comment",
            Self::UpdateRoundComment => "update-round-comment",
            Self::UpdateMatchDemoLocation => "update-match-demo-location",
            Self::InitializeVideo => "initialize-video",
            Self::ExportMatchChatMessages => "export-match-chat-messages",
            Self::ExportMatchesChatMessages => "export-matches-chat-messages",
            Self::FetchDemosTable => "fetch-demos-table",
            Self::LoadDemoByPath => "load-demo-by-path",
            Self::NavigateToDemoOrMatch => "navigate-to-demo-or-match",
            Self::FetchPlayersTable => "fetch-players-table",
            Self::FetchPlayerStats => "fetch-player-stats",
            Self::FetchTeamsTable => "fetch-teams-table",
            Self::FetchTeam => "fetch-team",
            Self::FetchTeamHeatmapPoints => "fetch-team-heatmap-points",
            Self::FetchPlayerHeatmapPoints => "fetch-player-heatmap-points",
            Self::FetchPlayerSprays => "fetch-player-sprays",
            Self::AddDemosToAnalyses => "add-demos-to-analyses",
            Self::RemoveDemosFromAnalyses => "remove-demos-from-analyses",
            Self::GenerateMatchPositions => "generate-match-positions",
            Self::RenameDemo => "rename-demo",
            Self::DeleteMatches => "delete-matches",
            Self::FetchBanStats => "fetch-ban-stats",
            Self::AddIgnoredSteamAccount => "add-ignored-steam-account",
            Self::DeleteIgnoredSteamAccount => "delete-ignored-steam-account",
            Self::FetchLastValveMatches => "fetch-last-valve-matches",
            Self::AddDownload => "add-download",
            Self::AddDownloads => "add-downloads",
            Self::AbortDownload => "abort-download",
            Self::AbortDownloads => "abort-downloads",
            Self::AddDownloadFromShareCode => "add-download-from-share-code",
            Self::DeleteDemos => "delete-demos",
            Self::UpdateDemosSource => "update-demos-source",
            Self::UpdateDemosType => "update-demos-type",
            Self::ExportDemoPlayersVoice => "export-demo-players-voice",
            Self::UpdateMatchesType => "update-matches-type",
            Self::UpdateMatchesTeamNames => "update-matches-team-names",
            Self::UpdateSteamAccountName => "update-steam-account-name",
            Self::ExportMatchesToXlsx => "export-matches-to-xslx",
            Self::ExportMatchesToJson => "export-matches-to-json",
            Self::ExportPlayersToXlsx => "export-players-to-xslx",
            Self::AddMap => "add-map",
            Self::UpdateMap => "update-map",
            Self::DeleteMap => "delete-map",
            Self::ResetMaps => "reset-maps",
            Self::AddCamera => "add-camera",
            Self::UpdateCamera => "update-camera",
            Self::DeleteCamera => "delete-camera",
            Self::WatchDemo => "watch-demo",
            Self::StartCounterStrike => "start-counter-strike",
            Self::WatchPlayerRounds => "watch-player-rounds",
            Self::WatchPlayerHighlights => "watch-player-highlights",
            Self::WatchPlayerLowlights => "watch-player-lowlights",
            Self::WatchPlayerAsSuspect => "watch-player-as-suspect",
            Self::DisconnectDatabase => "disconnect-database",
            Self::ConnectDatabase => "connect-database",
            Self::AddVideoToQueue => "add-video-to-queue",
            Self::ResumeVideoQueue => "resume-video-queue",
            Self::PauseVideoQueue => "pause-video-queue",
            Self::WatchVideoSequences => "watch-video-sequences",
            Self::InstallHlae => "install-hlae",
            Self::UpdateHlae => "update-hlae",
            Self::EnableHlaeCustomLocation => "enable-hlae-custom-location",
            Self::DisableHlaeCustomLocation => "disable-hlae-custom-location",
            Self::InstallVirtualDub => "install-virtual-dub",
            Self::InstallFfmpeg => "install-ffmpeg",
            Self::UpdateFfmpeg => "update-ffmpeg",
            Self::EnableFfmpegCustomLocation => "enable-ffmpeg-custom-location",
            Self::DisableFfmpegCustomLocation => "disable-ffmpeg-custom-location",
            Self::RemoveVideosFromQueue => "remove-videos-from-queue",
            Self::WriteBase64File => "write-base64-file",
            Self::InsertTag => "insert-tag",
            Self::UpdateTag => "update-tag",
            Self::DeleteTag => "delete-tag",
            Self::UpdateChecksumTags => "update-checksums-tags",
            Self::UpdatePlayersTags => "update-players-tags",
            Self::UpdateRoundTags => "update-round-tags",
            Self::IsCsRunning => "is-cs-running",
            Self::ResetTablesState => "reset-tables-state",
            Self::FetchLastFaceitMatches => "fetch-last-faceit-matches",
            Self::AddFaceitAccount => "add-faceit-account",
            Self::UpdateCurrentFaceitAccount => "update-current-faceit-account",
            Self::DeleteFaceitAccount => "delete-faceit-account",
            Self::FetchLast5EPlayMatches => "fetch-last-5eplay-matches",
            Self::Add5EPlayAccount => "add-5eplay-account",
            Self::Delete5EPlayAccount => "delete-5eplay-account",
            Self::UpdateCurrent5EPlayAccount => "update-current-5eplay-account",
            Self::FetchLastRenownMatches => "fetch-last-renown-matches",
            Self::AddRenownAccount => "add-renown-account",
            Self::DeleteRenownAccount => "delete-renown-account",
            Self::UpdateCurrentRenownAccount => "update-current-renown-account",
            Self::SearchEvent => "search-event",
            Self::SearchPlayers => "search-players",
            Self::SearchMaps => "search-maps",
            Self::FetchLastMigrations => "fetch-last-migrations",
            Self::FetchPostgreSqlVersion => "fetch-postgresql-version",
            Self::ImportDataFromV2Backup => "import-data-from-v2-backup",
            Self::CapturePlayerView => "capture-player-view",
        }
    }
}

fn parse_payload<T: for<'de> Deserialize<'de>>(
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<T> {
    serde_json::from_value(payload.unwrap_or(Value::Null)).map_err(|e| {
        HandlerError::InvalidPayload {
            message: name.to_string(),
            details: e.to_string(),
        }
    })
}

fn parse_optional_payload<T: for<'de> Deserialize<'de>>(
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<Option<T>> {
    match payload {
        None | Some(Value::Null) => Ok(None),
        Some(val) => serde_json::from_value(val).map(Some).map_err(|e| {
            HandlerError::InvalidPayload {
                message: name.to_string(),
                details: e.to_string(),
            }
        }),
    }
}

fn to_value<T: Serialize>(value: T) -> HandlerResult<Option<Value>> {
    serde_json::to_value(value)
        .map(Some)
        .map_err(|e| HandlerError::Message(e.to_string()))
}

fn opt_to_value<T: Serialize>(value: Option<T>) -> HandlerResult<Option<Value>> {
    match value {
        Some(v) => to_value(v),
        None => Ok(None),
    }
}

/// Dispatches any of the 113 Electron renderer messages according to `rendererHandlers`.
pub fn dispatch_renderer_message(
    runtime: &mut impl HandlerRuntime,
    name: &str,
    payload: Option<Value>,
) -> HandlerResult<Option<Value>> {
    let Some(msg) = RendererClientMessageName::from_wire_name(name) else {
        return Err(HandlerError::UnknownMessage(name.to_string()));
    };

    match msg {
        RendererClientMessageName::InitializeApplication => {
            to_value(initialize_application_handler(runtime)?)
        }
        RendererClientMessageName::IsCs2ConnectedToServer => {
            to_value(is_cs2_connected_to_server_handler(runtime)?)
        }
        RendererClientMessageName::AbortCurrentTask => {
            abort_current_task_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::GetDatabaseSize => {
            to_value(get_database_size_handler(runtime)?)
        }
        RendererClientMessageName::ResetDatabase => {
            reset_database_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::DeleteEmbeddedDatabaseData => {
            delete_embedded_database_data_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::OptimizeDatabase => {
            let req: OptimizeDatabasePayload = parse_payload(name, payload)?;
            optimize_database_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::FetchMatchesTable => {
            let req: FetchMatchesTablePayload = parse_payload(name, payload)?;
            to_value(fetch_matches_table_handler(runtime, req)?)
        }
        RendererClientMessageName::FetchMatchByChecksum => {
            let checksum: String = parse_payload(name, payload)?;
            to_value(fetch_match_by_checksum_handler(runtime, checksum)?)
        }
        RendererClientMessageName::FetchMatchHeatmapPoints => {
            let filter: MatchHeatmapFilter = parse_payload(name, payload)?;
            to_value(fetch_match_heatmap_points_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchTeamHeatmapPoints => {
            let filter: TeamHeatmapFilter = parse_payload(name, payload)?;
            to_value(fetch_team_heatmap_points_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchPlayerHeatmapPoints => {
            let filter: PlayerHeatmapFilter = parse_payload(name, payload)?;
            to_value(fetch_player_heatmap_points_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchPlayerSprays => {
            let req: FetchPlayerPayload = parse_payload(name, payload)?;
            to_value(fetch_player_sprays_handler(runtime, req)?)
        }
        RendererClientMessageName::Fetch2DViewerData => {
            let req: Fetch2dViewerDataPayload = parse_payload(name, payload)?;
            to_value(fetch_2d_viewer_data_handler(runtime, req)?)
        }
        RendererClientMessageName::FetchMapBombDamage => {
            let req: FetchMapBombDamagePayload = parse_payload(name, payload)?;
            to_value(fetch_map_bomb_damage_handler(runtime, req)?)
        }
        RendererClientMessageName::UpdateComment => {
            let req: UpdateCommentPayload = parse_payload(name, payload)?;
            update_comment_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdatePlayerComment => {
            let req: UpdatePlayerCommentPayload = parse_payload(name, payload)?;
            update_player_comment_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateRoundComment => {
            let req: UpdateRoundCommentPayload = parse_payload(name, payload)?;
            update_round_comment_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::InitializeVideo => {
            let req: InitializeVideoPayload = parse_payload(name, payload)?;
            to_value(initialize_video_handler(runtime, req)?)
        }
        RendererClientMessageName::FetchDemosTable => {
            let req: DemosTableFilter = parse_payload(name, payload)?;
            to_value(fetch_demos_table_handler(runtime, req)?)
        }
        RendererClientMessageName::LoadDemoByPath => {
            let demo_path: String = parse_payload(name, payload)?;
            to_value(load_demo_handler(runtime, demo_path)?)
        }
        RendererClientMessageName::NavigateToDemoOrMatch => {
            let demo_path: String = parse_payload(name, payload)?;
            navigate_to_demo_or_match_handler(runtime, demo_path)?;
            Ok(None)
        }
        RendererClientMessageName::FetchPlayersTable => {
            let filter: PlayersTableFilter = parse_payload(name, payload)?;
            to_value(fetch_players_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchTeamsTable => {
            let filter: TeamsTableFilter = parse_payload(name, payload)?;
            to_value(fetch_teams_table_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchTeam => {
            let filter: TeamFilters = parse_payload(name, payload)?;
            to_value(fetch_team_handler(runtime, filter)?)
        }
        RendererClientMessageName::AddDemosToAnalyses => {
            let demos: Vec<Demo> = parse_payload(name, payload)?;
            add_demos_to_analyses_handler(runtime, demos)?;
            Ok(None)
        }
        RendererClientMessageName::RemoveDemosFromAnalyses => {
            let checksums: Vec<String> = parse_payload(name, payload)?;
            remove_demos_from_analyses_handler(runtime, checksums)?;
            Ok(None)
        }
        RendererClientMessageName::GenerateMatchPositions => {
            let req: GenerateMatchPositionsPayload = parse_payload(name, payload)?;
            generate_match_positions_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::RenameDemo => {
            let req: RenameDemoPayload = parse_payload(name, payload)?;
            rename_demo_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::DeleteMatches => {
            let checksums: Vec<String> = parse_payload(name, payload)?;
            delete_matches_handler(runtime, checksums)?;
            Ok(None)
        }
        RendererClientMessageName::DeleteIgnoredSteamAccount => {
            let steam_id: String = parse_payload(name, payload)?;
            delete_ignored_steam_account_handler(runtime, steam_id)?;
            Ok(None)
        }
        RendererClientMessageName::FetchLastValveMatches => {
            fetch_last_valve_matches_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::AbortDownload => {
            let match_id: String = parse_payload(name, payload)?;
            abort_download_handler(runtime, match_id)?;
            Ok(None)
        }
        RendererClientMessageName::AbortDownloads => {
            abort_downloads_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::AddDownload => {
            let download: Download = parse_payload(name, payload)?;
            add_download_handler(runtime, download)?;
            Ok(None)
        }
        RendererClientMessageName::AddDownloads => {
            let downloads: Vec<Download> = parse_payload(name, payload)?;
            add_downloads_handler(runtime, downloads)?;
            Ok(None)
        }
        RendererClientMessageName::AddDownloadFromShareCode => {
            let share_code: String = parse_payload(name, payload)?;
            add_download_from_share_code_handler(runtime, share_code)?;
            Ok(None)
        }
        RendererClientMessageName::DeleteDemos => {
            let demos: Vec<Demo> = parse_payload(name, payload)?;
            to_value(delete_demos_handler(runtime, demos)?)
        }
        RendererClientMessageName::UpdateDemosType => {
            let req: UpdateDemosTypePayload = parse_payload(name, payload)?;
            update_demos_type_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateDemosSource => {
            let req: UpdateDemosSourcePayload = parse_payload(name, payload)?;
            update_demos_source_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::ExportDemoPlayersVoice => {
            let req: ExportDemoPlayersVoicePayload = parse_payload(name, payload)?;
            export_demo_players_voice_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateMatchesType => {
            let req: UpdateMatchesTypePayload = parse_payload(name, payload)?;
            update_matches_type_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateMatchesTeamNames => {
            let req: UpdateMatchesTeamNamesPayload = parse_payload(name, payload)?;
            to_value(update_matches_team_names_handler(runtime, req)?)
        }
        RendererClientMessageName::UpdateSteamAccountName => {
            let req: UpdateSteamAccountNamePayload = parse_payload(name, payload)?;
            to_value(update_steam_account_name_handler(runtime, req)?)
        }
        RendererClientMessageName::ExportMatchesToXlsx => {
            let req: ExportMatchesToXlsxPayload = parse_payload(name, payload)?;
            export_matches_to_xlsx_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::ExportMatchesToJson => {
            let req: ExportMatchesToJsonPayload = parse_payload(name, payload)?;
            export_matches_to_json_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::ExportPlayersToXlsx => {
            let req: ExportPlayersToXlsxPayload = parse_payload(name, payload)?;
            export_players_to_xlsx_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::AddIgnoredSteamAccount => {
            let steam_identifier: String = parse_payload(name, payload)?;
            to_value(add_ignored_steam_account_handler(runtime, steam_identifier)?)
        }
        RendererClientMessageName::AddMap => {
            let req: MapPayload = parse_payload(name, payload)?;
            to_value(add_map_handler(runtime, req)?)
        }
        RendererClientMessageName::UpdateMap => {
            let req: MapPayload = parse_payload(name, payload)?;
            to_value(update_map_handler(runtime, req)?)
        }
        RendererClientMessageName::DeleteMap => {
            let map: Map = parse_payload(name, payload)?;
            delete_map_handler(runtime, map)?;
            Ok(None)
        }
        RendererClientMessageName::AddCamera => {
            let req: CameraPayload = parse_payload(name, payload)?;
            to_value(add_camera_handler(runtime, req)?)
        }
        RendererClientMessageName::UpdateCamera => {
            let req: UpdateCameraPayload = parse_payload(name, payload)?;
            to_value(update_camera_handler(runtime, req)?)
        }
        RendererClientMessageName::DeleteCamera => {
            let camera_id: String = parse_payload(name, payload)?;
            delete_camera_handler(runtime, camera_id)?;
            Ok(None)
        }
        RendererClientMessageName::FetchBanStats => to_value(fetch_ban_stats_handler(runtime)?),
        RendererClientMessageName::DisconnectDatabase => {
            disconnect_database_connection_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::ConnectDatabase => {
            let settings: Option<DatabaseSettings> = parse_optional_payload(name, payload)?;
            opt_to_value(connect_database_handler(runtime, settings)?)
        }
        RendererClientMessageName::AddVideoToQueue => {
            let req: AddVideoPayload = parse_payload(name, payload)?;
            add_video_to_queue_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::ResumeVideoQueue => {
            resume_video_queue_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::PauseVideoQueue => {
            pause_video_queue_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateMatchDemoLocation => {
            let req: UpdateMatchDemoLocationPayload = parse_payload(name, payload)?;
            update_match_demo_location_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::InstallHlae => to_value(install_hlae_handler(runtime)?),
        RendererClientMessageName::UpdateHlae => to_value(update_hlae_handler(runtime)?),
        RendererClientMessageName::EnableHlaeCustomLocation => {
            let path: String = parse_payload(name, payload)?;
            to_value(enable_hlae_custom_location_handler(runtime, path)?)
        }
        RendererClientMessageName::DisableHlaeCustomLocation => {
            let clear: Option<bool> = parse_optional_payload(name, payload)?;
            to_value(disable_hlae_custom_location_handler(runtime, clear)?)
        }
        RendererClientMessageName::InstallVirtualDub => {
            to_value(install_virtual_dub_handler(runtime)?)
        }
        RendererClientMessageName::InstallFfmpeg => to_value(install_ffmpeg_handler(runtime)?),
        RendererClientMessageName::UpdateFfmpeg => to_value(update_ffmpeg_handler(runtime)?),
        RendererClientMessageName::EnableFfmpegCustomLocation => {
            let path: String = parse_payload(name, payload)?;
            to_value(enable_ffmpeg_custom_location_handler(runtime, path)?)
        }
        RendererClientMessageName::DisableFfmpegCustomLocation => {
            let clear: Option<bool> = parse_optional_payload(name, payload)?;
            to_value(disable_ffmpeg_custom_location_handler(runtime, clear)?)
        }
        RendererClientMessageName::RemoveVideosFromQueue => {
            let ids: Vec<String> = parse_payload(name, payload)?;
            remove_videos_from_queue_handler(runtime, ids)?;
            Ok(None)
        }
        RendererClientMessageName::FetchMatchFlashbangMatrixRows => {
            let checksum: String = parse_payload(name, payload)?;
            to_value(fetch_match_flashbang_matrix_rows_handler(
                runtime, checksum,
            )?)
        }
        RendererClientMessageName::FetchMatchDuelsMatrixRows => {
            let checksum: String = parse_payload(name, payload)?;
            to_value(fetch_match_duels_matrix_rows_handler(runtime, checksum)?)
        }
        RendererClientMessageName::FetchMatchGrenadesThrow => {
            let checksum: String = parse_payload(name, payload)?;
            to_value(fetch_match_grenades_throw_handler(runtime, checksum)?)
        }
        RendererClientMessageName::StartCounterStrike => {
            let req: StartCounterStrikePayload = parse_payload(name, payload)?;
            opt_to_value(start_counter_strike_handler(runtime, req)?)
        }
        RendererClientMessageName::WatchDemo => {
            let req: WatchDemoPayload = parse_payload(name, payload)?;
            opt_to_value(watch_demo_handler(runtime, req)?)
        }
        RendererClientMessageName::WatchPlayerRounds => {
            let req: WatchPlayerRoundsPayload = parse_payload(name, payload)?;
            opt_to_value(watch_player_rounds_handler(runtime, req)?)
        }
        RendererClientMessageName::WatchPlayerHighlights => {
            let req: WatchPlayerHighlightsPayload = parse_payload(name, payload)?;
            opt_to_value(watch_player_highlights_handler(runtime, req)?)
        }
        RendererClientMessageName::WatchPlayerLowlights => {
            let req: WatchPlayerLowlightsPayload = parse_payload(name, payload)?;
            opt_to_value(watch_player_lowlights_handler(runtime, req)?)
        }
        RendererClientMessageName::WatchPlayerAsSuspect => {
            let req: WatchPlayerAsSuspectPayload = parse_payload(name, payload)?;
            opt_to_value(watch_player_as_suspect_handler(runtime, req)?)
        }
        RendererClientMessageName::ExportMatchChatMessages => {
            let req: ExportChatMessagesPayload = parse_payload(name, payload)?;
            to_value(export_match_chat_messages_handler(runtime, req)?)
        }
        RendererClientMessageName::ExportMatchesChatMessages => {
            let req: ExportMatchesChatMessagesPayload = parse_payload(name, payload)?;
            to_value(export_matches_chat_messages_handler(runtime, req)?)
        }
        RendererClientMessageName::WriteBase64File => {
            let req: WriteBase64FilePayload = parse_payload(name, payload)?;
            write_base64_file_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::FetchPlayerStats => {
            let req: FetchPlayerPayload = parse_payload(name, payload)?;
            to_value(fetch_player_handler(runtime, req)?)
        }
        RendererClientMessageName::InsertTag => {
            let req: InsertTagPayload = parse_payload(name, payload)?;
            to_value(insert_tag_handler(runtime, req)?)
        }
        RendererClientMessageName::UpdateTag => {
            let req: Tag = parse_payload(name, payload)?;
            update_tag_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::DeleteTag => {
            let tag_id: String = parse_payload(name, payload)?;
            delete_tag_handler(runtime, tag_id)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateChecksumTags => {
            let req: UpdateChecksumsTagsPayload = parse_payload(name, payload)?;
            update_checksums_tags_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdatePlayersTags => {
            let req: UpdatePlayersTagsPayload = parse_payload(name, payload)?;
            update_players_tags_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::UpdateRoundTags => {
            let req: UpdateRoundTagsPayload = parse_payload(name, payload)?;
            update_round_tags_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::IsCsRunning => {
            to_value(is_counter_strike_running_handler(runtime)?)
        }
        RendererClientMessageName::ResetMaps => {
            let game: Game = parse_payload(name, payload)?;
            to_value(reset_maps_handler(runtime, game)?)
        }
        RendererClientMessageName::ResetTablesState => {
            reset_tables_state_handler(runtime)?;
            Ok(None)
        }
        RendererClientMessageName::FetchLastFaceitMatches => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(fetch_last_faceit_matches_handler(runtime, account_id)?)
        }
        RendererClientMessageName::AddFaceitAccount => {
            let nickname: String = parse_payload(name, payload)?;
            to_value(add_faceit_account_handler(runtime, nickname)?)
        }
        RendererClientMessageName::UpdateCurrentFaceitAccount => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(update_current_faceit_account_handler(runtime, account_id)?)
        }
        RendererClientMessageName::DeleteFaceitAccount => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(delete_faceit_account_handler(runtime, account_id)?)
        }
        RendererClientMessageName::SearchEvent => {
            let req: SearchPayload = parse_payload(name, payload)?;
            to_value(search_handler(runtime, req)?)
        }
        RendererClientMessageName::SearchPlayers => {
            let filter: PlayersFilter = parse_payload(name, payload)?;
            to_value(search_players_handler(runtime, filter)?)
        }
        RendererClientMessageName::SearchMaps => {
            let filter: MapNamesFilter = parse_payload(name, payload)?;
            to_value(search_map_names_handler(runtime, filter)?)
        }
        RendererClientMessageName::FetchLastMigrations => {
            to_value(fetch_migrations_handler(runtime)?)
        }
        RendererClientMessageName::FetchPostgreSqlVersion => {
            to_value(fetch_postgresql_version_handler(runtime)?)
        }
        RendererClientMessageName::ImportDataFromV2Backup => {
            let options: ImportV2BackupOptions = parse_payload(name, payload)?;
            to_value(import_data_from_v2_backup_handler(runtime, options)?)
        }
        RendererClientMessageName::FetchLast5EPlayMatches => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(fetch_last_5eplay_matches_handler(runtime, account_id)?)
        }
        RendererClientMessageName::Add5EPlayAccount => {
            let domain_id: String = parse_payload(name, payload)?;
            to_value(add_5eplay_account_handler(runtime, domain_id)?)
        }
        RendererClientMessageName::Delete5EPlayAccount => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(delete_5eplay_account_handler(runtime, account_id)?)
        }
        RendererClientMessageName::UpdateCurrent5EPlayAccount => {
            let account_id: String = parse_payload(name, payload)?;
            to_value(update_current_5eplay_account_handler(runtime, account_id)?)
        }
        RendererClientMessageName::FetchLastRenownMatches => {
            let steam_id: String = parse_payload(name, payload)?;
            to_value(fetch_last_renown_matches_handler(runtime, steam_id)?)
        }
        RendererClientMessageName::AddRenownAccount => {
            let steam_id: String = parse_payload(name, payload)?;
            to_value(add_renown_account_handler(runtime, steam_id)?)
        }
        RendererClientMessageName::DeleteRenownAccount => {
            let steam_id: String = parse_payload(name, payload)?;
            to_value(delete_renown_account_handler(runtime, steam_id)?)
        }
        RendererClientMessageName::UpdateCurrentRenownAccount => {
            let steam_id: String = parse_payload(name, payload)?;
            to_value(update_current_renown_account_handler(runtime, steam_id)?)
        }
        RendererClientMessageName::WatchVideoSequences => {
            let req: WatchVideoSequencesPayload = parse_payload(name, payload)?;
            watch_video_sequences_handler(runtime, req)?;
            Ok(None)
        }
        RendererClientMessageName::CapturePlayerView => {
            let game: Game = parse_payload(name, payload)?;
            to_value(capture_player_view_handler(runtime, game)?)
        }
    }
}
