// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/analyses.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/assert-never.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/assert-soft-never.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/error-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/get-locale-folder-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/install-source-map-support.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/ipc-channel.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/is-error-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/json.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/noop.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/on-window-error.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/sleep.ts

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;
use std::time::Duration;
use thiserror::Error;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/analyses.ts
pub const MAX_CONCURRENT_ANALYSES: usize = 8;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/assert-never.ts
pub fn assert_never(message: &str) -> ! {
    panic!("{message}");
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/assert-soft-never.ts
pub fn assert_soft_never<T, V>(_should_be_never: V, fallback: T) -> T {
    fallback
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.ts
pub fn compare_versions(version1: &str, version2: &str) -> i64 {
    let v1_parts: Vec<i64> = version1
        .split('.')
        .map(|part| part.trim().parse::<i64>().unwrap_or(0))
        .collect();
    let v2_parts: Vec<i64> = version2
        .split('.')
        .map(|part| part.trim().parse::<i64>().unwrap_or(0))
        .collect();

    let max_len = v1_parts.len().max(v2_parts.len());
    for i in 0..max_len {
        let part1 = v1_parts.get(i).copied().unwrap_or(0);
        let part2 = v2_parts.get(i).copied().unwrap_or(0);

        if part1 != part2 {
            return part1 - part2;
        }
    }

    0
}

pub fn compare_versions_ord(version1: &str, version2: &str) -> Ordering {
    compare_versions(version1, version2).cmp(&0)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/error-code.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Error)]
#[repr(u16)]
pub enum ErrorCode {
    #[error("UnknownError (1)")]
    UnknownError = 1,
    #[error("NetworkError (2)")]
    NetworkError = 2,
    #[error("RoundNotFound (403)")]
    RoundNotFound = 403,
    #[error("DemoNotFound (404)")]
    DemoNotFound = 404,
    #[error("MatchNotFound (405)")]
    MatchNotFound = 405,
    #[error("PlayerNotFound (406)")]
    PlayerNotFound = 406,
    #[error("CounterStrikeExecutableNotFound (407)")]
    CounterStrikeExecutableNotFound = 407,
    #[error("NoKillsFound (408)")]
    NoKillsFound = 408,
    #[error("NoDeathsFound (409)")]
    NoDeathsFound = 409,
    #[error("FileNotFound (410)")]
    FileNotFound = 410,
    #[error("DownloadFolderNotExists (411)")]
    DownloadFolderNotExists = 411,
    #[error("DownloadFolderNotDefined (412)")]
    DownloadFolderNotDefined = 412,
    #[error("DecodeShareCodeError (413)")]
    DecodeShareCodeError = 413,
    #[error("MatchAlreadyInDownloadQueue (414)")]
    MatchAlreadyInDownloadQueue = 414,
    #[error("MatchAlreadyDownloaded (415)")]
    MatchAlreadyDownloaded = 415,
    #[error("DemoLinkExpired (416)")]
    DemoLinkExpired = 416,
    #[error("WriteDemoInfoFileError (417)")]
    WriteDemoInfoFileError = 417,
    #[error("InvalidDemoHeader (418)")]
    InvalidDemoHeader = 418,
    #[error("StartCounterStrikeError (419)")]
    StartCounterStrikeError = 419,
    #[error("UnsupportedGame (420)")]
    UnsupportedGame = 420,
    #[error("GameError (421)")]
    GameError = 421,
    #[error("NoRoundsFound (422)")]
    NoRoundsFound = 422,
    #[error("AccessDenied (423)")]
    AccessDenied = 423,
    #[error("TeamNotFound (424)")]
    TeamNotFound = 424,
    #[error("TeamsNotFound (426)")]
    TeamsNotFound = 426,
    #[error("MissingPlayerSlot (427)")]
    MissingPlayerSlot = 427,
    #[error("CustomCounterStrikeExecutableNotFound (428)")]
    CustomCounterStrikeExecutableNotFound = 428,
    #[error("CounterStrikeAlreadyRunning (429)")]
    CounterStrikeAlreadyRunning = 429,
    #[error("CounterStrikeNotRunning (430)")]
    CounterStrikeNotRunning = 430,
    #[error("CounterStrikeNotConnected (431)")]
    CounterStrikeNotConnected = 431,
    #[error("CounterStrikeNoResponse (432)")]
    CounterStrikeNoResponse = 432,
    #[error("CounterStrikeVideoConfigNotFound (433)")]
    CounterStrikeVideoConfigNotFound = 433,
    #[error("InvalidDemoPath (505)")]
    InvalidDemoPath = 505,
    #[error("ChecksumsMismatch (506)")]
    ChecksumsMismatch = 506,
    #[error("DuplicateTeamName (507)")]
    DuplicateTeamName = 507,
    #[error("MapAlreadyExists (600)")]
    MapAlreadyExists = 600,
    #[error("DatabaseSchemaVersionMismatch (701)")]
    DatabaseSchemaVersionMismatch = 701,
    #[error("EmbeddedDatabaseBinariesNotFound (702)")]
    EmbeddedDatabaseBinariesNotFound = 702,
    #[error("EmbeddedDatabaseInitializationFailed (703)")]
    EmbeddedDatabaseInitializationFailed = 703,
    #[error("EmbeddedDatabaseStartFailed (704)")]
    EmbeddedDatabaseStartFailed = 704,
    #[error("EmbeddedDatabaseVersionMismatch (705)")]
    EmbeddedDatabaseVersionMismatch = 705,
    #[error("BoilerInvalidArgs (800)")]
    BoilerInvalidArgs = 800,
    #[error("BoilerCommunicationFailure (801)")]
    BoilerCommunicationFailure = 801,
    #[error("BoilerAlreadyConnected (802)")]
    BoilerAlreadyConnected = 802,
    #[error("BoilerSteamRestartRequired (803)")]
    BoilerSteamRestartRequired = 803,
    #[error("BoilerSteamNotRunningOrLoggedIn (804)")]
    BoilerSteamNotRunningOrLoggedIn = 804,
    #[error("BoilerUserNotConnected (805)")]
    BoilerUserNotConnected = 805,
    #[error("BoilerNoMatchesFound (806)")]
    BoilerNoMatchesFound = 806,
    #[error("BoilerWriteFileFailure (807)")]
    BoilerWriteFileFailure = 807,
    #[error("BoilerMatchesFileNotFound (808)")]
    BoilerMatchesFileNotFound = 808,
    #[error("BoilerUnknownError (809)")]
    BoilerUnknownError = 809,
    #[error("CsVoiceExtractorInvalidArgs (820)")]
    CsVoiceExtractorInvalidArgs = 820,
    #[error("CsVoiceExtractorLoadCsgoLibError (821)")]
    CsVoiceExtractorLoadCsgoLibError = 821,
    #[error("CsVoiceExtractorParsingError (822)")]
    CsVoiceExtractorParsingError = 822,
    #[error("CsVoiceExtractorUnsupportedAudioCodec (823)")]
    CsVoiceExtractorUnsupportedAudioCodec = 823,
    #[error("CsVoiceExtractorNoVoiceDataFound (824)")]
    CsVoiceExtractorNoVoiceDataFound = 824,
    #[error("CsVoiceExtractorDecodingError (825)")]
    CsVoiceExtractorDecodingError = 825,
    #[error("CsVoiceExtractorCreateAudioFileError (826)")]
    CsVoiceExtractorCreateAudioFileError = 826,
    #[error("CsVoiceExtractorOpenDemoError (827)")]
    CsVoiceExtractorOpenDemoError = 827,
    #[error("CsVoiceExtractorUnsupportedDemoFormat (828)")]
    CsVoiceExtractorUnsupportedDemoFormat = 828,
    #[error("CsVoiceExtractorMissingLibraryFiles (829)")]
    CsVoiceExtractorMissingLibraryFiles = 829,
    #[error("BadCpuType (830)")]
    BadCpuType = 830,
    #[error("InvalidShareCode (850)")]
    InvalidShareCode = 850,
    #[error("HlaeNotInstalled (900)")]
    HlaeNotInstalled = 900,
    #[error("NoSequencesFound (901)")]
    NoSequencesFound = 901,
    #[error("FfmpegNotInstalled (902)")]
    FfmpegNotInstalled = 902,
    #[error("FfmpegError (903)")]
    FfmpegError = 903,
    #[error("VirtualDubNotInstalled (904)")]
    VirtualDubNotInstalled = 904,
    #[error("VirtualDubError (905)")]
    VirtualDubError = 905,
    #[error("WavFileNotFound (906)")]
    WavFileNotFound = 906,
    #[error("RawFilesNotFound (907)")]
    RawFilesNotFound = 907,
    #[error("HlaeError (908)")]
    HlaeError = 908,
    #[error("InvalidFfmpegExecutable (909)")]
    InvalidFfmpegExecutable = 909,
    #[error("InvalidHlaeExecutable (910)")]
    InvalidHlaeExecutable = 910,
    #[error("SteamApiForbidden (1000)")]
    SteamApiForbidden = 1000,
    #[error("SteamApiError (1001)")]
    SteamApiError = 1001,
    #[error("SteamApiTooManyRequests (1002)")]
    SteamApiTooManyRequests = 1002,
    #[error("FaceItApiForbidden (1100)")]
    FaceItApiForbidden = 1100,
    #[error("FaceItApiError (1101)")]
    FaceItApiError = 1101,
    #[error("FaceItApiResourceNotFound (1102)")]
    FaceItApiResourceNotFound = 1102,
    #[error("FaceItApiUnauthorized (1103)")]
    FaceItApiUnauthorized = 1103,
    #[error("FaceItApiInvalidRequest (1104)")]
    FaceItApiInvalidRequest = 1104,
    #[error("FiveEPlayApiError (1200)")]
    FiveEPlayApiError = 1200,
    #[error("FiveEPlayApiResourceNotFound (1201)")]
    FiveEPlayApiResourceNotFound = 1201,
    #[error("FiveEPlayApiInvalidRequest (1202)")]
    FiveEPlayApiInvalidRequest = 1202,
    #[error("RenownApiError (1300)")]
    RenownApiError = 1300,
    #[error("RenownApiResourceNotFound (1301)")]
    RenownApiResourceNotFound = 1301,
    #[error("RenownTooManyRequests (1302)")]
    RenownTooManyRequests = 1302,
    #[error("RenownInvalidRequest (1303)")]
    RenownInvalidRequest = 1303,
    #[error("SteamAccountAlreadyIgnored (2000)")]
    SteamAccountAlreadyIgnored = 2000,
    #[error("SteamAccountNotFound (2001)")]
    SteamAccountNotFound = 2001,
    #[error("InvalidSteamCommunityUrl (2002)")]
    InvalidSteamCommunityUrl = 2002,
    #[error("SteamAccountNameTooLong (2003)")]
    SteamAccountNameTooLong = 2003,
    #[error("TagNameAlreadyTaken (3000)")]
    TagNameAlreadyTaken = 3000,
    #[error("TagNameTooShort (3001)")]
    TagNameTooShort = 3001,
    #[error("TagNameTooLong (3002)")]
    TagNameTooLong = 3002,
    #[error("InvalidTagColor (3003)")]
    InvalidTagColor = 3003,
    #[error("TagNotFound (3004)")]
    TagNotFound = 3004,
    #[error("CameraAlreadyExists (3010)")]
    CameraAlreadyExists = 3010,
    #[error("InvalidDemoName (3100)")]
    InvalidDemoName = 3100,
    #[error("InvalidMatchDate (3101)")]
    InvalidMatchDate = 3101,
    #[error("AnalyzeCorruptedDemo (3200)")]
    AnalyzeCorruptedDemo = 3200,
    #[error("InsertMatchDuplicatedChecksum (3201)")]
    InsertMatchDuplicatedChecksum = 3201,
    #[error("InsertRoundsError (3210)")]
    InsertRoundsError = 3210,
    #[error("SteamNotRunning (4000)")]
    SteamNotRunning = 4000,
    #[error("InvalidBackupFile (4100)")]
    InvalidBackupFile = 4100,
    #[error("InvalidFileExtension (4101)")]
    InvalidFileExtension = 4101,
    #[error("InvalidJson (4102)")]
    InvalidJson = 4102,
}

impl ErrorCode {
    pub const fn code(self) -> u16 {
        self as u16
    }

    pub const fn from_code(code: u16) -> Option<Self> {
        match code {
            1 => Some(Self::UnknownError),
            2 => Some(Self::NetworkError),
            403 => Some(Self::RoundNotFound),
            404 => Some(Self::DemoNotFound),
            405 => Some(Self::MatchNotFound),
            406 => Some(Self::PlayerNotFound),
            407 => Some(Self::CounterStrikeExecutableNotFound),
            408 => Some(Self::NoKillsFound),
            409 => Some(Self::NoDeathsFound),
            410 => Some(Self::FileNotFound),
            411 => Some(Self::DownloadFolderNotExists),
            412 => Some(Self::DownloadFolderNotDefined),
            413 => Some(Self::DecodeShareCodeError),
            414 => Some(Self::MatchAlreadyInDownloadQueue),
            415 => Some(Self::MatchAlreadyDownloaded),
            416 => Some(Self::DemoLinkExpired),
            417 => Some(Self::WriteDemoInfoFileError),
            418 => Some(Self::InvalidDemoHeader),
            419 => Some(Self::StartCounterStrikeError),
            420 => Some(Self::UnsupportedGame),
            421 => Some(Self::GameError),
            422 => Some(Self::NoRoundsFound),
            423 => Some(Self::AccessDenied),
            424 => Some(Self::TeamNotFound),
            426 => Some(Self::TeamsNotFound),
            427 => Some(Self::MissingPlayerSlot),
            428 => Some(Self::CustomCounterStrikeExecutableNotFound),
            429 => Some(Self::CounterStrikeAlreadyRunning),
            430 => Some(Self::CounterStrikeNotRunning),
            431 => Some(Self::CounterStrikeNotConnected),
            432 => Some(Self::CounterStrikeNoResponse),
            433 => Some(Self::CounterStrikeVideoConfigNotFound),
            505 => Some(Self::InvalidDemoPath),
            506 => Some(Self::ChecksumsMismatch),
            507 => Some(Self::DuplicateTeamName),
            600 => Some(Self::MapAlreadyExists),
            701 => Some(Self::DatabaseSchemaVersionMismatch),
            702 => Some(Self::EmbeddedDatabaseBinariesNotFound),
            703 => Some(Self::EmbeddedDatabaseInitializationFailed),
            704 => Some(Self::EmbeddedDatabaseStartFailed),
            705 => Some(Self::EmbeddedDatabaseVersionMismatch),
            800 => Some(Self::BoilerInvalidArgs),
            801 => Some(Self::BoilerCommunicationFailure),
            802 => Some(Self::BoilerAlreadyConnected),
            803 => Some(Self::BoilerSteamRestartRequired),
            804 => Some(Self::BoilerSteamNotRunningOrLoggedIn),
            805 => Some(Self::BoilerUserNotConnected),
            806 => Some(Self::BoilerNoMatchesFound),
            807 => Some(Self::BoilerWriteFileFailure),
            808 => Some(Self::BoilerMatchesFileNotFound),
            809 => Some(Self::BoilerUnknownError),
            820 => Some(Self::CsVoiceExtractorInvalidArgs),
            821 => Some(Self::CsVoiceExtractorLoadCsgoLibError),
            822 => Some(Self::CsVoiceExtractorParsingError),
            823 => Some(Self::CsVoiceExtractorUnsupportedAudioCodec),
            824 => Some(Self::CsVoiceExtractorNoVoiceDataFound),
            825 => Some(Self::CsVoiceExtractorDecodingError),
            826 => Some(Self::CsVoiceExtractorCreateAudioFileError),
            827 => Some(Self::CsVoiceExtractorOpenDemoError),
            828 => Some(Self::CsVoiceExtractorUnsupportedDemoFormat),
            829 => Some(Self::CsVoiceExtractorMissingLibraryFiles),
            830 => Some(Self::BadCpuType),
            850 => Some(Self::InvalidShareCode),
            900 => Some(Self::HlaeNotInstalled),
            901 => Some(Self::NoSequencesFound),
            902 => Some(Self::FfmpegNotInstalled),
            903 => Some(Self::FfmpegError),
            904 => Some(Self::VirtualDubNotInstalled),
            905 => Some(Self::VirtualDubError),
            906 => Some(Self::WavFileNotFound),
            907 => Some(Self::RawFilesNotFound),
            908 => Some(Self::HlaeError),
            909 => Some(Self::InvalidFfmpegExecutable),
            910 => Some(Self::InvalidHlaeExecutable),
            1000 => Some(Self::SteamApiForbidden),
            1001 => Some(Self::SteamApiError),
            1002 => Some(Self::SteamApiTooManyRequests),
            1100 => Some(Self::FaceItApiForbidden),
            1101 => Some(Self::FaceItApiError),
            1102 => Some(Self::FaceItApiResourceNotFound),
            1103 => Some(Self::FaceItApiUnauthorized),
            1104 => Some(Self::FaceItApiInvalidRequest),
            1200 => Some(Self::FiveEPlayApiError),
            1201 => Some(Self::FiveEPlayApiResourceNotFound),
            1202 => Some(Self::FiveEPlayApiInvalidRequest),
            1300 => Some(Self::RenownApiError),
            1301 => Some(Self::RenownApiResourceNotFound),
            1302 => Some(Self::RenownTooManyRequests),
            1303 => Some(Self::RenownInvalidRequest),
            2000 => Some(Self::SteamAccountAlreadyIgnored),
            2001 => Some(Self::SteamAccountNotFound),
            2002 => Some(Self::InvalidSteamCommunityUrl),
            2003 => Some(Self::SteamAccountNameTooLong),
            3000 => Some(Self::TagNameAlreadyTaken),
            3001 => Some(Self::TagNameTooShort),
            3002 => Some(Self::TagNameTooLong),
            3003 => Some(Self::InvalidTagColor),
            3004 => Some(Self::TagNotFound),
            3010 => Some(Self::CameraAlreadyExists),
            3100 => Some(Self::InvalidDemoName),
            3101 => Some(Self::InvalidMatchDate),
            3200 => Some(Self::AnalyzeCorruptedDemo),
            3201 => Some(Self::InsertMatchDuplicatedChecksum),
            3210 => Some(Self::InsertRoundsError),
            4000 => Some(Self::SteamNotRunning),
            4100 => Some(Self::InvalidBackupFile),
            4101 => Some(Self::InvalidFileExtension),
            4102 => Some(Self::InvalidJson),
            _ => None,
        }
    }
}

impl Serialize for ErrorCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u16(self.code())
    }
}

impl<'de> Deserialize<'de> for ErrorCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let code = u16::deserialize(deserializer)?;
        Self::from_code(code)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown ErrorCode: {code}")))
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/is-error-code.ts
pub fn is_error_code(code: i64) -> bool {
    u16::try_from(code)
        .ok()
        .and_then(ErrorCode::from_code)
        .is_some()
}

pub fn is_error_code_json(value: &serde_json::Value) -> bool {
    value
        .as_u64()
        .and_then(|v| u16::try_from(v).ok())
        .and_then(ErrorCode::from_code)
        .is_some()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/get-locale-folder-name.ts
pub fn get_locale_folder_name(locale: &str) -> String {
    const LOCALES_TO_PRESERVE: [&str; 3] = ["zh-CN", "zh-TW", "pt-BR"];
    if LOCALES_TO_PRESERVE.contains(&locale) {
        return locale.to_string();
    }

    locale
        .split(['-', '_'])
        .next()
        .unwrap_or(locale)
        .to_ascii_lowercase()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/install-source-map-support.ts
/// Native Rust binaries carry DWARF/PDB debug symbols directly rather than Node.js JS sourcemaps.
pub fn install_source_map_support() -> bool {
    true
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/ipc-channel.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum IpcChannel {
    #[serde(rename = "get-startup-arguments")]
    GetStartupArguments,
    #[serde(rename = "clear-startup-arguments")]
    ClearStartupArguments,
    #[serde(rename = "get-system-startup-behavior")]
    GetSystemStartupBehavior,
    #[serde(rename = "update-system-startup-behavior")]
    UpdateSystemStartupBehavior,
    #[serde(rename = "locale-changed")]
    LocaleChanged,
    #[serde(rename = "open-dem-file")]
    OpenDemFile,
    #[serde(rename = "open-settings")]
    OpenSettings,
    #[serde(rename = "toggle-settings-visibility")]
    ToggleSettingsVisibility,
    #[serde(rename = "toggle-about")]
    ShowAbout,
    #[serde(rename = "show-window")]
    ShowWindow,
    #[serde(rename = "reload-window")]
    ReloadWindow,
    #[serde(rename = "restart-app")]
    RestartApp,
    #[serde(rename = "browse-to-folder")]
    BrowseToFolder,
    #[serde(rename = "browse-to-file")]
    BrowseToFile,
    #[serde(rename = "show-title-bar-menu")]
    ShowTitleBarMenu,
    #[serde(rename = "minimize-window")]
    MinimizeWindow,
    #[serde(rename = "maximize-window")]
    MaximizeWindow,
    #[serde(rename = "un_maximize-window")]
    UnMazimizeWindow,
    #[serde(rename = "close-window")]
    CloseWindow,
    #[serde(rename = "window-close")]
    WindowClose,
    #[serde(rename = "is-window-maximized")]
    IsWindowMaximized,
    #[serde(rename = "window-un-maximized")]
    WindowUnMaximized,
    #[serde(rename = "window-maximized")]
    WindowMaximized,
    #[serde(rename = "show-save-dialog")]
    ShowSaveDialog,
    #[serde(rename = "show-open-dialog")]
    ShowOpenDialog,
    #[serde(rename = "can-go-back")]
    CanGoBack,
    #[serde(rename = "can-go-forward")]
    CanGoForward,
    #[serde(rename = "navigate-to-players")]
    NavigateToPlayers,
    #[serde(rename = "navigate-to-pending-downloads")]
    NavigateToPendingDownloads,
    #[serde(rename = "navigate-to-bans")]
    NavigateToBans,
    #[serde(rename = "has-update-ready-to-install")]
    HasUpdateReadyToInstall,
    #[serde(rename = "update-downloaded")]
    UpdateDownloaded,
    #[serde(rename = "install-update")]
    InstallUpdate,
    #[serde(rename = "toggle-auto-update")]
    ToggleAutoUpdate,
    #[serde(rename = "clear-clipboard")]
    ClearClipboard,
    #[serde(rename = "get-clipboard-text")]
    GetClipboardText,
}

impl IpcChannel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetStartupArguments => "get-startup-arguments",
            Self::ClearStartupArguments => "clear-startup-arguments",
            Self::GetSystemStartupBehavior => "get-system-startup-behavior",
            Self::UpdateSystemStartupBehavior => "update-system-startup-behavior",
            Self::LocaleChanged => "locale-changed",
            Self::OpenDemFile => "open-dem-file",
            Self::OpenSettings => "open-settings",
            Self::ToggleSettingsVisibility => "toggle-settings-visibility",
            Self::ShowAbout => "toggle-about",
            Self::ShowWindow => "show-window",
            Self::ReloadWindow => "reload-window",
            Self::RestartApp => "restart-app",
            Self::BrowseToFolder => "browse-to-folder",
            Self::BrowseToFile => "browse-to-file",
            Self::ShowTitleBarMenu => "show-title-bar-menu",
            Self::MinimizeWindow => "minimize-window",
            Self::MaximizeWindow => "maximize-window",
            Self::UnMazimizeWindow => "un_maximize-window",
            Self::CloseWindow => "close-window",
            Self::WindowClose => "window-close",
            Self::IsWindowMaximized => "is-window-maximized",
            Self::WindowUnMaximized => "window-un-maximized",
            Self::WindowMaximized => "window-maximized",
            Self::ShowSaveDialog => "show-save-dialog",
            Self::ShowOpenDialog => "show-open-dialog",
            Self::CanGoBack => "can-go-back",
            Self::CanGoForward => "can-go-forward",
            Self::NavigateToPlayers => "navigate-to-players",
            Self::NavigateToPendingDownloads => "navigate-to-pending-downloads",
            Self::NavigateToBans => "navigate-to-bans",
            Self::HasUpdateReadyToInstall => "has-update-ready-to-install",
            Self::UpdateDownloaded => "update-downloaded",
            Self::InstallUpdate => "install-update",
            Self::ToggleAutoUpdate => "toggle-auto-update",
            Self::ClearClipboard => "clear-clipboard",
            Self::GetClipboardText => "get-clipboard-text",
        }
    }
}

impl fmt::Display for IpcChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown IPC channel: {0}")]
pub struct ParseIpcChannelError(pub String);

impl FromStr for IpcChannel {
    type Err = ParseIpcChannelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "get-startup-arguments" => Ok(Self::GetStartupArguments),
            "clear-startup-arguments" => Ok(Self::ClearStartupArguments),
            "get-system-startup-behavior" => Ok(Self::GetSystemStartupBehavior),
            "update-system-startup-behavior" => Ok(Self::UpdateSystemStartupBehavior),
            "locale-changed" => Ok(Self::LocaleChanged),
            "open-dem-file" => Ok(Self::OpenDemFile),
            "open-settings" => Ok(Self::OpenSettings),
            "toggle-settings-visibility" => Ok(Self::ToggleSettingsVisibility),
            "toggle-about" => Ok(Self::ShowAbout),
            "show-window" => Ok(Self::ShowWindow),
            "reload-window" => Ok(Self::ReloadWindow),
            "restart-app" => Ok(Self::RestartApp),
            "browse-to-folder" => Ok(Self::BrowseToFolder),
            "browse-to-file" => Ok(Self::BrowseToFile),
            "show-title-bar-menu" => Ok(Self::ShowTitleBarMenu),
            "minimize-window" => Ok(Self::MinimizeWindow),
            "maximize-window" => Ok(Self::MaximizeWindow),
            "un_maximize-window" => Ok(Self::UnMazimizeWindow),
            "close-window" => Ok(Self::CloseWindow),
            "window-close" => Ok(Self::WindowClose),
            "is-window-maximized" => Ok(Self::IsWindowMaximized),
            "window-un-maximized" => Ok(Self::WindowUnMaximized),
            "window-maximized" => Ok(Self::WindowMaximized),
            "show-save-dialog" => Ok(Self::ShowSaveDialog),
            "show-open-dialog" => Ok(Self::ShowOpenDialog),
            "can-go-back" => Ok(Self::CanGoBack),
            "can-go-forward" => Ok(Self::CanGoForward),
            "navigate-to-players" => Ok(Self::NavigateToPlayers),
            "navigate-to-pending-downloads" => Ok(Self::NavigateToPendingDownloads),
            "navigate-to-bans" => Ok(Self::NavigateToBans),
            "has-update-ready-to-install" => Ok(Self::HasUpdateReadyToInstall),
            "update-downloaded" => Ok(Self::UpdateDownloaded),
            "install-update" => Ok(Self::InstallUpdate),
            "toggle-auto-update" => Ok(Self::ToggleAutoUpdate),
            "clear-clipboard" => Ok(Self::ClearClipboard),
            "get-clipboard-text" => Ok(Self::GetClipboardText),
            _ => Err(ParseIpcChannelError(s.to_string())),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/json.ts
pub fn is_valid_json(data: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(data).is_ok()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/noop.ts
pub fn noop() {}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/on-window-error.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowErrorEvent {
    pub message: String,
    pub error: Option<String>,
    pub stack: Option<String>,
    pub default_prevented: bool,
}

impl WindowErrorEvent {
    pub fn prevent_default(&mut self) {
        self.default_prevented = true;
    }
}

pub fn on_window_error<F>(event: &mut WindowErrorEvent, mut log_error: F)
where
    F: FnMut(&str),
{
    event.prevent_default();

    if let Some(stack) = event.stack.as_deref() {
        log_error(stack);
        return;
    }

    if let Some(error) = event.error.as_deref() {
        log_error(error);
        return;
    }

    log_error(&event.message);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/sleep.ts
pub fn sleep(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

#[cfg(test)]
mod tests {
    use super::*;

    // Ported from: rust-candidate/upstream/cs-demo-manager/src/common/compare-versions.test.ts
    #[test]
    fn compare_versions_compares_each_part_numerically() {
        assert!(compare_versions("10.0", "9.0") > 0);
        assert!(compare_versions("9.0", "10.0") < 0);
        assert!(compare_versions("9.10", "9.9") > 0);
    }

    #[test]
    fn compare_versions_treats_missing_parts_as_zero() {
        assert!(compare_versions("9.0.1", "9.0") > 0);
        assert_eq!(compare_versions("9", "9.0.0"), 0);
    }

    #[test]
    fn compare_versions_returns_zero_for_equal_versions() {
        assert_eq!(compare_versions("8.1", "8.1"), 0);
        assert_eq!(compare_versions_ord("8.1", "8.1"), Ordering::Equal);
    }

    #[test]
    fn error_code_roundtrip_and_check() {
        assert!(is_error_code(1));
        assert!(is_error_code(404));
        assert!(is_error_code(4102));
        assert!(!is_error_code(9999));
        assert!(!is_error_code(-1));
        assert!(is_error_code_json(&serde_json::json!(404)));
        assert!(!is_error_code_json(&serde_json::json!("404")));

        let json = serde_json::to_string(&ErrorCode::DemoNotFound).unwrap();
        assert_eq!(json, "404");
        let parsed: ErrorCode = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, ErrorCode::DemoNotFound);
    }

    #[test]
    fn locale_folder_name_preserves_specific_regions() {
        assert_eq!(get_locale_folder_name("zh-CN"), "zh-CN");
        assert_eq!(get_locale_folder_name("zh-TW"), "zh-TW");
        assert_eq!(get_locale_folder_name("pt-BR"), "pt-BR");
        assert_eq!(get_locale_folder_name("en-US"), "en");
        assert_eq!(get_locale_folder_name("fr-FR"), "fr");
        assert_eq!(get_locale_folder_name("pt-PT"), "pt");
    }

    #[test]
    fn json_and_ipc_and_window_error_helpers() {
        assert!(is_valid_json(r#"{"a":1,"b":[true,null]}"#));
        assert!(!is_valid_json("{invalid}"));
        assert_eq!(MAX_CONCURRENT_ANALYSES, 8);
        assert!(install_source_map_support());
        noop();
        assert_eq!(assert_soft_never("unexpected", 42), 42);

        let chan = IpcChannel::from_str("un_maximize-window").unwrap();
        assert_eq!(chan, IpcChannel::UnMazimizeWindow);
        assert_eq!(serde_json::to_string(&chan).unwrap(), "\"un_maximize-window\"");

        let mut logged = Vec::new();
        let mut evt = WindowErrorEvent {
            message: "fallback msg".into(),
            error: Some("err msg".into()),
            stack: Some("Error: boom\n at line 1".into()),
            default_prevented: false,
        };
        on_window_error(&mut evt, |msg| logged.push(msg.to_string()));
        assert!(evt.default_prevented);
        assert_eq!(logged, vec!["Error: boom\n at line 1"]);

        evt.stack = None;
        evt.default_prevented = false;
        on_window_error(&mut evt, |msg| logged.push(msg.to_string()));
        assert_eq!(logged.last().unwrap(), "err msg");

        evt.error = None;
        on_window_error(&mut evt, |msg| logged.push(msg.to_string()));
        assert_eq!(logged.last().unwrap(), "fallback msg");
    }
}
