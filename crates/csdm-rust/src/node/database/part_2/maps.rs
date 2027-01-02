use serde::{Deserialize, Serialize};

use super::sql::{ParamCollector, SqlQuery};
use super::types::{DatabasePart2Error, Game, is_pg_error_code, pg_error_code};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/map-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapRow {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub position_x: f64,
    pub position_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertableMap {
    pub name: String,
    pub game: Game,
    pub position_x: f64,
    pub position_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UpdatableMap {
    pub id: Option<String>,
    pub name: Option<String>,
    pub game: Option<Game>,
    pub position_x: Option<f64>,
    pub position_y: Option<f64>,
    pub threshold_z: Option<f64>,
    pub scale: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMap {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: u32,
    pub radar_file_path: Option<String>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/errors/map-already-exists.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapAlreadyExists;

impl MapAlreadyExists {
    pub fn into_error(self) -> DatabasePart2Error {
        DatabasePart2Error::MapAlreadyExists
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/map-row-to-map.ts
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapAssetPaths {
    pub radar_file_path: Option<String>,
    pub radar_png_width: Option<u32>,
    pub lower_radar_file_path: Option<String>,
    pub thumbnail_file_path: Option<String>,
}

pub fn map_row_to_map(row: MapRow, assets: MapAssetPaths) -> CsdmMap {
    let radar_size = if assets.radar_file_path.is_some() {
        assets.radar_png_width.unwrap_or(1024)
    } else {
        1024
    };
    CsdmMap {
        id: row.id,
        name: row.name,
        game: row.game,
        pos_x: row.position_x,
        pos_y: row.position_y,
        threshold_z: row.threshold_z,
        scale: row.scale,
        radar_size,
        radar_file_path: assets.radar_file_path,
        lower_radar_file_path: assets.lower_radar_file_path,
        thumbnail_file_path: assets.thumbnail_file_path,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/delete-map.ts
pub fn build_delete_map_query(map_id: &str) -> SqlQuery {
    let mut p = ParamCollector::new();
    let id = p.bind(map_id);
    p.finish(format!("DELETE FROM \"maps\" WHERE \"id\" = {id}"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/fetch-maps.ts
pub fn build_fetch_maps_query() -> SqlQuery {
    SqlQuery::static_sql("SELECT * FROM \"maps\" ORDER BY \"name\"")
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/insert-default-maps.ts
pub fn build_insert_default_maps_query(default_maps: &[InsertableMap]) -> Option<SqlQuery> {
    if default_maps.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let groups: Vec<String> = default_maps
        .iter()
        .map(|m| {
            let vals = [
                p.bind(m.name.as_str()),
                p.bind(m.game.as_str()),
                p.bind(m.position_x),
                p.bind(m.position_y),
                p.bind(m.threshold_z),
                p.bind(m.scale),
            ];
            format!("({})", vals.join(", "))
        })
        .collect();
    Some(p.finish(format!(
        "INSERT INTO \"maps\" (\"name\", \"game\", \"position_x\", \"position_y\", \"threshold_z\", \"scale\") VALUES {} ON CONFLICT ON CONSTRAINT \"maps_name_game_unique\" DO NOTHING",
        groups.join(", ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/insert-maps.ts
pub fn build_insert_maps_query(maps: &[InsertableMap]) -> Option<SqlQuery> {
    if maps.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let groups: Vec<String> = maps
        .iter()
        .map(|m| {
            let vals = [
                p.bind(m.name.as_str()),
                p.bind(m.game.as_str()),
                p.bind(m.position_x),
                p.bind(m.position_y),
                p.bind(m.threshold_z),
                p.bind(m.scale),
            ];
            format!("({})", vals.join(", "))
        })
        .collect();
    Some(p.finish(format!(
        "INSERT INTO \"maps\" (\"name\", \"game\", \"position_x\", \"position_y\", \"threshold_z\", \"scale\") VALUES {} RETURNING *",
        groups.join(", ")
    )))
}

pub fn map_insert_maps_error(err: DatabasePart2Error) -> DatabasePart2Error {
    if is_pg_error_code(&err, pg_error_code::UNIQUE_VIOLATION) {
        MapAlreadyExists.into_error()
    } else {
        err
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/reset-default-maps.ts
pub fn build_reset_default_maps_query(default_maps: &[InsertableMap]) -> Option<SqlQuery> {
    if default_maps.is_empty() {
        return None;
    }
    let mut p = ParamCollector::new();
    let groups: Vec<String> = default_maps
        .iter()
        .map(|m| {
            let vals = [
                p.bind(m.name.as_str()),
                p.bind(m.game.as_str()),
                p.bind(m.position_x),
                p.bind(m.position_y),
                p.bind(m.threshold_z),
                p.bind(m.scale),
            ];
            format!("({})", vals.join(", "))
        })
        .collect();
    Some(p.finish(format!(
        "INSERT INTO \"maps\" (\"name\", \"game\", \"position_x\", \"position_y\", \"threshold_z\", \"scale\") VALUES {} ON CONFLICT ON CONSTRAINT \"maps_name_game_unique\" DO UPDATE SET \"position_x\" = EXCLUDED.\"position_x\", \"position_y\" = EXCLUDED.\"position_y\", \"scale\" = EXCLUDED.\"scale\", \"name\" = EXCLUDED.\"name\"",
        groups.join(", ")
    )))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/maps/update-map.ts
pub fn build_update_map_query(map: &UpdatableMap) -> Result<SqlQuery, DatabasePart2Error> {
    let name = map
        .name
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or(DatabasePart2Error::MapNameRequired)?;
    let game = map.game.ok_or(DatabasePart2Error::MapGameRequired)?;
    let id = map
        .id
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or(DatabasePart2Error::MapIdRequired)?;

    let mut p = ParamCollector::new();
    let mut sets = vec![
        format!("\"name\" = {}", p.bind(name)),
        format!("\"game\" = {}", p.bind(game.as_str())),
    ];
    if let Some(position_x) = map.position_x {
        sets.push(format!("\"position_x\" = {}", p.bind(position_x)));
    }
    if let Some(position_y) = map.position_y {
        sets.push(format!("\"position_y\" = {}", p.bind(position_y)));
    }
    if let Some(threshold_z) = map.threshold_z {
        sets.push(format!("\"threshold_z\" = {}", p.bind(threshold_z)));
    }
    if let Some(scale) = map.scale {
        sets.push(format!("\"scale\" = {}", p.bind(scale)));
    }
    let id_p = p.bind(id);
    Ok(p.finish(format!(
        "UPDATE \"maps\" SET {} WHERE \"id\" = {id_p} RETURNING *",
        sets.join(", ")
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_queries_and_validation() {
        let m = InsertableMap {
            name: "de_mirage".to_owned(),
            game: Game::Cs2,
            position_x: -3230.0,
            position_y: 1713.0,
            threshold_z: 0.0,
            scale: 5.0,
        };
        assert_eq!(build_fetch_maps_query().sql, "SELECT * FROM \"maps\" ORDER BY \"name\"");
        assert!(build_insert_default_maps_query(&[m.clone()]).unwrap().sql.contains("DO NOTHING"));
        assert!(build_reset_default_maps_query(&[m.clone()]).unwrap().sql.contains("DO UPDATE SET"));
        assert!(build_insert_maps_query(&[m]).unwrap().sql.ends_with("RETURNING *"));
        assert_eq!(build_delete_map_query("7").sql, "DELETE FROM \"maps\" WHERE \"id\" = $1");

        let err = build_update_map_query(&UpdatableMap::default()).unwrap_err();
        assert!(matches!(err, DatabasePart2Error::MapNameRequired));

        let q = build_update_map_query(&UpdatableMap {
            id: Some("7".to_owned()),
            name: Some("de_mirage".to_owned()),
            game: Some(Game::Cs2),
            scale: Some(5.2),
            ..UpdatableMap::default()
        })
        .unwrap();
        assert!(q.sql.contains("\"scale\" = $3"));
        assert!(q.sql.ends_with("WHERE \"id\" = $4 RETURNING *"));
    }

    #[test]
    fn map_row_mapper_and_unique_error() {
        let mapped = map_row_to_map(
            MapRow {
                id: "1".to_owned(),
                name: "de_nuke".to_owned(),
                game: Game::Cs2,
                position_x: -3453.0,
                position_y: 2887.0,
                threshold_z: -495.0,
                scale: 7.0,
            },
            MapAssetPaths {
                radar_file_path: Some("/radars/de_nuke.png".to_owned()),
                radar_png_width: Some(2048),
                lower_radar_file_path: Some("/radars/de_nuke_lower.png".to_owned()),
                thumbnail_file_path: None,
            },
        );
        assert_eq!(mapped.radar_size, 2048);

        let err = map_insert_maps_error(DatabasePart2Error::Database {
            code: Some(pg_error_code::UNIQUE_VIOLATION.to_owned()),
            message: "dup".to_owned(),
        });
        assert!(matches!(err, DatabasePart2Error::MapAlreadyExists));
    }
}
