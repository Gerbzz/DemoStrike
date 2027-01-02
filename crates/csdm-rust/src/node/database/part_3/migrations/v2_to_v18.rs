// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v2/create-round-tags-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v3.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v4.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v5.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v6.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v7.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v8.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v9.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v10.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v11.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v12.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v13.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v14.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v15.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v16.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v17.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v18.ts
//! Schema migrations v2 through v18.

use super::super::sql::{
    ColumnDef, CreateTableDef, DbError, ForeignKeyDef, SqlExecutor, SqlParam, SqlQuery,
    alter_table_add_column_sql, alter_table_drop_columns_sql, create_index_sql, drop_index_sql,
    drop_table_sql,
};
use super::super::types::{DEFAULT_MAP_THRESHOLDS, Game};
use super::Migration;

/// Tables dropped of their legacy `frame` column in migration v15.
pub const V15_TABLES_WITH_FRAME: &[&str] = &[
    "bombs_defuse_start",
    "bombs_defused",
    "bombs_exploded",
    "bombs_plant_start",
    "bombs_planted",
    "chat_messages",
    "chicken_deaths",
    "clutches",
    "damages",
    "decoys_start",
    "flashbangs_explode",
    "grenade_bounces",
    "grenade_projectiles_destroy",
    "he_grenades_explode",
    "hostage_pick_up_start",
    "hostage_picked_up",
    "hostage_rescued",
    "kills",
    "player_blinds",
    "player_buys",
    "shots",
    "smokes_start",
];

/// Columns dropped from `matches` in migration v12 after consolidating metadata into `demos`.
pub const V12_DROPPED_MATCH_COLUMNS: &[&str] = &[
    "name",
    "game",
    "source",
    "type",
    "date",
    "map_name",
    "tick_count",
    "tickrate",
    "framerate",
    "duration",
    "server_name",
    "client_name",
    "network_protocol",
    "build_number",
    "share_code",
];

pub fn create_round_tags_table() -> Migration {
    let sql = CreateTableDef::new("round_tags", true)
        .column(ColumnDef::new("checksum", "varchar").not_null())
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tag_id", "int8").not_null())
        .unique(
            "round_tags_checksum_round_number_tag_id_unique",
            &["checksum", "round_number", "tag_id"],
        )
        .to_sql();
    Migration::new(2, "create_round_tags_table", vec![SqlQuery::ddl(sql)])
}

pub fn migration_v3() -> Migration {
    let mut statements = vec![SqlQuery::ddl(alter_table_add_column_sql(
        "maps",
        &ColumnDef::new("threshold_z", "integer").not_null().default_to("0"),
    ))];
    for seed in DEFAULT_MAP_THRESHOLDS {
        statements.push(SqlQuery::new(
            "UPDATE maps SET threshold_z = $1 WHERE name = $2",
            vec![SqlParam::I32(seed.threshold_z), SqlParam::Text(seed.name.to_owned())],
        ));
    }
    Migration::new(3, "v3_add_maps_threshold_z", statements)
}

/// Runs migration v3 conditionally, skipping if `maps.threshold_z` already exists.
pub fn run_v3<E: SqlExecutor>(executor: &mut E) -> Result<bool, DbError> {
    if executor.has_column("maps", "threshold_z")? {
        return Ok(false);
    }
    let m = migration_v3();
    for stmt in &m.statements {
        executor.execute(stmt)?;
    }
    Ok(true)
}

pub fn migration_v4() -> Migration {
    let sql = CreateTableDef::new("steam_account_tags", true)
        .column(ColumnDef::new("steam_id", "varchar").not_null())
        .column(ColumnDef::new("tag_id", "int8").not_null())
        .unique("steam_account_tags_steam_id_tag_id_unique", &["steam_id", "tag_id"])
        .to_sql();
    Migration::new(4, "v4_create_steam_account_tags_and_maps", vec![SqlQuery::ddl(sql)])
}

pub fn migration_v5() -> Migration {
    let sql = CreateTableDef::new("steam_account_overrides", true)
        .column(ColumnDef::new("steam_id", "varchar").primary_key().not_null())
        .column(ColumnDef::new("name", "text").not_null())
        .to_sql();
    Migration::new(5, "v5_create_steam_account_overrides", vec![SqlQuery::ddl(sql)])
}

pub fn migration_v6() -> Migration {
    Migration::new(
        6,
        "v6_update_cs2_de_train_radar",
        vec![SqlQuery::new(
            "UPDATE maps SET position_x = $1, position_y = $2, scale = $3 WHERE name = $4 AND game = $5",
            vec![
                SqlParam::I32(-2308),
                SqlParam::I32(2078),
                SqlParam::F64(4.082077),
                SqlParam::Text("de_train".to_owned()),
                SqlParam::Text(Game::Cs2.as_str().to_owned()),
            ],
        )],
    )
}

pub fn migration_v7() -> Migration {
    let sql = CreateTableDef::new("5eplay_accounts", true)
        .column(ColumnDef::new("id", "varchar").not_null().unique().primary_key())
        .column(ColumnDef::new("domain_id", "varchar").not_null().unique())
        .column(ColumnDef::new("nickname", "varchar").not_null())
        .column(ColumnDef::new("avatar_url", "varchar").not_null())
        .column(ColumnDef::new("is_current", "boolean").not_null())
        .to_sql();
    Migration::new(7, "v7_create_5eplay_accounts", vec![SqlQuery::ddl(sql)])
}

pub fn migration_v8() -> Migration {
    // Inserts default maps from May 9, 2025 update (seed hook executed externally by maps repository).
    Migration::new(8, "v8_insert_default_maps_2025_05_09", Vec::new())
}

pub fn migration_v9() -> Migration {
    // Inserts default maps from 02/10/2025 update (seed hook executed externally by maps repository).
    Migration::new(9, "v9_insert_default_maps_2025_10_02", Vec::new())
}

pub fn migration_v10() -> Migration {
    let round_comments = CreateTableDef::new("round_comments", true)
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .column(ColumnDef::new("number", "integer").not_null())
        .column(ColumnDef::new("comment", "text").not_null().default_to("''"))
        .primary_key("round_comments_pkey", &["match_checksum", "number"])
        .to_sql();
    let cameras = CreateTableDef::new("cameras", true)
        .column(
            ColumnDef::new("id", "uuid")
                .primary_key()
                .not_null()
                .default_to("gen_random_uuid()"),
        )
        .column(ColumnDef::new("game", "varchar").not_null())
        .column(ColumnDef::new("name", "text").not_null())
        .column(ColumnDef::new("map_name", "varchar").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .column(ColumnDef::new("pitch", "float8").not_null())
        .column(ColumnDef::new("yaw", "float8").not_null())
        .column(ColumnDef::new("comment", "text").not_null().default_to("''"))
        .column(ColumnDef::new("color", "varchar").not_null())
        .unique("cameras_game_name_map_unique", &["game", "name", "map_name"])
        .to_sql();
    let renown_accounts = CreateTableDef::new("renown_accounts", true)
        .column(ColumnDef::new("steam_id", "varchar").primary_key().not_null())
        .column(ColumnDef::new("nickname", "varchar").not_null())
        .column(ColumnDef::new("avatar_url", "varchar").not_null())
        .column(ColumnDef::new("is_current", "boolean").not_null())
        .to_sql();
    Migration::new(
        10,
        "v10_round_comments_cameras_renown",
        vec![
            SqlQuery::ddl(round_comments),
            SqlQuery::ddl(cameras),
            SqlQuery::ddl(renown_accounts),
        ],
    )
}

pub fn migration_v11() -> Migration {
    Migration::new(11, "v11_insert_default_maps", Vec::new())
}

pub fn migration_v12() -> Migration {
    let view_sql = "\
CREATE OR REPLACE VIEW player_ban_per_match AS \
WITH match_steam_ids_with_date AS (\
  SELECT matches.checksum, demos.date AS match_date, players.steam_id \
  FROM matches \
  INNER JOIN demos ON demos.checksum = matches.checksum \
  LEFT JOIN players ON matches.checksum = players.match_checksum\
) \
SELECT checksum AS match_checksum, \
SUM(CASE WHEN steam_accounts.last_ban_date IS NULL THEN 0 ELSE 1 END) AS player_ban_count \
FROM match_steam_ids_with_date \
LEFT JOIN steam_accounts ON steam_accounts.steam_id = match_steam_ids_with_date.steam_id \
WHERE steam_accounts.last_ban_date >= match_steam_ids_with_date.match_date \
AND steam_accounts.steam_id NOT IN (SELECT steam_id FROM ignored_steam_accounts) \
GROUP BY match_steam_ids_with_date.checksum";
    let drop_sql = alter_table_drop_columns_sql("matches", V12_DROPPED_MATCH_COLUMNS);
    Migration::new(
        12,
        "v12_deduplicate_matches_columns",
        vec![SqlQuery::ddl(view_sql), SqlQuery::ddl(drop_sql)],
    )
}

pub fn migration_v13() -> Migration {
    Migration::new(13, "v13_insert_default_maps", Vec::new())
}

pub fn migration_v14() -> Migration {
    Migration::new(
        14,
        "v14_update_cs2_de_cache_radar",
        vec![SqlQuery::new(
            "UPDATE maps SET position_x = $1, position_y = $2, scale = $3 WHERE name = $4 AND game = $5",
            vec![
                SqlParam::I32(-2000),
                SqlParam::I32(3250),
                SqlParam::F64(5.5),
                SqlParam::Text("de_cache".to_owned()),
                SqlParam::Text(Game::Cs2.as_str().to_owned()),
            ],
        )],
    )
}

pub fn migration_v15() -> Migration {
    let mut stmts = vec![
        SqlQuery::ddl(create_index_sql(
            "kills_match_checksum_round_number_idx",
            "kills",
            &["match_checksum", "round_number"],
            true,
            None,
        )),
        SqlQuery::ddl(create_index_sql(
            "rounds_match_checksum_number_idx",
            "rounds",
            &["match_checksum", "number"],
            true,
            None,
        )),
        SqlQuery::ddl(drop_index_sql("shots_match_checksum_idx", true)),
    ];

    for table in V15_TABLES_WITH_FRAME {
        stmts.push(SqlQuery::ddl(alter_table_drop_columns_sql(table, &["frame"])));
    }
    stmts.push(SqlQuery::ddl(alter_table_drop_columns_sql(
        "rounds",
        &[
            "start_frame",
            "freeze_time_end_frame",
            "end_frame",
            "end_officially_frame",
        ],
    )));

    // Recreate player_positions as binary-packed columns.
    stmts.push(SqlQuery::ddl(drop_table_sql("player_positions", true)));
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("player_positions", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "player_positions_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("player_steam_id", "varchar").not_null())
            .column(ColumnDef::new("player_name", "varchar").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("x", "bytea").not_null())
            .column(ColumnDef::new("y", "bytea").not_null())
            .column(ColumnDef::new("z", "bytea").not_null())
            .column(ColumnDef::new("yaw", "bytea").not_null())
            .column(ColumnDef::new("flash_duration_remaining", "bytea").not_null())
            .column(ColumnDef::new("is_ducking", "bytea").not_null())
            .column(ColumnDef::new("is_airborne", "bytea").not_null())
            .column(ColumnDef::new("state_ticks", "bytea").not_null())
            .column(ColumnDef::new("is_alive", "bytea").not_null())
            .column(ColumnDef::new("side", "bytea").not_null())
            .column(ColumnDef::new("money", "bytea").not_null())
            .column(ColumnDef::new("health", "bytea").not_null())
            .column(ColumnDef::new("armor", "bytea").not_null())
            .column(ColumnDef::new("has_helmet", "bytea").not_null())
            .column(ColumnDef::new("has_bomb", "bytea").not_null())
            .column(ColumnDef::new("has_defuse_kit", "bytea").not_null())
            .column(ColumnDef::new("is_scoping", "bytea").not_null())
            .column(ColumnDef::new("is_defusing", "bytea").not_null())
            .column(ColumnDef::new("is_planting", "bytea").not_null())
            .column(ColumnDef::new("is_grabbing_hostage", "bytea").not_null())
            .column(ColumnDef::new("active_weapon_name", "text[]").not_null())
            .column(ColumnDef::new("equipments", "text[]").not_null())
            .column(ColumnDef::new("grenades", "text[]").not_null())
            .column(ColumnDef::new("pistols", "text[]").not_null())
            .column(ColumnDef::new("smgs", "text[]").not_null())
            .column(ColumnDef::new("rifles", "text[]").not_null())
            .column(ColumnDef::new("heavy", "text[]").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "player_positions_match_checksum_round_number_idx",
        "player_positions",
        &["match_checksum", "round_number"],
        false,
        None,
    )));

    // Create player_position_samples.
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("player_position_samples", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "player_position_samples_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("player_steam_id", "varchar").not_null())
            .column(ColumnDef::new("side", "int2").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("x", "bytea").not_null())
            .column(ColumnDef::new("y", "bytea").not_null())
            .column(ColumnDef::new("z", "bytea").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "player_position_samples_match_checksum_round_number_idx",
        "player_position_samples",
        &["match_checksum", "round_number"],
        false,
        None,
    )));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "player_position_samples_player_steam_id_idx",
        "player_position_samples",
        &["player_steam_id"],
        false,
        None,
    )));

    // Recreate grenade_positions.
    stmts.push(SqlQuery::ddl(drop_table_sql("grenade_positions", true)));
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("grenade_positions", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "grenade_positions_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("grenade_id", "varchar").not_null())
            .column(ColumnDef::new("projectile_id", "varchar").not_null())
            .column(ColumnDef::new("grenade_name", "varchar").not_null())
            .column(ColumnDef::new("thrower_steam_id", "varchar").not_null())
            .column(ColumnDef::new("thrower_name", "varchar").not_null())
            .column(ColumnDef::new("thrower_side", "int2").not_null())
            .column(ColumnDef::new("thrower_team_name", "varchar").not_null())
            .column(ColumnDef::new("thrower_velocity_x", "real").not_null())
            .column(ColumnDef::new("thrower_velocity_y", "real").not_null())
            .column(ColumnDef::new("thrower_velocity_z", "real").not_null())
            .column(ColumnDef::new("thrower_yaw", "real").not_null())
            .column(ColumnDef::new("thrower_pitch", "real").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("x", "bytea").not_null())
            .column(ColumnDef::new("y", "bytea").not_null())
            .column(ColumnDef::new("z", "bytea").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "grenade_positions_match_checksum_round_number_idx",
        "grenade_positions",
        &["match_checksum", "round_number"],
        false,
        None,
    )));

    // Recreate inferno_positions.
    stmts.push(SqlQuery::ddl(drop_table_sql("inferno_positions", true)));
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("inferno_positions", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "inferno_positions_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("unique_id", "varchar").not_null())
            .column(ColumnDef::new("thrower_steam_id", "varchar").not_null())
            .column(ColumnDef::new("thrower_name", "varchar").not_null())
            .column(ColumnDef::new("x", "real").not_null())
            .column(ColumnDef::new("y", "real").not_null())
            .column(ColumnDef::new("z", "real").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("convex_hulls_2d", "text[]").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "inferno_positions_match_checksum_round_number_idx",
        "inferno_positions",
        &["match_checksum", "round_number"],
        false,
        None,
    )));

    // Recreate hostage_positions.
    stmts.push(SqlQuery::ddl(drop_table_sql("hostage_positions", true)));
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("hostage_positions", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "hostage_positions_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("x", "bytea").not_null())
            .column(ColumnDef::new("y", "bytea").not_null())
            .column(ColumnDef::new("z", "bytea").not_null())
            .column(ColumnDef::new("state_ticks", "bytea").not_null())
            .column(ColumnDef::new("states", "bytea").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "hostage_positions_match_checksum_round_number_idx",
        "hostage_positions",
        &["match_checksum", "round_number"],
        false,
        None,
    )));

    // Recreate chicken_positions.
    stmts.push(SqlQuery::ddl(drop_table_sql("chicken_positions", true)));
    stmts.push(SqlQuery::ddl(
        CreateTableDef::new("chicken_positions", false)
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .foreign_key(ForeignKeyDef::cascade(
                "chicken_positions_match_checksum_fk",
                &["match_checksum"],
                "matches",
                &["checksum"],
            ))
            .column(ColumnDef::new("round_number", "integer").not_null())
            .column(ColumnDef::new("ticks", "bytea").not_null())
            .column(ColumnDef::new("x", "bytea").not_null())
            .column(ColumnDef::new("y", "bytea").not_null())
            .column(ColumnDef::new("z", "bytea").not_null())
            .to_sql(),
    ));
    stmts.push(SqlQuery::ddl(create_index_sql(
        "chicken_positions_match_checksum_round_number_idx",
        "chicken_positions",
        &["match_checksum", "round_number"],
        false,
        None,
    )));

    // PL/pgSQL helpers for querying big-endian packed bytea arrays in SQL.
    stmts.push(SqlQuery::ddl(
        "CREATE OR REPLACE FUNCTION float32_be(buf bytea, idx integer) RETURNS real LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL SAFE AS $$ \
         DECLARE w bytea := substring(buf FROM idx * 4 + 1 FOR 4); bits bigint; e integer; m integer; v float8; \
         BEGIN IF idx < 0 OR length(w) < 4 THEN RETURN NULL; END IF; \
         bits := (get_byte(w, 0)::bigint << 24) | (get_byte(w, 1) << 16) | (get_byte(w, 2) << 8) | get_byte(w, 3); \
         e := (bits >> 23) & 255; m := bits & 8388607; \
         IF e = 255 THEN RETURN CASE WHEN m <> 0 THEN 'NaN'::real WHEN bits >> 31 = 1 THEN '-Infinity'::real ELSE 'Infinity'::real END; END IF; \
         v := CASE WHEN e = 0 THEN m * 2::float8 ^ -149 ELSE (m + 8388608) * 2::float8 ^ (e - 150) END; \
         RETURN CASE WHEN bits >> 31 = 1 THEN -v ELSE v END; END $$",
    ));
    stmts.push(SqlQuery::ddl(
        "CREATE OR REPLACE FUNCTION float32_be_array(buf bytea) RETURNS real[] LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL SAFE AS $$ \
         DECLARE b bytea := buf || ''::bytea; result real[] := '{}'; \
         BEGIN FOR k IN 0 .. length(b) / 4 - 1 LOOP result[k + 1] := float32_be(b, k); END LOOP; RETURN result; END $$",
    ));
    stmts.push(SqlQuery::ddl(
        "CREATE OR REPLACE FUNCTION int32_be_array(buf bytea) RETURNS integer[] LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL SAFE AS $$ \
         DECLARE b bytea := buf || ''::bytea; result integer[] := '{}'; bits bigint; \
         BEGIN FOR k IN 0 .. length(b) / 4 - 1 LOOP \
         bits := (get_byte(b, k * 4)::bigint << 24) | (get_byte(b, k * 4 + 1) << 16) | (get_byte(b, k * 4 + 2) << 8) | get_byte(b, k * 4 + 3); \
         result[k + 1] := CASE WHEN bits >= 2147483648 THEN bits - 4294967296 ELSE bits END; END LOOP; RETURN result; END $$",
    ));
    stmts.push(SqlQuery::ddl(
        "CREATE OR REPLACE FUNCTION bool_array(buf bytea) RETURNS boolean[] LANGUAGE plpgsql IMMUTABLE STRICT PARALLEL SAFE AS $$ \
         DECLARE b bytea := buf || ''::bytea; result boolean[] := '{}'; \
         BEGIN FOR k IN 0 .. length(b) - 1 LOOP result[k + 1] := get_byte(b, k) = 1; END LOOP; RETURN result; END $$",
    ));

    Migration::new(15, "v15_packed_positions_drop_frames", stmts)
}

pub fn migration_v16() -> Migration {
    Migration::new(
        16,
        "v16_update_cs2_de_cbble_radar",
        vec![SqlQuery::new(
            "UPDATE maps SET position_x = $1, position_y = $2, scale = $3 WHERE name = $4 AND game = $5",
            vec![
                SqlParam::I32(-3615),
                SqlParam::I32(2712),
                SqlParam::F64(4.724792),
                SqlParam::Text("de_cbble".to_owned()),
                SqlParam::Text(Game::Cs2.as_str().to_owned()),
            ],
        )],
    )
}

pub fn migration_v17() -> Migration {
    Migration::new(
        17,
        "v17_flash_facing_and_time_to_damage_kill",
        vec![
            SqlQuery::ddl(alter_table_add_column_sql(
                "player_blinds",
                &ColumnDef::new("is_flashed_facing_flashbang", "boolean")
                    .not_null()
                    .default_to("true"),
            )),
            SqlQuery::ddl(alter_table_add_column_sql(
                "damages",
                &ColumnDef::new("time_to_damage", "integer").not_null().default_to("-1"),
            )),
            SqlQuery::ddl(alter_table_add_column_sql(
                "kills",
                &ColumnDef::new("time_to_kill", "integer").not_null().default_to("-1"),
            )),
            SqlQuery::ddl(alter_table_add_column_sql(
                "players",
                &ColumnDef::new("average_time_to_damage", "float8")
                    .not_null()
                    .default_to("-1"),
            )),
            SqlQuery::ddl(alter_table_add_column_sql(
                "players",
                &ColumnDef::new("average_time_to_kill", "float8")
                    .not_null()
                    .default_to("-1"),
            )),
            SqlQuery::ddl(alter_table_add_column_sql(
                "matches",
                &ColumnDef::new("map_geometry_checksum", "varchar"),
            )),
            SqlQuery::ddl(create_index_sql(
                "damages_attacker_steam_id_time_to_damage_idx",
                "damages",
                &["attacker_steam_id"],
                false,
                Some("time_to_damage >= 0"),
            )),
            SqlQuery::ddl(create_index_sql(
                "kills_killer_steam_id_time_to_kill_idx",
                "kills",
                &["killer_steam_id"],
                false,
                Some("time_to_kill >= 0"),
            )),
        ],
    )
}

pub fn migration_v18() -> Migration {
    Migration::new(
        18,
        "v18_add_shots_fire_mode",
        vec![SqlQuery::ddl(alter_table_add_column_sql(
            "shots",
            &ColumnDef::new("fire_mode", "int2").not_null().default_to("-1"),
        ))],
    )
}

pub fn v2_to_v18_migrations() -> Vec<Migration> {
    vec![
        create_round_tags_table(),
        migration_v3(),
        migration_v4(),
        migration_v5(),
        migration_v6(),
        migration_v7(),
        migration_v8(),
        migration_v9(),
        migration_v10(),
        migration_v11(),
        migration_v12(),
        migration_v13(),
        migration_v14(),
        migration_v15(),
        migration_v16(),
        migration_v17(),
        migration_v18(),
    ]
}
