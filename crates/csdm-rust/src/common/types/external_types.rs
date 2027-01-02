// Self-contained mirrors of upstream types referenced by `common/types/*.ts` from outside `common/types/`.
// Mirrors:
// - rust-candidate/upstream/cs-demo-manager/src/common/error-code.ts
// - rust-candidate/upstream/cs-demo-manager/src/common/argument/argument-name.ts
// - rust-candidate/upstream/cs-demo-manager/src/ui/maps/radar-level.ts
// - rust-candidate/upstream/cs-demo-manager/src/node/database/players/fetch-players-utility-stats.ts
// - rust-candidate/upstream/cs-demo-manager/src/node/database/player/fetch-player-opening-duels-stats.ts
// - rust-candidate/upstream/cs-demo-manager/src/node/steam-web-api/steam-constants.ts
// - rust-candidate/upstream/cs-demo-manager/src/node/settings/settings.ts (FfmpegSettings)

use serde::{Deserialize, Serialize};

use super::counter_strike::{int_enum, WeaponName};
use super::video_container::VideoContainer;

int_enum! {
    /// Numeric error codes mirrored from `src/common/error-code.ts`.
    pub enum ErrorCode {
        UnknownError = 1,
        NetworkError = 2,
        RoundNotFound = 403,
        DemoNotFound = 404,
        MatchNotFound = 405,
        PlayerNotFound = 406,
        CounterStrikeExecutableNotFound = 407,
        NoKillsFound = 408,
        NoDeathsFound = 409,
        FileNotFound = 410,
        DownloadFolderNotExists = 411,
        DownloadFolderNotDefined = 412,
        DecodeShareCodeError = 413,
        MatchAlreadyInDownloadQueue = 414,
        MatchAlreadyDownloaded = 415,
        DemoLinkExpired = 416,
        WriteDemoInfoFileError = 417,
        InvalidDemoHeader = 418,
        StartCounterStrikeError = 419,
        UnsupportedGame = 420,
        GameError = 421,
        NoRoundsFound = 422,
        AccessDenied = 423,
        TeamNotFound = 424,
        TeamsNotFound = 426,
        MissingPlayerSlot = 427,
        CustomCounterStrikeExecutableNotFound = 428,
        CounterStrikeAlreadyRunning = 429,
        CounterStrikeNotRunning = 430,
        CounterStrikeNotConnected = 431,
        CounterStrikeNoResponse = 432,
        CounterStrikeVideoConfigNotFound = 433,
        InvalidDemoPath = 505,
        ChecksumsMismatch = 506,
        DuplicateTeamName = 507,
        MapAlreadyExists = 600,
        DatabaseSchemaVersionMismatch = 701,
        EmbeddedDatabaseBinariesNotFound = 702,
        EmbeddedDatabaseInitializationFailed = 703,
        EmbeddedDatabaseStartFailed = 704,
        EmbeddedDatabaseVersionMismatch = 705,
        BoilerInvalidArgs = 800,
        BoilerCommunicationFailure = 801,
        BoilerAlreadyConnected = 802,
        BoilerSteamRestartRequired = 803,
        BoilerSteamNotRunningOrLoggedIn = 804,
        BoilerUserNotConnected = 805,
        BoilerNoMatchesFound = 806,
        BoilerWriteFileFailure = 807,
        BoilerMatchesFileNotFound = 808,
        BoilerUnknownError = 809,
        CsVoiceExtractorInvalidArgs = 820,
        CsVoiceExtractorLoadCsgoLibError = 821,
        CsVoiceExtractorParsingError = 822,
        CsVoiceExtractorUnsupportedAudioCodec = 823,
        CsVoiceExtractorNoVoiceDataFound = 824,
        CsVoiceExtractorDecodingError = 825,
        CsVoiceExtractorCreateAudioFileError = 826,
        CsVoiceExtractorOpenDemoError = 827,
        CsVoiceExtractorUnsupportedDemoFormat = 828,
        CsVoiceExtractorMissingLibraryFiles = 829,
        BadCpuType = 830,
        InvalidShareCode = 850,
        HlaeNotInstalled = 900,
        NoSequencesFound = 901,
        FfmpegNotInstalled = 902,
        FfmpegError = 903,
        VirtualDubNotInstalled = 904,
        VirtualDubError = 905,
        WavFileNotFound = 906,
        RawFilesNotFound = 907,
        HlaeError = 908,
        InvalidFfmpegExecutable = 909,
        InvalidHlaeExecutable = 910,
        SteamApiForbidden = 1000,
        SteamApiError = 1001,
        SteamApiTooManyRequests = 1002,
        FaceItApiForbidden = 1100,
        FaceItApiError = 1101,
        FaceItApiResourceNotFound = 1102,
        FaceItApiUnauthorized = 1103,
        FaceItApiInvalidRequest = 1104,
        FiveEPlayApiError = 1200,
        FiveEPlayApiResourceNotFound = 1201,
        FiveEPlayApiInvalidRequest = 1202,
        RenownApiError = 1300,
        RenownApiResourceNotFound = 1301,
        RenownTooManyRequests = 1302,
        RenownInvalidRequest = 1303,
        SteamAccountAlreadyIgnored = 2000,
        SteamAccountNotFound = 2001,
        InvalidSteamCommunityUrl = 2002,
        SteamAccountNameTooLong = 2003,
        TagNameAlreadyTaken = 3000,
        TagNameTooShort = 3001,
        TagNameTooLong = 3002,
        InvalidTagColor = 3003,
        TagNotFound = 3004,
        CameraAlreadyExists = 3010,
        InvalidDemoName = 3100,
        InvalidMatchDate = 3101,
        AnalyzeCorruptedDemo = 3200,
        InsertMatchDuplicatedChecksum = 3201,
        InsertRoundsError = 3210,
        SteamNotRunning = 4000,
        InvalidBackupFile = 4100,
        InvalidFileExtension = 4101,
        InvalidJson = 4102,
    }
}

/// CLI argument names mirrored from `src/common/argument/argument-name.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgumentName {
    #[serde(rename = "start-path")]
    StartPath,
    #[serde(rename = "demo-path")]
    DemoPath,
    /// Used to know when the app was opened automatically by the system at login.
    #[serde(rename = "app-opened-at-login")]
    AppOpenedAtLogin,
}

/// Radar vertical level mirrored from `src/ui/maps/radar-level.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RadarLevel {
    #[serde(rename = "upper")]
    Upper,
    #[serde(rename = "lower")]
    Lower,
}

/// Steam economy ban status mirrored from `src/node/steam-web-api/steam-constants.ts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EconomyBan {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "probation")]
    Probation,
    #[serde(rename = "banned")]
    Banned,
}

/// Player utility statistics mirrored from
/// `src/node/database/players/fetch-players-utility-stats.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerUtilityStats {
    pub steam_id: String,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

/// Player opening duel statistics mirrored from
/// `src/node/database/player/fetch-player-opening-duels-stats.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOpeningDuelsStats {
    pub success_percentage: f64,
    pub trade_percentage: f64,
    pub best_weapon: WeaponName,
}

/// Opening duel statistics split by side (`ct`, `t`, `all`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOpeningDuelsStatsPerSide {
    pub ct: PlayerOpeningDuelsStats,
    pub t: PlayerOpeningDuelsStats,
    pub all: PlayerOpeningDuelsStats,
}

/// FFmpeg encoding settings mirrored from `src/node/settings/settings.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegSettings {
    pub audio_bitrate: u32,
    /// Has no effect when `output_parameters` is set.
    pub constant_rate_factor: u32,
    pub custom_location_enabled: bool,
    pub custom_executable_location: String,
    pub video_container: VideoContainer,
    pub video_codec: String,
    pub audio_codec: String,
    pub input_parameters: String,
    pub output_parameters: String,
}
