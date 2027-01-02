//! Port of `src/ui/settings/cameras/` (23 source files).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::types::{
    format_js_number, round_number, Camera, CameraCoordinates, ErrorCode, Game, Map,
    SelectOption, SettingsError, SettingsToast, Status,
};

/// Default camera marker color matching upstream `CameraFormProvider`.
pub const DEFAULT_CAMERA_COLOR: &str = "#2fdecf";
/// Target width (px) when resizing camera preview images.
pub const CAMERA_PREVIEW_WIDTH_PX: u32 = 800;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/extract-coordinates-from-setpos-command.ts
/// Parses coordinates from `spec_goto`, `setpos;setang`, or `setpos_exact;setang_exact`.
pub fn extract_coordinates_from_command(command: &str) -> Result<CameraCoordinates, SettingsError> {
    if command.starts_with("spec_goto") {
        let parts: Vec<&str> = command.split(' ').collect();
        if parts.len() != 6 {
            return Err(SettingsError::InvalidSpecGotoCommand);
        }
        let x = parts[1].parse::<f64>().map_err(|_| SettingsError::InvalidSpecGotoCommand)?;
        let y = parts[2].parse::<f64>().map_err(|_| SettingsError::InvalidSpecGotoCommand)?;
        let z = parts[3].parse::<f64>().map_err(|_| SettingsError::InvalidSpecGotoCommand)?;
        let pitch = parts[4].parse::<f64>().map_err(|_| SettingsError::InvalidSpecGotoCommand)?;
        let yaw = parts[5].parse::<f64>().map_err(|_| SettingsError::InvalidSpecGotoCommand)?;
        if [x, y, z, pitch, yaw].iter().any(|v| v.is_nan()) {
            return Err(SettingsError::InvalidSpecGotoCommand);
        }
        return Ok(CameraCoordinates { x, y, z, yaw, pitch });
    }

    let parts: Vec<&str> = command.split(';').collect();
    if parts.len() != 2 {
        return Err(SettingsError::InvalidSetposCommand);
    }
    let position_parts: Vec<&str> = parts[0].trim().split(' ').collect();
    if position_parts.len() != 4 {
        return Err(SettingsError::InvalidSetposCommand);
    }
    let angle_parts: Vec<&str> = parts[1].trim().split(' ').collect();
    if angle_parts.len() != 4 {
        return Err(SettingsError::InvalidSetangCommand);
    }
    let x = position_parts[1].parse::<f64>().map_err(|_| SettingsError::InvalidSetposOrSetangCommand)?;
    let y = position_parts[2].parse::<f64>().map_err(|_| SettingsError::InvalidSetposOrSetangCommand)?;
    let z = position_parts[3].parse::<f64>().map_err(|_| SettingsError::InvalidSetposOrSetangCommand)?;
    let pitch = angle_parts[1].parse::<f64>().map_err(|_| SettingsError::InvalidSetposOrSetangCommand)?;
    let yaw = angle_parts[2].parse::<f64>().map_err(|_| SettingsError::InvalidSetposOrSetangCommand)?;
    if [x, y, z, pitch, yaw].iter().any(|v| v.is_nan()) {
        return Err(SettingsError::InvalidSetposOrSetangCommand);
    }
    Ok(CameraCoordinates { x, y, z, yaw, pitch })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-form-provider.tsx
/// Form field names matching upstream `FieldName`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CameraFieldName {
    Name,
    X,
    Y,
    Z,
    Pitch,
    Yaw,
    Comment,
    Color,
    PreviewBase64,
}

impl CameraFieldName {
    pub const ALL: &'static [Self] = &[
        Self::Name,
        Self::Color,
        Self::X,
        Self::Y,
        Self::Z,
        Self::Pitch,
        Self::Yaw,
        Self::PreviewBase64,
        Self::Comment,
    ];
}

/// Initial values passed into `CameraFormProvider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraFormValues {
    pub name: String,
    pub x: String,
    pub y: String,
    pub z: String,
    pub pitch: String,
    pub yaw: String,
    pub comment: String,
    pub color: String,
    pub preview_base64: Option<String>,
}

/// Single form field holding current value and validation error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraFieldState {
    pub value: String,
    pub error: Option<String>,
}

/// Payload submitted by `CameraForm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraPayload {
    pub id: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub comment: String,
    pub preview_base64: String,
    pub color: String,
}

/// Form provider state for adding or editing a camera.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CameraFormState {
    pub id: Option<String>,
    pub game: Game,
    pub map_name: String,
    pub fields: BTreeMap<CameraFieldName, CameraFieldState>,
}

impl CameraFormState {
    pub fn new(
        id: Option<String>,
        game: Game,
        map_name: impl Into<String>,
        initial: Option<CameraFormValues>,
    ) -> Self {
        let mut fields = BTreeMap::new();
        let (name, color, x, y, z, pitch, yaw, preview, comment) = match initial {
            Some(v) => (
                v.name,
                v.color,
                v.x,
                v.y,
                v.z,
                v.pitch,
                v.yaw,
                v.preview_base64.unwrap_or_default(),
                v.comment,
            ),
            None => (
                String::new(),
                DEFAULT_CAMERA_COLOR.to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                String::new(),
                String::new(),
            ),
        };
        fields.insert(CameraFieldName::Name, CameraFieldState { value: name, error: None });
        fields.insert(CameraFieldName::Color, CameraFieldState { value: color, error: None });
        fields.insert(CameraFieldName::X, CameraFieldState { value: x, error: None });
        fields.insert(CameraFieldName::Y, CameraFieldState { value: y, error: None });
        fields.insert(CameraFieldName::Z, CameraFieldState { value: z, error: None });
        fields.insert(CameraFieldName::Pitch, CameraFieldState { value: pitch, error: None });
        fields.insert(CameraFieldName::Yaw, CameraFieldState { value: yaw, error: None });
        fields.insert(CameraFieldName::PreviewBase64, CameraFieldState { value: preview, error: None });
        fields.insert(CameraFieldName::Comment, CameraFieldState { value: comment, error: None });
        Self {
            id,
            game,
            map_name: map_name.into(),
            fields,
        }
    }

    pub fn set_field(&mut self, field: CameraFieldName, value: impl Into<String>, error: Option<String>) {
        if let Some(entry) = self.fields.get_mut(&field) {
            entry.value = value.into();
            entry.error = error;
        }
    }

    pub fn validate_field(&mut self, field: CameraFieldName) -> Option<String> {
        let value = self.fields.get(&field).map(|f| f.value.as_str()).unwrap_or("");
        let error = match field {
            CameraFieldName::Name if value.is_empty() => Some("Name is required.".to_string()),
            CameraFieldName::Color if value.is_empty() => Some("Color is required.".to_string()),
            CameraFieldName::X if value.is_empty() => Some("Coordinate X is required.".to_string()),
            CameraFieldName::Y if value.is_empty() => Some("Coordinate Y is required.".to_string()),
            CameraFieldName::Z if value.is_empty() => Some("Coordinate Z is required.".to_string()),
            CameraFieldName::Pitch if value.is_empty() => Some("Pitch is required.".to_string()),
            CameraFieldName::Yaw if value.is_empty() => Some("Yaw is required.".to_string()),
            _ => None,
        };
        if let Some(entry) = self.fields.get_mut(&field) {
            entry.error = error.clone();
        }
        error
    }

    pub fn validate(&mut self) -> bool {
        let mut is_valid = true;
        for &field in CameraFieldName::ALL {
            if self.validate_field(field).is_some() {
                is_valid = false;
            }
        }
        is_valid
    }

    pub fn try_updating_coordinates_from_game_command(&mut self, command: &str) -> bool {
        match extract_coordinates_from_command(command) {
            Ok(coords) => {
                self.set_field(CameraFieldName::X, format_js_number(coords.x), None);
                self.set_field(CameraFieldName::Y, format_js_number(coords.y), None);
                self.set_field(CameraFieldName::Z, format_js_number(coords.z), None);
                self.set_field(CameraFieldName::Pitch, format_js_number(coords.pitch), None);
                self.set_field(CameraFieldName::Yaw, format_js_number(coords.yaw), None);
                true
            }
            Err(_) => false,
        }
    }

    /// Applies rounded coordinates captured from the in-game player view.
    pub fn apply_captured_view(&mut self, preview_base64: String, coords: Option<CameraCoordinates>) {
        self.set_field(CameraFieldName::PreviewBase64, preview_base64, None);
        if let Some(c) = coords {
            self.set_field(CameraFieldName::X, format_js_number(round_number(c.x, 1)), None);
            self.set_field(CameraFieldName::Y, format_js_number(round_number(c.y, 1)), None);
            self.set_field(CameraFieldName::Z, format_js_number(round_number(c.z, 1)), None);
            self.set_field(CameraFieldName::Yaw, format_js_number(round_number(c.yaw, 1)), None);
            self.set_field(CameraFieldName::Pitch, format_js_number(round_number(c.pitch, 1)), None);
        }
    }

    pub fn field(&self, name: CameraFieldName) -> &CameraFieldState {
        &self.fields[&name]
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/use-camera-form.ts
pub fn use_camera_form(form: &CameraFormState) -> &CameraFormState {
    form
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/use-camera-form-field.ts
pub fn use_camera_form_field(form: &CameraFormState, name: CameraFieldName) -> &CameraFieldState {
    form.field(name)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-form.tsx
/// Validates the form and converts it into a `CameraPayload`.
pub fn build_camera_payload(form: &mut CameraFormState) -> Result<CameraPayload, SettingsError> {
    if !form.validate() {
        return Err(SettingsError::Validation("Camera form contains invalid fields".to_string()));
    }
    let parse_f64 = |field: CameraFieldName| -> Result<f64, SettingsError> {
        form.field(field)
            .value
            .parse::<f64>()
            .map_err(|_| SettingsError::Validation(format!("Invalid numeric value for {:?}", field)))
    };
    Ok(CameraPayload {
        id: form.id.clone(),
        name: form.field(CameraFieldName::Name).value.clone(),
        game: form.game,
        map_name: form.map_name.clone(),
        x: parse_f64(CameraFieldName::X)?,
        y: parse_f64(CameraFieldName::Y)?,
        z: parse_f64(CameraFieldName::Z)?,
        yaw: parse_f64(CameraFieldName::Yaw)?,
        pitch: parse_f64(CameraFieldName::Pitch)?,
        comment: form.field(CameraFieldName::Comment).value.clone(),
        preview_base64: form.field(CameraFieldName::PreviewBase64).value.clone(),
        color: form.field(CameraFieldName::Color).value.clone(),
    })
}

/// Maps camera capture errors to a toast message matching upstream `CameraForm`.
pub fn capture_view_error_toast(error_code: ErrorCode) -> SettingsToast {
    let msg = if error_code == ErrorCode::RawFilesNotFound {
        "Unable to generate the screenshot, make sure the game is fully loaded and you are in-game."
    } else {
        "An error occurred"
    };
    SettingsToast::error(None, msg)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-color-input.tsx
pub fn set_camera_color_field(form: &mut CameraFormState, color: impl Into<String>) {
    form.set_field(CameraFieldName::Color, color, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-coordinates-input-number.tsx
/// Handles pasting a console command or typing a coordinate value into a camera numeric input.
pub fn handle_camera_coordinate_paste(form: &mut CameraFormState, pasted_text: &str) -> bool {
    form.try_updating_coordinates_from_game_command(pasted_text)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/camera-preview-input.tsx
pub const CAMERA_PREVIEW_EXTENSIONS: &'static [&'static str] = &["png", "jpg", "jpeg"];

pub fn set_camera_preview_base64(form: &mut CameraFormState, base64: impl Into<String>) {
    form.set_field(CameraFieldName::PreviewBase64, base64, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-x-input.tsx
pub fn set_camera_x_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::X, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-y-input.tsx
pub fn set_camera_y_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::Y, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/coordinate-z-input.tsx
pub fn set_camera_z_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::Z, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/name-input.tsx
pub fn set_camera_name_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::Name, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/pitch-input.tsx
pub fn set_camera_pitch_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::Pitch, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/form/yaw-input.tsx
pub fn set_camera_yaw_field(form: &mut CameraFormState, value: impl Into<String>) {
    form.set_field(CameraFieldName::Yaw, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/add-camera-button.tsx
/// Launches the camera creation form provider state.
pub fn open_add_camera_form(game: Game, map_name: impl Into<String>) -> CameraFormState {
    CameraFormState::new(None, game, map_name, None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/add-camera-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddCameraDialogState {
    pub error: Option<String>,
    pub dialog_open: bool,
}

impl AddCameraDialogState {
    pub fn new() -> Self {
        Self { error: None, dialog_open: true }
    }

    pub fn finish_submit(&mut self, result: Result<Camera, ()>, cameras: &mut Vec<Camera>) {
        match result {
            Ok(camera) => {
                cameras.push(camera);
                self.error = None;
                self.dialog_open = false;
            }
            Err(()) => {
                self.error = Some("An error occurred".to_string());
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/edit-camera-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditCameraDialogState {
    pub camera_id: String,
    pub error: Option<String>,
    pub dialog_open: bool,
}

impl EditCameraDialogState {
    pub fn new(camera_id: impl Into<String>) -> Self {
        Self {
            camera_id: camera_id.into(),
            error: None,
            dialog_open: true,
        }
    }

    pub fn finish_submit(&mut self, result: Result<Camera, ()>, cameras: &mut [Camera]) {
        match result {
            Ok(updated) => {
                if let Some(existing) = cameras.iter_mut().find(|c| c.id == updated.id) {
                    *existing = updated;
                }
                self.error = None;
                self.dialog_open = false;
            }
            Err(()) => {
                self.error = Some("An error occurred".to_string());
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/delete-camera-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeleteCameraDialogState {
    pub camera_id: String,
    pub status: Status,
    pub dialog_open: bool,
}

impl DeleteCameraDialogState {
    pub fn new(camera_id: impl Into<String>) -> Self {
        Self {
            camera_id: camera_id.into(),
            status: Status::Idle,
            dialog_open: true,
        }
    }

    pub fn confirm_with_result(&mut self, result: Result<(), ()>, cameras: &mut Vec<Camera>) {
        self.status = Status::Loading;
        match result {
            Ok(()) => {
                cameras.retain(|c| c.id != self.camera_id);
                self.status = Status::Success;
                self.dialog_open = false;
            }
            Err(()) => {
                self.status = Status::Error;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/camera-entry.tsx
/// Formats the CS console `spec_goto` command for a camera.
pub fn format_spec_goto_command(camera: &Camera) -> String {
    format!(
        "spec_goto {} {} {} {} {}",
        format_js_number(camera.x),
        format_js_number(camera.y),
        format_js_number(camera.z),
        format_js_number(camera.pitch),
        format_js_number(camera.yaw),
    )
}

/// Builds initial form values for editing an existing camera.
pub fn camera_to_form_values(camera: &Camera, preview_base64: Option<String>) -> CameraFormValues {
    CameraFormValues {
        name: camera.name.clone(),
        x: format_js_number(camera.x),
        y: format_js_number(camera.y),
        z: format_js_number(camera.z),
        pitch: format_js_number(camera.pitch),
        yaw: format_js_number(camera.yaw),
        comment: camera.comment.clone(),
        color: camera.color.clone(),
        preview_base64,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-game-input.tsx
/// Returns selectable games for cameras settings (excludes CS2 Limited Test).
pub fn camera_game_options() -> Vec<SelectOption<Game>> {
    vec![
        SelectOption {
            value: Game::Cs2,
            label: Game::Cs2.display_name().to_string(),
        },
        SelectOption {
            value: Game::Csgo,
            label: Game::Csgo.display_name().to_string(),
        },
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-map-input.tsx
/// Returns selectable map options; empty list hides the selector upstream.
pub fn camera_map_options(maps: &[Map]) -> Vec<SelectOption<String>> {
    maps.iter()
        .map(|m| SelectOption {
            value: m.name.clone(),
            label: m.name.clone(),
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras.tsx
/// Filters cameras matching the selected game and map name.
pub fn filter_cameras_for_map<'a>(cameras: &'a [Camera], game: Game, map_name: &str) -> Vec<&'a Camera> {
    cameras
        .iter()
        .filter(|c| c.game == game && c.map_name == map_name)
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/cameras/cameras-settings.tsx
/// Picks `de_dust2` (case-insensitive) if available, else the first map, else empty string.
pub fn get_default_camera_map_name(maps: &[Map]) -> String {
    if maps.is_empty() {
        return String::new();
    }
    if let Some(dust2) = maps.iter().find(|m| m.name.eq_ignore_ascii_case("de_dust2")) {
        return dust2.name.clone();
    }
    maps[0].name.clone()
}

/// Top-level state for the Cameras settings tab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CamerasSettingsState {
    pub game: Game,
    pub map_name: String,
}

impl CamerasSettingsState {
    pub fn new(maps_for_cs2: &[Map]) -> Self {
        Self {
            game: Game::Cs2,
            map_name: get_default_camera_map_name(maps_for_cs2),
        }
    }

    pub fn change_game(&mut self, game: Game, maps_for_game: &[Map]) {
        self.game = game;
        self.map_name = get_default_camera_map_name(maps_for_game);
    }

    pub fn change_map(&mut self, map_name: impl Into<String>) {
        self.map_name = map_name.into();
    }
}
