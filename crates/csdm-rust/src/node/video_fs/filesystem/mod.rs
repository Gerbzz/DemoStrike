//! Ported `node/filesystem` helpers (50 TypeScript source files).

pub mod archives;
pub mod cameras;
pub mod errors;
pub mod glob;
pub mod gzip;
pub mod images;
pub mod io;
pub mod maps;
pub mod paths;

pub use archives::{
    ArchiveCommandSpec, MAX_ARCHIVE_REDIRECTIONS, archive_filename_from_url,
    build_download_command, build_extract_xz_command, build_extract_zip_command,
    download_and_extract_xz_archive, download_and_extract_zip_archive,
};
pub use cameras::{
    delete_camera_preview_file, ensure_cameras_previews_folder_exist, get_camera_preview_base64,
    get_camera_preview_image_path, get_cameras_previews_folder_path, get_user_cameras_folder_path,
    write_camera_preview_image,
};
pub use errors::FilesystemError;
pub use glob::{GlobOptions, glob, glob_match, match_segment};
pub use gzip::{crc32, gunzip, gzip_stored};
pub use images::{
    ImageFormat, PNG_HEADER_SIGNATURE, get_image_format_from_base64, get_image_information,
    get_jpg_information, get_png_information, is_png_base64_string, parse_jpg_information,
    parse_png_information, read_image_file, strip_image_data_uri_prefix,
};
pub use io::{
    file_checksum_hex, fnv1a_64_hex, is_path_writable, move_files, move_path, write_base64_file,
    write_json_file,
};
pub use maps::{
    delete_map_image_files, ensure_map_images_folders_exist, get_game_maps_images_folder_path,
    get_map_bomb_damage_file_path, get_map_lower_radar_base64, get_map_lower_radar_file_path,
    get_map_radar_base64, get_map_radar_file_path, get_map_thumbnail_base64,
    get_map_thumbnail_file_path, get_maps_bomb_damage_folder_path, get_maps_images_folder_path,
    get_maps_radars_folder_path, get_maps_thumbnails_folder_path, get_unknown_image_file_path,
    get_user_maps_bomb_damage_folder_path, get_user_maps_images_folder_path,
    get_user_maps_radars_folder_path, get_user_maps_thumbnails_folder_path, read_map_bomb_damage,
    write_map_lower_radar_file_from_base64, write_map_radar_file_from_base64,
    write_map_thumbnail_file_from_base64,
};
pub use paths::{
    get_app_folder_path, get_images_folder_path, get_log_folder_path, get_premier_rank_image_src,
    get_premier_rank_tier, get_rank_image_src, get_static_folder_path, get_static_folder_path_from,
    get_user_images_folder_path, resolve_app_folder_path, resolve_home_dir,
    windows_to_unix_path_separator,
};
