//! Ported `node/video` helpers (57 TypeScript source files).

pub mod errors;
pub mod ffmpeg;
pub mod generation;
pub mod hlae;
pub mod output_folder;
pub mod virtual_dub;

pub use errors::{CommandError, VideoError};
pub use ffmpeg::{
    EvermeetResponse, FFMPEG_EVERMEET_RELEASE_URL, FFMPEG_GITHUB_LATEST_RELEASE_URL,
    FfmpegInstallPlan, FfmpegVersion, build_ffmpeg_command_line, build_install_ffmpeg_plan,
    check_for_ffmpeg_update, execute_ffmpeg, fetch_last_ffmpeg_version, ffmpeg_process_name,
    find_ffmpeg_version_from_github_release, get_default_ffmpeg_executable_path,
    get_default_ffmpeg_installation_path, get_ffmpeg_archive_name, get_ffmpeg_archive_url,
    get_ffmpeg_executable_path, get_ffmpeg_version_from_executable, get_installed_ffmpeg_version,
    install_ffmpeg, is_ffmpeg_installed, is_ffmpeg_update_available, kill_ffmpeg_process,
    parse_ffmpeg_version_from_stdout, split_ffmpeg_args_to_argv,
};
pub use generation::*;
pub use hlae::{
    HLAE_GITHUB_LATEST_RELEASE_URL, HLAE_PROCESS_NAME, HLAE_UPDATE_CHECK_INTERVAL_MS,
    HLAE_USER_AGENT, HlaeLaunchCommandOptions, build_hlae_ffmpeg_ini_content,
    build_hlae_launch_command, check_for_hlae_update, download_hlae, extract_hlae_release_version,
    fetch_last_hlae_release, get_default_hlae_executable_path,
    get_default_hlae_installation_folder_path, get_hlae_executable_path,
    get_hlae_executable_path_or_throw, get_hlae_folder_path, get_hlae_version_from_executable,
    get_installed_hlae_version, install_hlae, is_hlae_installed, is_hlae_update_available,
    is_valid_hlae_executable_path, kill_hlae_process, resolve_hlae_download_asset,
    trim_hlae_version_to_release_semver,
};
pub use output_folder::{
    OutputFolderResolution, get_output_folder_path, resolve_output_folder_path,
};
pub use virtual_dub::{
    VIRTUALDUB_VERSION, download_and_extract_virtual_dub, get_installed_virtual_dub_version,
    get_virtual_dub_download_url, get_virtual_dub_executable_path, get_virtual_dub_folder_path,
    get_virtual_dub_version_file_path, is_virtual_dub_installed, kill_virtual_dub_process,
    virtual_dub_executable_name,
};
