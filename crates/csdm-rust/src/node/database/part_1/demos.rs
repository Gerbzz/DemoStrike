// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/delete-demos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/delete-orphan-demo-paths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-path-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-row-to-demo.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demo-to-demo-row.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/demos-table-filter.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/errors/invalid-demo-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demo-by-checksum.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demos-by-file-paths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/fetch-demos-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/insert-demos.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/is-demo-by-path-in-database.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/rename-demo.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/update-demos-source.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/demos/update-demos-type.ts

use super::types::{
    is_blank_string, AnalysisStatusFilter, ColumnId, DatabaseError, DemoSource, DemoType, Game,
    SqlQuery, SqlValue,
};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const DEMOS_TABLE: &str = "demos";
pub const DEMO_PATHS_TABLE: &str = "demo_paths";
pub const INSERT_DEMOS_BATCH_SIZE: usize = 1000;

/// Row schema matching `DemoPathTable` / `DemoPathRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoPathRow {
    pub checksum: String,
    pub file_path: String,
}

/// Row schema matching `DemoTable` / `DemoRow` / `InsertableDemoRow`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoRow {
    pub checksum: String,
    pub name: String,
    pub game: Game,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: DateTime<Utc>,
    pub network_protocol: i32,
    /// CS2 only.
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub framerate: f64,
    pub duration: f64,
    pub map_name: String,
    pub share_code: Option<String>,
}

/// Extended row returned by `fetchDemoByChecksum` and `fetchDemosByFilePaths`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DemoJoinRow {
    #[serde(flatten)]
    pub demo: DemoRow,
    pub file_path: String,
    pub comment: Option<String>,
    pub analyze_date: Option<DateTime<Utc>>,
}

/// Domain DTO matching `csdm/common/types/demo.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Demo {
    pub checksum: String,
    pub game: Game,
    pub file_path: String,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: String,
    pub network_protocol: i32,
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub map_name: String,
    pub share_code: String,
    pub analyze_date: Option<String>,
    pub comment: String,
    pub tag_ids: Vec<String>,
}

/// Filter DTO matching `DemosTableFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemosTableFilter {
    pub sources: Vec<DemoSource>,
    pub types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub tag_ids: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub analysis_status: AnalysisStatusFilter,
}

/// Port of `InvalidDemoName`.
pub fn invalid_demo_name_error() -> DatabaseError {
    DatabaseError::InvalidDemoName
}

/// Port of `demoRowToDemo`.
pub fn demo_row_to_demo(
    row: &DemoRow,
    analyze_date: Option<DateTime<Utc>>,
    file_path: &str,
    tag_ids: &[ColumnId],
    comment: Option<&str>,
) -> Demo {
    Demo {
        checksum: row.checksum.clone(),
        game: row.game,
        file_path: file_path.to_owned(),
        name: row.name.clone(),
        source: row.source,
        demo_type: row.demo_type,
        date: row.date.to_rfc3339_opts(SecondsFormat::Millis, true),
        network_protocol: row.network_protocol,
        build_number: row.build_number,
        server_name: row.server_name.clone(),
        client_name: row.client_name.clone(),
        tick_count: row.tick_count,
        tickrate: row.tickrate,
        frame_rate: row.framerate,
        duration: row.duration,
        map_name: row.map_name.clone(),
        share_code: row.share_code.clone().unwrap_or_default(),
        analyze_date: analyze_date.map(|d| d.to_rfc3339_opts(SecondsFormat::Millis, true)),
        comment: comment.unwrap_or_default().to_owned(),
        tag_ids: tag_ids.iter().map(ColumnId::as_string_value).collect(),
    }
}

/// Port of `demoToDemoRow`.
pub fn demo_to_demo_row(demo: &Demo) -> Result<DemoRow, DatabaseError> {
    let parsed_date = DateTime::parse_from_rfc3339(&demo.date)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|err| DatabaseError::Sql {
            code: None,
            message: format!("invalid demo date '{}': {err}", demo.date),
        })?;

    Ok(DemoRow {
        checksum: demo.checksum.clone(),
        name: demo.name.clone(),
        game: demo.game,
        source: demo.source,
        demo_type: demo.demo_type,
        date: parsed_date,
        network_protocol: demo.network_protocol,
        build_number: demo.build_number,
        server_name: demo.server_name.clone(),
        client_name: demo.client_name.clone(),
        tick_count: demo.tick_count,
        tickrate: demo.tickrate,
        framerate: demo.frame_rate,
        duration: demo.duration,
        map_name: demo.map_name.clone(),
        share_code: Some(demo.share_code.clone()),
    })
}

/// Transactional SQL statements for `deleteDemos`.
/// Deletes rows from `demos` and `demo_paths` only when no matching row exists in `matches`.
pub fn build_delete_demos_queries() -> [SqlQuery; 2] {
    [
        SqlQuery::simple(
            "DELETE FROM \"demos\" WHERE NOT EXISTS (SELECT \"matches\".\"checksum\" FROM \"matches\" WHERE \"matches\".\"checksum\" = \"demos\".\"checksum\")",
        ),
        SqlQuery::simple(
            "DELETE FROM \"demo_paths\" WHERE NOT EXISTS (SELECT \"matches\".\"checksum\" FROM \"matches\" WHERE \"matches\".\"checksum\" = \"demo_paths\".\"checksum\")",
        ),
    ]
}

/// SQL builder for selecting all `demo_paths` rows in `deleteOrphanDemoPaths`.
pub fn build_fetch_all_demo_paths_query() -> SqlQuery {
    SqlQuery::simple("SELECT * FROM \"demo_paths\"")
}

/// Returns paths from `rows` that no longer exist on disk (`deleteOrphanDemoPaths`).
pub fn find_orphan_demo_paths<F>(rows: &[DemoPathRow], mut path_exists: F) -> Vec<String>
where
    F: FnMut(&Path) -> bool,
{
    rows.iter()
        .filter(|row| !path_exists(Path::new(&row.file_path)))
        .map(|row| row.file_path.clone())
        .collect()
}

/// SQL builder for deleting orphan `demo_paths` entries.
pub fn build_delete_demo_paths_query(paths: &[String]) -> Option<SqlQuery> {
    if paths.is_empty() {
        return None;
    }
    let placeholders = SqlQuery::push_placeholders(1, paths.len());
    let params = paths.iter().map(|p| SqlValue::from(p.as_str())).collect();
    Some(SqlQuery::new(
        format!("DELETE FROM \"demo_paths\" WHERE \"file_path\" IN ({placeholders})"),
        params,
    ))
}

/// SQL builder for `fetchDemoByChecksum`.
pub fn build_fetch_demo_by_checksum_query(checksum: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"demos\".*, \"demos\".\"checksum\" AS \"checksum\", \"demo_paths\".\"file_path\", \"matches\".\"analyze_date\" AS \"analyzeDate\", \"comments\".\"comment\" FROM \"demos\" INNER JOIN \"demo_paths\" ON \"demo_paths\".\"checksum\" = \"demos\".\"checksum\" LEFT JOIN \"matches\" ON \"matches\".\"checksum\" = \"demos\".\"checksum\" LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"demos\".\"checksum\" WHERE \"demos\".\"checksum\" = $1 LIMIT 1",
        vec![SqlValue::from(checksum)],
    )
}

/// SQL builder for `fetchDemosByFilePaths` (returns `None` when `file_paths` is empty).
pub fn build_fetch_demos_by_file_paths_query(file_paths: &[String]) -> Option<SqlQuery> {
    if file_paths.is_empty() {
        return None;
    }
    let placeholders = SqlQuery::push_placeholders(1, file_paths.len());
    let params = file_paths
        .iter()
        .map(|p| SqlValue::from(p.as_str()))
        .collect();
    Some(SqlQuery::new(
        format!(
            "SELECT \"demos\".*, \"demo_paths\".\"file_path\", \"demo_paths\".\"checksum\", \"comments\".\"comment\", \"matches\".\"analyze_date\" AS \"analyzeDate\" FROM \"demos\" INNER JOIN \"demo_paths\" ON \"demo_paths\".\"checksum\" = \"demos\".\"checksum\" LEFT JOIN \"comments\" ON \"comments\".\"checksum\" = \"demos\".\"checksum\" LEFT JOIN \"matches\" ON \"matches\".\"checksum\" = \"demos\".\"checksum\" WHERE \"demo_paths\".\"file_path\" IN ({placeholders})"
        ),
        params,
    ))
}

/// Filters demos using `DemosTableFilter` (port of `applyFilters` in `fetch-demos-table.ts`).
///
/// Note: upstream `fetch-demos-table.ts` had a copy-paste bug where `filter.types` overwrote
/// `sourceMatch` instead of checking a separate `typeMatch`. Here both `source_match` and
/// `type_match` are enforced independently.
pub fn apply_demos_table_filters(filter: &DemosTableFilter, demos: &[Demo]) -> Vec<Demo> {
    let start_date = filter
        .start_date
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc));
    let end_date = filter
        .end_date
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.with_timezone(&Utc));

    demos
        .iter()
        .filter(|demo| {
            let mut date_match = true;
            if let (Some(start), Some(end)) = (start_date, end_date) {
                if let Ok(date) = DateTime::parse_from_rfc3339(&demo.date) {
                    let utc = date.with_timezone(&Utc);
                    if utc < start || utc > end {
                        date_match = false;
                    }
                }
            }

            let tags_match = if filter.tag_ids.is_empty() {
                true
            } else {
                filter
                    .tag_ids
                    .iter()
                    .any(|tag_id| demo.tag_ids.contains(tag_id))
            };

            let source_match = filter.sources.is_empty() || filter.sources.contains(&demo.source);
            let type_match = filter.types.is_empty() || filter.types.contains(&demo.demo_type);
            let game_match = filter.games.is_empty() || filter.games.contains(&demo.game);

            date_match && tags_match && source_match && type_match && game_match
        })
        .cloned()
        .collect()
}

/// Builds batched `(demos INSERT, demo_paths INSERT)` SQL statements (`insertDemos`, batch size 1000).
pub fn build_insert_demos_batches(demos: &[Demo]) -> Result<Vec<[SqlQuery; 2]>, DatabaseError> {
    let mut batches = Vec::new();
    for chunk in demos.chunks(INSERT_DEMOS_BATCH_SIZE) {
        let mut demo_tuples = Vec::with_capacity(chunk.len());
        let mut demo_params = Vec::with_capacity(chunk.len() * 16);
        let mut path_tuples = Vec::with_capacity(chunk.len());
        let mut path_params = Vec::with_capacity(chunk.len() * 2);

        for (idx, demo) in chunk.iter().enumerate() {
            let row = demo_to_demo_row(demo)?;
            let base = idx * 16 + 1;
            demo_tuples.push(format!("({})", SqlQuery::push_placeholders(base, 16)));
            demo_params.push(SqlValue::from(row.checksum.as_str()));
            demo_params.push(SqlValue::from(row.game.as_str()));
            demo_params.push(SqlValue::from(row.source.as_str()));
            demo_params.push(SqlValue::from(row.demo_type.as_str()));
            demo_params.push(SqlValue::from(row.name.as_str()));
            demo_params.push(SqlValue::from(row.map_name.as_str()));
            demo_params.push(SqlValue::from(
                row.date.to_rfc3339_opts(SecondsFormat::Millis, true),
            ));
            demo_params.push(SqlValue::from(row.build_number));
            demo_params.push(SqlValue::from(row.network_protocol));
            demo_params.push(SqlValue::from(row.server_name.as_str()));
            demo_params.push(SqlValue::from(row.client_name.as_str()));
            demo_params.push(SqlValue::from(row.tick_count));
            demo_params.push(SqlValue::from(row.tickrate));
            demo_params.push(SqlValue::from(row.framerate));
            demo_params.push(SqlValue::from(row.duration));
            demo_params.push(SqlValue::from(row.share_code.clone()));

            let path_base = idx * 2 + 1;
            path_tuples.push(format!("({})", SqlQuery::push_placeholders(path_base, 2)));
            path_params.push(SqlValue::from(demo.checksum.as_str()));
            path_params.push(SqlValue::from(demo.file_path.as_str()));
        }

        let insert_demos_query = SqlQuery::new(
            format!(
                "INSERT INTO \"demos\" (\"checksum\", \"game\", \"source\", \"type\", \"name\", \"map_name\", \"date\", \"build_number\", \"network_protocol\", \"server_name\", \"client_name\", \"tick_count\", \"tickrate\", \"framerate\", \"duration\", \"share_code\") VALUES {} ON CONFLICT (\"checksum\") DO NOTHING",
                demo_tuples.join(", ")
            ),
            demo_params,
        );
        let insert_paths_query = SqlQuery::new(
            format!(
                "INSERT INTO \"demo_paths\" (\"checksum\", \"file_path\") VALUES {} ON CONFLICT (\"checksum\", \"file_path\") DO NOTHING",
                path_tuples.join(", ")
            ),
            path_params,
        );
        batches.push([insert_demos_query, insert_paths_query]);
    }
    Ok(batches)
}

/// SQL builder for `isDemoByPathInDatabase`.
pub fn build_is_demo_by_path_in_database_query(file_path: &str) -> SqlQuery {
    SqlQuery::new(
        "SELECT \"checksum\" FROM \"matches\" WHERE \"demo_path\" = $1 LIMIT 1",
        vec![SqlValue::from(file_path)],
    )
}

/// SQL builder for `renameDemo`, returning `DatabaseError::InvalidDemoName` for blank names.
pub fn build_rename_demo_query(checksum: &str, name: &str) -> Result<SqlQuery, DatabaseError> {
    if is_blank_string(name) {
        return Err(DatabaseError::InvalidDemoName);
    }
    Ok(SqlQuery::new(
        "UPDATE \"demos\" SET \"name\" = $1 WHERE \"checksum\" = $2",
        vec![SqlValue::from(name), SqlValue::from(checksum)],
    ))
}

/// SQL builder for `updateDemosSource`.
pub fn build_update_demos_source_query(checksums: &[String], source: DemoSource) -> SqlQuery {
    let placeholders = SqlQuery::push_placeholders(2, checksums.len());
    let mut params = Vec::with_capacity(1 + checksums.len());
    params.push(SqlValue::from(source.as_str()));
    for checksum in checksums {
        params.push(SqlValue::from(checksum.as_str()));
    }
    SqlQuery::new(
        format!("UPDATE \"demos\" SET \"source\" = $1 WHERE \"checksum\" IN ({placeholders})"),
        params,
    )
}

/// SQL builder for `updateDemosType`.
pub fn build_update_demos_type_query(checksums: &[String], demo_type: DemoType) -> SqlQuery {
    let placeholders = SqlQuery::push_placeholders(2, checksums.len());
    let mut params = Vec::with_capacity(1 + checksums.len());
    params.push(SqlValue::from(demo_type.as_str()));
    for checksum in checksums {
        params.push(SqlValue::from(checksum.as_str()));
    }
    SqlQuery::new(
        format!("UPDATE \"demos\" SET \"type\" = $1 WHERE \"checksum\" IN ({placeholders})"),
        params,
    )
}
