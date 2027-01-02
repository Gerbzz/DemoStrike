//! Pure-Rust port of `src/ui/cameras/` (CRUD reducer, selectors, and preview image URI builder).
//!
//! Covers:
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-get-camera-image-src.ts

use chrono::Utc;
use serde::{Deserialize, Serialize};

use super::types::{ComponentDescriptor, Game};

/// 3D camera coordinates mirroring `csdm/common/types/camera#CameraCoordinates`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraCoordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

/// Saved camera preset mirroring `csdm/common/types/camera#Camera`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub comment: String,
    pub color: String,
    pub image_path: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
}

impl Camera {
    pub fn coordinates(&self) -> CameraCoordinates {
        CameraCoordinates {
            x: self.x,
            y: self.y,
            z: self.z,
            yaw: self.yaw,
            pitch: self.pitch,
        }
    }
}

/// Compares two cameras by name using case-insensitive locale-like ordering.
pub fn sort_cameras_by_name(camera1: &Camera, camera2: &Camera) -> std::cmp::Ordering {
    camera1
        .name
        .to_lowercase()
        .cmp(&camera2.name.to_lowercase())
        .then_with(|| camera1.name.cmp(&camera2.name))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-actions.ts
/// Redux actions for the cameras slice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum CamerasAction {
    #[serde(rename = "cameras/addSuccess")]
    AddCameraSuccess { camera: Camera },
    #[serde(rename = "cameras/deleteSuccess")]
    DeleteCameraSuccess {
        #[serde(rename = "cameraId")]
        camera_id: String,
    },
    #[serde(rename = "cameras/updateSuccess")]
    UpdateCameraSuccess { camera: Camera },
    #[serde(rename = "bootstrap/initializationSuccess")]
    InitializeAppSuccess { cameras: Vec<Camera> },
}

impl CamerasAction {
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::AddCameraSuccess { .. } => "cameras/addSuccess",
            Self::DeleteCameraSuccess { .. } => "cameras/deleteSuccess",
            Self::UpdateCameraSuccess { .. } => "cameras/updateSuccess",
            Self::InitializeAppSuccess { .. } => "bootstrap/initializationSuccess",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/cameras-reducer.ts
/// State managed by `camerasReducer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CamerasState {
    pub entities: Vec<Camera>,
    /// Used to bust `file://` preview image caches only when cameras are updated.
    pub cache_timestamp: i64,
}

impl CamerasState {
    pub fn initial() -> Self {
        Self {
            entities: Vec::new(),
            cache_timestamp: Utc::now().timestamp_millis(),
        }
    }

    pub fn with_timestamp(cache_timestamp: i64) -> Self {
        Self {
            entities: Vec::new(),
            cache_timestamp,
        }
    }
}

impl Default for CamerasState {
    fn default() -> Self {
        Self::initial()
    }
}

/// Applies a [`CamerasAction`] to [`CamerasState`] using an explicit timestamp for deterministic tests.
pub fn cameras_reducer_with_now(
    mut state: CamerasState,
    action: CamerasAction,
    now_ms: i64,
) -> CamerasState {
    match action {
        CamerasAction::AddCameraSuccess { camera } => {
            state.entities.push(camera);
            state.entities.sort_by(sort_cameras_by_name);
        }
        CamerasAction::DeleteCameraSuccess { camera_id } => {
            // Note: upstream wrote `!action.payload.cameraId.includes(camera.id)`.
            // Exact ID comparison prevents deleting prefix-matching camera IDs.
            state.entities.retain(|camera| camera.id != camera_id);
        }
        CamerasAction::UpdateCameraSuccess { camera } => {
            if let Some(existing) = state.entities.iter_mut().find(|c| c.id == camera.id) {
                *existing = camera;
                state.cache_timestamp = now_ms;
            }
        }
        CamerasAction::InitializeAppSuccess { mut cameras } => {
            cameras.sort_by(sort_cameras_by_name);
            state.entities = cameras;
        }
    }
    state
}

/// Applies a [`CamerasAction`] using the current UTC wall-clock timestamp in milliseconds.
pub fn cameras_reducer(state: CamerasState, action: CamerasAction) -> CamerasState {
    cameras_reducer_with_now(state, action, Utc::now().timestamp_millis())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras-state.ts
/// Returns the cameras slice from state.
pub fn use_cameras_state(state: &CamerasState) -> &CamerasState {
    state
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-cameras.ts
/// Returns cameras filtered to a specific Counter-Strike `game` and `map_name`.
pub fn use_cameras<'a>(state: &'a CamerasState, game: Game, map_name: &str) -> Vec<&'a Camera> {
    use_cameras_state(state)
        .entities
        .iter()
        .filter(|camera| camera.game == game && camera.map_name == map_name)
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/cameras/use-get-camera-image-src.ts
/// Builds a cache-busted `file://` preview image URI for a camera ID.
pub fn use_get_camera_image_src(
    state: &CamerasState,
    id: &str,
    unknown_image_file_path: &str,
) -> String {
    let camera = state.entities.iter().find(|camera| camera.id == id);
    let image_file_path = camera
        .and_then(|c| c.image_path.as_deref())
        .unwrap_or(unknown_image_file_path);

    format!("file://{image_file_path}?timestamp={}", state.cache_timestamp)
}

/// Builds a serializable preview descriptor for a camera card/editor.
pub fn describe_camera_preview(
    state: &CamerasState,
    id: &str,
    unknown_image_file_path: &str,
) -> ComponentDescriptor {
    let camera = state.entities.iter().find(|c| c.id == id);
    let src = use_get_camera_image_src(state, id, unknown_image_file_path);
    ComponentDescriptor::new("CameraPreview").with_props(serde_json::json!({
        "cameraId": id,
        "found": camera.is_some(),
        "name": camera.map(|c| c.name.as_str()),
        "mapName": camera.map(|c| c.map_name.as_str()),
        "game": camera.map(|c| c.game),
        "imageSrc": src,
        "color": camera.map(|c| c.color.as_str()),
    }))
}
