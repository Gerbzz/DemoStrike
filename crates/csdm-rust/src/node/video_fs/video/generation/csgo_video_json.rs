// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/video/generation/create-csgo-video-json-file.ts

//! CS:GO server-plugin JSON action script builder for video recording and sequence previewing.

use super::super::super::filesystem::windows_to_unix_path_separator;
use super::super::super::types::{
    EncoderSoftware, FfmpegPresetSettings, Game, JsonActionsFileGenerator, RecordingOutput,
    RecordingSystem, Sequence, SequencePlayerOptions, format_js_number,
};
use super::super::errors::VideoError;
use super::cs2_video_json::VideoJsonActionType;
use super::sequence_paths::get_sequence_name;
use std::path::PathBuf;

/// Parameters for generating a CS:GO `<demoPath>.json` playback/recording script.
#[derive(Debug, Clone)]
pub struct CreateCsgoVideoJsonOptions {
    pub action_type: VideoJsonActionType,
    pub recording_system: RecordingSystem,
    pub recording_output: RecordingOutput,
    pub encoder_software: EncoderSoftware,
    pub output_folder_path: String,
    pub framerate: u32,
    pub demo_path: String,
    pub sequences: Vec<Sequence>,
    pub close_game_after_recording: bool,
    pub tickrate: f64,
    pub ffmpeg_settings: FfmpegPresetSettings,
}

/// Formats `<unix(outputFolderPath)>/<sequenceName>` for HLAE `mirv_streams` commands.
pub fn get_csgo_hlae_output_folder_path(output_folder_path: &str, sequence: &Sequence) -> String {
    format!(
        "{}/{}",
        windows_to_unix_path_separator(output_folder_path),
        get_sequence_name(sequence)
    )
}

/// Returns a JSON-compatible HLAE `mirv_replace_name` command wrapped in `mirv_exec`
/// so double quotes inside player names are escaped as `{QUOTE}`.
pub fn build_csgo_replace_player_name_command(player: &SequencePlayerOptions) -> String {
    let escaped = player.player_name.replace('"', "{QUOTE}");
    format!(
        "mirv_exec mirv_replace_name filter add x{} \"{}\"",
        player.steam_id, escaped
    )
}

/// Builds the complete CS:GO `JsonActionsFileGenerator` without writing to disk.
pub fn build_csgo_video_json_generator(
    options: &CreateCsgoVideoJsonOptions,
) -> JsonActionsFileGenerator {
    let mut json = JsonActionsFileGenerator::new(&options.demo_path, Game::Csgo);
    let mandatory_commands = [
        "sv_cheats 1",
        "volume 1",
        "net_graph 0",
        "host_timescale 0",
        "mirv_snd_timescale 1",
        "mirv_gameoverlay enable 0",
    ];

    let rounded_tickrate = options.tickrate.round() as i64;
    let first_actions_tick = rounded_tickrate.min(128);
    let total_sequences = options.sequences.len();

    for (i, sequence) in options.sequences.iter().enumerate() {
        for command in mandatory_commands {
            json.add_exec_command(first_actions_tick, command);
        }

        json.add_exec_command(
            first_actions_tick,
            format!(
                "cl_draw_only_deathnotices {}",
                if sequence.show_only_death_notices { 1 } else { 0 }
            ),
        );
        json.add_exec_command(
            first_actions_tick,
            format!(
                "mirv_deathmsg lifetime {}",
                format_js_number(sequence.death_notices_duration)
            ),
        );
        json.add_exec_command(1, "mirv_deathmsg filter clear");

        if sequence.player_voices_enabled {
            json.enable_player_voices(first_actions_tick);
        } else {
            json.disable_player_voices(first_actions_tick);
        }

        let setup_sequence_tick = if sequence.start_tick - rounded_tickrate > 0 {
            sequence.start_tick - rounded_tickrate
        } else {
            1
        };

        let hlae_output_folder_path =
            get_csgo_hlae_output_folder_path(&options.output_folder_path, sequence);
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
        .add_exec_command(setup_sequence_tick, "mirv_replace_name filter clear")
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
        )
        .add_exec_command(
            setup_sequence_tick,
            format!("host_framerate {}", options.framerate),
        );

        if preset_name != "afxClassic" {
            let mut preset_parameters = format!("-c:v {}", options.ffmpeg_settings.video_codec);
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
                format!("mirv_streams settings edit afxDefault settings {preset_name}"),
            );
        }

        if let Some(cfg) = &sequence.cfg {
            for command in cfg.split('\n') {
                json.add_exec_command(setup_sequence_tick, command);
            }
        }

        json.add_go_to_tick(first_actions_tick, setup_sequence_tick);

        for camera in &sequence.player_cameras {
            json.add_spec_player(camera.tick, &camera.player_steam_id);
        }

        json.add_exec_command(setup_sequence_tick, "mirv_deathmsg filter clear");
        if !sequence.players_options.is_empty() {
            json.add_exec_command(setup_sequence_tick, "mirv_deathmsg filter add block=1");
        }

        for player_options in &sequence.players_options {
            json.add_exec_command(
                setup_sequence_tick,
                build_csgo_replace_player_name_command(player_options),
            );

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

        if options.action_type == VideoJsonActionType::Record {
            if options.recording_system == RecordingSystem::Hlae {
                json.add_exec_command(sequence.start_tick, "mirv_streams add normal defaultNormal")
                    .add_exec_command(sequence.start_tick, "mirv_streams record start")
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
                json.add_exec_command(last.end_tick + 1, "quit");
            }
        } else {
            json.add_go_to_next_sequence(sequence.end_tick + rounded_tickrate);
        }
    }

    json
}

/// Builds and writes the CS:GO `<demoPath>.json` actions file to disk.
pub fn create_csgo_video_json_file(
    options: &CreateCsgoVideoJsonOptions,
) -> Result<PathBuf, VideoError> {
    let mut json = build_csgo_video_json_generator(options);
    Ok(json.write()?)
}
