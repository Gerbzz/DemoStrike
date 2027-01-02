// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/video-queue.ts

use std::collections::{HashMap, VecDeque};
use std::path::Path;

use chrono::Utc;

use super::abort_controller::{AbortController, AbortSignal};
use super::get_error_code_from_error::get_error_code_from_error;
use super::messages::{Message, ServerPushMessageName};
use super::server::WebSocketServer;
use super::types::{
    generate_uuid_v4, AddVideoPayload, ServerError, Video, VideoStatus, VideoUpdate,
};

/// Streaming callbacks reported while generating a video.
pub trait VideoGenerationCallbacks {
    fn on_game_start(&mut self);
    fn on_move_files_start(&mut self);
    fn on_sequence_start(&mut self, sequence_number: u32, sequence_position: u32);
    fn on_concatenate_sequences_start(&mut self);
}

/// Pluggable backend executing video recording/encoding for a queued `Video`.
pub trait VideoGeneratorBackend: Send + Sync {
    fn generate_video(
        &self,
        video: &Video,
        signal: &AbortSignal,
        callbacks: &mut dyn VideoGenerationCallbacks,
    ) -> Result<(), ServerError>;
}

/// Video generation queue faithfully porting `VideoQueue` from `src/server/video-queue.ts`.
pub struct VideoQueue {
    videos: VecDeque<Video>,
    current_video: Option<Video>,
    abort_controllers: HashMap<String, AbortController>,
    /// Tracks which client connection queued a video so its videos can be canceled on disconnect.
    client_id_per_video_id: HashMap<String, String>,
    is_paused: bool,
}

impl Default for VideoQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl VideoQueue {
    pub fn new() -> Self {
        Self {
            videos: VecDeque::new(),
            current_video: None,
            abort_controllers: HashMap::new(),
            client_id_per_video_id: HashMap::new(),
            is_paused: true,
        }
    }

    pub fn resume(&mut self, server: &WebSocketServer) {
        if !self.is_paused {
            return;
        }
        self.is_paused = false;
        server.send_push_message(&Message::without_payload(
            ServerPushMessageName::VideoQueueResumed,
        ));
    }

    /// Resumes the queue and immediately runs `process_queue` against `generator`.
    pub fn resume_and_process(
        &mut self,
        server: &WebSocketServer,
        generator: &dyn VideoGeneratorBackend,
    ) {
        self.resume(server);
        self.process_queue(server, generator);
    }

    pub fn pause(&mut self, server: &WebSocketServer) {
        self.is_paused = true;
        server.send_push_message(&Message::without_payload(
            ServerPushMessageName::VideoQueuePaused,
        ));
    }

    pub fn remove_videos(&mut self, ids: &[String], server: &WebSocketServer) {
        for id in ids {
            self.abort_video(id);
        }
        if let Ok(msg) = Message::from_typed(ServerPushMessageName::VideosRemovedFromQueue, &ids) {
            server.send_push_message(&msg);
        }
    }

    /// Removes all pending and in-progress videos queued by `client_id`.
    pub fn remove_videos_added_by_client(
        &mut self,
        client_id: &str,
        server: &WebSocketServer,
    ) -> Vec<String> {
        let video_ids: Vec<String> = self
            .client_id_per_video_id
            .iter()
            .filter_map(|(video_id, owner_client_id)| {
                if owner_client_id == client_id {
                    Some(video_id.clone())
                } else {
                    None
                }
            })
            .collect();

        if !video_ids.is_empty() {
            self.remove_videos(&video_ids, server);
        }

        video_ids
    }

    /// Returns `true` when a video is actively being generated OR the queue is unpaused with pending videos.
    pub fn is_busy(&self) -> bool {
        self.current_video.is_some() || (!self.is_paused && !self.videos.is_empty())
    }

    pub fn get_is_paused(&self) -> bool {
        self.is_paused
    }

    /// Adds a video to the queue (generating an id and nested output folder for new videos,
    /// or preserving `output_folder_path` when updating an existing video id).
    pub fn add_video(
        &mut self,
        partial_video: AddVideoPayload,
        client_id: Option<&str>,
        server: &WebSocketServer,
    ) -> Video {
        let is_update = partial_video.id.is_some();
        let id = partial_video.id.unwrap_or_else(generate_uuid_v4);
        let date = partial_video.date.unwrap_or_else(|| Utc::now().to_rfc3339());
        let output_folder_path = if is_update {
            partial_video.output_folder_path
        } else {
            Path::new(&partial_video.output_folder_path)
                .join(&id)
                .to_string_lossy()
                .into_owned()
        };

        let video = Video {
            id: id.clone(),
            date,
            checksum: partial_video.checksum,
            demo_path: partial_video.demo_path,
            map_name: partial_video.map_name,
            game: partial_video.game,
            tickrate: partial_video.tickrate,
            recording_system: partial_video.recording_system,
            recording_output: partial_video.recording_output,
            encoder_software: partial_video.encoder_software,
            framerate: partial_video.framerate,
            width: partial_video.width,
            height: partial_video.height,
            close_game_after_recording: partial_video.close_game_after_recording,
            keep_raw_files_on_game_error: partial_video.keep_raw_files_on_game_error,
            concatenate_sequences: partial_video.concatenate_sequences,
            output_file_name: partial_video.output_file_name,
            ffmpeg_settings: partial_video.ffmpeg_settings,
            output_folder_path,
            sequences: partial_video.sequences,
            output: String::new(),
            status: VideoStatus::Pending,
            true_view: partial_video.true_view,
            error_code: None,
            current_sequence: None,
            current_sequence_position: None,
        };

        self.videos.push_back(video.clone());
        self.abort_controllers
            .insert(id.clone(), AbortController::new());
        if let Some(cid) = client_id {
            self.client_id_per_video_id
                .insert(id.clone(), cid.to_owned());
        }

        if let Ok(msg) = Message::from_typed(ServerPushMessageName::VideoAddedToQueue, &video) {
            server.send_push_message(&msg);
        }

        video
    }

    /// Transitions the next pending video into `current_video` (status `Recording`) if not paused
    /// and nothing is currently running. Useful for step-driven execution and unit tests.
    pub fn start_next_video(&mut self, server: &WebSocketServer) -> Option<Video> {
        if self.is_paused || self.current_video.is_some() {
            return None;
        }
        let next = self.videos.pop_front()?;
        self.abort_controllers
            .insert(next.id.clone(), AbortController::new());
        self.current_video = Some(next);
        self.update_current_video_and_notify(
            VideoUpdate {
                status: Some(VideoStatus::Recording),
                ..Default::default()
            },
            server,
        );
        self.current_video.clone()
    }

    /// Drains and processes queued videos sequentially until the queue is empty or paused.
    pub fn process_queue(
        &mut self,
        server: &WebSocketServer,
        generator: &dyn VideoGeneratorBackend,
    ) {
        if self.is_paused || self.current_video.is_some() {
            return;
        }

        while !self.is_paused {
            let Some(video) = self.videos.pop_front() else {
                break;
            };
            self.current_video = Some(video.clone());
            self.process_current_video(video, server, generator);
            self.current_video = None;
        }
    }

    fn process_current_video(
        &mut self,
        video: Video,
        server: &WebSocketServer,
        generator: &dyn VideoGeneratorBackend,
    ) {
        self.update_current_video_and_notify(
            VideoUpdate {
                status: Some(VideoStatus::Recording),
                ..Default::default()
            },
            server,
        );

        let ctrl = AbortController::new();
        let signal = ctrl.signal();
        self.abort_controllers.insert(video.id.clone(), ctrl);

        let current_snapshot = self.current_video.clone().unwrap_or_else(|| video.clone());

        struct QueueCallbacks<'a> {
            queue: &'a mut VideoQueue,
            server: &'a WebSocketServer,
        }

        impl VideoGenerationCallbacks for QueueCallbacks<'_> {
            fn on_game_start(&mut self) {
                self.queue.update_current_video_and_notify(
                    VideoUpdate {
                        status: Some(VideoStatus::Recording),
                        ..Default::default()
                    },
                    self.server,
                );
            }

            fn on_move_files_start(&mut self) {
                self.queue.update_current_video_and_notify(
                    VideoUpdate {
                        status: Some(VideoStatus::MovingFiles),
                        ..Default::default()
                    },
                    self.server,
                );
            }

            fn on_sequence_start(&mut self, sequence_number: u32, sequence_position: u32) {
                self.queue.update_current_video_and_notify(
                    VideoUpdate {
                        status: Some(VideoStatus::Converting),
                        current_sequence: Some(sequence_number),
                        current_sequence_position: Some(sequence_position),
                        ..Default::default()
                    },
                    self.server,
                );
            }

            fn on_concatenate_sequences_start(&mut self) {
                self.queue.update_current_video_and_notify(
                    VideoUpdate {
                        status: Some(VideoStatus::Concatenating),
                        ..Default::default()
                    },
                    self.server,
                );
            }
        }

        let outcome = {
            let mut callbacks = QueueCallbacks {
                queue: self,
                server,
            };
            generator.generate_video(&current_snapshot, &signal, &mut callbacks)
        };

        match outcome {
            Ok(()) => {
                self.update_current_video_and_notify(
                    VideoUpdate {
                        status: Some(VideoStatus::Success),
                        ..Default::default()
                    },
                    server,
                );
            }
            Err(error) => {
                if error.is_abort() {
                    self.abort_video(&video.id);
                } else {
                    let error_code = get_error_code_from_error(&error);
                    let output = error
                        .command_output()
                        .map(str::to_owned)
                        .unwrap_or_else(|| error.to_string());
                    self.update_current_video_and_notify(
                        VideoUpdate {
                            status: Some(VideoStatus::Error),
                            output: Some(output),
                            error_code: Some(error_code),
                            ..Default::default()
                        },
                        server,
                    );
                }
            }
        }

        self.abort_controllers.remove(&video.id);
        self.client_id_per_video_id.remove(&video.id);
    }

    pub fn get_videos(&self) -> Vec<Video> {
        let mut all: Vec<Video> = self.videos.iter().cloned().collect();
        if let Some(current) = &self.current_video {
            all.push(current.clone());
        }
        all
    }

    pub fn get_abort_signal(&self, video_id: &str) -> Option<AbortSignal> {
        self.abort_controllers
            .get(video_id)
            .map(AbortController::signal)
    }

    fn abort_video(&mut self, id: &str) {
        if let Some(controller) = self.abort_controllers.remove(id) {
            controller.abort();
        }
        self.client_id_per_video_id.remove(id);

        if self.current_video.as_ref().is_some_and(|v| v.id == id) {
            self.current_video = None;
        }
        self.videos.retain(|v| v.id != id);
    }

    fn update_current_video_and_notify(
        &mut self,
        update: VideoUpdate,
        server: &WebSocketServer,
    ) {
        let Some(current) = self.current_video.as_mut() else {
            return;
        };
        if let Some(status) = update.status {
            current.status = status;
        }
        if let Some(output) = update.output {
            current.output = output;
        }
        if let Some(code) = update.error_code {
            current.error_code = Some(code);
        }
        if let Some(seq) = update.current_sequence {
            current.current_sequence = Some(seq);
        }
        if let Some(pos) = update.current_sequence_position {
            current.current_sequence_position = Some(pos);
        }

        if let Ok(msg) = Message::from_typed(ServerPushMessageName::VideoUpdated, current) {
            server.send_push_message(&msg);
        }
    }
}
