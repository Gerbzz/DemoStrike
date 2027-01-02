// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/camera-payload.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/add-camera-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/delete-camera-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/update-camera-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/map-payload.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/add-map-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/delete-map-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/reset-maps-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/update-map-handler.ts

use serde::{Deserialize, Serialize};

use super::error::{handle_error, HandlerResult, RuntimeError};
use super::runtime::HandlerRuntime;
use super::types::{
    get_image_format_from_base64, is_png_base64_string, Camera, Game, Map,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/camera-payload.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub comment: String,
    pub color: String,
    pub preview_base64: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCameraPayload {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub comment: String,
    pub color: String,
    pub preview_base64: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/add-camera-handler.ts
pub fn add_camera_handler(
    runtime: &mut impl HandlerRuntime,
    payload: CameraPayload,
) -> HandlerResult<Camera> {
    let mut run = || -> Result<Camera, RuntimeError> {
        runtime.ensure_cameras_previews_folder_exist()?;
        let camera = runtime.insert_camera(&payload)?;
        if let Some(format) = get_image_format_from_base64(&payload.preview_base64) {
            runtime.write_camera_preview_image(&camera.id, &payload.preview_base64, format)?;
        }
        Ok(camera)
    };

    run().map_err(|err| handle_error(&err, "Error while adding camera"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/delete-camera-handler.ts
pub fn delete_camera_handler(
    runtime: &mut impl HandlerRuntime,
    camera_id: String,
) -> HandlerResult<()> {
    runtime
        .delete_camera(&camera_id)
        .map_err(|err| handle_error(&err, "Error while deleting camera"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/cameras/update-camera-handler.ts
pub fn update_camera_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateCameraPayload,
) -> HandlerResult<Camera> {
    let mut run = || -> Result<Camera, RuntimeError> {
        runtime.ensure_cameras_previews_folder_exist()?;
        let camera = runtime.update_camera(&payload)?;
        let current_preview_base64 = runtime.get_camera_preview_base64(&payload.id)?;
        if let Some(format) = get_image_format_from_base64(&payload.preview_base64)
            && current_preview_base64.as_deref() != Some(payload.preview_base64.as_str())
        {
            runtime.write_camera_preview_image(&payload.id, &payload.preview_base64, format)?;
        }
        Ok(camera)
    };

    run().map_err(|err| handle_error(&err, "Error while updating camera"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/map-payload.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub thumbnail_base64: String,
    pub radar_base64: String,
    pub lower_radar_base64: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/add-map-handler.ts
pub fn add_map_handler(
    runtime: &mut impl HandlerRuntime,
    payload: MapPayload,
) -> HandlerResult<Map> {
    let mut run = || -> Result<Map, RuntimeError> {
        runtime.ensure_map_images_folders_exist()?;
        let map = runtime.insert_map(&payload)?;
        if is_png_base64_string(&payload.thumbnail_base64) {
            runtime.write_map_thumbnail_base64(
                &payload.name,
                payload.game,
                &payload.thumbnail_base64,
            )?;
        }
        if is_png_base64_string(&payload.radar_base64) {
            runtime.write_map_radar_base64(&payload.name, payload.game, &payload.radar_base64)?;
        }
        if is_png_base64_string(&payload.lower_radar_base64) {
            runtime.write_map_lower_radar_base64(
                &payload.name,
                payload.game,
                &payload.lower_radar_base64,
            )?;
        }
        Ok(map)
    };

    run().map_err(|err| handle_error(&err, "Error while adding map"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/delete-map-handler.ts
pub fn delete_map_handler(
    runtime: &mut impl HandlerRuntime,
    map: Map,
) -> HandlerResult<()> {
    runtime
        .delete_map(&map)
        .map_err(|err| handle_error(&err, "Error while deleting map"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/reset-maps-handler.ts
pub fn reset_maps_handler(
    runtime: &mut impl HandlerRuntime,
    game: Game,
) -> HandlerResult<Vec<Map>> {
    let mut run = || -> Result<Vec<Map>, RuntimeError> {
        runtime.reset_default_maps(game)?;
        runtime.fetch_maps()
    };

    run().map_err(|err| handle_error(&err, "Error while resetting maps"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/map/update-map-handler.ts
pub fn update_map_handler(
    runtime: &mut impl HandlerRuntime,
    payload: MapPayload,
) -> HandlerResult<Map> {
    let mut run = || -> Result<Map, RuntimeError> {
        runtime.ensure_map_images_folders_exist()?;
        let updated_map = runtime.update_map(&payload)?;

        let current_thumbnail = runtime.get_map_thumbnail_base64(&payload.name, payload.game)?;
        if is_png_base64_string(&payload.thumbnail_base64)
            && current_thumbnail.as_deref() != Some(payload.thumbnail_base64.as_str())
        {
            runtime.write_map_thumbnail_base64(
                &payload.name,
                payload.game,
                &payload.thumbnail_base64,
            )?;
        }

        let current_radar = runtime.get_map_radar_base64(&payload.name, payload.game)?;
        if is_png_base64_string(&payload.radar_base64)
            && current_radar.as_deref() != Some(payload.radar_base64.as_str())
        {
            runtime.write_map_radar_base64(&payload.name, payload.game, &payload.radar_base64)?;
        }

        let current_lower_radar =
            runtime.get_map_lower_radar_base64(&payload.name, payload.game)?;
        if is_png_base64_string(&payload.lower_radar_base64)
            && current_lower_radar.as_deref() != Some(payload.lower_radar_base64.as_str())
        {
            runtime.write_map_lower_radar_base64(
                &payload.name,
                payload.game,
                &payload.lower_radar_base64,
            )?;
        }

        Ok(updated_map)
    };

    run().map_err(|err| handle_error(&err, "Error while updating map"))
}
