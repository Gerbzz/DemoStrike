// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-accounts-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-match-players-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-match-teams-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-faceit-matches-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-flashbangs-explode-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-bounces-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-positions-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-grenade-projectiles-destroy-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-he-grenades-explode-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-pick-up-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-picked-up-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-positions-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-hostage-rescued-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-ignored-steam-accounts-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-inferno-positions-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-kills-table.ts
//! Schema v1 table migrations (part B: 16 tables).

use super::super::sql::{ColumnDef, CreateTableDef, ForeignKeyDef, SqlQuery, create_index_sql};
use super::Migration;

fn match_fk(constraint_name: &str) -> ForeignKeyDef {
    ForeignKeyDef::cascade(constraint_name, &["match_checksum"], "matches", &["checksum"])
}

fn grenade_event_migration(table: &str, fk_name: &str, has_grenade_name: bool, migration_name: &str) -> Migration {
    let mut def = CreateTableDef::new(table, true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk(fk_name))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null());
    if has_grenade_name {
        def = def.column(ColumnDef::new("grenade_name", "varchar").not_null());
    }
    let sql = def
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
        &format!("{table}_match_checksum_round_number_idx"),
        table,
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, migration_name, vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

fn hostage_event_migration(table: &str, fk_name: &str, migration_name: &str) -> Migration {
    let sql = CreateTableDef::new(table, true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk(fk_name))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("hostage_entity_id", "integer").not_null())
        .column(ColumnDef::new("player_steam_id", "varchar").not_null())
        .column(ColumnDef::new("is_player_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .to_sql();
    Migration::new(1, migration_name, vec![SqlQuery::ddl(sql)])
}

pub fn create_faceit_accounts_table() -> Migration {
    let sql = CreateTableDef::new("faceit_accounts", true)
        .column(ColumnDef::new("id", "varchar").not_null().unique().primary_key())
        .column(ColumnDef::new("nickname", "varchar").not_null())
        .column(ColumnDef::new("avatar_url", "varchar").not_null())
        .column(ColumnDef::new("is_current", "boolean").not_null())
        .to_sql();
    Migration::new(1, "create_faceit_accounts_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_faceit_match_players_table() -> Migration {
    let sql = CreateTableDef::new("faceit_match_players", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("faceit_id", "varchar").not_null())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("avatar_url", "varchar").not_null())
        .column(ColumnDef::new("team_id", "varchar").not_null())
        .column(ColumnDef::new("team_name", "varchar").not_null())
        .column(ColumnDef::new("kill_count", "integer").not_null())
        .column(ColumnDef::new("assist_count", "integer").not_null())
        .column(ColumnDef::new("death_count", "integer").not_null())
        .column(ColumnDef::new("headshot_count", "integer").not_null())
        .column(ColumnDef::new("headshot_percentage", "float4").not_null())
        .column(ColumnDef::new("kill_death_ratio", "float4").not_null())
        .column(ColumnDef::new("kill_per_round", "float4").not_null())
        .column(ColumnDef::new("mvp_count", "integer").not_null())
        .column(ColumnDef::new("three_kill_count", "integer").not_null())
        .column(ColumnDef::new("four_kill_count", "integer").not_null())
        .column(ColumnDef::new("five_kill_count", "integer").not_null())
        .column(ColumnDef::new("faceit_match_id", "varchar").not_null())
        .foreign_key(ForeignKeyDef::cascade(
            "faceit_match_players_match_id_fk",
            &["faceit_match_id"],
            "faceit_matches",
            &["id"],
        ))
        .unique(
            "faceit_match_players_faceit_id_faceit_match_id_unique",
            &["faceit_id", "faceit_match_id"],
        )
        .to_sql();
    Migration::new(1, "create_faceit_match_players_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_faceit_match_teams_table() -> Migration {
    let sql = CreateTableDef::new("faceit_match_teams", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("faceit_id", "varchar").not_null())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("score", "integer").not_null())
        .column(ColumnDef::new("first_half_score", "integer").not_null())
        .column(ColumnDef::new("second_half_score", "integer").not_null())
        .column(ColumnDef::new("overtime_score", "integer").not_null())
        .column(ColumnDef::new("faceit_match_id", "varchar").not_null())
        .foreign_key(ForeignKeyDef::cascade(
            "faceit_match_teams_match_id_fk",
            &["faceit_match_id"],
            "faceit_matches",
            &["id"],
        ))
        .unique(
            "faceit_match_teams_faceit_id_faceit_match_id_unique",
            &["faceit_id", "faceit_match_id"],
        )
        .to_sql();
    Migration::new(1, "create_faceit_match_teams_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_faceit_matches_table() -> Migration {
    let sql = CreateTableDef::new("faceit_matches", true)
        .column(ColumnDef::new("id", "varchar").not_null().unique().primary_key())
        .column(ColumnDef::new("game", "varchar").not_null())
        .column(ColumnDef::new("date", "timestamptz").not_null())
        .column(ColumnDef::new("duration_in_seconds", "integer").not_null())
        .column(ColumnDef::new("demo_url", "varchar").not_null())
        .column(ColumnDef::new("map_name", "varchar").not_null())
        .column(ColumnDef::new("url", "varchar").not_null())
        .column(ColumnDef::new("game_mode", "varchar").not_null())
        .column(ColumnDef::new("winner_id", "varchar").not_null())
        .column(ColumnDef::new("winner_name", "varchar").not_null())
        .to_sql();
    Migration::new(1, "create_faceit_matches_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_flashbangs_explode_table() -> Migration {
    grenade_event_migration(
        "flashbangs_explode",
        "flashbangs_explode_match_checksum_fk",
        false,
        "create_flashbangs_explode_table",
    )
}

pub fn create_grenade_bounces_table() -> Migration {
    grenade_event_migration(
        "grenade_bounces",
        "grenade_bounces_match_checksum_fk",
        true,
        "create_grenade_bounces_table",
    )
}

pub fn create_grenade_positions_table() -> Migration {
    grenade_event_migration(
        "grenade_positions",
        "grenade_positions_match_checksum_fk",
        true,
        "create_grenade_positions_table",
    )
}

pub fn create_grenade_projectiles_destroy_table() -> Migration {
    grenade_event_migration(
        "grenade_projectiles_destroy",
        "grenade_projectiles_destroy_match_checksum_fk",
        true,
        "create_grenade_projectiles_destroy_table",
    )
}

pub fn create_he_grenades_explode_table() -> Migration {
    grenade_event_migration(
        "he_grenades_explode",
        "he_grenades_explode_match_checksum_fk",
        false,
        "create_he_grenades_explode_table",
    )
}

pub fn create_hostage_pick_up_start_table() -> Migration {
    hostage_event_migration(
        "hostage_pick_up_start",
        "hostage_pick_up_start_match_checksum_fk",
        "create_hostage_pick_up_start_table",
    )
}

pub fn create_hostage_picked_up_table() -> Migration {
    hostage_event_migration(
        "hostage_picked_up",
        "hostage_picked_up_match_checksum_fk",
        "create_hostage_picked_up_table",
    )
}

pub fn create_hostage_positions_table() -> Migration {
    let sql = CreateTableDef::new("hostage_positions", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("hostage_positions_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("state", "integer").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .to_sql();
    let idx = create_index_sql(
        "hostage_positions_match_checksum_round_number_idx",
        "hostage_positions",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_hostage_positions_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_hostage_rescued_table() -> Migration {
    hostage_event_migration(
        "hostage_rescued",
        "hostage_rescued_match_checksum_fk",
        "create_hostage_rescued_table",
    )
}

pub fn create_ignored_steam_accounts_table() -> Migration {
    let sql = CreateTableDef::new("ignored_steam_accounts", true)
        .column(
            ColumnDef::new("steam_id", "varchar")
                .not_null()
                .primary_key()
                .check("length((steam_id)::text) > 0"),
        )
        .to_sql();
    Migration::new(1, "create_ignored_steam_accounts_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_inferno_positions_table() -> Migration {
    let sql = CreateTableDef::new("inferno_positions", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("inferno_position_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("thrower_steam_id", "varchar").not_null())
        .column(ColumnDef::new("thrower_name", "varchar").not_null())
        .column(ColumnDef::new("unique_id", "varchar").not_null())
        .column(ColumnDef::new("convex_hull_2d", "varchar").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .to_sql();
    let idx = create_index_sql(
        "inferno_positions_match_checksum_round_number_idx",
        "inferno_positions",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_inferno_positions_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_kills_table() -> Migration {
    let sql = CreateTableDef::new("kills", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("kills_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("killer_steam_id", "varchar").default_to("NULL"))
        .column(ColumnDef::new("killer_name", "varchar").default_to("NULL"))
        .column(ColumnDef::new("killer_team_name", "varchar").default_to("NULL"))
        .column(ColumnDef::new("killer_side", "int2").default_to("NULL"))
        .column(ColumnDef::new("victim_steam_id", "varchar").not_null())
        .column(ColumnDef::new("victim_name", "varchar").not_null())
        .column(ColumnDef::new("victim_team_name", "varchar").not_null())
        .column(ColumnDef::new("victim_side", "int2").not_null())
        .column(ColumnDef::new("assister_steam_id", "varchar").default_to("NULL"))
        .column(ColumnDef::new("assister_name", "varchar").default_to("NULL"))
        .column(ColumnDef::new("assister_team_name", "varchar").default_to("NULL"))
        .column(ColumnDef::new("assister_side", "int2").default_to("NULL"))
        .column(ColumnDef::new("is_headshot", "boolean").not_null())
        .column(ColumnDef::new("is_assisted_flash", "boolean").not_null())
        .column(ColumnDef::new("penetrated_objects", "integer").not_null())
        .column(ColumnDef::new("killer_x", "float8").not_null())
        .column(ColumnDef::new("killer_y", "float8").not_null())
        .column(ColumnDef::new("killer_z", "float8").not_null())
        .column(ColumnDef::new("is_killer_airborne", "boolean").not_null())
        .column(ColumnDef::new("is_killer_blinded", "boolean").not_null())
        .column(ColumnDef::new("victim_x", "float8").not_null())
        .column(ColumnDef::new("victim_y", "float8").not_null())
        .column(ColumnDef::new("victim_z", "float8").not_null())
        .column(ColumnDef::new("is_victim_airborne", "boolean").not_null())
        .column(ColumnDef::new("is_victim_blinded", "boolean").not_null())
        .column(ColumnDef::new("is_victim_inspecting_weapon", "boolean").not_null())
        .column(ColumnDef::new("assister_x", "float8").not_null())
        .column(ColumnDef::new("assister_y", "float8").not_null())
        .column(ColumnDef::new("assister_z", "float8").not_null())
        .column(ColumnDef::new("weapon_name", "varchar").not_null())
        .column(ColumnDef::new("weapon_type", "varchar").not_null())
        .column(ColumnDef::new("is_killer_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("is_victim_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("is_assister_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("is_trade_kill", "boolean").not_null())
        .column(ColumnDef::new("is_trade_death", "boolean").not_null())
        .column(ColumnDef::new("is_through_smoke", "boolean").not_null())
        .column(ColumnDef::new("is_no_scope", "boolean").not_null())
        .column(ColumnDef::new("distance", "float8").not_null())
        .to_sql();
    Migration::new(1, "create_kills_table", vec![SqlQuery::ddl(sql)])
}

pub fn v1_b_migrations() -> Vec<Migration> {
    vec![
        create_faceit_accounts_table(),
        create_faceit_match_players_table(),
        create_faceit_match_teams_table(),
        create_faceit_matches_table(),
        create_flashbangs_explode_table(),
        create_grenade_bounces_table(),
        create_grenade_positions_table(),
        create_grenade_projectiles_destroy_table(),
        create_he_grenades_explode_table(),
        create_hostage_pick_up_start_table(),
        create_hostage_picked_up_table(),
        create_hostage_positions_table(),
        create_hostage_rescued_table(),
        create_ignored_steam_accounts_table(),
        create_inferno_positions_table(),
        create_kills_table(),
    ]
}
