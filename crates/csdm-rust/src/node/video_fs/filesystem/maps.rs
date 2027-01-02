// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/delete-map-image-files.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/ensure-maps-images-folders-exist.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-game-maps-images-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-bomb-damage-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-lower-radar-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-lower-radar-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-radar-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-radar-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-thumbnail-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-map-thumbnail-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-maps-bomb-damage-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-maps-images-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-maps-radars-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-maps-thumbnails-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-unknown-image-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-user-maps-bomb-damage-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-user-maps-images-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-user-maps-radars-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/get-user-maps-thumbnails-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/read-map-bomb-damage.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/write-map-lower-radar-file-from-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/write-map-radar-image-from-base64.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/maps/write-map-thumbnail-file.ts

//! Map radar, lower-radar, thumbnail, and gzipped bomb-damage filesystem helpers.

use super::super::types::{Game, MapBombDamage, base64_decode, base64_encode};
use super::errors::FilesystemError;
use super::gzip::gunzip;
use super::paths::{get_images_folder_path, get_user_images_folder_path};
use std::fs;
use std::path::{Path, PathBuf};

/// Returns `<static>/images/maps`.
pub fn get_maps_images_folder_path(static_folder_path: &Path) -> PathBuf {
    get_images_folder_path(static_folder_path).join("maps")
}

/// Returns `<static>/images/maps/<csgo|cs2>`.
pub fn get_game_maps_images_folder_path(game: Game, static_folder_path: &Path) -> PathBuf {
    get_maps_images_folder_path(static_folder_path).join(game.folder_name())
}

/// Returns `<static>/images/maps/<csgo|cs2>/radars`.
pub fn get_maps_radars_folder_path(game: Game, static_folder_path: &Path) -> PathBuf {
    get_game_maps_images_folder_path(game, static_folder_path).join("radars")
}

/// Returns `<static>/images/maps/<csgo|cs2>/thumbnails`.
pub fn get_maps_thumbnails_folder_path(game: Game, static_folder_path: &Path) -> PathBuf {
    get_game_maps_images_folder_path(game, static_folder_path).join("thumbnails")
}

/// Returns `<static>/images/maps/thumbnail_unknown.png`.
pub fn get_unknown_image_file_path(static_folder_path: &Path) -> PathBuf {
    get_maps_images_folder_path(static_folder_path).join("thumbnail_unknown.png")
}

/// Returns `<static>/maps/<csgo|cs2>/bomb-damage`.
pub fn get_maps_bomb_damage_folder_path(game: Game, static_folder_path: &Path) -> PathBuf {
    static_folder_path
        .join("maps")
        .join(game.folder_name())
        .join("bomb-damage")
}

/// Returns `<app>/images/maps/<csgo|cs2>`.
pub fn get_user_maps_images_folder_path(game: Game, app_folder_path: &Path) -> PathBuf {
    get_user_images_folder_path(app_folder_path)
        .join("maps")
        .join(game.folder_name())
}

/// Returns `<app>/images/maps/<csgo|cs2>/radars`.
pub fn get_user_maps_radars_folder_path(game: Game, app_folder_path: &Path) -> PathBuf {
    get_user_maps_images_folder_path(game, app_folder_path).join("radars")
}

/// Returns `<app>/images/maps/<csgo|cs2>/thumbnails`.
pub fn get_user_maps_thumbnails_folder_path(game: Game, app_folder_path: &Path) -> PathBuf {
    get_user_maps_images_folder_path(game, app_folder_path).join("thumbnails")
}

/// Returns `<app>/maps/<csgo|cs2>/bomb-damage`.
pub fn get_user_maps_bomb_damage_folder_path(game: Game, app_folder_path: &Path) -> PathBuf {
    app_folder_path
        .join("maps")
        .join(game.folder_name())
        .join("bomb-damage")
}

/// Ensures user radar and thumbnail directories exist for both CS:GO and CS2.
pub fn ensure_map_images_folders_exist(app_folder_path: &Path) -> Result<(), FilesystemError> {
    for dir in [
        get_user_maps_radars_folder_path(Game::Csgo, app_folder_path),
        get_user_maps_thumbnails_folder_path(Game::Csgo, app_folder_path),
        get_user_maps_radars_folder_path(Game::Cs2, app_folder_path),
        get_user_maps_thumbnails_folder_path(Game::Cs2, app_folder_path),
    ] {
        fs::create_dir_all(dir)?;
    }
    Ok(())
}

/// Resolves `<mapName>.png` radar path (user folder overrides static folder).
pub fn get_map_radar_file_path(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    let user_path = get_user_maps_radars_folder_path(game, app_folder_path)
        .join(format!("{map_name}.png"));
    if user_path.exists() {
        return Some(user_path);
    }
    let app_path = get_maps_radars_folder_path(game, static_folder_path)
        .join(format!("{map_name}.png"));
    app_path.exists().then_some(app_path)
}

/// Resolves `<mapName>_lower.png` lower radar path (user folder overrides static folder).
pub fn get_map_lower_radar_file_path(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    let user_path = get_user_maps_radars_folder_path(game, app_folder_path)
        .join(format!("{map_name}_lower.png"));
    if user_path.exists() {
        return Some(user_path);
    }
    let app_path = get_maps_radars_folder_path(game, static_folder_path)
        .join(format!("{map_name}_lower.png"));
    app_path.exists().then_some(app_path)
}

/// Resolves `<mapName>.png` map thumbnail path (user folder overrides static folder).
pub fn get_map_thumbnail_file_path(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    let user_path = get_user_maps_thumbnails_folder_path(game, app_folder_path)
        .join(format!("{map_name}.png"));
    if user_path.exists() {
        return Some(user_path);
    }
    let app_path = get_maps_thumbnails_folder_path(game, static_folder_path)
        .join(format!("{map_name}.png"));
    app_path.exists().then_some(app_path)
}

/// Resolves `<mapName>.json.gz` bomb damage path (user folder takes precedence over static).
pub fn get_map_bomb_damage_file_path(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<PathBuf> {
    let file_name = format!("{map_name}.json.gz");
    let folders = [
        get_user_maps_bomb_damage_folder_path(game, app_folder_path),
        get_maps_bomb_damage_folder_path(game, static_folder_path),
    ];
    for folder in folders {
        let candidate = folder.join(&file_name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

fn read_png_as_data_uri(path: Option<PathBuf>) -> Result<Option<String>, FilesystemError> {
    let Some(file_path) = path else {
        return Ok(None);
    };
    if !file_path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(file_path)?;
    Ok(Some(format!(
        "data:image/png;base64,{}",
        base64_encode(&bytes)
    )))
}

/// Reads a map radar PNG as a `data:image/png;base64,...` URI.
pub fn get_map_radar_base64(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Result<Option<String>, FilesystemError> {
    read_png_as_data_uri(get_map_radar_file_path(
        map_name,
        game,
        app_folder_path,
        static_folder_path,
    ))
}

/// Reads a map lower radar PNG as a `data:image/png;base64,...` URI.
pub fn get_map_lower_radar_base64(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Result<Option<String>, FilesystemError> {
    read_png_as_data_uri(get_map_lower_radar_file_path(
        map_name,
        game,
        app_folder_path,
        static_folder_path,
    ))
}

/// Reads a map thumbnail PNG as a `data:image/png;base64,...` URI.
pub fn get_map_thumbnail_base64(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Result<Option<String>, FilesystemError> {
    read_png_as_data_uri(get_map_thumbnail_file_path(
        map_name,
        game,
        app_folder_path,
        static_folder_path,
    ))
}

fn strip_png_prefix(base64: &str) -> &str {
    base64.strip_prefix("data:image/png;base64,").unwrap_or(base64)
}

/// Writes `<app>/images/maps/<game>/radars/<mapName>.png` from Base64.
pub fn write_map_radar_file_from_base64(
    map_name: &str,
    game: Game,
    base64: &str,
    app_folder_path: &Path,
) -> Result<PathBuf, FilesystemError> {
    let radars_folder_path = get_user_maps_radars_folder_path(game, app_folder_path);
    fs::create_dir_all(&radars_folder_path)?;
    let radar_path = radars_folder_path.join(format!("{map_name}.png"));
    let bytes = base64_decode(strip_png_prefix(base64)).map_err(FilesystemError::InvalidBase64)?;
    fs::write(&radar_path, bytes)?;
    Ok(radar_path)
}

/// Writes `<app>/images/maps/<game>/radars/<mapName>_lower.png` from Base64.
pub fn write_map_lower_radar_file_from_base64(
    map_name: &str,
    game: Game,
    base64: &str,
    app_folder_path: &Path,
) -> Result<PathBuf, FilesystemError> {
    let radars_folder_path = get_user_maps_radars_folder_path(game, app_folder_path);
    fs::create_dir_all(&radars_folder_path)?;
    let lower_radar_path = radars_folder_path.join(format!("{map_name}_lower.png"));
    let bytes = base64_decode(strip_png_prefix(base64)).map_err(FilesystemError::InvalidBase64)?;
    fs::write(&lower_radar_path, bytes)?;
    Ok(lower_radar_path)
}

/// Writes `<app>/images/maps/<game>/thumbnails/<mapName>.png` from Base64.
pub fn write_map_thumbnail_file_from_base64(
    map_name: &str,
    game: Game,
    base64: &str,
    app_folder_path: &Path,
) -> Result<PathBuf, FilesystemError> {
    let user_thumbnails_folder_path = get_user_maps_thumbnails_folder_path(game, app_folder_path);
    fs::create_dir_all(&user_thumbnails_folder_path)?;
    let thumbnail_path = user_thumbnails_folder_path.join(format!("{map_name}.png"));
    let bytes = base64_decode(strip_png_prefix(base64)).map_err(FilesystemError::InvalidBase64)?;
    fs::write(&thumbnail_path, bytes)?;
    Ok(thumbnail_path)
}

/// Removes user-stored thumbnail, radar, and lower radar images for `map_name`.
pub fn delete_map_image_files(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
) -> Result<(), FilesystemError> {
    let thumbnail_path = get_user_maps_thumbnails_folder_path(game, app_folder_path)
        .join(format!("{map_name}.png"));
    let radars_folder = get_user_maps_radars_folder_path(game, app_folder_path);
    let radar_path = radars_folder.join(format!("{map_name}.png"));
    let lower_radar_path = radars_folder.join(format!("{map_name}_lower.png"));

    for path in [thumbnail_path, radar_path, lower_radar_path] {
        if path.exists() {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

/// Reads and decompresses `<mapName>.json.gz` bomb damage data, validating `version == 1`.
///
/// Mirrors `readMapBombDamage`: returns `None` if missing, invalid gzip, invalid JSON,
/// or unsupported version.
pub fn read_map_bomb_damage(
    map_name: &str,
    game: Game,
    app_folder_path: &Path,
    static_folder_path: &Path,
) -> Option<MapBombDamage> {
    let file_path =
        get_map_bomb_damage_file_path(map_name, game, app_folder_path, static_folder_path)?;
    let compressed = fs::read(file_path).ok()?;
    let decompressed = gunzip(&compressed).ok()?;
    let data: MapBombDamage = serde_json::from_slice(&decompressed).ok()?;
    if data.version != 1 {
        return None;
    }
    Some(data)
}
