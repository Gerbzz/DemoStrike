// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/create-cs2-video-json-file.ts

//! CS2 server-plugin JSON action script builder for video recording and sequence previewing.

use super::super::super::filesystem::windows_to_unix_path_separator;
use super::super::super::types::{
    Camera, EncoderSoftware, FfmpegPresetSettings, Game, JsonActionsFileGenerator, PlayerWatchInfo,
    RecordingOutput, RecordingSystem, Sequence, format_js_number, generate_player_voices_values,
};
use super::super::errors::VideoError;
use super::sequence_paths::get_sequence_name;
use std::path::PathBuf;

/// Execution mode for CS2/CS:GO video JSON scripts (`'record' | 'watch'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoJsonActionType {
    Record,
    Watch,
}

/// Parameters for generating a CS2 `<demoPath>.json` playback/recording script.
#[derive(Debug, Clone)]
pub struct CreateCs2VideoJsonOptions {
    pub action_type: VideoJsonActionType,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub output_folder_path: String,
    pub framerate: u32,
    pub demo_path: String,
    pub sequences: Vec<Sequence>,
    pub close_game_after_recording: bool,
    pub true_view: bool,
    pub tickrate: f64,
    pub players: Vec<PlayerWatchInfo>,
    pub cameras: Vec<Camera>,
    pub ffmpeg_settings: FfmpegPresetSettings,
}

/// Formats `<unix(outputFolderPath)>/<sequenceName>` for HLAE `mirv_streams` commands.
pub fn get_cs2_hlae_output_folder_path(output_folder_path: &str, sequence: &Sequence) -> String {
    format!(
        "{}/{}",
        windows_to_unix_path_separator(output_folder_path),
        get_sequence_name(sequence)
    )
}

/// Builds the complete CS2 `JsonActionsFileGenerator` without writing to disk.
pub fn build_cs2_video_json_generator(
    options: &CreateCs2VideoJsonOptions,
) -> JsonActionsFileGenerator {
    let mut json = JsonActionsFileGenerator::new(&options.demo_path, Game::Cs2);

    let mandatory_commands = [
        "sv_cheats 1".to_string(),
        "volume 1".to_string(),
        "cl_hud_telemetry_frametime_show 0".to_string(),
        "cl_hud_telemetry_net_misdelivery_show 0".to_string(),
        "cl_hud_telemetry_ping_show 0".to_string(),
        "cl_hud_telemetry_serverrecvmargin_graph_show 0".to_string(),
        "cl_trueview_show_status 0".to_string(),
        "r_show_build_info 0".to_string(),
        "mirv_streams record screen enabled 1".to_string(),
        format!("cl_demo_predict {}", if options.true_view { 1 } else { 0 }),
    ];

    let total_sequences = options.sequences.len();
    for (i, sequence) in options.sequences.iter().enumerate() {
        for command in &mandatory_commands {
            json.add_exec_command(1, command.clone());
        }

        json.add_exec_command(
            1,
            format!(
                "cl_draw_only_deathnotices {}",
                if sequence.show_only_death_notices { 1 } else { 0 }
            ),
        );
        json.add_exec_command(
            1,
            format!(
                "mirv_deathmsg lifetime {}",
                format_js_number(sequence.death_notices_duration)
            ),
        );
        json.add_exec_command(1, "mirv_deathmsg filter clear");

        if sequence.player_voices_enabled {
            json.enable_player_voices(1);
        } else {
            json.disable_player_voices(1);
        }

        let rounded_tickrate = options.tickrate.round() as i64;
        let setup_sequence_tick = (sequence.start_tick - rounded_tickrate).max(1);

        let hlae_output_folder_path =
            get_cs2_hlae_output_folder_path(&options.output_folder_path, sequence);
        let preset_name = if options.recording_output == RecordingOutput::Video
            && options.encoder_software == EncoderSoftware::FFmpeg
        {
            format!("csdmPreset{}", sequence.number)
        } else {
            "afxClassic".to_string()
        };

        json.add_exec_command(
            setup_sequence_tick,
            format!(
                "mirv_streams record startMovieWav {}",
                if sequence.record_audio { 1 } else { 0 }
            ),
        )
        .add_exec_command(
            setup_sequence_tick,
            format!("mirv_streams record name \"{hlae_output_folder_path}\""),
        )
        .add_exec_command(setup_sequence_tick, "mirv_deathmsg clear")
        .add_exec_command(
            setup_sequence_tick,
            format!("spec_show_xray {}", if sequence.show_x_ray { 1 } else { 0 }),
        )
        .add_exec_command(
            setup_sequence_tick,
            format!(
                "mp_display_kill_assists {}",
                if sequence.show_assists { 1 } else { 0 }
            ),
        );

        if preset_name != "afxClassic" {
            let mut preset_parameters = format!(
                "-c:v {} -pix_fmt yuv420p",
                options.ffmpeg_settings.video_codec
            );
            if options.ffmpeg_settings.output_parameters.is_empty() {
                preset_parameters.push_str(&format!(
                    " -crf {}",
                    options.ffmpeg_settings.constant_rate_factor
                ));
            } else {
                preset_parameters.push(' ');
                preset_parameters.push_str(&options.ffmpeg_settings.output_parameters);
            }

            json.add_exec_command(
                setup_sequence_tick,
                format!(
                    "mirv_streams settings add ffmpeg {preset_name} \"{preset_parameters} {{QUOTE}}{hlae_output_folder_path}\\\\video.{}{{QUOTE}}\"",
                    options.ffmpeg_settings.video_container.as_str()
                ),
            )
            .add_exec_command(
                setup_sequence_tick,
                format!("mirv_streams record screen settings {preset_name}"),
            );
        }

        if options.recording_system == RecordingSystem::Hlae {
            json.add_exec_command(
                setup_sequence_tick,
                format!("mirv_streams record fps {}", options.framerate),
            );
        } else {
            json.add_exec_command(
                setup_sequence_tick,
                format!("host_framerate {}", options.framerate),
            );
        }

        if let Some(cfg) = &sequence.cfg {
            for command in cfg.split('\n') {
                json.add_exec_command(setup_sequence_tick, command);
            }
        }

        // Pause playback slightly before start_tick so skipped ticks never drop startmovie/mirv_streams.
        json.add_pause_playback((sequence.start_tick - 4).max(1));

        // Jump to 1 tick before setup_sequence_tick so setup + spec_player commands reliably fire (issue #1238).
        json.add_go_to_tick(1, (setup_sequence_tick - 1).max(1));

        for camera in &sequence.player_cameras {
            if let Some(player) = options
                .players
                .iter()
                .find(|p| p.steam_id == camera.player_steam_id)
            {
                json.add_spec_player(camera.tick, player.slot);
            }
        }

        for focus in &sequence.cameras {
            if let Some(camera) = options.cameras.iter().find(|c| c.id == focus.id) {
                json.add_focus_camera(focus.tick, camera);
            }
        }

        json.add_exec_command(setup_sequence_tick, "mirv_deathmsg filter clear");
        if !sequence.players_options.is_empty() {
            json.add_exec_command(setup_sequence_tick, "mirv_deathmsg filter add block=1");
        }

        for player_options in &sequence.players_options {
            let replace_cmd = format!(
                "mirv_replace_name byXuid add x{} \"{}\"",
                player_options.steam_id, player_options.player_name
            );
            json.add_exec_command(setup_sequence_tick, replace_cmd);

            if player_options.show_kill {
                json.add_exec_command(
                    setup_sequence_tick,
                    format!(
                        "mirv_deathmsg filter add attackerMatch=x{} attackerIsLocal={} block=0",
                        player_options.steam_id,
                        if player_options.highlight_kill { "1" } else { "0" }
                    ),
                );
            }
        }

        let players_with_voice: Vec<_> = sequence
            .players_options
            .iter()
            .filter(|po| po.is_voice_enabled)
            .collect();
        if sequence.player_voices_enabled
            && !players_with_voice.is_empty()
            && players_with_voice.len() != sequence.players_options.len()
        {
            let mut user_ids = Vec::new();
            for po in players_with_voice {
                if let Some(player) = options.players.iter().find(|p| p.steam_id == po.steam_id) {
                    user_ids.push(player.user_id);
                }
            }
            let voices = generate_player_voices_values(&user_ids);
            json.add_exec_command(
                setup_sequence_tick,
                format!("tv_listen_voice_indices {}", voices.value_low),
            );
            json.add_exec_command(
                setup_sequence_tick,
                format!("tv_listen_voice_indices_h {}", voices.value_high),
            );
        }

        if options.action_type == VideoJsonActionType::Record {
            if options.recording_system == RecordingSystem::Hlae {
                json.add_exec_command(sequence.start_tick, "mirv_streams record start")
                    .add_exec_command(sequence.end_tick, "mirv_streams record end");
            } else {
                json.add_exec_command(
                    sequence.start_tick,
                    format!("startmovie {}", get_sequence_name(sequence)),
                )
                .add_exec_command(sequence.end_tick, "endmovie");
            }
        }

        if options.close_game_after_recording && i == total_sequences - 1 {
            if let Some(last) = options.sequences.last() {
                json.add_exec_command(last.end_tick + 64, "quit");
            }
        } else {
            json.add_go_to_next_sequence(sequence.end_tick + 64);
        }
    }

    json
}

/// Builds and writes the CS2 `<demoPath>.json` actions file to disk.
pub fn create_cs2_video_json_file(
    options: &CreateCs2VideoJsonOptions,
) -> Result<PathBuf, VideoError> {
    let mut json = build_cs2_video_json_generator(options);
    Ok(json.write()?)
}
