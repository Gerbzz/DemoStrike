// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-get-boiler-error-message-from-error-code.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/downloads/use-get-downloaded-demo-path.ts

//! Error message resolvers, downloaded demo path helper, and platform startability check.

use super::types::{ErrorCode, Game};

/// Translates boiler-writter error codes into localized user messages.
pub fn get_boiler_error_message_from_error_code(message: &str, error_code: ErrorCode) -> String {
    match error_code {
        ErrorCode::BoilerInvalidArgs => "Invalid arguments provided to boiler.".to_owned(),
        ErrorCode::BoilerCommunicationFailure => {
            "Error while contacting Steam, make sure your Steam account is not currently in-game on another device, otherwise please retry later.".to_owned()
        }
        ErrorCode::BoilerAlreadyConnected => {
            "You are already connected to the CS game coordinator, make sure to close CS and retry.".to_owned()
        }
        ErrorCode::BoilerSteamRestartRequired => "Steam needs to be restarted.".to_owned(),
        ErrorCode::SteamNotRunning | ErrorCode::BoilerSteamNotRunningOrLoggedIn => {
            "Steam is not running or the current account is not logged in.".to_owned()
        }
        ErrorCode::BoilerUserNotConnected => "Steam account not connected.".to_owned(),
        ErrorCode::BoilerNoMatchesFound => "No matches found.".to_owned(),
        ErrorCode::BoilerWriteFileFailure => {
            "An error occurred while writing the matches file.".to_owned()
        }
        ErrorCode::BoilerMatchesFileNotFound => "Matches file not found.".to_owned(),
        _ => message.to_owned(),
    }
}

/// Resolves the error toast message for single-demo `AddDownload` failures.
pub fn download_demo_error_message(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::DownloadFolderNotDefined => {
            "A download folder is required. You can change it from settings."
        }
        ErrorCode::DownloadFolderNotExists => {
            "The download folder doesn't exist, please change it from the settings."
        }
        ErrorCode::MatchAlreadyInDownloadQueue => "This match is already in pending downloads.",
        ErrorCode::MatchAlreadyDownloaded => "This match is already in your downloads folder.",
        ErrorCode::DemoLinkExpired => "The download link has expired.",
        _ => "An error occurred.",
    }
}

/// Resolves the error toast message for batch `AddDownloads` failures.
pub fn download_demos_error_message(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::DownloadFolderNotDefined => {
            "A download folder is required. You can change it from settings."
        }
        ErrorCode::DownloadFolderNotExists => {
            "The download folder doesn't exist, please change it from the settings."
        }
        _ => "An error occurred.",
    }
}

/// Resolves the error message for `AddDownloadFromShareCode` failures.
pub fn share_code_error_message(error_code: ErrorCode) -> String {
    match error_code {
        ErrorCode::InvalidShareCode => "Invalid share code.".to_owned(),
        ErrorCode::DecodeShareCodeError => {
            "An error occurred while decoding the share code.".to_owned()
        }
        ErrorCode::DownloadFolderNotDefined => {
            "A download folder is required. You can change it from settings.".to_owned()
        }
        ErrorCode::DownloadFolderNotExists => {
            "The download folder doesn't exist, please change it from the settings.".to_owned()
        }
        ErrorCode::MatchAlreadyInDownloadQueue => {
            "This match is already in pending downloads.".to_owned()
        }
        ErrorCode::MatchAlreadyDownloaded => {
            "This match is already in your downloads folder.".to_owned()
        }
        ErrorCode::DemoLinkExpired => "The download link has expired.".to_owned(),
        other => get_boiler_error_message_from_error_code("An error occurred.", other),
    }
}

/// Resolves FACEIT match-fetch failure messages.
pub fn faceit_fetch_error_message(error_code: Option<ErrorCode>) -> &'static str {
    match error_code {
        Some(ErrorCode::FaceItApiForbidden) => {
            "The API returned a forbidden error, please check your API key."
        }
        Some(ErrorCode::FaceItApiUnauthorized) => {
            "The API returned an unauthorized status code, please check your API key."
        }
        Some(ErrorCode::FaceItApiInvalidRequest) => "Invalid API request.",
        Some(ErrorCode::FaceItApiError) => "The API returned an error, please re-try later.",
        _ => "An error occurred.",
    }
}

/// Resolves 5EPlay match-fetch failure messages.
pub fn five_eplay_fetch_error_message(error_code: Option<ErrorCode>) -> &'static str {
    match error_code {
        Some(ErrorCode::FiveEPlayApiInvalidRequest) => "Invalid request.",
        Some(ErrorCode::FiveEPlayApiError) => "The API returned an error, please re-try later.",
        _ => "An error occurred.",
    }
}

/// Resolves Renown match-fetch failure messages.
pub fn renown_fetch_error_message(error_code: Option<ErrorCode>) -> &'static str {
    match error_code {
        Some(ErrorCode::RenownTooManyRequests) => "Too many requests sent to the API.",
        Some(ErrorCode::RenownInvalidRequest) => "Invalid API request.",
        Some(ErrorCode::RenownApiError) => "The API returned an error, please re-try later.",
        _ => "An error occurred.",
    }
}

/// Builds `{downloadFolderPath}/{demoFileName}.dem` when a non-empty folder is configured.
pub fn get_downloaded_demo_path(
    download_folder_path: Option<&str>,
    demo_file_name: &str,
) -> Option<String> {
    let folder = download_folder_path?;
    if folder.is_empty() {
        return None;
    }
    Some(format!("{folder}/{demo_file_name}.dem"))
}

/// Mirrors `isCounterStrikeStartable(game)` (`use-counter-strike.tsx`).
pub fn is_counter_strike_startable(game: Game, is_mac: bool) -> bool {
    if is_mac {
        return game == Game::Csgo;
    }
    true
}
