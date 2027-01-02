// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-defuse-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-defused-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-exploded-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-plant-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-bombs-planted-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chat-messages-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-checksum-tags-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chicken-deaths-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-chicken-positions-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-clutches-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-comments-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-damages-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-decoys-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-demo-paths-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-demos-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-downloads-history-table.ts
//! Schema v1 table migrations (part A: 16 tables).

use super::super::sql::{ColumnDef, CreateTableDef, ForeignKeyDef, SqlQuery, create_index_sql};
use super::Migration;

fn match_fk(constraint_name: &str) -> ForeignKeyDef {
    ForeignKeyDef::cascade(constraint_name, &["match_checksum"], "matches", &["checksum"])
}

fn bomb_event_table(table: &str, fk_name: &str, has_site: bool, actor_prefix: &str) -> CreateTableDef {
    let mut def = CreateTableDef::new(table, true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk(fk_name))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null());
    if has_site {
        def = def.column(ColumnDef::new("site", "varchar").not_null());
    }
    def.column(ColumnDef::new(format!("{actor_prefix}_steam_id"), "varchar").not_null())
        .column(ColumnDef::new(format!("{actor_prefix}_name"), "varchar").not_null())
        .column(ColumnDef::new(format!("is_{actor_prefix}_controlling_bot"), "boolean").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
}

pub fn create_bombs_defuse_start_table() -> Migration {
    Migration::new(
        1,
        "create_bombs_defuse_start_table",
        vec![SqlQuery::ddl(
            bomb_event_table("bombs_defuse_start", "bombs_defuse_start_match_checksum_fk", false, "defuser").to_sql(),
        )],
    )
}

pub fn create_bombs_defused_table() -> Migration {
    let sql = bomb_event_table("bombs_defused", "bombs_defused_match_checksum_fk", true, "defuser")
        .column(ColumnDef::new("ct_alive_count", "integer").not_null())
        .column(ColumnDef::new("t_alive_count", "integer").not_null())
        .to_sql();
    Migration::new(1, "create_bombs_defused_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_bombs_exploded_table() -> Migration {
    Migration::new(
        1,
        "create_bombs_exploded_table",
        vec![SqlQuery::ddl(
            bomb_event_table("bombs_exploded", "bombs_exploded_match_checksum_fk", true, "planter").to_sql(),
        )],
    )
}

pub fn create_bombs_plant_start_table() -> Migration {
    Migration::new(
        1,
        "create_bombs_plant_start_table",
        vec![SqlQuery::ddl(
            bomb_event_table("bombs_plant_start", "bombs_plant_start_match_checksum_fk", true, "planter").to_sql(),
        )],
    )
}

pub fn create_bombs_planted_table() -> Migration {
    Migration::new(
        1,
        "create_bombs_planted_table",
        vec![SqlQuery::ddl(
            bomb_event_table("bombs_planted", "bombs_planted_match_checksum_fk", true, "planter").to_sql(),
        )],
    )
}

pub fn create_chat_messages_table() -> Migration {
    let sql = CreateTableDef::new("chat_messages", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("chat_messages_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("message", "varchar").not_null().default_to("''"))
        .column(ColumnDef::new("sender_steam_id", "varchar").not_null())
        .column(ColumnDef::new("sender_name", "varchar").not_null())
        .column(ColumnDef::new("sender_is_alive", "boolean").not_null())
        .column(ColumnDef::new("sender_side", "int2").not_null())
        .to_sql();
    Migration::new(1, "create_chat_messages_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_checksum_tags_table() -> Migration {
    let sql = CreateTableDef::new("checksum_tags", true)
        .column(ColumnDef::new("checksum", "varchar").not_null())
        .column(ColumnDef::new("tag_id", "int8").not_null())
        .unique("checksum_tags_checksum_tag_id_unique", &["checksum", "tag_id"])
        .to_sql();
    Migration::new(1, "create_checksum_tags_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_chicken_deaths_table() -> Migration {
    let sql = CreateTableDef::new("chicken_deaths", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("chicken_deaths_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("killer_steam_id", "varchar").not_null())
        .column(ColumnDef::new("weapon_name", "varchar").not_null())
        .to_sql();
    Migration::new(1, "create_chicken_deaths_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_chicken_positions_table() -> Migration {
    let sql = CreateTableDef::new("chicken_positions", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("chicken_positions_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .to_sql();
    let idx = create_index_sql(
        "chicken_positions_match_checksum_round_number_idx",
        "chicken_positions",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_chicken_positions_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_clutches_table() -> Migration {
    let sql = CreateTableDef::new("clutches", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("clutches_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("clutcher_name", "varchar").not_null())
        .column(ColumnDef::new("clutcher_steam_id", "varchar").not_null())
        .column(ColumnDef::new("won", "boolean").not_null())
        .column(ColumnDef::new("side", "int2").not_null())
        .column(ColumnDef::new("opponent_count", "integer").not_null())
        .column(ColumnDef::new("has_clutcher_survived", "boolean").not_null())
        .column(ColumnDef::new("clutcher_kill_count", "integer").not_null())
        .to_sql();
    Migration::new(1, "create_clutches_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_comments_table() -> Migration {
    let sql = CreateTableDef::new("comments", true)
        .column(ColumnDef::new("checksum", "varchar").not_null().primary_key())
        .column(ColumnDef::new("comment", "text").not_null().default_to("''"))
        .unique("comments_checksum_comment_unique", &["checksum", "comment"])
        .to_sql();
    Migration::new(1, "create_comments_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_damages_table() -> Migration {
    let sql = CreateTableDef::new("damages", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("damages_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("health_damage", "integer").not_null())
        .column(ColumnDef::new("armor_damage", "integer").not_null())
        .column(ColumnDef::new("victim_health", "integer").not_null())
        .column(ColumnDef::new("victim_new_health", "integer").not_null())
        .column(ColumnDef::new("victim_armor", "integer").not_null())
        .column(ColumnDef::new("victim_new_armor", "integer").not_null())
        .column(ColumnDef::new("is_victim_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("hitgroup", "int2").not_null())
        .column(ColumnDef::new("weapon_name", "varchar").not_null())
        .column(ColumnDef::new("weapon_type", "varchar").not_null())
        .column(ColumnDef::new("attacker_steam_id", "varchar"))
        .column(ColumnDef::new("attacker_side", "int2").not_null())
        .column(ColumnDef::new("attacker_team_name", "varchar"))
        .column(ColumnDef::new("is_attacker_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("victim_steam_id", "varchar").not_null())
        .column(ColumnDef::new("victim_side", "int2").not_null())
        .column(ColumnDef::new("victim_team_name", "varchar").not_null())
        .column(ColumnDef::new("weapon_unique_id", "varchar").not_null())
        .to_sql();
    Migration::new(1, "create_damages_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_decoys_start_table() -> Migration {
    let sql = CreateTableDef::new("decoys_start", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("decoys_start_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("thrower_steam_id", "varchar").not_null())
        .column(ColumnDef::new("thrower_name", "varchar").not_null())
        .column(ColumnDef::new("thrower_team_name", "varchar").not_null())
        .column(ColumnDef::new("thrower_side", "int2").not_null())
        .column(ColumnDef::new("thrower_velocity_x", "float8").not_null())
        .column(ColumnDef::new("thrower_velocity_y", "float8").not_null())
        .column(ColumnDef::new("thrower_velocity_z", "float8").not_null())
        .column(ColumnDef::new("thrower_yaw", "float8").not_null())
        .column(ColumnDef::new("thrower_pitch", "float8").not_null())
        .column(ColumnDef::new("grenade_id", "varchar").not_null())
        .column(ColumnDef::new("projectile_id", "varchar").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .to_sql();
    let idx = create_index_sql(
        "decoys_start_match_checksum_round_number_idx",
        "decoys_start",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_decoys_start_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_demo_paths_table() -> Migration {
    let sql = CreateTableDef::new("demo_paths", true)
        .column(ColumnDef::new("checksum", "varchar").not_null())
        .column(ColumnDef::new("file_path", "varchar").not_null())
        .primary_key("demo_paths_pk", &["checksum", "file_path"])
        .to_sql();
    Migration::new(1, "create_demo_paths_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_demos_table() -> Migration {
    let sql = CreateTableDef::new("demos", true)
        .column(ColumnDef::new("checksum", "varchar").not_null().primary_key())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("game", "varchar").not_null())
        .column(ColumnDef::new("source", "varchar").not_null())
        .column(ColumnDef::new("type", "varchar").not_null())
        .column(ColumnDef::new("date", "timestamptz").not_null())
        .column(ColumnDef::new("map_name", "varchar").not_null())
        .column(ColumnDef::new("tick_count", "integer").not_null())
        .column(ColumnDef::new("tickrate", "double precision").not_null())
        .column(ColumnDef::new("framerate", "double precision").not_null())
        .column(ColumnDef::new("duration", "double precision").not_null())
        .column(ColumnDef::new("server_name", "varchar").not_null())
        .column(ColumnDef::new("client_name", "varchar").not_null())
        .column(ColumnDef::new("network_protocol", "integer").not_null().default_to("0"))
        .column(ColumnDef::new("build_number", "integer").not_null().default_to("0"))
        .column(ColumnDef::new("share_code", "varchar").default_to("''"))
        .to_sql();
    Migration::new(1, "create_demos_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_downloads_history_table() -> Migration {
    let sql = CreateTableDef::new("download_history", true)
        .column(ColumnDef::new("match_id", "varchar").primary_key())
        .column(ColumnDef::new("downloaded_at", "timestamp").not_null().default_to("now()"))
        .to_sql();
    Migration::new(1, "create_downloads_history_table", vec![SqlQuery::ddl(sql)])
}

pub fn v1_a_migrations() -> Vec<Migration> {
    vec![
        create_bombs_defuse_start_table(),
        create_bombs_defused_table(),
        create_bombs_exploded_table(),
        create_bombs_plant_start_table(),
        create_bombs_planted_table(),
        create_chat_messages_table(),
        create_checksum_tags_table(),
        create_chicken_deaths_table(),
        create_chicken_positions_table(),
        create_clutches_table(),
        create_comments_table(),
        create_damages_table(),
        create_decoys_start_table(),
        create_demo_paths_table(),
        create_demos_table(),
        create_downloads_history_table(),
    ]
}
