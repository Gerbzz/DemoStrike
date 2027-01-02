// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/video-queue.test.ts

use super::server::WebSocketServer;
use super::types::{
    AddVideoPayload, EncoderSoftware, FfmpegSettings, Game, RecordingOutput, RecordingSystem,
    VideoContainer, VideoStatus,
};
use super::video_queue::VideoQueue;

fn build_payload() -> AddVideoPayload {
    AddVideoPayload {
        id: None,
        date: None,
        checksum: "checksum".to_owned(),
        demo_path: "/demos/demo.dem".to_owned(),
        map_name: "de_dust2".to_owned(),
        game: Game::Cs2,
        tickrate: 64.0,
        recording_system: RecordingSystem::Hlae,
        recording_output: RecordingOutput::Video,
        encoder_software: EncoderSoftware::Ffmpeg,
        framerate: 60,
        width: 1920,
        height: 1080,
        close_game_after_recording: true,
        keep_raw_files_on_game_error: false,
        concatenate_sequences: false,
        output_file_name: "sequence-{sequenceNumber}".to_owned(),
        ffmpeg_settings: FfmpegSettings {
            custom_location_enabled: false,
            custom_executable_location: String::new(),
            audio_bitrate: 256,
            constant_rate_factor: 23,
            video_codec: "libx264".to_owned(),
            audio_codec: "aac".to_owned(),
            video_container: VideoContainer::Mp4,
            input_parameters: String::new(),
            output_parameters: String::new(),
        },
        output_folder_path: "/videos".to_owned(),
        sequences: Vec::new(),
        true_view: false,
    }
}

#[test]
fn returns_created_video_with_generated_id_and_nested_output_folder() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    let video = queue.add_video(build_payload(), None, &server);

    assert!(!video.id.is_empty());
    assert_eq!(video.status, VideoStatus::Pending);
    assert!(video.output_folder_path.contains(&video.id));
}

#[test]
fn keeps_output_folder_when_updating_existing_video() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    let mut payload = build_payload();
    payload.id = Some("existing-id".to_owned());
    let video = queue.add_video(payload, None, &server);

    assert_eq!(video.id, "existing-id");
    assert_eq!(video.output_folder_path, "/videos");
}

#[test]
fn is_not_busy_when_paused_with_pending_videos() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    queue.add_video(build_payload(), None, &server);

    assert!(queue.get_is_paused());
    assert!(!queue.is_busy());
}

#[test]
fn is_busy_while_video_is_being_processed() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    queue.add_video(build_payload(), None, &server);
    queue.resume(&server);
    let started = queue.start_next_video(&server);

    assert!(started.is_some());
    assert!(!queue.get_is_paused());
    assert!(queue.is_busy());
}

#[test]
fn removes_only_pending_videos_queued_by_given_client() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    let cli_video = queue.add_video(build_payload(), Some("cli-client-1"), &server);
    let other_cli_video = queue.add_video(build_payload(), Some("cli-client-2"), &server);
    let renderer_video = queue.add_video(build_payload(), None, &server);

    queue.remove_videos_added_by_client("cli-client-1", &server);

    let remaining_ids: Vec<String> = queue.get_videos().into_iter().map(|v| v.id).collect();
    assert!(!remaining_ids.contains(&cli_video.id));
    assert!(remaining_ids.contains(&other_cli_video.id));
    assert!(remaining_ids.contains(&renderer_video.id));
}

#[test]
fn aborts_video_being_processed_when_its_client_is_removed() {
    let server = WebSocketServer::new(false);
    let mut queue = VideoQueue::new();

    let video = queue.add_video(build_payload(), Some("cli-client-1"), &server);
    queue.resume(&server);
    let started = queue.start_next_video(&server).expect("video should start");
    let signal = queue
        .get_abort_signal(&started.id)
        .expect("abort signal should exist");
    assert_eq!(started.id, video.id);
    assert!(queue.is_busy());
    assert!(!signal.is_aborted());

    queue.remove_videos_added_by_client("cli-client-1", &server);

    assert!(signal.is_aborted());
    assert!(queue.get_videos().is_empty());
    assert!(!queue.is_busy());
}
