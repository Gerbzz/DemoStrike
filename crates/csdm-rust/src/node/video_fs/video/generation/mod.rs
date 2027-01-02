//! Ported `node/video/generation` helpers (17 TypeScript source files).

pub mod concatenate;
pub mod cs2_video_json;
pub mod csgo_video_json;
pub mod ffmpeg_video;
pub mod filename_placeholders;
pub mod move_raw_files;
pub mod orchestrator;
pub mod raw_files;
pub mod sequence_paths;
pub mod validation;
pub mod virtual_dub_video;

pub use concatenate::{
    ConcatenateVideosOptions, build_concat_list_content, build_concatenate_ffmpeg_args,
    concatenate_videos_from_sequences,
};
pub use cs2_video_json::{
    CreateCs2VideoJsonOptions, VideoJsonActionType, build_cs2_video_json_generator,
    create_cs2_video_json_file, get_cs2_hlae_output_folder_path,
};
pub use csgo_video_json::{
    CreateCsgoVideoJsonOptions, build_csgo_replace_player_name_command,
    build_csgo_video_json_generator, create_csgo_video_json_file,
    get_csgo_hlae_output_folder_path,
};
pub use ffmpeg_video::{
    GenerateVideoWithFfmpegSettings, audio_codec_extension, build_convert_game_audio_args,
    build_hlae_video_mux_args, build_raw_tga_pattern, build_tga_to_video_ffmpeg_args,
    convert_game_audio_file, generate_video_with_ffmpeg, generate_video_with_ffmpeg_from_raw,
    replace_wav_extension,
};
pub use filename_placeholders::{
    FilenamePlaceholderValues, replace_filename_placeholders, replace_filename_placeholders_at,
};
pub use move_raw_files::{
    move_hlae_raw_files_to_output_folder, move_start_movie_files_to_output_folder,
};
pub use orchestrator::{
    GameLaunchRequest, GenerateVideoParameters, VideoGenerationHooks,
    WatchVideoSequencesParameters, build_videos, generate_video, watch_video_sequences,
};
pub use raw_files::{
    DeleteSequencesRawFilesParams, GetHlaeRawFilesOptions, GetSequenceRawFilesOptions, RawFiles,
    delete_cs2_raw_files, delete_csgo_raw_files, delete_hlae_raw_files,
    delete_sequences_raw_files, delete_start_movie_raw_files, get_hlae_raw_files,
    get_hlae_take_folder_path, get_sequence_raw_files, get_start_movie_raw_files,
    resolve_cs2_startmovie_wav_folder,
};
pub use sequence_paths::{
    get_sequence_name, get_sequence_output_file_path, get_sequence_output_folder_path,
};
pub use validation::{
    AssertVideoGenerationParams, VideoGenerationCheckContext, assert_video_generation_is_possible,
};
pub use virtual_dub_video::{
    GenerateVideoWithVirtualDubSettings, VIRTUAL_DUB_SCRIPT_FILENAME,
    build_virtual_dub_command_line, execute_virtual_dub, generate_video_with_virtual_dub,
    generate_virtual_dub_script, sanitize_virtual_dub_path, write_virtual_dub_script,
};
