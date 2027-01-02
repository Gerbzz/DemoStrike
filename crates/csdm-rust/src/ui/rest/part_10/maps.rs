//! Port of `src/ui/settings/maps/` (20 source files).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::types::{
    format_js_number, ErrorCode, Game, ImageInfo, Map, SelectOption, SettingsError, Status,
};

/// Maximum thumbnail PNG width in pixels matching upstream `ThumbnailInput`.
pub const MAX_THUMBNAIL_WIDTH_PX: u32 = 600;
/// Maximum thumbnail PNG height in pixels matching upstream `ThumbnailInput`.
pub const MAX_THUMBNAIL_HEIGHT_PX: u32 = 340;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/map-form-provider.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MapFieldName {
    Name,
    PosX,
    PosY,
    ThresholdZ,
    Scale,
    ThumbnailBase64,
    RadarBase64,
    LowerRadarBase64,
}

impl MapFieldName {
    pub const ALL: &'static [Self] = &[
        Self::Name,
        Self::PosX,
        Self::PosY,
        Self::ThresholdZ,
        Self::Scale,
        Self::RadarBase64,
        Self::LowerRadarBase64,
        Self::ThumbnailBase64,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapFormValues {
    pub name: String,
    pub pos_x: String,
    pub pos_y: String,
    pub threshold_z: String,
    pub scale: String,
    pub thumbnail_base64: Option<String>,
    pub radar_base64: Option<String>,
    pub lower_radar_base64: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapFieldState {
    pub value: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPayload {
    pub id: Option<String>,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_base64: String,
    pub lower_radar_base64: String,
    pub thumbnail_base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapFormState {
    pub id: Option<String>,
    pub game: Game,
    pub fields: BTreeMap<MapFieldName, MapFieldState>,
}

impl MapFormState {
    pub fn new(id: Option<String>, game: Game, initial: Option<MapFormValues>) -> Self {
        let mut fields = BTreeMap::new();
        let (name, pos_x, pos_y, threshold_z, scale, radar, lower_radar, thumb) = match initial {
            Some(v) => (
                v.name,
                v.pos_x,
                v.pos_y,
                v.threshold_z,
                v.scale,
                v.radar_base64.unwrap_or_default(),
                v.lower_radar_base64.unwrap_or_default(),
                v.thumbnail_base64.unwrap_or_default(),
            ),
            None => (
                String::new(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                String::new(),
                String::new(),
                String::new(),
            ),
        };
        fields.insert(MapFieldName::Name, MapFieldState { value: name, error: None });
        fields.insert(MapFieldName::PosX, MapFieldState { value: pos_x, error: None });
        fields.insert(MapFieldName::PosY, MapFieldState { value: pos_y, error: None });
        fields.insert(MapFieldName::ThresholdZ, MapFieldState { value: threshold_z, error: None });
        fields.insert(MapFieldName::Scale, MapFieldState { value: scale, error: None });
        fields.insert(MapFieldName::RadarBase64, MapFieldState { value: radar, error: None });
        fields.insert(MapFieldName::LowerRadarBase64, MapFieldState { value: lower_radar, error: None });
        fields.insert(MapFieldName::ThumbnailBase64, MapFieldState { value: thumb, error: None });
        Self { id, game, fields }
    }

    pub fn set_field(&mut self, field: MapFieldName, value: impl Into<String>, error: Option<String>) {
        if let Some(entry) = self.fields.get_mut(&field) {
            entry.value = value.into();
            entry.error = error;
        }
    }

    pub fn validate_field(&mut self, field: MapFieldName) -> Option<String> {
        let value = self.fields.get(&field).map(|f| f.value.as_str()).unwrap_or("");
        let error = match field {
            MapFieldName::Name if value.is_empty() => Some("Name is required.".to_string()),
            MapFieldName::PosX if value.is_empty() => Some("Coordinate X is required.".to_string()),
            MapFieldName::PosY if value.is_empty() => Some("Coordinate Y is required.".to_string()),
            MapFieldName::ThresholdZ if value.is_empty() => Some("Threshold Z is required.".to_string()),
            MapFieldName::Scale if value.is_empty() => Some("Scale is required.".to_string()),
            _ => None,
        };
        if let Some(entry) = self.fields.get_mut(&field) {
            entry.error = error.clone();
        }
        error
    }

    pub fn validate(&self) -> bool {
        for &field in MapFieldName::ALL {
            let value = self.fields.get(&field).map(|f| f.value.as_str()).unwrap_or("");
            let invalid = matches!(
                field,
                MapFieldName::Name
                    | MapFieldName::PosX
                    | MapFieldName::PosY
                    | MapFieldName::ThresholdZ
                    | MapFieldName::Scale
            ) && value.is_empty();
            if invalid {
                return false;
            }
        }
        true
    }

    pub fn field(&self, name: MapFieldName) -> &MapFieldState {
        &self.fields[&name]
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/use-map-form.ts
pub fn use_map_form(form: &MapFormState) -> &MapFormState {
    form
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/use-map-form-field.ts
pub fn use_map_form_field(form: &MapFormState, name: MapFieldName) -> &MapFieldState {
    form.field(name)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/map-form-dialog.tsx
pub fn build_map_payload(form: &MapFormState) -> Result<MapPayload, SettingsError> {
    if !form.validate() {
        return Err(SettingsError::Validation("Map form contains invalid fields".to_string()));
    }
    let parse_f64 = |field: MapFieldName| -> Result<f64, SettingsError> {
        form.field(field)
            .value
            .parse::<f64>()
            .map_err(|_| SettingsError::Validation(format!("Invalid numeric value for {:?}", field)))
    };
    Ok(MapPayload {
        id: form.id.clone(),
        name: form.field(MapFieldName::Name).value.clone(),
        game: form.game,
        pos_x: parse_f64(MapFieldName::PosX)?,
        pos_y: parse_f64(MapFieldName::PosY)?,
        threshold_z: parse_f64(MapFieldName::ThresholdZ)?,
        scale: parse_f64(MapFieldName::Scale)?,
        radar_base64: form.field(MapFieldName::RadarBase64).value.clone(),
        lower_radar_base64: form.field(MapFieldName::LowerRadarBase64).value.clone(),
        thumbnail_base64: form.field(MapFieldName::ThumbnailBase64).value.clone(),
    })
}

/// Validates a PNG radar image and applies it to `field` (`RadarBase64` or `LowerRadarBase64`).
fn apply_radar_png_result(
    form: &mut MapFormState,
    field: MapFieldName,
    result: Result<(ImageInfo, String), ()>,
) {
    let current = form.field(field).value.clone();
    match result {
        Ok((info, base64)) => {
            if info.width != info.height {
                form.set_field(field, current, Some("The radar image must be a square.".to_string()));
            } else {
                form.set_field(field, base64, None);
            }
        }
        Err(()) => {
            form.set_field(field, current, Some("Invalid PNG file.".to_string()));
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/radar-input.tsx
pub fn apply_radar_image(form: &mut MapFormState, result: Result<(ImageInfo, String), ()>) {
    apply_radar_png_result(form, MapFieldName::RadarBase64, result);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/lower-radar-input.tsx
pub fn apply_lower_radar_image(form: &mut MapFormState, result: Result<(ImageInfo, String), ()>) {
    apply_radar_png_result(form, MapFieldName::LowerRadarBase64, result);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/thumbnail-input.tsx
pub fn apply_thumbnail_image(form: &mut MapFormState, result: Result<(ImageInfo, String), ()>) {
    let current = form.field(MapFieldName::ThumbnailBase64).value.clone();
    match result {
        Ok((info, base64)) => {
            if info.width > MAX_THUMBNAIL_WIDTH_PX || info.height > MAX_THUMBNAIL_HEIGHT_PX {
                form.set_field(
                    MapFieldName::ThumbnailBase64,
                    current,
                    Some(format!(
                        "Thumbnail image pixels must be smaller than {MAX_THUMBNAIL_WIDTH_PX}x{MAX_THUMBNAIL_HEIGHT_PX}"
                    )),
                );
            } else {
                form.set_field(MapFieldName::ThumbnailBase64, base64, None);
            }
        }
        Err(()) => {
            form.set_field(
                MapFieldName::ThumbnailBase64,
                current,
                Some("Invalid PNG file.".to_string()),
            );
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/coordinate-x-input.tsx
pub fn set_map_pos_x_field(form: &mut MapFormState, value: impl Into<String>) {
    form.set_field(MapFieldName::PosX, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/coordinate-y-input.tsx
pub fn set_map_pos_y_field(form: &mut MapFormState, value: impl Into<String>) {
    form.set_field(MapFieldName::PosY, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/name-input.tsx
pub const MAP_NAME_PLACEHOLDER: &str = "de_example";

pub fn set_map_name_field(form: &mut MapFormState, value: impl Into<String>) {
    form.set_field(MapFieldName::Name, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/scale-input.tsx
pub fn set_map_scale_field(form: &mut MapFormState, value: impl Into<String>) {
    form.set_field(MapFieldName::Scale, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-dialog/threshold-z-input.tsx
pub fn set_map_threshold_z_field(form: &mut MapFormState, value: impl Into<String>) {
    form.set_field(MapFieldName::ThresholdZ, value, None);
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/add-map-button.tsx
pub fn open_add_map_form(game: Game) -> MapFormState {
    MapFormState::new(None, game, None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/add-map-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddMapDialogState {
    pub error: Option<String>,
    pub dialog_open: bool,
}

impl AddMapDialogState {
    pub fn new() -> Self {
        Self { error: None, dialog_open: true }
    }

    pub fn finish_submit(&mut self, result: Result<Map, ErrorCode>, maps: &mut Vec<Map>) {
        match result {
            Ok(map) => {
                maps.push(map);
                self.error = None;
                self.dialog_open = false;
            }
            Err(ErrorCode::MapAlreadyExists) => {
                self.error = Some("This map already exists.".to_string());
            }
            Err(_) => {
                self.error = Some("An error occurred".to_string());
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/edit-map-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EditMapDialogState {
    pub error: Option<String>,
    pub dialog_open: bool,
    pub name_disabled: bool,
}

impl EditMapDialogState {
    pub fn new() -> Self {
        Self {
            error: None,
            dialog_open: true,
            name_disabled: true,
        }
    }

    pub fn finish_submit(&mut self, result: Result<Map, ()>, maps: &mut [Map]) {
        match result {
            Ok(updated) => {
                if let Some(existing) = maps.iter_mut().find(|m| m.id == updated.id) {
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/delete-map-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeleteMapDialogState {
    pub map_id: String,
    pub status: Status,
    pub dialog_open: bool,
}

impl DeleteMapDialogState {
    pub fn new(map_id: impl Into<String>) -> Self {
        Self {
            map_id: map_id.into(),
            status: Status::Idle,
            dialog_open: true,
        }
    }

    pub fn confirm_with_result(&mut self, result: Result<(), ()>, maps: &mut Vec<Map>) {
        self.status = Status::Loading;
        match result {
            Ok(()) => {
                maps.retain(|m| m.id != self.map_id);
                self.status = Status::Success;
                self.dialog_open = false;
            }
            Err(()) => {
                self.status = Status::Error;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/reset-default-maps-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetDefaultMapsDialogState {
    pub game: Game,
    pub status: Status,
    pub dialog_open: bool,
    pub block_navigation: bool,
}

impl ResetDefaultMapsDialogState {
    pub fn new(game: Game) -> Self {
        Self {
            game,
            status: Status::Idle,
            dialog_open: true,
            block_navigation: false,
        }
    }

    pub fn begin_reset(&mut self) {
        self.status = Status::Loading;
        self.block_navigation = true;
    }

    pub fn finish_reset(&mut self, result: Result<Vec<Map>, ()>, maps: &mut Vec<Map>) {
        match result {
            Ok(reset_maps) => {
                *maps = reset_maps;
                self.status = Status::Success;
                self.block_navigation = false;
                self.dialog_open = false;
            }
            Err(()) => {
                self.status = Status::Error;
                self.block_navigation = false;
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/map-entry.tsx
pub fn map_to_form_values(
    map: &Map,
    radar_base64: Option<String>,
    lower_radar_base64: Option<String>,
    thumbnail_base64: Option<String>,
) -> MapFormValues {
    MapFormValues {
        name: map.name.clone(),
        pos_x: format_js_number(map.pos_x),
        pos_y: format_js_number(map.pos_y),
        threshold_z: format_js_number(map.threshold_z),
        scale: format_js_number(map.scale),
        radar_base64,
        lower_radar_base64,
        thumbnail_base64,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/maps.tsx
pub fn filter_maps_for_game(maps: &[Map], game: Game) -> Vec<&Map> {
    maps.iter().filter(|m| m.game == game).collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/maps/maps-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapsSettingsState {
    pub game: Game,
    pub game_options: Vec<SelectOption<Game>>,
}

impl Default for MapsSettingsState {
    fn default() -> Self {
        Self {
            game: Game::Cs2,
            game_options: vec![
                SelectOption {
                    value: Game::Cs2,
                    label: Game::Cs2.display_name().to_string(),
                },
                SelectOption {
                    value: Game::Csgo,
                    label: Game::Csgo.display_name().to_string(),
                },
            ],
        }
    }
}

impl MapsSettingsState {
    pub fn set_game(&mut self, game: Game) {
        self.game = game;
    }
}
