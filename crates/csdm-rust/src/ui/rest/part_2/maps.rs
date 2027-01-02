// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/get-scaled-coordinate-x.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/get-scaled-coordinate-y.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/maps-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/maps-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/radar-level.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-game-maps.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-get-map-radar-src.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-get-map-thumbnail-src.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-maps-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/maps/use-maps.ts

//! Maps radar coordinate scaling, Redux-equivalent actions/reducer, and map asset selectors.

use serde::{Deserialize, Serialize};

use super::types::{Game, MapEntry, now_epoch_ms};

/// Radar elevation level matching `RadarLevel` (`radar-level.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RadarLevel {
    #[default]
    Upper,
    Lower,
}

impl RadarLevel {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Upper => "upper",
            Self::Lower => "lower",
        }
    }
}

/// Mirrors `getScaledCoordinateX` (`get-scaled-coordinate-x.ts`).
pub fn get_scaled_coordinate_x(map: &MapEntry, image_size: f64, x_from_demo: f64) -> f64 {
    let x_for_default_radar_width = (x_from_demo - map.pos_x) / map.scale;
    (x_for_default_radar_width * image_size) / map.radar_size
}

/// Mirrors `getScaledCoordinateY` (`get-scaled-coordinate-y.ts`).
pub fn get_scaled_coordinate_y(map: &MapEntry, image_size: f64, y_from_demo: f64) -> f64 {
    let y_for_default_radar_height = (map.pos_y - y_from_demo) / map.scale;
    (y_for_default_radar_height * image_size) / map.radar_size
}

/// Actions handled by `maps_reducer`, matching `maps-actions.ts` plus `initializeAppSuccess`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum MapsAction {
    #[serde(rename = "maps/addSuccess")]
    AddMapSuccess { map: MapEntry },
    #[serde(rename = "maps/deleteSuccess")]
    DeleteMapSuccess {
        #[serde(rename = "mapId")]
        map_id: String,
    },
    #[serde(rename = "maps/updateSuccess")]
    UpdateMapSuccess { map: MapEntry },
    #[serde(rename = "maps/resetMaps")]
    ResetMaps { maps: Vec<MapEntry> },
    #[serde(rename = "bootstrap/initializeAppSuccess")]
    InitializeAppSuccess { maps: Vec<MapEntry> },
}

impl MapsAction {
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::AddMapSuccess { .. } => "maps/addSuccess",
            Self::DeleteMapSuccess { .. } => "maps/deleteSuccess",
            Self::UpdateMapSuccess { .. } => "maps/updateSuccess",
            Self::ResetMaps { .. } => "maps/resetMaps",
            Self::InitializeAppSuccess { .. } => "bootstrap/initializeAppSuccess",
        }
    }
}

/// Redux state slice matching `MapsState` (`maps-reducer.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapsState {
    pub entities: Vec<MapEntry>,
    pub cache_timestamp: i64,
}

impl Default for MapsState {
    fn default() -> Self {
        Self::with_timestamp(now_epoch_ms())
    }
}

impl MapsState {
    pub fn with_timestamp(cache_timestamp: i64) -> Self {
        Self {
            entities: Vec::new(),
            cache_timestamp,
        }
    }
}

fn sort_maps_by_name(maps: &mut [MapEntry]) {
    maps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then_with(|| a.name.cmp(&b.name)));
}

/// Pure reducer mirroring `mapsReducer` (`maps-reducer.ts`), accepting an explicit timestamp for determinism.
pub fn maps_reducer_at(mut state: MapsState, action: MapsAction, timestamp_ms: i64) -> MapsState {
    match action {
        MapsAction::AddMapSuccess { map } => {
            state.entities.push(map);
            sort_maps_by_name(&mut state.entities);
            state
        }
        MapsAction::DeleteMapSuccess { map_id } => {
            // Preserves upstream check: `!action.payload.mapId.includes(map.id)`.
            state.entities.retain(|map| !map_id.contains(&map.id));
            state
        }
        MapsAction::UpdateMapSuccess { map } => {
            if let Some(existing) = state.entities.iter_mut().find(|m| m.id == map.id) {
                *existing = map;
                state.cache_timestamp = timestamp_ms;
            }
            state
        }
        MapsAction::InitializeAppSuccess { mut maps } => {
            sort_maps_by_name(&mut maps);
            state.entities = maps;
            state
        }
        MapsAction::ResetMaps { maps } => {
            state.entities = maps;
            state
        }
    }
}

/// Pure reducer mirroring `mapsReducer`, using current UTC epoch milliseconds on updates.
pub fn maps_reducer(state: MapsState, action: MapsAction) -> MapsState {
    maps_reducer_at(state, action, now_epoch_ms())
}

/// Mirrors `useMapsState`.
pub fn select_maps_state(state: &MapsState) -> &MapsState {
    state
}

/// Mirrors `useMaps`.
pub fn select_maps(state: &MapsState) -> &[MapEntry] {
    &state.entities
}

/// Mirrors `useGetGameMaps` / `useGameMaps`.
pub fn select_game_maps(state: &MapsState, game: Game) -> Vec<&MapEntry> {
    state.entities.iter().filter(|map| map.game == game).collect()
}

fn find_preferred_map<'a>(maps: &'a [MapEntry], map_name: &str, game: Option<Game>) -> Option<&'a MapEntry> {
    let possible_maps: Vec<&MapEntry> = maps.iter().filter(|map| map.name == map_name).collect();
    if possible_maps.is_empty() {
        return None;
    }

    let matched = match game {
        Some(Game::CSGO) => possible_maps.iter().copied().find(|m| m.game == Game::CSGO),
        Some(Game::CS2) | Some(Game::CS2LT) | None => possible_maps
            .iter()
            .copied()
            .find(|m| m.game == Game::CS2 || m.game == Game::CS2LT),
    };

    matched.or_else(|| possible_maps.first().copied())
}

/// Mirrors `useGetMapRadarSrc`.
pub fn get_map_radar_src(
    state: &MapsState,
    map_name: Option<&str>,
    game: Game,
    radar_level: RadarLevel,
) -> Option<String> {
    let name = map_name?;
    let map = find_preferred_map(&state.entities, name, Some(game))?;
    let radar_file_path = match radar_level {
        RadarLevel::Upper => map.radar_file_path.as_deref(),
        RadarLevel::Lower => map.lower_radar_file_path.as_deref(),
    }?;
    Some(format!("file://{radar_file_path}?timestamp={}", state.cache_timestamp))
}

/// Mirrors `useGetMapThumbnailSrc`.
pub fn get_map_thumbnail_src(
    state: &MapsState,
    name: &str,
    game: Option<Game>,
    unknown_image_file_path: &str,
) -> String {
    let map = find_preferred_map(&state.entities, name, game);
    let thumbnail_file_path = map
        .and_then(|m| m.thumbnail_file_path.as_deref())
        .unwrap_or(unknown_image_file_path);
    format!(
        "file://{thumbnail_file_path}?timestamp={}",
        state.cache_timestamp
    )
}
