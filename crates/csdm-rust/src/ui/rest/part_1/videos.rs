//! Pure-Rust port of `ui/videos/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/remove-all-videos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/remove-completed-videos-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/resume-or-pause-video-queue-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-is-video-queue-paused.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-remove-videos.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-videos-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/use-videos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/video-entry.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/videos/videos.tsx

use serde::{Deserialize, Serialize};

use super::types::{
    EncoderSoftware, ErrorCode, RecordingOutput, Video, VideoSequence, VideoStatus, parse_date_utc,
};

/// State slice matching `VideosState` in `videos-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideosState {
    pub videos: Vec<Video>,
    pub is_paused: bool,
}

impl Default for VideosState {
    fn default() -> Self {
        Self {
            videos: Vec::new(),
            is_paused: true,
        }
    }
}

/// Actions matching `videos-actions.ts` plus `initializeAppSuccess`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VideosAction {
    VideoAddedToQueue(Video),
    VideosRemovedFromQueue(Vec<String>),
    VideoUpdated(Video),
    RemoveCompletedVideos,
    InitializeAppSuccess {
        videos: Vec<Video>,
        is_video_queue_paused: bool,
    },
    ResumeQueue,
    PauseQueue,
}

/// Exact port of `videosReducer` in `videos-reducer.ts`.
pub fn videos_reducer(state: &VideosState, action: VideosAction) -> VideosState {
    let mut next = state.clone();
    match action {
        VideosAction::VideoAddedToQueue(video) => {
            if !video.id.is_empty()
                && let Some(idx) = next.videos.iter().position(|v| v.id == video.id)
            {
                next.videos[idx] = video;
                return next;
            }
            next.videos.push(video);
        }
        VideosAction::VideoUpdated(video) => {
            if let Some(idx) = next.videos.iter().position(|v| v.id == video.id) {
                next.videos[idx] = video;
            }
        }
        VideosAction::VideosRemovedFromQueue(ids) => {
            next.videos.retain(|v| !ids.contains(&v.id));
        }
        VideosAction::RemoveCompletedVideos => {
            next.videos
                .retain(|v| v.status != VideoStatus::Error && v.status != VideoStatus::Success);
        }
        VideosAction::InitializeAppSuccess {
            videos,
            is_video_queue_paused,
        } => {
            next.videos = videos;
            next.is_paused = is_video_queue_paused;
        }
        VideosAction::ResumeQueue => {
            next.is_paused = false;
        }
        VideosAction::PauseQueue => {
            next.is_paused = true;
        }
    }
    next
}

/// Selector matching `useVideosState`.
pub fn select_videos_state(state: &VideosState) -> &VideosState {
    state
}

/// Selector matching `useVideoQueuePaused`.
pub fn select_is_video_queue_paused(state: &VideosState) -> bool {
    state.is_paused
}

/// Selector matching `useVideos` — sorted ascending by `video.date`.
pub fn select_videos_sorted(state: &VideosState) -> Vec<&Video> {
    let mut sorted: Vec<&Video> = state.videos.iter().collect();
    sorted.sort_by_key(|video| {
        parse_date_utc(&video.date)
            .map(|dt| dt.timestamp_millis())
            .unwrap_or(0)
    });
    sorted
}

/// Button descriptors matching the three video toolbar buttons.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoveAllVideosButtonModel {
    pub is_disabled: bool,
    pub video_ids: Vec<String>,
    pub label: &'static str,
}

pub fn build_remove_all_videos_button(
    videos: &[&Video],
    is_removing_videos: bool,
) -> RemoveAllVideosButtonModel {
    RemoveAllVideosButtonModel {
        is_disabled: is_removing_videos,
        video_ids: videos.iter().map(|v| v.id.clone()).collect(),
        label: "Remove all",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoveCompletedVideosButtonModel {
    pub label: &'static str,
    pub dispatches_remove_completed: bool,
}

pub fn build_remove_completed_videos_button() -> RemoveCompletedVideosButtonModel {
    RemoveCompletedVideosButtonModel {
        label: "Remove completed",
        dispatches_remove_completed: true,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResumeOrPauseVideoQueueButtonModel {
    pub is_paused: bool,
    pub label: &'static str,
    pub variant: &'static str,
    pub message_name: &'static str,
    pub warning_message: Option<&'static str>,
}

pub fn build_resume_or_pause_button(is_paused: bool) -> ResumeOrPauseVideoQueueButtonModel {
    ResumeOrPauseVideoQueueButtonModel {
        is_paused,
        label: if is_paused { "Resume" } else { "Pause" },
        variant: if is_paused { "primary" } else { "default" },
        message_name: if is_paused {
            "resume-video-queue"
        } else {
            "pause-video-queue"
        },
        warning_message: is_paused.then_some("The video queue is paused!"),
    }
}

/// Helper state for `useRemoveVideos`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct RemoveVideosState {
    pub is_removing_videos: bool,
    pub last_error_toast: Option<&'static str>,
}

impl RemoveVideosState {
    pub fn begin(&mut self) {
        self.is_removing_videos = true;
        self.last_error_toast = None;
    }

    pub fn finish(&mut self, succeeded: bool) {
        if !succeeded {
            self.last_error_toast = Some("An error occurred");
        }
        self.is_removing_videos = false;
    }
}

/// Status step icon kind matching `renderCurrentStepMessage` in `video-entry.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoStepIcon {
    None,
    CheckCircle,
    TimesCircle,
    Spinner,
}

/// Exact port of `getStatusMessage` in `video-entry.tsx`.
pub fn format_video_status_message(video: &Video) -> String {
    match video.status {
        VideoStatus::Pending => "Waiting…".to_string(),
        VideoStatus::Recording => "In-game recording in progress…".to_string(),
        VideoStatus::MovingFiles => "Moving final files…".to_string(),
        VideoStatus::Converting => {
            let number = video.current_sequence.unwrap_or(0);
            let position = video.current_sequence_position.unwrap_or(0);
            let sequence_count = video.sequences.len();
            format!("Generating video for sequence #{number} ({position} / {sequence_count})…")
        }
        VideoStatus::Concatenating => "Merging videos into a single file…".to_string(),
        VideoStatus::Error => "An error occurred".to_string(),
        VideoStatus::Success => "Video generation done".to_string(),
    }
}

pub fn video_step_icon(status: VideoStatus) -> VideoStepIcon {
    match status {
        VideoStatus::Pending => VideoStepIcon::None,
        VideoStatus::Success => VideoStepIcon::CheckCircle,
        VideoStatus::Error => VideoStepIcon::TimesCircle,
        VideoStatus::Recording
        | VideoStatus::MovingFiles
        | VideoStatus::Converting
        | VideoStatus::Concatenating => VideoStepIcon::Spinner,
    }
}

/// Row view model for a sequence entry inside `VideoEntry`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoSequenceRowView {
    pub number: u32,
    pub start_tick: u32,
    pub end_tick: u32,
    pub show_x_ray: bool,
    pub show_assists: bool,
    pub record_audio: bool,
    pub player_voices_enabled: bool,
    pub player_camera_count: usize,
    pub first_camera_name: Option<String>,
    pub is_current_sequence: bool,
}

/// Resolves the earliest camera (comparing first player camera vs first custom camera)
/// matching `video-entry.tsx`.
pub fn resolve_first_camera_name(sequence: &VideoSequence) -> Option<String> {
    let mut candidates: Vec<(u32, &str)> = Vec::new();
    if let Some(player_cam) = sequence.player_cameras.first() {
        candidates.push((player_cam.tick, &player_cam.player_name));
    }
    if let Some(custom_cam) = sequence.cameras.first() {
        candidates.push((custom_cam.tick, &custom_cam.name));
    }
    candidates.sort_by_key(|(tick, _)| *tick);
    candidates.first().map(|(_, name)| (*name).to_string())
}

/// Full view model matching `VideoEntry` in `video-entry.tsx`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoEntryView {
    pub id: String,
    pub map_name: String,
    pub resolution: String,
    pub framerate: u32,
    pub encoder_software: EncoderSoftware,
    pub recording_output: RecordingOutput,
    pub concatenate_sequences: bool,
    pub close_game_after_recording: bool,
    pub show_close_game_warning: bool,
    pub demo_path: String,
    pub output_folder_path: String,
    pub sequence_count: usize,
    pub status: VideoStatus,
    pub status_message: String,
    pub step_icon: VideoStepIcon,
    pub error_code: Option<ErrorCode>,
    pub show_retry_button: bool,
    pub remove_disabled: bool,
    pub sequence_rows: Vec<VideoSequenceRowView>,
    pub output: Option<String>,
}

pub fn build_video_entry_view(video: &Video, is_removing_videos: bool) -> VideoEntryView {
    let sequence_rows = video
        .sequences
        .iter()
        .map(|seq| VideoSequenceRowView {
            number: seq.number,
            start_tick: seq.start_tick,
            end_tick: seq.end_tick,
            show_x_ray: seq.show_x_ray,
            show_assists: seq.show_assists,
            record_audio: seq.record_audio,
            player_voices_enabled: seq.player_voices_enabled,
            player_camera_count: seq.player_cameras.len(),
            first_camera_name: resolve_first_camera_name(seq),
            is_current_sequence: video.status == VideoStatus::Converting
                && video.current_sequence == Some(seq.number),
        })
        .collect();

    VideoEntryView {
        id: video.id.clone(),
        map_name: video.map_name.clone(),
        resolution: format!("{}x{}", video.width, video.height),
        framerate: video.framerate,
        encoder_software: video.encoder_software,
        recording_output: video.recording_output,
        concatenate_sequences: video.concatenate_sequences,
        close_game_after_recording: video.close_game_after_recording,
        show_close_game_warning: !video.close_game_after_recording,
        demo_path: video.demo_path.clone(),
        output_folder_path: video.output_folder_path.clone(),
        sequence_count: video.sequences.len(),
        status: video.status,
        status_message: format_video_status_message(video),
        step_icon: video_step_icon(video.status),
        error_code: video.error_code,
        show_retry_button: video.status == VideoStatus::Error,
        remove_disabled: is_removing_videos,
        sequence_rows,
        output: (!video.output.is_empty()).then(|| video.output.clone()),
    }
}

/// Top-level view model matching `Videos` (`ui/videos/videos.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VideosView {
    pub empty_message: Option<&'static str>,
    pub resume_or_pause_button: Option<ResumeOrPauseVideoQueueButtonModel>,
    pub remove_completed_button: Option<RemoveCompletedVideosButtonModel>,
    pub remove_all_button: Option<RemoveAllVideosButtonModel>,
    pub entries: Vec<VideoEntryView>,
}

pub fn build_videos_view(state: &VideosState, is_removing_videos: bool) -> VideosView {
    let sorted = select_videos_sorted(state);
    if sorted.is_empty() {
        return VideosView {
            empty_message: Some("No video generation in progress."),
            resume_or_pause_button: None,
            remove_completed_button: None,
            remove_all_button: None,
            entries: Vec::new(),
        };
    }

    let entries = sorted
        .iter()
        .map(|video| build_video_entry_view(video, is_removing_videos))
        .collect();

    VideosView {
        empty_message: None,
        resume_or_pause_button: Some(build_resume_or_pause_button(state.is_paused)),
        remove_completed_button: Some(build_remove_completed_videos_button()),
        remove_all_button: Some(build_remove_all_videos_button(&sorted, is_removing_videos)),
        entries,
    }
}
