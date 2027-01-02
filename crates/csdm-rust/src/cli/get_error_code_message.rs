// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/get-error-code-message.ts

use crate::cli::types::CliErrorCode;

/// Maps every `CliErrorCode` variant to its exact user-facing CLI error message.
pub fn get_error_code_message(error_code: CliErrorCode) -> &'static str {
    match error_code {
        CliErrorCode::UnknownError => {
            "An unknown error occurred, see the log file for details."
        }
        CliErrorCode::NetworkError => {
            "A network error occurred, check your internet connection."
        }
        CliErrorCode::DemoNotFound => "Demo not found.",
        CliErrorCode::MatchNotFound => {
            "Match not found in the database, make sure the demo has been analyzed."
        }
        CliErrorCode::InvalidDemoPath => {
            "The demo path contains characters that are not supported by Counter-Strike. Move the demo in a folder that contains only Basic Latin characters, see https://cs-demo-manager.com/docs/guides/playback#cs2-demo-playback-doesnt-start-or-crashes"
        }
        CliErrorCode::InvalidDemoHeader => {
            "The demo header is invalid, the file may be corrupted."
        }
        CliErrorCode::InvalidDemoName => "The demo name is invalid.",
        CliErrorCode::InvalidMatchDate => "The match date is invalid.",
        CliErrorCode::AnalyzeCorruptedDemo => {
            "The demo is corrupted and could not be analyzed."
        }
        CliErrorCode::InsertMatchDuplicatedChecksum => {
            "The match is already in the database."
        }
        CliErrorCode::InsertRoundsError => {
            "Error while inserting the match rounds into the database."
        }
        CliErrorCode::DatabaseSchemaVersionMismatch => {
            "The database schema is outdated, start the GUI to run the migrations."
        }
        CliErrorCode::EmbeddedDatabaseBinariesNotFound => {
            "The PostgreSQL binaries bundled with the app are missing, reinstall CS Demo Manager or use an external PostgreSQL server."
        }
        CliErrorCode::EmbeddedDatabaseInitializationFailed => {
            "Failed to initialize the embedded database, see the log file for details."
        }
        CliErrorCode::EmbeddedDatabaseStartFailed => {
            "Failed to start the embedded database, see the log file for details."
        }
        CliErrorCode::EmbeddedDatabaseVersionMismatch => {
            "The embedded database files were created by a different PostgreSQL version."
        }
        CliErrorCode::StartCounterStrikeError => {
            "Failed to start the game, make sure Steam is running and you are connected."
        }
        CliErrorCode::CounterStrikeExecutableNotFound => {
            "Counter-Strike executable not found, see https://cs-demo-manager.com/docs/guides/playback#counter-strike-executable-not-found"
        }
        CliErrorCode::CustomCounterStrikeExecutableNotFound => {
            "Counter-Strike executable not found, check your app playback settings."
        }
        CliErrorCode::UnsupportedGame => {
            "This game is not supported on your operating system."
        }
        CliErrorCode::CounterStrikeAlreadyRunning => {
            "Counter-Strike is already running."
        }
        CliErrorCode::CounterStrikeNotRunning => "Counter-Strike is not running.",
        CliErrorCode::CounterStrikeNotConnected => {
            "Unable to communicate with Counter-Strike."
        }
        CliErrorCode::CounterStrikeNoResponse => {
            "Counter-Strike did not respond, please try again."
        }
        CliErrorCode::CounterStrikeVideoConfigNotFound => {
            "Counter-Strike video config file not found, make sure the game has been launched at least once from Steam."
        }
        CliErrorCode::GameError => {
            "The game crashed, see https://cs-demo-manager.com/docs/guides/playback#cs2-demo-playback-doesnt-start-or-crashes"
        }
        CliErrorCode::AccessDenied => {
            "The game process exited with an access denied error, make sure to close any anti-cheat software and retry."
        }
        CliErrorCode::SteamNotRunning => "Steam is not running.",
        CliErrorCode::HlaeNotInstalled => "HLAE is not installed.",
        CliErrorCode::HlaeError => "HLAE returned an error.",
        CliErrorCode::InvalidHlaeExecutable => "The HLAE executable is invalid.",
        CliErrorCode::VirtualDubNotInstalled => "VirtualDub is not installed.",
        CliErrorCode::VirtualDubError => "VirtualDub returned an error.",
        CliErrorCode::FfmpegNotInstalled => "FFmpeg is not installed.",
        CliErrorCode::FfmpegError => "FFmpeg returned an error.",
        CliErrorCode::InvalidFfmpegExecutable => "The FFmpeg executable is invalid.",
        CliErrorCode::NoSequencesFound => "No sequences provided.",
        CliErrorCode::NoKillsFound => "No kills found.",
        CliErrorCode::NoDeathsFound => "No deaths found.",
        CliErrorCode::NoRoundsFound => "No rounds found.",
        CliErrorCode::RoundNotFound => "Round not found.",
        CliErrorCode::PlayerNotFound => "Player not found.",
        CliErrorCode::TeamNotFound => "Team not found.",
        CliErrorCode::TeamsNotFound => "Teams not found.",
        CliErrorCode::DuplicateTeamName => "A team with this name already exists.",
        CliErrorCode::MissingPlayerSlot => {
            "This demo needs to be re-analyzed to make the camera focus work."
        }
        CliErrorCode::WavFileNotFound => "WAV file not found.",
        CliErrorCode::RawFilesNotFound => "Raw files not found.",
        CliErrorCode::BadCpuType => {
            "The executable is not compatible with your CPU architecture."
        }
        CliErrorCode::FileNotFound => "File not found.",
        CliErrorCode::DownloadFolderNotExists => {
            "The download folder does not exist."
        }
        CliErrorCode::DownloadFolderNotDefined => {
            "The download folder is not defined, set it from the GUI settings."
        }
        CliErrorCode::DecodeShareCodeError => "Failed to decode the share code.",
        CliErrorCode::InvalidShareCode => "The share code is invalid.",
        CliErrorCode::MatchAlreadyInDownloadQueue => {
            "The match is already in the download queue."
        }
        CliErrorCode::MatchAlreadyDownloaded => {
            "The match has already been downloaded."
        }
        CliErrorCode::DemoLinkExpired => "The demo link has expired.",
        CliErrorCode::WriteDemoInfoFileError => {
            "An error occurred while writing the demo information file."
        }
        CliErrorCode::ChecksumsMismatch => "The demo checksums do not match.",
        CliErrorCode::MapAlreadyExists => "This map already exists.",
        CliErrorCode::BoilerInvalidArgs => "Invalid arguments provided to boiler.",
        CliErrorCode::BoilerCommunicationFailure => {
            "Error while contacting Steam, make sure your Steam account is not currently in-game on another device, otherwise please retry later."
        }
        CliErrorCode::BoilerAlreadyConnected => {
            "You are already connected to the CS game coordinator, make sure to close CS and retry."
        }
        CliErrorCode::BoilerSteamRestartRequired => "Steam needs to be restarted.",
        CliErrorCode::BoilerSteamNotRunningOrLoggedIn => {
            "Steam is not running or the current account is not logged in."
        }
        CliErrorCode::BoilerUserNotConnected => "Steam account not connected.",
        CliErrorCode::BoilerNoMatchesFound => "No matches found.",
        CliErrorCode::BoilerWriteFileFailure => {
            "An error occurred while writing the matches file."
        }
        CliErrorCode::BoilerMatchesFileNotFound => "Matches file not found.",
        CliErrorCode::BoilerUnknownError => {
            "An unknown error occurred while communicating with Steam."
        }
        CliErrorCode::CsVoiceExtractorInvalidArgs => {
            "Invalid arguments provided to the voice extractor."
        }
        CliErrorCode::CsVoiceExtractorLoadCsgoLibError => {
            "Failed to load the Counter-Strike audio library."
        }
        CliErrorCode::CsVoiceExtractorParsingError => "Failed to parse the demo.",
        CliErrorCode::CsVoiceExtractorUnsupportedAudioCodec => {
            "Unsupported audio codec."
        }
        CliErrorCode::CsVoiceExtractorNoVoiceDataFound => {
            "No voice data found in the demo."
        }
        CliErrorCode::CsVoiceExtractorDecodingError => {
            "Error while decoding voice data."
        }
        CliErrorCode::CsVoiceExtractorCreateAudioFileError => {
            "Failed to create the audio file."
        }
        CliErrorCode::CsVoiceExtractorOpenDemoError => {
            "Failed to open the demo file."
        }
        CliErrorCode::CsVoiceExtractorUnsupportedDemoFormat => {
            "This demo format is not supported."
        }
        CliErrorCode::CsVoiceExtractorMissingLibraryFiles => {
            "Some required library files are missing."
        }
        CliErrorCode::SteamApiForbidden => {
            "The Steam API returned a forbidden error."
        }
        CliErrorCode::SteamApiError => "The Steam API returned an error.",
        CliErrorCode::SteamApiTooManyRequests => {
            "Too many requests sent to the Steam API, please retry later."
        }
        CliErrorCode::FaceItApiForbidden => {
            "The FACEIT API returned a forbidden error."
        }
        CliErrorCode::FaceItApiError => "The FACEIT API returned an error.",
        CliErrorCode::FaceItApiResourceNotFound => "Resource not found on FACEIT.",
        CliErrorCode::FaceItApiUnauthorized => "Unauthorized FACEIT API request.",
        CliErrorCode::FaceItApiInvalidRequest => "Invalid FACEIT API request.",
        CliErrorCode::FiveEPlayApiError => "The 5EPlay API returned an error.",
        CliErrorCode::FiveEPlayApiResourceNotFound => {
            "Resource not found on 5EPlay."
        }
        CliErrorCode::FiveEPlayApiInvalidRequest => "Invalid 5EPlay API request.",
        CliErrorCode::RenownApiError => "The Renown API returned an error.",
        CliErrorCode::RenownApiResourceNotFound => "Resource not found on Renown.",
        CliErrorCode::RenownTooManyRequests => {
            "Too many requests sent to the Renown API, please retry later."
        }
        CliErrorCode::RenownInvalidRequest => "Invalid Renown API request.",
        CliErrorCode::SteamAccountAlreadyIgnored => {
            "This Steam account is already ignored."
        }
        CliErrorCode::SteamAccountNotFound => "Steam account not found.",
        CliErrorCode::InvalidSteamCommunityUrl => "Invalid Steam community URL.",
        CliErrorCode::SteamAccountNameTooLong => {
            "The Steam account name is too long."
        }
        CliErrorCode::TagNameAlreadyTaken => {
            "A tag with this name already exists."
        }
        CliErrorCode::TagNameTooShort => "The tag name is too short.",
        CliErrorCode::TagNameTooLong => "The tag name is too long.",
        CliErrorCode::InvalidTagColor => "The tag color is invalid.",
        CliErrorCode::TagNotFound => "Tag not found.",
        CliErrorCode::CameraAlreadyExists => "This camera already exists.",
        CliErrorCode::InvalidBackupFile => "The backup file is invalid.",
        CliErrorCode::InvalidFileExtension => "The file extension is invalid.",
        CliErrorCode::InvalidJson => "The JSON is invalid.",
    }
}

/// Resolves a numeric error code, mirroring `assertSoftNever` fallback behavior for unknown codes.
pub fn get_error_code_message_from_u32(code: u32) -> String {
    match CliErrorCode::from_u32(code) {
        Some(known) => get_error_code_message(known).to_string(),
        None => format!("An error occurred (error code {code}), see the log file for details."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_known_and_unknown_error_codes() {
        assert_eq!(get_error_code_message(CliErrorCode::DemoNotFound), "Demo not found.");
        assert_eq!(
            get_error_code_message(CliErrorCode::NetworkError),
            "A network error occurred, check your internet connection."
        );
        assert_eq!(
            get_error_code_message_from_u32(99999),
            "An error occurred (error code 99999), see the log file for details."
        );
    }
}
