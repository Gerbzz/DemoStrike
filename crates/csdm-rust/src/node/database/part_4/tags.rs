// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/assert-valid-tag.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/checksum-tag-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/delete-tag.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/invalid-tag-color.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-already-taken.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-long.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-name-too-short.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/errors/tag-not-found.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-checksum-tag-ids.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-checksum-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-players-tag-ids.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-players-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-round-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/fetch-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/insert-default-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/insert-tag.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/round-tag-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/steam-account-tag-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/tag-row-to-tag.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/tag-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-checksums-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-players-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-round-tags.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/tags/update-tag.ts

use std::collections::{BTreeMap, HashSet};
use serde::{Deserialize, Serialize};
use super::errors::DatabaseDomainError;
use super::sql_builder::{BuiltQuery, ParamCollector, SelectQueryBuilder, SqlParam};
use super::types::{ColumnId, PostgresqlErrorCode};

/// Maximum tag name length (`assert-valid-tag.ts`).
pub const MAX_TAG_NAME_LENGTH: usize = 40;

/// Database row DTO for `tags` (`tag-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagRow {
    pub id: ColumnId,
    pub name: String,
    pub color: String,
}

/// Insertable DTO for `tags` (`tag-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InsertableTag {
    pub name: String,
    pub color: String,
}

/// Domain tag DTO (`common/types/tag.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

/// Database row DTO for `checksum_tags` (`checksum-tag-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecksumTagRow {
    pub checksum: String,
    pub tag_id: ColumnId,
}

/// Database row DTO for `round_tags` (`round-tag-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundTagRow {
    pub checksum: String,
    pub round_number: i32,
    pub tag_id: ColumnId,
}

/// Database row DTO for `steam_account_tags` (`steam-account-tag-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SteamAccountTagRow {
    pub steam_id: String,
    pub tag_id: ColumnId,
}

/// Helper row for `fetchPlayersTagIds` (`fetch-players-tag-ids.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerTagIdRow {
    pub steam_id: String,
    pub tag_id: ColumnId,
}

/// Deduplicates strings while preserving first-seen order (`uniqueArray`).
fn unique_strings(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for v in values {
        if seen.insert(v.as_str()) {
            out.push(v.clone());
        }
    }
    out
}

/// Validates hex color strictly against `/^#[\dA-F]{6}$/` (case-insensitive).
fn assert_hex_color(hex: &str) -> Result<(), DatabaseDomainError> {
    let bytes = hex.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' {
        return Err(DatabaseDomainError::InvalidTagColor);
    }
    if !bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        return Err(DatabaseDomainError::InvalidTagColor);
    }
    Ok(())
}

/// Validates tag name length (1..=40 chars, matching JS `tagName.length`).
fn assert_tag_length(tag_name: &str) -> Result<(), DatabaseDomainError> {
    let len = tag_name.chars().count();
    if len == 0 {
        return Err(DatabaseDomainError::TagNameTooShort);
    }
    if len > MAX_TAG_NAME_LENGTH {
        return Err(DatabaseDomainError::TagNameTooLong);
    }
    Ok(())
}

/// Validates a tag name and hex color (`assert-valid-tag.ts`).
pub fn assert_valid_tag(name: &str, color: &str) -> Result<(), DatabaseDomainError> {
    assert_tag_length(name)?;
    assert_hex_color(color)?;
    Ok(())
}

/// Converts a `TagRow` into domain `Tag` (`tag-row-to-tag.ts`).
pub fn tag_row_to_tag(row: TagRow) -> Tag {
    Tag {
        id: row.id.as_string(),
        name: row.name,
        color: row.color,
    }
}

/// Maps a PostgreSQL error code during tag insert/update into a domain error.
pub fn map_tag_pg_error(pg_code: &str) -> Option<DatabaseDomainError> {
    match PostgresqlErrorCode::from_code(pg_code) {
        Some(PostgresqlErrorCode::UniqueViolation) => Some(DatabaseDomainError::TagNameAlreadyTaken),
        _ => None,
    }
}

/// Default tags inserted during DB initialization (`insert-default-tags.ts`).
pub fn default_tags() -> [InsertableTag; 2] {
    [
        InsertableTag {
            name: "To watch".to_owned(),
            color: "#f29423".to_owned(),
        },
        InsertableTag {
            name: "Watched".to_owned(),
            color: "#33ab84".to_owned(),
        },
    ]
}

/// Builds SQL INSERT for `insertDefaultTags` (`insert-default-tags.ts`).
pub fn build_insert_default_tags_query() -> BuiltQuery {
    let defaults = default_tags();
    let mut pc = ParamCollector::new();
    let mut tuples = Vec::with_capacity(defaults.len());
    for tag in defaults {
        let name_ph = pc.push(tag.name);
        let color_ph = pc.push(tag.color);
        tuples.push(format!("({name_ph}, {color_ph})"));
    }
    BuiltQuery::new(
        format!(
            "INSERT INTO tags (name, color) VALUES {} ON CONFLICT (name) DO NOTHING",
            tuples.join(", ")
        ),
        pc.into_params(),
    )
}

/// Validates and builds SQL INSERT ... RETURNING * for `insertTag` (`insert-tag.ts`).
pub fn build_insert_tag_query(tag: &InsertableTag) -> Result<BuiltQuery, DatabaseDomainError> {
    assert_valid_tag(&tag.name, &tag.color)?;
    Ok(BuiltQuery::new(
        "INSERT INTO tags (name, color) VALUES ($1, $2) RETURNING *",
        vec![SqlParam::from(tag.name.clone()), SqlParam::from(tag.color.clone())],
    ))
}

/// Validates and builds SQL UPDATE for `updateTag` (`update-tag.ts`).
pub fn build_update_tag_query(tag: &Tag) -> Result<BuiltQuery, DatabaseDomainError> {
    assert_valid_tag(&tag.name, &tag.color)?;
    Ok(BuiltQuery::new(
        "UPDATE tags SET id = $1, name = $2, color = $3 WHERE id = $4",
        vec![
            SqlParam::from(tag.id.clone()),
            SqlParam::from(tag.name.clone()),
            SqlParam::from(tag.color.clone()),
            SqlParam::from(tag.id.clone()),
        ],
    ))
}

/// Builds SQL DELETE for `deleteTag` (`delete-tag.ts`).
pub fn build_delete_tag_query(tag_id: &str) -> BuiltQuery {
    BuiltQuery::new(
        "DELETE FROM tags WHERE id = $1",
        vec![SqlParam::from(tag_id)],
    )
}

/// Builds SQL SELECT for `fetchTags` (`fetch-tags.ts`).
pub fn build_fetch_tags_query() -> BuiltQuery {
    SelectQueryBuilder::new("tags").order_by("name ASC").build()
}

/// Builds SQL SELECT for `fetchChecksumTagIds` (`fetch-checksum-tag-ids.ts`).
pub fn build_fetch_checksum_tag_ids_query(checksum: &str) -> BuiltQuery {
    SelectQueryBuilder::new("tags")
        .select("tags.id")
        .left_join("checksum_tags", "checksum_tags.tag_id = tags.id")
        .where_eq("checksum", checksum)
        .build()
}

/// Builds SQL SELECT for `fetchChecksumTags` (`fetch-checksum-tags.ts`).
pub fn build_fetch_checksum_tags_query() -> BuiltQuery {
    SelectQueryBuilder::new("checksum_tags").build()
}

/// Builds SQL SELECT for `fetchPlayersTagIds` (`fetch-players-tag-ids.ts`).
/// Returns `None` when `steam_ids` is empty (short-circuits to empty map).
pub fn build_fetch_players_tag_ids_query(steam_ids: &[String]) -> Option<BuiltQuery> {
    if steam_ids.is_empty() {
        return None;
    }
    Some(
        SelectQueryBuilder::new("steam_account_tags")
            .distinct()
            .select_many(&["steam_id AS steamId", "tag_id"])
            .where_in_strings("steam_id", steam_ids)
            .build(),
    )
}

/// Groups `PlayerTagIdRow` entries into `steam_id -> Vec<tag_id>` (`fetch-players-tag-ids.ts`).
pub fn group_players_tag_ids(rows: &[PlayerTagIdRow]) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in rows {
        map.entry(row.steam_id.clone())
            .or_default()
            .push(row.tag_id.as_string());
    }
    map
}

/// Builds SQL SELECT for `fetchPlayersTags` (`fetch-players-tags.ts`).
pub fn build_fetch_players_tags_query() -> BuiltQuery {
    SelectQueryBuilder::new("steam_account_tags").build()
}

/// Builds SQL SELECT for `fetchRoundTags` (`fetch-round-tags.ts`).
/// Matches upstream truthiness check `if (roundNumber)` (skips `0` and `None`).
pub fn build_fetch_round_tags_query(checksum: &str, round_number: Option<i32>) -> BuiltQuery {
    let mut query = SelectQueryBuilder::new("round_tags")
        .select_many(&["checksum", "round_number", "CAST(tag_id AS TEXT) AS tag_id"])
        .where_eq("checksum", checksum);

    if let Some(rn) = round_number
        && rn != 0
    {
        query = query.where_eq("round_number", rn);
    }

    query.build()
}

/// Builds transactional DELETE + INSERT queries for `updateChecksumsTags` (`update-checksums-tags.ts`).
pub fn build_update_checksums_tags_queries(
    checksums: &[String],
    tag_ids: &[String],
) -> Option<[BuiltQuery; 2]> {
    let unique_tags = unique_strings(tag_ids);
    if unique_tags.is_empty() || checksums.is_empty() {
        return None;
    }

    let mut del_pc = ParamCollector::new();
    let checksum_list = del_pc.push_list(checksums, |c| SqlParam::from(c.clone()));
    let tag_list = del_pc.push_list(&unique_tags, |t| SqlParam::from(t.clone()));
    let delete_q = BuiltQuery::new(
        format!("DELETE FROM checksum_tags WHERE checksum IN {checksum_list} AND tag_id NOT IN {tag_list}"),
        del_pc.into_params(),
    );

    let mut ins_pc = ParamCollector::new();
    let mut tuples = Vec::with_capacity(checksums.len() * unique_tags.len());
    for checksum in checksums {
        for tag_id in &unique_tags {
            let c_ph = ins_pc.push(checksum.clone());
            let t_ph = ins_pc.push(tag_id.clone());
            tuples.push(format!("({c_ph}, {t_ph})"));
        }
    }
    let insert_q = BuiltQuery::new(
        format!(
            "INSERT INTO checksum_tags (checksum, tag_id) VALUES {} ON CONFLICT (checksum, tag_id) DO NOTHING",
            tuples.join(", ")
        ),
        ins_pc.into_params(),
    );

    Some([delete_q, insert_q])
}

/// Builds transactional DELETE + INSERT queries for `updatePlayersTags` (`update-players-tags.ts`).
pub fn build_update_players_tags_queries(
    steam_ids: &[String],
    tag_ids: &[String],
) -> Option<[BuiltQuery; 2]> {
    let unique_tags = unique_strings(tag_ids);
    if unique_tags.is_empty() || steam_ids.is_empty() {
        return None;
    }

    let mut del_pc = ParamCollector::new();
    let steam_list = del_pc.push_list(steam_ids, |s| SqlParam::from(s.clone()));
    let tag_list = del_pc.push_list(&unique_tags, |t| SqlParam::from(t.clone()));
    let delete_q = BuiltQuery::new(
        format!("DELETE FROM steam_account_tags WHERE steam_id IN {steam_list} AND tag_id NOT IN {tag_list}"),
        del_pc.into_params(),
    );

    let mut ins_pc = ParamCollector::new();
    let mut tuples = Vec::with_capacity(steam_ids.len() * unique_tags.len());
    for steam_id in steam_ids {
        for tag_id in &unique_tags {
            let s_ph = ins_pc.push(steam_id.clone());
            let t_ph = ins_pc.push(tag_id.clone());
            tuples.push(format!("({s_ph}, {t_ph})"));
        }
    }
    let insert_q = BuiltQuery::new(
        format!(
            "INSERT INTO steam_account_tags (steam_id, tag_id) VALUES {} ON CONFLICT (steam_id, tag_id) DO NOTHING",
            tuples.join(", ")
        ),
        ins_pc.into_params(),
    );

    Some([delete_q, insert_q])
}

/// Builds transactional DELETE + INSERT queries for `updateRoundTags` (`update-round-tags.ts`).
pub fn build_update_round_tags_queries(
    checksum: &str,
    round_number: i32,
    tag_ids: &[String],
) -> Option<[BuiltQuery; 2]> {
    let unique_tags = unique_strings(tag_ids);
    if unique_tags.is_empty() {
        return None;
    }

    let mut del_pc = ParamCollector::new();
    let c_ph = del_pc.push(checksum);
    let r_ph = del_pc.push(round_number);
    let tag_list = del_pc.push_list(&unique_tags, |t| SqlParam::from(t.clone()));
    let delete_q = BuiltQuery::new(
        format!(
            "DELETE FROM round_tags WHERE checksum = {c_ph} AND round_number = {r_ph} AND tag_id NOT IN {tag_list}"
        ),
        del_pc.into_params(),
    );

    let mut ins_pc = ParamCollector::new();
    let mut tuples = Vec::with_capacity(unique_tags.len());
    for tag_id in &unique_tags {
        let cp = ins_pc.push(checksum);
        let rp = ins_pc.push(round_number);
        let tp = ins_pc.push(tag_id.clone());
        tuples.push(format!("({cp}, {rp}, {tp})"));
    }
    let insert_q = BuiltQuery::new(
        format!(
            "INSERT INTO round_tags (checksum, round_number, tag_id) VALUES {} ON CONFLICT (checksum, round_number, tag_id) DO NOTHING",
            tuples.join(", ")
        ),
        ins_pc.into_params(),
    );

    Some([delete_q, insert_q])
}
