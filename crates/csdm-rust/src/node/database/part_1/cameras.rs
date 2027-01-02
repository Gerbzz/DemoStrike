// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/cameras-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/camera-row-to-camera.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/delete-camera.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/errors/camera-already-exists.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/fetch-cameras.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/fetch-map-cameras.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/insert-cameras.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/insert-default-cameras.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/cameras/update-camera.ts

use super::types::{ColumnId, DatabaseError, Game, PostgresqlErrorCode, SqlQuery, SqlValue};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "cameras";

/// Row schema matching `CamerasTable` / `CameraRow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraRow {
    pub id: ColumnId,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub color: String,
    pub comment: String,
}

/// Insert DTO matching `InsertableCamera`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InsertableCamera {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<ColumnId>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub color: String,
    pub comment: String,
}

/// Update DTO matching `UpdatableCamera`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpdatableCamera {
    pub id: ColumnId,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub color: String,
    pub comment: String,
}

/// Subset returned by `fetchMapCameras`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapCamera {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub pitch: f64,
    pub yaw: f64,
    pub color: String,
}

/// Domain DTO matching `Camera`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub id: String,
    pub name: String,
    pub map_name: String,
    pub game: Game,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub comment: String,
    pub color: String,
    pub image_path: String,
}

/// Port of `CameraAlreadyExists`.
pub fn camera_already_exists_error() -> DatabaseError {
    DatabaseError::CameraAlreadyExists
}

/// Maps a PostgreSQL SQLSTATE error from inserting a camera to `CameraAlreadyExists` when `23505`.
pub fn map_insert_camera_error(sqlstate: Option<&str>, message: impl Into<String>) -> DatabaseError {
    if let Some(code) = sqlstate
        && PostgresqlErrorCode::from_code(code) == Some(PostgresqlErrorCode::UniqueViolation)
    {
        return DatabaseError::CameraAlreadyExists;
    }
    DatabaseError::Sql {
        code: sqlstate.map(str::to_owned),
        message: message.into(),
    }
}

/// Port of `cameraRowToCamera`.
pub fn camera_row_to_camera(row: &CameraRow, image_path: String) -> Camera {
    Camera {
        id: row.id.as_string_value(),
        name: row.name.clone(),
        map_name: row.map_name.clone(),
        game: row.game,
        x: row.x,
        y: row.y,
        z: row.z,
        yaw: row.yaw,
        pitch: row.pitch,
        comment: row.comment.clone(),
        color: row.color.clone(),
        image_path,
    }
}

/// SQL builder for `deleteCamera`.
pub fn build_delete_camera_query(camera_id: &str) -> SqlQuery {
    SqlQuery::new(
        "DELETE FROM \"cameras\" WHERE \"id\" = $1",
        vec![SqlValue::from(camera_id)],
    )
}

/// SQL builder for `fetchCameras`.
pub fn build_fetch_cameras_query(game: Option<Game>) -> SqlQuery {
    match game {
        Some(g) => SqlQuery::new(
            "SELECT * FROM \"cameras\" WHERE \"game\" = $1 ORDER BY \"name\"",
            vec![SqlValue::from(g.as_str())],
        ),
        None => SqlQuery::simple("SELECT * FROM \"cameras\" ORDER BY \"name\""),
    }
}

/// SQL builder for `fetchMapCameras`.
pub fn build_fetch_map_cameras_query(game: Game, map_name: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"name\", \"x\", \"y\", \"z\", \"pitch\", \"yaw\", \"color\" FROM \"cameras\" WHERE \"game\" = $1 AND \"map_name\" = $2 ORDER BY \"name\"",
        vec![SqlValue::from(game.as_str()), SqlValue::from(map_name)],
    )
}

/// SQL builder for `insertCamera`.
pub fn build_insert_camera_query(camera: &InsertableCamera) -> SqlQuery {
    match &camera.id {
        Some(id) => SqlQuery::new(
            "INSERT INTO \"cameras\" (\"id\", \"name\", \"game\", \"map_name\", \"x\", \"y\", \"z\", \"yaw\", \"pitch\", \"color\", \"comment\") VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11) RETURNING *",
            vec![
                SqlValue::from(id.clone()),
                SqlValue::from(camera.name.as_str()),
                SqlValue::from(camera.game.as_str()),
                SqlValue::from(camera.map_name.as_str()),
                SqlValue::from(camera.x),
                SqlValue::from(camera.y),
                SqlValue::from(camera.z),
                SqlValue::from(camera.yaw),
                SqlValue::from(camera.pitch),
                SqlValue::from(camera.color.as_str()),
                SqlValue::from(camera.comment.as_str()),
            ],
        ),
        None => SqlQuery::new(
            "INSERT INTO \"cameras\" (\"name\", \"game\", \"map_name\", \"x\", \"y\", \"z\", \"yaw\", \"pitch\", \"color\", \"comment\") VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) RETURNING *",
            vec![
                SqlValue::from(camera.name.as_str()),
                SqlValue::from(camera.game.as_str()),
                SqlValue::from(camera.map_name.as_str()),
                SqlValue::from(camera.x),
                SqlValue::from(camera.y),
                SqlValue::from(camera.z),
                SqlValue::from(camera.yaw),
                SqlValue::from(camera.pitch),
                SqlValue::from(camera.color.as_str()),
                SqlValue::from(camera.comment.as_str()),
            ],
        ),
    }
}

/// SQL builder for `updateCamera`.
pub fn build_update_camera_query(camera: &UpdatableCamera) -> SqlQuery {
    SqlQuery::new(
        "UPDATE \"cameras\" SET \"id\" = $1, \"name\" = $2, \"game\" = $3, \"map_name\" = $4, \"x\" = $5, \"y\" = $6, \"z\" = $7, \"yaw\" = $8, \"pitch\" = $9, \"color\" = $10, \"comment\" = $11 WHERE \"id\" = $12 RETURNING *",
        vec![
            SqlValue::from(camera.id.clone()),
            SqlValue::from(camera.name.as_str()),
            SqlValue::from(camera.game.as_str()),
            SqlValue::from(camera.map_name.as_str()),
            SqlValue::from(camera.x),
            SqlValue::from(camera.y),
            SqlValue::from(camera.z),
            SqlValue::from(camera.yaw),
            SqlValue::from(camera.pitch),
            SqlValue::from(camera.color.as_str()),
            SqlValue::from(camera.comment.as_str()),
            SqlValue::from(camera.id.clone()),
        ],
    )
}

/// All 19 default CS2 `de_dust2` camera definitions from `insert-default-cameras.ts`.
pub fn default_cameras() -> Vec<InsertableCamera> {
    let entries: &[(&str, &str, f64, f64, f64, f64, f64, &str)] = &[
        (
            "0c495c90-a9a2-4273-b1d5-85d74a408c39",
            "Tunnels",
            -2028.0,
            1043.0,
            125.0,
            5.4,
            63.4,
            "#FF6B6B",
        ),
        (
            "2b6dc61a-7ad3-4275-93b5-849f27dfa5e4",
            "B from tunnels",
            -2110.9,
            1811.2,
            269.9,
            30.9,
            52.0,
            "#4ECDC4",
        ),
        (
            "2ccda5b5-cfa7-4479-804f-8790c993d300",
            "A ninja to Cat",
            1417.9,
            2732.1,
            372.2,
            30.9,
            -152.6,
            "#95E1D3",
        ),
        (
            "2d172d1f-507a-4965-b1ab-f59c69fde040",
            "B back",
            -2061.0,
            2902.0,
            389.1,
            37.8,
            -46.8,
            "#FFD93D",
        ),
        (
            "2d54ddfa-05a3-4892-80d8-fb2f8fde425d",
            "Pit",
            1603.5,
            1183.5,
            240.0,
            22.6,
            -138.3,
            "#A8E6CF",
        ),
        (
            "327504c1-8402-4083-af28-3b568874a00d",
            "Tunnels 2",
            -1097.4,
            1058.5,
            203.9,
            20.6,
            152.1,
            "#FF8B94",
        ),
        (
            "55269299-fd3c-478c-a519-56ed503a02dc",
            "Double doors from CT",
            -352.0,
            2418.0,
            115.9,
            21.1,
            -130.4,
            "#C7CEEA",
        ),
        (
            "5dd3fd45-0a98-40fb-a5f0-85815247b093",
            "A to CT Spawn",
            1522.0,
            2104.0,
            362.0,
            32.1,
            153.0,
            "#FFEAA7",
        ),
        (
            "637286ae-0fa1-4585-8444-ec0e1e3ae8fd",
            "Tunnels 3",
            -1204.9,
            1517.8,
            15.9,
            14.4,
            -34.6,
            "#DFE6E9",
        ),
        (
            "64f24111-90c9-413d-beb9-744cb5243f13",
            "A from Cat",
            302.0,
            2007.0,
            297.0,
            21.4,
            56.0,
            "#74B9FF",
        ),
        (
            "6e236cfd-ef8b-4c6f-ac7b-5fac3dba957d",
            "Pit long",
            1479.6,
            729.9,
            197.7,
            20.4,
            114.2,
            "#FD79A8",
        ),
        (
            "6f6bb70f-0950-4254-a81e-134e3225eae2",
            "A ninja to Long",
            1473.5,
            3000.0,
            260.7,
            1.0,
            -99.0,
            "#A29BFE",
        ),
        (
            "718a3e5c-38f7-4374-bdf4-f9e626f7a00d",
            "T to long",
            773.3,
            -319.8,
            219.9,
            26.7,
            143.0,
            "#55EFC4",
        ),
        (
            "80d0e704-b9bc-40a1-9d57-77c2d8526c04",
            "Mid Catwalk2",
            -410.5,
            1170.8,
            247.2,
            39.6,
            65.0,
            "#FAB1A0",
        ),
        (
            "90b74432-e8fb-42e2-b40c-f8eaffd8495f",
            "Catwalk",
            -483.8,
            1496.0,
            228.0,
            20.2,
            -41.1,
            "#81ECEC",
        ),
        (
            "948d3f34-fb0e-428f-a55b-ce8013d80481",
            "Mid to top mid",
            -465.9,
            1595.7,
            98.5,
            12.7,
            -68.2,
            "#FF7675",
        ),
        (
            "980de200-ff60-42da-a3a4-6d4926595df1",
            "Double doors to CT",
            -613.3,
            1987.9,
            -34.6,
            8.0,
            38.9,
            "#6C5CE7",
        ),
        (
            "cf25dfc2-8d3b-4bf9-9c5f-f6c729579b6c",
            "Top mid",
            -593.3,
            675.4,
            235.0,
            22.5,
            -36.5,
            "#FDCB6E",
        ),
        (
            "d403e38d-f23f-46cd-9877-020e34b1cb9a",
            "B window",
            -1216.7,
            2728.3,
            437.1,
            43.8,
            -130.3,
            "#00B894",
        ),
    ];

    entries
        .iter()
        .map(|&(id, name, x, y, z, pitch, yaw, color)| InsertableCamera {
            id: Some(ColumnId::from(id)),
            name: name.to_owned(),
            game: Game::Cs2,
            map_name: "de_dust2".to_owned(),
            x,
            y,
            z,
            yaw,
            pitch,
            color: color.to_owned(),
            comment: String::new(),
        })
        .collect()
}

/// SQL builder for `insertDefaultCameras` with `ON CONFLICT ("id") DO NOTHING`.
pub fn build_insert_default_cameras_query() -> SqlQuery {
    let cameras = default_cameras();
    let mut tuples = Vec::with_capacity(cameras.len());
    let mut params = Vec::with_capacity(cameras.len() * 11);
    for (idx, cam) in cameras.iter().enumerate() {
        let base = idx * 11 + 1;
        tuples.push(format!("({})", SqlQuery::push_placeholders(base, 11)));
        params.push(SqlValue::from(cam.id.clone().unwrap_or_else(|| ColumnId::from(""))));
        params.push(SqlValue::from(cam.game.as_str()));
        params.push(SqlValue::from(cam.map_name.as_str()));
        params.push(SqlValue::from(cam.name.as_str()));
        params.push(SqlValue::from(cam.x));
        params.push(SqlValue::from(cam.y));
        params.push(SqlValue::from(cam.z));
        params.push(SqlValue::from(cam.pitch));
        params.push(SqlValue::from(cam.yaw));
        params.push(SqlValue::from(cam.comment.as_str()));
        params.push(SqlValue::from(cam.color.as_str()));
    }
    SqlQuery::new(
        format!(
            "INSERT INTO \"cameras\" (\"id\", \"game\", \"map_name\", \"name\", \"x\", \"y\", \"z\", \"pitch\", \"yaw\", \"comment\", \"color\") VALUES {} ON CONFLICT (\"id\") DO NOTHING",
            tuples.join(", ")
        ),
        params,
    )
}
