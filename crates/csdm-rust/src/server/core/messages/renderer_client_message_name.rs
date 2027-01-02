// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/messages/renderer-client-message-name.ts

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Message names sent from the renderer Electron process to the WebSocket server.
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
    pub const ALL: [RendererClientMessageName; 113] = [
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

    pub const fn as_str(self) -> &'static str {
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

impl fmt::Display for RendererClientMessageName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for RendererClientMessageName {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|variant| variant.as_str() == s)
            .ok_or_else(|| format!("unknown RendererClientMessageName: {s}"))
    }
}
