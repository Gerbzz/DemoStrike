//! Comprehensive unit tests for `video_fs` (FFmpeg/HLAE/VirtualDub command builders,
//! CS2/CS:GO recording tick ranges, voice extractor, filesystem paths/images/gzip/glob, and OS helpers).

use super::PORTED_SOURCE_FILES;
use super::filesystem::*;
use super::os::*;
use super::types::*;
use super::video::*;
use super::voice_extractor::*;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

fn make_temp_dir(label: &str) -> PathBuf {
    let id = TEST_DIR_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "csdm_video_fs_test_{label}_{}_{id}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn sample_sequence(number: u32, start_tick: i64, end_tick: i64) -> Sequence {
    Sequence {
        number,
        start_tick,
        end_tick,
        show_x_ray: true,
        show_assists: false,
        show_only_death_notices: true,
        players_options: vec![
            SequencePlayerOptions {
                player_name: "s1mple \"GOAT\"".to_string(),
                steam_id: "76561198034202275".to_string(),
                show_kill: true,
                highlight_kill: true,
                is_voice_enabled: true,
            },
            SequencePlayerOptions {
                player_name: "ZywOo".to_string(),
                steam_id: "76561198113666193".to_string(),
                show_kill: false,
                highlight_kill: false,
                is_voice_enabled: false,
            },
        ],
        player_cameras: vec![PlayerCameraFocus {
            tick: start_tick + 10,
            player_steam_id: "76561198034202275".to_string(),
            player_name: "s1mple".to_string(),
        }],
        cameras: vec![CustomCameraFocus {
            tick: start_tick + 20,
            id: "cam-a-site".to_string(),
            name: "A Site".to_string(),
            color: "#ff0000".to_string(),
        }],
        player_voices_enabled: true,
        record_audio: true,
        death_notices_duration: 5.0,
        cfg: Some("cl_draw_hud 0\nspec_show_xray 0".to_string()),
    }
}

fn sample_ffmpeg_settings() -> FfmpegSettings {
    FfmpegSettings {
        audio_bitrate: 256,
        constant_rate_factor: 18,
        custom_location_enabled: false,
        custom_executable_location: String::new(),
        video_container: VideoContainer::Mp4,
        video_codec: "libx264".to_string(),
        audio_codec: "aac".to_string(),
        input_parameters: String::new(),
        output_parameters: String::new(),
    }
}

#[test]
fn ported_source_files_has_exact_130_unique_entries() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 130);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 130);
    assert!(PORTED_SOURCE_FILES
        .iter()
        .all(|p| p.starts_with("rust-candidate/upstream/cs-demo-manager/src/node/")));
}

#[test]
fn ffmpeg_version_parser_handles_all_upstream_patterns() {
    assert_eq!(
        parse_ffmpeg_version_from_stdout(
            "ffmpeg version n4.3.1-11-g2c887141b8-20211231 Copyright (c) 2000-2021"
        ),
        FfmpegVersion::Known("4.3.1".to_string())
    );
    assert_eq!(
        parse_ffmpeg_version_from_stdout(
            "ffmpeg version n8.0-3-g08a81b090b-20250904 Copyright (c) 2000-2025"
        ),
        FfmpegVersion::Known("8.0".to_string())
    );
    assert_eq!(
        parse_ffmpeg_version_from_stdout("ffmpeg version 4.3.1 Copyright"),
        FfmpegVersion::Known("4.3.1".to_string())
    );
    assert_eq!(
        parse_ffmpeg_version_from_stdout(
            "ffmpeg version 2025-05-05-git-f4e72eb5a3-full_build-www.gyan.dev"
        ),
        FfmpegVersion::Known("2025-05-05-git-f4e72eb5a3".to_string())
    );
    assert_eq!(
        parse_ffmpeg_version_from_stdout("unrecognized output"),
        FfmpegVersion::Unknown
    );
}

#[test]
fn ffmpeg_github_release_picks_highest_semver_per_platform() {
    let release = GitHubReleaseResponse {
        tag_name: "latest".to_string(),
        assets: vec![
            GitHubAssetResponse {
                name: "ffmpeg-n7.1-latest-win64-gpl-7.1.zip".to_string(),
                browser_download_url: "https://example.invalid/7.1.zip".to_string(),
            },
            GitHubAssetResponse {
                name: "ffmpeg-n8.0.1-latest-win64-gpl-8.0.1.zip".to_string(),
                browser_download_url: "https://example.invalid/8.0.1.zip".to_string(),
            },
            GitHubAssetResponse {
                name: "ffmpeg-n7.1-latest-linux64-gpl-7.1.tar.xz".to_string(),
                browser_download_url: "https://example.invalid/7.1.tar.xz".to_string(),
            },
        ],
    };

    assert_eq!(
        find_ffmpeg_version_from_github_release(&release, TargetPlatform::Windows).unwrap(),
        "8.0.1"
    );
    assert_eq!(
        find_ffmpeg_version_from_github_release(&release, TargetPlatform::Linux).unwrap(),
        "7.1"
    );

    let win_plan = build_install_ffmpeg_plan("8.0.1-20250904", Path::new("/app"), TargetPlatform::Windows);
    assert_eq!(win_plan.version_without_date, "8.0.1");
    assert!(!win_plan.is_xz_archive);
    assert!(win_plan.archive_url.ends_with(".zip"));

    let linux_plan = build_install_ffmpeg_plan("7.1", Path::new("/app"), TargetPlatform::Linux);
    assert!(linux_plan.is_xz_archive);
    assert!(linux_plan.archive_url.ends_with(".tar.xz"));

    let mac_plan = build_install_ffmpeg_plan("7.1", Path::new("/app"), TargetPlatform::MacOs);
    assert_eq!(
        mac_plan.archive_url,
        "https://evermeet.cx/ffmpeg/ffmpeg-7.1.zip"
    );
}

#[test]
fn ffmpeg_command_generation_for_tga_mux_audio_and_concat() {
    let seq = sample_sequence(2, 1000, 2500);

    // Raw TGA pattern differs by recording system and game
    assert_eq!(
        build_raw_tga_pattern(RecordingSystem::Hlae, Game::Cs2, &seq, Path::new("/raw")),
        PathBuf::from("/raw/%05d.tga")
    );
    assert_eq!(
        build_raw_tga_pattern(
            RecordingSystem::CounterStrike,
            Game::Csgo,
            &seq,
            Path::new("/raw")
        ),
        PathBuf::from("/raw/2-sequence%04d.tga")
    );
    assert_eq!(
        build_raw_tga_pattern(
            RecordingSystem::CounterStrike,
            Game::Cs2,
            &seq,
            Path::new("/raw")
        ),
        PathBuf::from("/raw/2-sequence%08d.tga")
    );

    // TGA -> MP4 args with audio + default CRF
    let settings = GenerateVideoWithFfmpegSettings {
        ffmpeg_executable_path: PathBuf::from("C:/app/ffmpeg/bin/ffmpeg.exe"),
        recording_system: RecordingSystem::Hlae,
        recording_output: RecordingOutput::ImagesAndVideo,
        game: Game::Cs2,
        output_folder_path: PathBuf::from("C:/videos"),
        recording_folder_path: None,
        framerate: 300,
        video_container: VideoContainer::Mp4,
        video_codec: "libx264".to_string(),
        audio_codec: "aac".to_string(),
        constant_rate_factor: 18,
        audio_bitrate: 256,
        sequence: seq.clone(),
        input_parameters: "-thread_queue_size 1024".to_string(),
        output_parameters: String::new(),
        record_audio: true,
    };

    let tga_args = build_tga_to_video_ffmpeg_args(
        &settings,
        Path::new("C:/videos/2-sequence/take0000/%05d.tga"),
        Some(Path::new("C:/videos/2-sequence/take0000/audio.wav")),
        Path::new("C:/videos/sequence-2-tick-1000-to-2500.mp4"),
    );
    assert_eq!(
        tga_args,
        vec![
            "-y",
            "-framerate 300",
            "-thread_queue_size 1024",
            "-i \"C:/videos/2-sequence/take0000/%05d.tga\"",
            "-i \"C:/videos/2-sequence/take0000/audio.wav\"",
            "-vcodec libx264",
            "-acodec aac",
            "-b:a 256K",
            "-pix_fmt yuv420p",
            "-crf 18",
            "\"C:/videos/sequence-2-tick-1000-to-2500.mp4\"",
        ]
    );

    // Audio codec extension mapping + convert args
    assert_eq!(audio_codec_extension("aac"), ".m4a");
    assert_eq!(audio_codec_extension("libmp3lame_mp3"), ".mp3");
    assert_eq!(audio_codec_extension("libopus"), ".opus");
    assert_eq!(audio_codec_extension("pcm_s16le"), ".wav");

    let mux_args = build_hlae_video_mux_args(
        Path::new("C:/videos/2-sequence/video.mp4"),
        Some(Path::new("C:/videos/2-sequence/take0000/audio.m4a")),
        Path::new("C:/videos/sequence-2-tick-1000-to-2500.mp4"),
        "",
        "-movflags +faststart",
    );
    assert!(mux_args.contains(&"-c copy".to_string()));
    assert!(mux_args.contains(&"-map 0:v:0".to_string()));
    assert!(mux_args.contains(&"-map 1:a:0".to_string()));
    assert_eq!(mux_args.last().unwrap(), "-movflags +faststart");

    // Concatenation list sorts by sequence number regardless of input order
    let seq1 = sample_sequence(1, 5000, 6000);
    let (paths, content) =
        build_concat_list_content(Path::new("/out"), &[seq.clone(), seq1], VideoContainer::Mp4);
    assert_eq!(paths.len(), 2);
    assert!(paths[0].to_string_lossy().contains("sequence-1-tick-5000-to-6000.mp4"));
    assert!(paths[1].to_string_lossy().contains("sequence-2-tick-1000-to-2500.mp4"));
    assert_eq!(content.lines().count(), 2);

    let concat_args = build_concatenate_ffmpeg_args(
        Path::new("/app/videos.txt"),
        Path::new("/out"),
        "de_mirage_highlights",
        VideoContainer::Mp4,
    );
    assert_eq!(concat_args[0], "-y");
    assert_eq!(concat_args[1], "-f concat");
    assert_eq!(concat_args[2], "-safe 0");
    assert_eq!(concat_args[4], "-c copy");
    assert!(concat_args[5].contains("de_mirage_highlights.mp4"));
}

#[test]
fn hlae_command_generation_and_pe_version_parsing() {
    let cs2_cmd = build_hlae_launch_command(&HlaeLaunchCommandOptions {
        hlae_executable_path: PathBuf::from("C:/app/hlae/hlae.exe"),
        cs_executable_path: PathBuf::from("C:/Steam/cs2.exe"),
        game: Game::Cs2,
        demo_path: Some("C:/demos/match.dem".to_string()),
        display_mode: DisplayMode::Windowed,
        width: 1920,
        height: 1080,
        additional_launch_parameters: vec!["-high".to_string()],
        user_launch_parameters: "-console".to_string(),
        hlae_parameters: Some("-customFlag".to_string()),
    });
    assert!(cs2_cmd.contains("-noGui -autoStart -noConfig -afxDisableSteamStorage"));
    assert!(cs2_cmd.contains("-customLoader"));
    assert!(cs2_cmd.contains("AfxHookSource2.dll"));
    assert!(cs2_cmd.contains("-programPath \"C:/Steam/cs2.exe\""));
    assert!(cs2_cmd.contains("+playdemo \\\"C:/demos/match.dem\\\""));
    assert!(cs2_cmd.contains("-width 1920 -height 1080 -sw"));
    assert!(cs2_cmd.ends_with("-customFlag"));

    let csgo_cmd = build_hlae_launch_command(&HlaeLaunchCommandOptions {
        hlae_executable_path: PathBuf::from("C:/app/hlae/hlae.exe"),
        cs_executable_path: PathBuf::from("C:/Steam/csgo.exe"),
        game: Game::Csgo,
        demo_path: None,
        display_mode: DisplayMode::FullscreenWindowed,
        width: 1920,
        height: 1080,
        additional_launch_parameters: vec![],
        user_launch_parameters: String::new(),
        hlae_parameters: None,
    });
    assert!(csgo_cmd.contains("-csgoLauncher"));
    assert!(csgo_cmd.contains("-csgoExe \"C:/Steam/csgo.exe\""));
    assert!(!csgo_cmd.contains("-width"));

    assert_eq!(
        build_hlae_ffmpeg_ini_content(Path::new("C:/app/ffmpeg/bin/ffmpeg.exe")),
        "[Ffmpeg]\nPath=C:/app/ffmpeg/bin/ffmpeg.exe"
    );

    // Synthetic PE buffer with embedded UTF-16LE VS_VERSION_INFO + VS_FIXEDFILEINFO
    let mut pe = vec![0u8; 16];
    for ch in "VS_VERSION_INFO".encode_utf16() {
        pe.extend_from_slice(&ch.to_le_bytes());
    }
    pe.extend_from_slice(&[0, 0]); // UTF-16LE null terminator
    pe.extend_from_slice(&[0, 0]); // 2-byte DWORD align padding
    pe.extend_from_slice(&0xFEEF_04BDu32.to_le_bytes()); // dwSignature
    pe.extend_from_slice(&0x0001_0000u32.to_le_bytes()); // dwStrucVersion
    let ms = (2u32 << 16) | 160u32; // 2.160
    let ls = (4u32 << 16) | 99u32; // 4.99
    pe.extend_from_slice(&ms.to_le_bytes());
    pe.extend_from_slice(&ls.to_le_bytes());

    let full_ver = parse_windows_exe_version_from_bytes(&pe).unwrap();
    assert_eq!(full_ver, "2.160.4.99");
    assert_eq!(trim_hlae_version_to_release_semver(&full_ver), "2.160.4");
    assert!(is_valid_hlae_executable_path(Path::new("C:/tools/HLAE.EXE")));
    assert!(!is_valid_hlae_executable_path(Path::new("C:/tools/not_hlae.exe")));
}

#[test]
fn cs2_and_csgo_video_json_tick_ranges_cameras_deathnotices_and_cfg() {
    let seq1 = sample_sequence(1, 500, 1200);
    let seq2 = sample_sequence(2, 120, 400); // tests low start_tick clamping to >= 96!

    let cameras = vec![Camera {
        id: "cam-a-site".to_string(),
        name: "A Site".to_string(),
        game: Game::Cs2,
        map_name: "de_mirage".to_string(),
        comment: String::new(),
        color: "#ff0000".to_string(),
        image_path: None,
        x: -100.0,
        y: 250.5,
        z: 64.0,
        yaw: 90.0,
        pitch: 12.5,
    }];
    let players = vec![
        PlayerWatchInfo {
            steam_id: "76561198034202275".to_string(),
            slot: 3,
            user_id: 1,
            side: 2,
        },
        PlayerWatchInfo {
            steam_id: "76561198113666193".to_string(),
            slot: 7,
            user_id: 35,
            side: 3,
        },
    ];

    let cs2_gen = build_cs2_video_json_generator(&CreateCs2VideoJsonOptions {
        action_type: VideoJsonActionType::Record,
        recording_system: RecordingSystem::Hlae,
        recording_output: RecordingOutput::Video,
        encoder_software: EncoderSoftware::FFmpeg,
        output_folder_path: "C:\\Videos\\Out".to_string(),
        framerate: 240,
        demo_path: "C:\\Demos\\test.dem".to_string(),
        sequences: vec![seq1.clone(), seq2.clone()],
        close_game_after_recording: true,
        true_view: true,
        tickrate: 64.0,
        players: players.clone(),
        cameras: cameras.clone(),
        ffmpeg_settings: FfmpegPresetSettings {
            constant_rate_factor: 18,
            video_container: VideoContainer::Mp4,
            video_codec: "libx264".to_string(),
            output_parameters: String::new(),
        },
    });

    assert_eq!(cs2_gen.file_path(), "C:/Demos/test.dem.json");
    let seqs = cs2_gen.sequences_snapshot();
    assert_eq!(seqs.len(), 2);

    // Sequence 1: setup_tick = 500 - 64 = 436, goto_tick = 435, pause_tick = 496, end_tick = 1200
    let s1 = &seqs[0].actions;
    assert!(s1.iter().any(|a| a.tick == 96 && a.cmd == "cl_demo_predict 1"));
    assert!(s1.iter().any(|a| a.tick == 96 && a.cmd == "demo_gototick 435"));
    assert!(s1.iter().any(|a| a.tick == 496 && a.cmd == "pause_playback"));
    assert!(s1.iter().any(|a| a.tick == 436 && a.cmd == "mirv_streams record name \"C:/Videos/Out/1-sequence\""));
    assert!(s1.iter().any(|a| a.tick == 436 && a.cmd.contains("csdmPreset1") && a.cmd.contains("{QUOTE}C:/Videos/Out/1-sequence\\\\video.mp4{QUOTE}")));
    assert!(s1.iter().any(|a| a.tick == 436 && a.cmd == "cl_draw_hud 0"));
    assert!(s1.iter().any(|a| a.tick == 510 && a.cmd == "spec_mode 1"));
    assert!(s1.iter().any(|a| a.tick == 510 && a.cmd == "spec_player 3"));
    assert!(s1.iter().any(|a| a.tick == 520 && a.cmd == "cl_demo_freecam 0"));
    assert!(s1.iter().any(|a| a.tick == 520 && a.cmd == "spec_goto -100 250.5 64 12.5 90"));
    assert!(s1.iter().any(|a| a.tick == 436 && a.cmd == "tv_listen_voice_indices 2")); // bit 1 for userId=1
    assert!(s1.iter().any(|a| a.tick == 436 && a.cmd == "tv_listen_voice_indices_h 0"));
    assert!(s1.iter().any(|a| a.tick == 500 && a.cmd == "mirv_streams record start"));
    assert!(s1.iter().any(|a| a.tick == 1200 && a.cmd == "mirv_streams record end"));
    assert!(s1.iter().any(|a| a.tick == 1264 && a.cmd == "go_to_next_sequence"));

    // Sequence 2: start_tick=120 -> setup=56 -> clamped to MIN_VALID_TICK(96); final sequence executes quit at 464
    let s2 = &seqs[1].actions;
    assert!(s2.iter().all(|a| a.tick >= JsonActionsFileGenerator::MIN_VALID_TICK));
    assert!(s2.iter().any(|a| a.tick == 464 && a.cmd == "quit"));

    // CS:GO JSON generation with {QUOTE} escaping and startmovie/endmovie
    let csgo_gen = build_csgo_video_json_generator(&CreateCsgoVideoJsonOptions {
        action_type: VideoJsonActionType::Record,
        recording_system: RecordingSystem::CounterStrike,
        recording_output: RecordingOutput::Images,
        encoder_software: EncoderSoftware::FFmpeg,
        output_folder_path: "C:\\Videos".to_string(),
        framerate: 120,
        demo_path: "C:\\Demos\\csgo.dem".to_string(),
        sequences: vec![seq1],
        close_game_after_recording: true,
        tickrate: 128.0,
        ffmpeg_settings: FfmpegPresetSettings {
            constant_rate_factor: 20,
            video_container: VideoContainer::Avi,
            video_codec: "libx264".to_string(),
            output_parameters: String::new(),
        },
    });
    let csgo_actions = &csgo_gen.sequences_snapshot()[0].actions;
    assert!(csgo_actions.iter().any(|a| a.tick == 128 && a.cmd == "sv_cheats 1"));
    assert!(csgo_actions.iter().any(|a| a.cmd == "mirv_exec mirv_replace_name filter add x76561198034202275 \"s1mple {QUOTE}GOAT{QUOTE}\""));
    assert!(csgo_actions.iter().any(|a| a.tick == 500 && a.cmd == "startmovie 1-sequence"));
    assert!(csgo_actions.iter().any(|a| a.tick == 1200 && a.cmd == "endmovie"));
    assert!(csgo_actions.iter().any(|a| a.tick == 1201 && a.cmd == "quit"));
    assert!(csgo_actions.iter().any(|a| a.tick == 510 && a.cmd == "spec_lock_to_accountid 76561198034202275"));
    assert!(csgo_actions.iter().any(|a| a.tick == 510 && a.cmd == "spec_player_by_accountid 76561198034202275"));
}

#[test]
fn virtual_dub_script_and_paths() {
    assert_eq!(
        sanitize_virtual_dub_path("C:\\Users\\alice/Desktop"),
        "C:\\\\Users\\\\alice\\\\Desktop"
    );
    let script = generate_virtual_dub_script(
        60,
        "C:\\\\raw\\\\00000.tga",
        Some("C:\\\\raw\\\\audio.wav"),
        1800,
        "C:\\\\out\\\\sequence-1.avi",
    );
    assert!(script.contains("VirtualDub.Open(\"C:\\\\raw\\\\00000.tga\",\"\",0);"));
    assert!(script.contains("VirtualDub.audio.SetSource(\"C:\\\\raw\\\\audio.wav\", \"\");"));
    assert!(script.contains("VirtualDub.video.SetFrameRate2(60, 1, 1);"));
    assert!(script.contains("VirtualDub.subset.AddRange(0, 1800);"));
    assert!(script.contains("VirtualDub.SaveAVI(\"C:\\\\out\\\\sequence-1.avi\");"));
    assert_eq!(
        build_virtual_dub_command_line(Path::new("C:/app/virtualdub/Veedub64.exe")),
        "\"C:/app/virtualdub/Veedub64.exe\" /s csdm.jobs /x"
    );
    assert!(get_virtual_dub_download_url(true).ends_with("VirtualDub-1.10.4-AMD64.zip"));
    assert!(get_virtual_dub_download_url(false).ends_with("VirtualDub-1.10.4.zip"));
}

#[test]
fn voice_extractor_command_and_exit_code_mapping() {
    let opts = CsgoVoiceExtractorOptions {
        demo_path: PathBuf::from("/demos/match.dem"),
        output_folder_path: PathBuf::from("/out/voices"),
        mode: ExportVoiceMode::SplitCompact,
        steam_ids: vec!["76561198000000001".into(), "76561198000000002".into()],
    };

    let mac_spec = build_csgo_voice_extractor_command(&opts, Path::new("/static"), TargetPlatform::MacOs);
    assert_eq!(mac_spec.library_path_env_var, "DYLD_LIBRARY_PATH");
    assert!(mac_spec.executable_path.ends_with("csgove"));
    assert!(mac_spec.command_line.contains("-exit-on-first-error"));
    assert!(mac_spec.command_line.contains("-mode=split-compact"));
    assert!(mac_spec.command_line.contains("-steam-ids=\"76561198000000001,76561198000000002\""));

    let win_spec = build_csgo_voice_extractor_command(&opts, Path::new("C:/static"), TargetPlatform::Windows);
    assert_eq!(win_spec.library_path_env_var, "LD_LIBRARY_PATH");
    assert!(win_spec.executable_path.ends_with("csgove.exe"));

    assert!(VoiceExtractorError::from_exit_status(Some(0), "").is_ok());
    assert_eq!(
        VoiceExtractorError::from_exit_status(Some(1), "exec: Bad CPU type in executable")
            .unwrap_err()
            .error_code(),
        ErrorCode::BadCpuType
    );
    assert_eq!(
        VoiceExtractorError::from_exit_status(Some(exit_codes::NO_VOICE_DATA_FOUND), "")
            .unwrap_err()
            .error_code(),
        ErrorCode::CsVoiceExtractorNoVoiceDataFound
    );
    assert_eq!(
        VoiceExtractorError::from_exit_status(Some(exit_codes::MISSING_LIBRARY_FILES), "")
            .unwrap_err()
            .error_code(),
        ErrorCode::CsVoiceExtractorMissingLibraryFiles
    );
}

#[test]
fn filesystem_paths_images_gzip_glob_and_maps() {
    // Platform-specific app folders
    assert_eq!(
        resolve_app_folder_path(false, TargetPlatform::Windows, Path::new("C:/Users/bob"), None),
        PathBuf::from("C:/Users/bob/.csdm")
    );
    assert_eq!(
        resolve_app_folder_path(true, TargetPlatform::MacOs, Path::new("/Users/bob"), None),
        PathBuf::from("/Users/bob/.csdm-dev")
    );
    assert_eq!(
        resolve_app_folder_path(false, TargetPlatform::Linux, Path::new("/home/bob"), None),
        PathBuf::from("/home/bob/.config/csdm")
    );
    assert_eq!(
        resolve_app_folder_path(
            true,
            TargetPlatform::Linux,
            Path::new("/home/bob"),
            Some("/xdg")
        ),
        PathBuf::from("/xdg/csdm-dev")
    );

    assert_eq!(windows_to_unix_path_separator("C:\\a\\b\\c"), "C:/a/b/c");
    assert_eq!(get_premier_rank_tier(0), 0);
    assert_eq!(get_premier_rank_tier(14_999), 2);
    assert_eq!(get_premier_rank_tier(35_000), 6);
    assert!(get_premier_rank_image_src(20_000, Path::new("/img")).ends_with("tier-4.png"));
    assert!(get_rank_image_src(18, Path::new("/img")).ends_with("18.png"));

    // Armory update CS2 WAV folder path resolution
    assert_eq!(
        resolve_cs2_startmovie_wav_folder("C:/Steam/game/csgo/csdm/movie/20250101"),
        "C:/Steam/game/csgo/movie/20250101"
    );

    // PNG binary dimension parser
    let mut png = Vec::new();
    png.extend_from_slice(&PNG_HEADER_SIGNATURE);
    png.extend_from_slice(&13u32.to_be_bytes()); // IHDR length
    png.extend_from_slice(b"IHDR");
    png.extend_from_slice(&1920u32.to_be_bytes());
    png.extend_from_slice(&1080u32.to_be_bytes());
    let png_info = parse_png_information(&png).unwrap();
    assert_eq!(png_info.width, 1920);
    assert_eq!(png_info.height, 1080);
    assert!(png_info.base64.starts_with("data:image/png;base64, "));

    // JPEG binary SOF0 parser
    let jpg: Vec<u8> = vec![
        0xff, 0xd8, // SOI
        0xff, 0xe0, 0x00, 0x04, 0x00, 0x00, // APP0 (len=4)
        0xff, 0xc0, 0x00, 0x0b, 0x08, // SOF0, len=11, precision=8
        0x02, 0xd0, // height = 720
        0x05, 0x00, // width = 1280
        0x03, 0x01, 0x11, 0x00,
    ];
    let jpg_info = parse_jpg_information(&jpg).unwrap();
    assert_eq!(jpg_info.width, 1280);
    assert_eq!(jpg_info.height, 720);
    assert!(jpg_info.base64.starts_with("data:image/jpeg;base64,"));

    // End-to-end filesystem temp dir checks: maps, bomb damage .json.gz, cameras, write_json_file, glob
    let tmp = make_temp_dir("fs_all");
    let app_dir = tmp.join("app");
    let static_dir = tmp.join("static");
    ensure_map_images_folders_exist(&app_dir).unwrap();
    ensure_cameras_previews_folder_exist(&static_dir).unwrap();

    // Write map radar & check user precedence
    let payload_b64 = format!("data:image/png;base64,{}", base64_encode(&png));
    write_map_radar_file_from_base64("de_mirage", Game::Cs2, &payload_b64, &app_dir).unwrap();
    let radar_uri = get_map_radar_base64("de_mirage", Game::Cs2, &app_dir, &static_dir)
        .unwrap()
        .unwrap();
    assert!(is_png_base64_string(&radar_uri));

    // Gzipped bomb damage round-trip
    let bomb_damage = MapBombDamage {
        version: 1,
        source_sha256: "deadbeef".to_string(),
        min_network_protocol: 14000,
        grid: MapBombDamageGrid {
            origin_x: -3200.0,
            origin_y: 1700.0,
            cell_size: 32.0,
            columns: 2,
            rows: 2,
        },
        sites: vec![MapBombDamageSite {
            letter: "A".to_string(),
            min: Vector3 { x: 0.0, y: 0.0, z: 0.0 },
            max: Vector3 { x: 100.0, y: 100.0, z: 100.0 },
            lethal_reach: 500.0,
        }],
        layers: vec![MapBombDamageLayer {
            level: "upper".to_string(),
            floor_z: "AAAAAA==".to_string(),
            distances: vec!["AAAAAA==".to_string()],
        }],
    };
    let bd_dir = get_user_maps_bomb_damage_folder_path(Game::Cs2, &app_dir);
    fs::create_dir_all(&bd_dir).unwrap();
    let bd_json = serde_json::to_vec(&bomb_damage).unwrap();
    fs::write(bd_dir.join("de_mirage.json.gz"), gzip_stored(&bd_json)).unwrap();
    let parsed_bd = read_map_bomb_damage("de_mirage", Game::Cs2, &app_dir, &static_dir).unwrap();
    assert_eq!(parsed_bd, bomb_damage);

    // write_json_file extension & JSON validation
    assert!(matches!(
        write_json_file(&tmp.join("bad.txt"), "{}"),
        Err(FilesystemError::InvalidFileExtension)
    ));
    assert!(matches!(
        write_json_file(&tmp.join("bad.json"), "{invalid"),
        Err(FilesystemError::InvalidJson)
    ));
    write_json_file(&tmp.join("good.json"), r#"{"ok":true}"#).unwrap();
    assert!(is_path_writable(&tmp.join("good.json")));
    assert_eq!(file_checksum_hex(&tmp.join("good.json")).unwrap().len(), 16);

    // Glob matching
    let found = glob(
        &["**/*.png"],
        &GlobOptions {
            cwd: app_dir.clone(),
            absolute: true,
            only_files: true,
            only_directories: false,
            deep: None,
            follow_symbolic_links: true,
        },
    )
    .unwrap();
    assert_eq!(found.len(), 1);
    assert!(found[0].ends_with("de_mirage.png"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn os_commands_and_validation_checks() {
    let win_kill = build_kill_processes_commands(&["cs2.exe", "hlae.exe"], TargetPlatform::Windows);
    assert_eq!(
        win_kill[0].to_command_line(),
        "taskkill /f /im cs2.exe /im hlae.exe"
    );

    let linux_kill = build_kill_processes_commands(&["cs2", "ffmpeg"], TargetPlatform::Linux);
    assert_eq!(linux_kill.len(), 2);
    assert_eq!(linux_kill[0].to_command_line(), "pkill -9 cs2");
    assert_eq!(linux_kill[1].to_command_line(), "pkill -9 ffmpeg");

    let reg_stdout = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    c:/program files (x86)/steam\r\n";
    assert_eq!(
        parse_reg_query_stdout(reg_stdout, "SteamPath").as_deref(),
        Some("c:/program files (x86)/steam")
    );
    assert_eq!(normalize_windows_process_stem("cs2.EXE"), "cs2");

    // Pre-flight video generation validation order
    let seq = sample_sequence(1, 1000, 2000);
    let err = assert_video_generation_is_possible(
        &AssertVideoGenerationParams {
            recording_system: RecordingSystem::Hlae,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            tickrate: 64.0,
            sequences: &[],
        },
        &VideoGenerationCheckContext {
            hlae_installed: true,
            virtual_dub_installed: true,
            ffmpeg_installed: true,
            steam_running: true,
        },
    )
    .unwrap_err();
    assert_eq!(err.error_code(), ErrorCode::NoSequencesFound);

    let err_hlae = assert_video_generation_is_possible(
        &AssertVideoGenerationParams {
            recording_system: RecordingSystem::Hlae,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            tickrate: 64.0,
            sequences: std::slice::from_ref(&seq),
        },
        &VideoGenerationCheckContext {
            hlae_installed: false,
            virtual_dub_installed: true,
            ffmpeg_installed: true,
            steam_running: true,
        },
    )
    .unwrap_err();
    assert_eq!(err_hlae.error_code(), ErrorCode::HlaeNotInstalled);

    let err_steam = assert_video_generation_is_possible(
        &AssertVideoGenerationParams {
            recording_system: RecordingSystem::CounterStrike,
            recording_output: RecordingOutput::Images,
            encoder_software: EncoderSoftware::FFmpeg,
            tickrate: 64.0,
            sequences: &[seq],
        },
        &VideoGenerationCheckContext {
            hlae_installed: false,
            virtual_dub_installed: false,
            ffmpeg_installed: false,
            steam_running: false,
        },
    )
    .unwrap_err();
    assert_eq!(err_steam.error_code(), ErrorCode::SteamNotRunning);
}

#[test]
fn orchestrator_watch_video_sequences_writes_json_and_invokes_launcher() {
    struct MockHooks {
        launched_hlae: Vec<GameLaunchRequest>,
        launched_cs: Vec<GameLaunchRequest>,
    }

    impl VideoGenerationHooks for MockHooks {
        fn check_environment(&self) -> VideoGenerationCheckContext {
            VideoGenerationCheckContext {
                hlae_installed: true,
                virtual_dub_installed: true,
                ffmpeg_installed: true,
                steam_running: true,
            }
        }
        fn fetch_cameras(&self, _game: Game) -> Result<Vec<Camera>, VideoError> {
            Ok(Vec::new())
        }
        fn fetch_match_players_slots(
            &self,
            _checksum: &str,
        ) -> Result<Vec<PlayerWatchInfo>, VideoError> {
            Ok(vec![PlayerWatchInfo {
                steam_id: "76561198034202275".to_string(),
                slot: 2,
                user_id: 4,
                side: 2,
            }])
        }
        fn delete_playback_files(&self, _demo_path: &str) -> Result<(), VideoError> {
            Ok(())
        }
        fn launch_with_hlae(
            &mut self,
            request: &GameLaunchRequest,
            _signal: &AbortSignal,
        ) -> Result<(), VideoError> {
            self.launched_hlae.push(request.clone());
            Ok(())
        }
        fn launch_counter_strike(
            &mut self,
            request: &GameLaunchRequest,
            _signal: &AbortSignal,
        ) -> Result<(), VideoError> {
            self.launched_cs.push(request.clone());
            Ok(())
        }
        fn uninstall_server_plugin(&mut self, _game: Game) -> Result<(), VideoError> {
            Ok(())
        }
    }

    let tmp = make_temp_dir("watch_orch");
    let demo_path = tmp.join("match.dem");
    let mut hooks = MockHooks {
        launched_hlae: Vec::new(),
        launched_cs: Vec::new(),
    };

    watch_video_sequences(
        &WatchVideoSequencesParameters {
            checksum: "abc123".to_string(),
            game: Game::Cs2,
            tickrate: 64.0,
            recording_system: RecordingSystem::Hlae,
            recording_output: RecordingOutput::Video,
            encoder_software: EncoderSoftware::FFmpeg,
            framerate: 60,
            width: 1920,
            height: 1080,
            close_game_after_recording: false,
            ffmpeg_settings: sample_ffmpeg_settings(),
            output_folder_path: tmp.join("out"),
            demo_path: demo_path.to_string_lossy().into_owned(),
            sequences: vec![sample_sequence(1, 1000, 1500)],
            true_view: false,
        },
        &mut hooks,
    )
    .unwrap();

    assert_eq!(hooks.launched_hlae.len(), 1);
    assert!(hooks.launched_cs.is_empty());
    let json_path = PathBuf::from(format!("{}.json", demo_path.to_string_lossy()));
    assert!(json_path.exists());
    let json_text = fs::read_to_string(&json_path).unwrap();
    // In watch mode, recording start/end commands must NOT be emitted
    assert!(!json_text.contains("\"mirv_streams record start\""));
    assert!(!json_text.contains("\"mirv_streams record end\""));
    assert!(json_text.contains("spec_player 2"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn gzip_decompresses_fixed_huffman_and_raw_file_lifecycle_works() {
    // Real RFC 1952 gzip (fixed-Huffman compressed) for "hello demostrike"
    let fixed_huffman_gz: &[u8] = &[
        0x1f, 0x8b, 0x08, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0xcb, 0x48, 0xcd, 0xc9,
        0xc9, 0x57, 0x48, 0x49, 0xcd, 0xcd, 0x2f, 0x2e, 0x29, 0xca, 0xcc, 0x4e, 0x05, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    // Verify CRC-32 + ISIZE computation matches stored round-trip too
    let stored = gzip_stored(b"hello demostrike");
    assert_eq!(gunzip(&stored).unwrap(), b"hello demostrike");
    // Patch exact CRC-32 and ISIZE for our fixed-Huffman vector ("hello demostrike")
    let mut patched = fixed_huffman_gz.to_vec();
    let expected_crc = crc32(b"hello demostrike");
    let expected_len = b"hello demostrike".len() as u32;
    let tail = patched.len() - 8;
    patched[tail..tail + 4].copy_from_slice(&expected_crc.to_le_bytes());
    patched[tail + 4..tail + 8].copy_from_slice(&expected_len.to_le_bytes());
    assert_eq!(gunzip(&patched).unwrap(), b"hello demostrike");

    // End-to-end HLAE raw file discovery, move, and cleanup
    let tmp = make_temp_dir("raw_lifecycle");
    let seq = sample_sequence(1, 500, 1000);
    let take0 = tmp.join("1-sequence").join("take0000");
    let take1 = tmp.join("1-sequence").join("take0001");
    fs::create_dir_all(&take0).unwrap();
    fs::create_dir_all(&take1).unwrap();
    fs::write(take1.join("00000.tga"), b"frame0").unwrap();
    fs::write(take1.join("00001.tga"), b"frame1").unwrap();
    fs::write(take1.join("audio.wav"), b"RIFF").unwrap();

    let raw = get_sequence_raw_files(&GetSequenceRawFilesOptions {
        recording_system: RecordingSystem::Hlae,
        recording_output: RecordingOutput::ImagesAndVideo,
        sequence: &seq,
        game: Game::Cs2,
        output_folder_path: &tmp,
        recording_folder_path: None,
        video_container: VideoContainer::Mp4,
        record_audio: true,
    })
    .unwrap();
    assert_eq!(raw.tga_files.len(), 2);
    assert!(raw.wav_file_path.as_ref().unwrap().ends_with("audio.wav"));

    move_hlae_raw_files_to_output_folder(std::slice::from_ref(&seq), &tmp, Game::Cs2).unwrap();
    assert!(tmp.join("1-sequence").join("00000.tga").exists());
    assert!(tmp.join("1-sequence").join("audio.wav").exists());

    delete_sequences_raw_files(&DeleteSequencesRawFilesParams {
        sequences: &[seq],
        game: Game::Cs2,
        recording_system: RecordingSystem::Hlae,
        output_folder_path: &tmp,
        csgo_folder_path: None,
        recording_output: RecordingOutput::ImagesAndVideo,
    })
    .unwrap();
    assert!(!take0.exists());
    assert!(!take1.exists());
    assert!(tmp.join("1-sequence").join("00000.tga").exists());

    let _ = fs::remove_dir_all(&tmp);
}
