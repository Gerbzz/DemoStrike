// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/delete-camera-preview-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/ensure-cameras-previews-folders-exist.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/get-camera-preview-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/get-camera-preview-image-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/get-cameras-previews-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/get-user-cameras-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/cameras/write-camera-preview-image.ts

//! Camera preview image folder paths and read/write/delete helpers.

use super::super::types::{base64_decode, base64_encode};
use super::errors::FilesystemError;
use super::images::{ImageFormat, strip_image_data_uri_prefix};
use super::paths::{get_images_folder_path, get_user_images_folder_path};
use std::fs;
use std::path::{Path, PathBuf};

/// Returns `<static>/images/cameras`.
pub fn get_cameras_previews_folder_path(static_folder_path: &Path) -> PathBuf {
    get_images_folder_path(static_folder_path).join("cameras")
}

/// Returns `<app>/images/cameras`.
pub fn get_user_cameras_folder_path(app_folder_path: &Path) -> PathBuf {
    get_user_images_folder_path(app_folder_path).join("cameras")
}

/// Ensures the built-in cameras previews directory exists.
pub fn ensure_cameras_previews_folder_exist(
    static_folder_path: &Path,
) -> Result<(), FilesystemError> {
    fs::create_dir_all(get_cameras_previews_folder_path(static_folder_path))?;
    Ok(())
}

fn get_camera_image_path_in_user_folder(camera_id: &str, app_folder_path: &Path) -> Option<PathBuf> {
    let previews_folder_path = get_user_cameras_folder_path(app_folder_path);
    for ext in ["png", "jpg"] {
        let file_path = previews_folder_path.join(format!("{camera_id}.{ext}"));
        if file_path.exists() {
            return Some(file_path);
        }
    }
    None
}

fn get_camera_image_path_in_app_folder(
    camera_id: &str,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    let previews_folder_path = get_cameras_previews_folder_path(static_folder_path);
    let image_file_path = previews_folder_path.join(format!("{camera_id}.png"));
    image_file_path.exists().then_some(image_file_path)
}

/// Resolves the preview image path for `camera_id`, giving user folder overrides precedence
/// over bundled app previews.
pub fn get_camera_preview_image_path(
    camera_id: &str,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    if let Some(user_path) = get_camera_image_path_in_user_folder(camera_id, app_folder_path) {
        return Some(user_path);
    }
    get_camera_image_path_in_app_folder(camera_id, static_folder_path)
}

/// Reads the camera preview image for `camera_id` as a `data:image/...;base64,...` URI.
pub fn get_camera_preview_base64(
    camera_id: &str,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Result<Option<String>, FilesystemError> {
    let Some(file_path) =
        get_camera_preview_image_path(camera_id, app_folder_path, static_folder_path)
    else {
        return Ok(None);
    };

    let bytes = fs::read(&file_path)?;
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e.to_ascii_lowercase()))
        .unwrap_or_default();
    let mime_type = if matches!(ext.as_str(), ".jpg" | ".jpeg") {
        "image/jpeg"
    } else {
        "image/png"
    };
    Ok(Some(format!(
        "data:{mime_type};base64,{}",
        base64_encode(&bytes)
    )))
}

/// Writes a camera preview image decoded from Base64 into `<static>/images/cameras/<cameraId>.<ext>`.
pub fn write_camera_preview_image(
    camera_id: &str,
    base64: &str,
    format: ImageFormat,
    static_folder_path: &Path,
) -> Result<PathBuf, FilesystemError> {
    let cameras_previews_folder_path = get_cameras_previews_folder_path(static_folder_path);
    fs::create_dir_all(&cameras_previews_folder_path)?;

    let extension = format.file_extension();
    let preview_path = cameras_previews_folder_path.join(format!("{camera_id}.{extension}"));
    let raw_base64 = strip_image_data_uri_prefix(base64);
    let bytes = base64_decode(raw_base64).map_err(FilesystemError::InvalidBase64)?;
    fs::write(&preview_path, bytes)?;
    Ok(preview_path)
}

/// Deletes the resolved preview image for `camera_id` if it exists.
pub fn delete_camera_preview_file(
    camera_id: &str,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Result<(), FilesystemError> {
    if let Some(camera_preview_image_path) =
        get_camera_preview_image_path(camera_id, app_folder_path, static_folder_path)
        && camera_preview_image_path.exists()
    {
        fs::remove_file(camera_preview_image_path)?;
    }
    Ok(())
}
