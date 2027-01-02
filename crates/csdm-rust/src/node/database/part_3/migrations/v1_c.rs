// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-maps-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-matches-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-blinds-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-buys-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-comments-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-economies-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-player-positions-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-players-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-rounds-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-shots-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-smokes-start-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-steam-accounts-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-tags-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-teams-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/migrations/v1/create-timestamps-table.ts
//! Schema v1 table migrations (part C: 15 tables + triggers + `player_ban_per_match` view).

use super::super::sql::{ColumnDef, CreateTableDef, ForeignKeyDef, SqlQuery, create_index_sql};
use super::Migration;

fn match_fk(constraint_name: &str) -> ForeignKeyDef {
    ForeignKeyDef::cascade(constraint_name, &["match_checksum"], "matches", &["checksum"])
}

pub fn create_maps_table() -> Migration {
    let sql = CreateTableDef::new("maps", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("game", "varchar").not_null())
        .column(ColumnDef::new("position_x", "integer").not_null())
        .column(ColumnDef::new("position_y", "integer").not_null())
        .column(ColumnDef::new("scale", "float4").not_null())
        .column(ColumnDef::new("threshold_z", "integer").not_null().default_to("0"))
        .unique("maps_name_game_unique", &["name", "game"])
        .to_sql();
    Migration::new(1, "create_maps_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_matches_table() -> Migration {
    let sql = CreateTableDef::new("matches", true)
        .column(ColumnDef::new("checksum", "varchar").not_null().primary_key())
        .column(ColumnDef::new("demo_path", "varchar").not_null())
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
        .column(ColumnDef::new("game_type", "integer").not_null())
        .column(ColumnDef::new("game_mode", "integer").not_null())
        .column(ColumnDef::new("game_mode_str", "varchar"))
        .column(ColumnDef::new("is_ranked", "boolean").not_null())
        .column(ColumnDef::new("kill_count", "integer").not_null())
        .column(ColumnDef::new("death_count", "integer").not_null())
        .column(ColumnDef::new("assist_count", "integer").not_null())
        .column(ColumnDef::new("shot_count", "integer").not_null())
        .column(ColumnDef::new("share_code", "varchar").default_to("''"))
        .column(ColumnDef::new("analyze_date", "timestamptz").not_null().default_to("now()"))
        .column(ColumnDef::new("winner_name", "varchar"))
        .column(ColumnDef::new("winner_side", "int2").not_null().default_to("0"))
        .column(ColumnDef::new("overtime_count", "integer").not_null().default_to("0"))
        .column(ColumnDef::new("max_rounds", "integer").not_null().default_to("30"))
        .column(ColumnDef::new("has_vac_live_ban", "boolean").not_null().default_to("false"))
        .to_sql();
    Migration::new(1, "create_matches_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_player_blinds_table() -> Migration {
    let sql = CreateTableDef::new("player_blinds", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("player_blinds_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("duration", "float8").not_null())
        .column(ColumnDef::new("flasher_steam_id", "varchar").not_null())
        .column(ColumnDef::new("flasher_name", "varchar").not_null())
        .column(ColumnDef::new("flasher_side", "int2").not_null())
        .column(ColumnDef::new("is_flasher_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("flashed_steam_id", "varchar").not_null())
        .column(ColumnDef::new("flashed_name", "varchar").not_null())
        .column(ColumnDef::new("flashed_side", "int2").not_null())
        .column(ColumnDef::new("is_flashed_controlling_bot", "boolean").not_null())
        .to_sql();
    Migration::new(1, "create_player_blinds_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_player_buys_table() -> Migration {
    let sql = CreateTableDef::new("player_buys", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("player_buys_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("player_steam_id", "varchar").not_null())
        .column(ColumnDef::new("player_name", "varchar").not_null())
        .column(ColumnDef::new("player_side", "int2").not_null())
        .column(ColumnDef::new("weapon_name", "varchar").not_null())
        .column(ColumnDef::new("weapon_type", "varchar").not_null())
        .column(ColumnDef::new("weapon_unique_id", "varchar").not_null())
        .column(ColumnDef::new("has_refunded", "boolean").not_null().default_to("false"))
        .to_sql();
    Migration::new(1, "create_player_buys_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_player_comments_table() -> Migration {
    let sql = CreateTableDef::new("player_comments", true)
        .column(ColumnDef::new("steam_id", "varchar").not_null().primary_key())
        .column(ColumnDef::new("comment", "text").not_null().default_to("''"))
        .to_sql();
    Migration::new(1, "create_player_comments_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_player_economies_table() -> Migration {
    let sql = CreateTableDef::new("player_economies", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("player_economies_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("player_steam_id", "varchar").not_null())
        .column(ColumnDef::new("player_name", "varchar").not_null())
        .column(ColumnDef::new("player_side", "int2").default_to("NULL"))
        .column(ColumnDef::new("start_money", "integer").not_null())
        .column(ColumnDef::new("money_spent", "integer").not_null())
        .column(ColumnDef::new("equipment_value", "integer").not_null())
        .column(ColumnDef::new("type", "varchar").not_null())
        .to_sql();
    Migration::new(1, "create_player_economies_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_player_positions_table() -> Migration {
    let sql = CreateTableDef::new("player_positions", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("player_positions_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("player_steam_id", "varchar").not_null())
        .column(ColumnDef::new("player_name", "varchar").not_null())
        .column(ColumnDef::new("is_alive", "boolean").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .column(ColumnDef::new("yaw", "float8").not_null())
        .column(ColumnDef::new("flash_duration_remaining", "float8").not_null())
        .column(ColumnDef::new("side", "int2").not_null())
        .column(ColumnDef::new("health", "integer").not_null())
        .column(ColumnDef::new("money", "integer").not_null())
        .column(ColumnDef::new("armor", "integer").not_null())
        .column(ColumnDef::new("has_helmet", "boolean").not_null())
        .column(ColumnDef::new("has_bomb", "boolean").not_null())
        .column(ColumnDef::new("has_defuse_kit", "boolean").not_null())
        .column(ColumnDef::new("is_ducking", "boolean").not_null())
        .column(ColumnDef::new("is_airborne", "boolean").not_null())
        .column(ColumnDef::new("is_scoping", "boolean").not_null())
        .column(ColumnDef::new("is_defusing", "boolean").not_null())
        .column(ColumnDef::new("is_planting", "boolean").not_null())
        .column(ColumnDef::new("is_grabbing_hostage", "boolean").not_null())
        .column(ColumnDef::new("active_weapon_name", "varchar"))
        .column(ColumnDef::new("equipments", "varchar"))
        .column(ColumnDef::new("grenades", "varchar"))
        .column(ColumnDef::new("pistols", "varchar"))
        .column(ColumnDef::new("smgs", "varchar"))
        .column(ColumnDef::new("rifles", "varchar"))
        .column(ColumnDef::new("heavy", "varchar"))
        .to_sql();
    let idx = create_index_sql(
        "player_positions_match_checksum_round_number_idx",
        "player_positions",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_player_positions_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_players_table() -> Migration {
    let sql = CreateTableDef::new("players", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("players_match_checksum_fk"))
        .column(ColumnDef::new("steam_id", "varchar").not_null())
        .column(ColumnDef::new("index", "int2").not_null())
        .column(ColumnDef::new("team_name", "varchar").not_null())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("kill_count", "integer").not_null())
        .column(ColumnDef::new("death_count", "integer").not_null())
        .column(ColumnDef::new("assist_count", "integer").not_null())
        .column(
            ColumnDef::new("kill_death_ratio", "float4")
                .not_null()
                .generated_stored("ROUND(kill_count/GREATEST(death_count,1)::numeric, 2)"),
        )
        .column(ColumnDef::new("headshot_count", "integer").not_null())
        .column(
            ColumnDef::new("headshot_percentage", "float4")
                .not_null()
                .generated_stored("ROUND(headshot_count*100/GREATEST(kill_count,1))"),
        )
        .column(ColumnDef::new("damage_health", "integer").not_null())
        .column(ColumnDef::new("damage_armor", "integer").not_null())
        .column(ColumnDef::new("first_kill_count", "integer").not_null())
        .column(ColumnDef::new("first_death_count", "integer").not_null())
        .column(ColumnDef::new("mvp_count", "integer").not_null())
        .column(ColumnDef::new("average_damage_per_round", "float4").not_null())
        .column(ColumnDef::new("average_kill_per_round", "float4").not_null())
        .column(ColumnDef::new("average_death_per_round", "float4").not_null())
        .column(ColumnDef::new("utility_damage_per_round", "float4").not_null())
        .column(ColumnDef::new("rank_type", "integer").not_null())
        .column(ColumnDef::new("rank", "integer").not_null())
        .column(ColumnDef::new("old_rank", "integer").not_null())
        .column(ColumnDef::new("wins_count", "integer").not_null())
        .column(ColumnDef::new("bomb_planted_count", "integer").not_null())
        .column(ColumnDef::new("bomb_defused_count", "integer").not_null())
        .column(ColumnDef::new("hostage_rescued_count", "integer").not_null())
        .column(ColumnDef::new("score", "integer").not_null())
        .column(ColumnDef::new("kast", "float4").not_null())
        .column(ColumnDef::new("hltv_rating", "float4").not_null())
        .column(ColumnDef::new("hltv_rating_2", "float4").not_null())
        .column(ColumnDef::new("utility_damage", "integer").not_null())
        .column(ColumnDef::new("trade_kill_count", "integer").not_null())
        .column(ColumnDef::new("trade_death_count", "integer").not_null())
        .column(ColumnDef::new("first_trade_kill_count", "integer").not_null())
        .column(ColumnDef::new("first_trade_death_count", "integer").not_null())
        .column(ColumnDef::new("one_kill_count", "integer").not_null())
        .column(ColumnDef::new("two_kill_count", "integer").not_null())
        .column(ColumnDef::new("three_kill_count", "integer").not_null())
        .column(ColumnDef::new("four_kill_count", "integer").not_null())
        .column(ColumnDef::new("five_kill_count", "integer").not_null())
        .column(ColumnDef::new("inspect_weapon_count", "integer").not_null())
        .column(ColumnDef::new("color", "integer").not_null())
        .column(ColumnDef::new("crosshair_share_code", "varchar").default_to("NULL"))
        .unique("players_steam_id_match_checksum_unique", &["steam_id", "match_checksum"])
        .to_sql();
    Migration::new(1, "create_players_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_rounds_table() -> Migration {
    let sql = CreateTableDef::new("rounds", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("rounds_match_checksum_fk"))
        .column(ColumnDef::new("number", "integer").not_null())
        .column(ColumnDef::new("start_tick", "integer").not_null())
        .column(ColumnDef::new("start_frame", "integer").not_null())
        .column(ColumnDef::new("freeze_time_end_tick", "integer").not_null())
        .column(ColumnDef::new("freeze_time_end_frame", "integer").not_null())
        .column(ColumnDef::new("end_tick", "integer").not_null())
        .column(ColumnDef::new("end_frame", "integer").not_null())
        .column(ColumnDef::new("end_officially_tick", "integer").not_null())
        .column(ColumnDef::new("end_officially_frame", "integer").not_null())
        .column(ColumnDef::new("team_a_name", "varchar").not_null())
        .column(ColumnDef::new("team_b_name", "varchar").not_null())
        .column(ColumnDef::new("team_a_score", "integer").not_null())
        .column(ColumnDef::new("team_b_score", "integer").not_null())
        .column(ColumnDef::new("team_a_side", "int2").not_null())
        .column(ColumnDef::new("team_b_side", "int2").not_null())
        .column(ColumnDef::new("team_a_start_money", "integer").not_null())
        .column(ColumnDef::new("team_b_start_money", "integer").not_null())
        .column(ColumnDef::new("team_a_equipment_value", "integer").not_null())
        .column(ColumnDef::new("team_b_equipment_value", "integer").not_null())
        .column(ColumnDef::new("team_a_money_spent", "integer").not_null())
        .column(ColumnDef::new("team_b_money_spent", "integer").not_null())
        .column(ColumnDef::new("team_a_economy_type", "varchar").not_null())
        .column(ColumnDef::new("team_b_economy_type", "varchar").not_null())
        .column(ColumnDef::new("duration", "integer").not_null())
        .column(ColumnDef::new("end_reason", "int2").not_null())
        .column(ColumnDef::new("winner_name", "varchar").not_null())
        .column(ColumnDef::new("winner_side", "int2").not_null())
        .column(ColumnDef::new("overtime_number", "integer").not_null().default_to("0"))
        .to_sql();
    Migration::new(1, "create_rounds_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_shots_table() -> Migration {
    let sql = CreateTableDef::new("shots", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("shots_match_checksum_fk"))
        .column(ColumnDef::new("round_number", "integer").not_null())
        .column(ColumnDef::new("tick", "integer").not_null())
        .column(ColumnDef::new("frame", "integer").not_null())
        .column(ColumnDef::new("weapon_name", "varchar").not_null())
        .column(ColumnDef::new("weapon_id", "varchar").not_null())
        .column(ColumnDef::new("projectile_id", "varchar").not_null())
        .column(ColumnDef::new("player_steam_id", "varchar").not_null())
        .column(ColumnDef::new("player_side", "int2").not_null())
        .column(ColumnDef::new("player_name", "varchar").not_null())
        .column(ColumnDef::new("player_team_name", "varchar").not_null())
        .column(ColumnDef::new("is_player_controlling_bot", "boolean").not_null())
        .column(ColumnDef::new("x", "float8").not_null())
        .column(ColumnDef::new("y", "float8").not_null())
        .column(ColumnDef::new("z", "float8").not_null())
        .column(ColumnDef::new("player_velocity_x", "float8").not_null())
        .column(ColumnDef::new("player_velocity_y", "float8").not_null())
        .column(ColumnDef::new("player_velocity_z", "float8").not_null())
        .column(ColumnDef::new("player_yaw", "float8").not_null())
        .column(ColumnDef::new("player_pitch", "float8").not_null())
        .column(ColumnDef::new("recoil_index", "float8").not_null())
        .column(ColumnDef::new("aim_punch_angle_x", "float8").not_null())
        .column(ColumnDef::new("aim_punch_angle_y", "float8").not_null())
        .column(ColumnDef::new("view_punch_angle_x", "float8").not_null())
        .column(ColumnDef::new("view_punch_angle_y", "float8").not_null())
        .to_sql();
    let idx1 = create_index_sql("shots_match_checksum_idx", "shots", &["match_checksum"], true, None);
    let idx2 = create_index_sql(
        "shots_match_checksum_round_number_idx",
        "shots",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(
        1,
        "create_shots_table",
        vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx1), SqlQuery::ddl(idx2)],
    )
}

pub fn create_smokes_start_table() -> Migration {
    let sql = CreateTableDef::new("smokes_start", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("smokes_start_match_checksum_fk"))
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
        "smokes_start_match_checksum_round_number_idx",
        "smokes_start",
        &["match_checksum", "round_number"],
        true,
        None,
    );
    Migration::new(1, "create_smokes_start_table", vec![SqlQuery::ddl(sql), SqlQuery::ddl(idx)])
}

pub fn create_steam_accounts_table() -> Migration {
    let table_sql = CreateTableDef::new("steam_accounts", true)
        .column(ColumnDef::new("steam_id", "varchar").primary_key().not_null())
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("avatar", "varchar").not_null())
        .column(ColumnDef::new("last_ban_date", "timestamptz"))
        .column(ColumnDef::new("is_community_banned", "boolean").not_null())
        .column(ColumnDef::new("has_private_profile", "boolean").not_null())
        .column(ColumnDef::new("vac_ban_count", "integer").not_null())
        .column(ColumnDef::new("game_ban_count", "integer").not_null())
        .column(ColumnDef::new("economy_ban", "varchar").not_null())
        .column(ColumnDef::new("creation_date", "timestamptz"))
        .column(ColumnDef::new("created_at", "timestamp").not_null().default_to("now()"))
        .column(ColumnDef::new("updated_at", "timestamp").not_null().default_to("now()"))
        .to_sql();

    let cleanup_fn = "\
CREATE OR REPLACE FUNCTION cleanup_ignored_steam_accounts_tables() \
RETURNS trigger LANGUAGE PLPGSQL AS $$ \
BEGIN DELETE FROM ignored_steam_accounts WHERE steam_id = OLD.steam_id; RETURN OLD; END; $$";

    let delete_trigger = "\
CREATE TRIGGER steam_account_deleted BEFORE DELETE ON steam_accounts \
FOR EACH ROW EXECUTE PROCEDURE cleanup_ignored_steam_accounts_tables();";

    let update_fn = "\
CREATE FUNCTION update_updated_at_steam_account() \
RETURNS TRIGGER LANGUAGE PLPGSQL AS $$ \
BEGIN NEW.updated_at = now(); RETURN NEW; END; $$;";

    let update_trigger = "\
CREATE TRIGGER update_steam_account_updated_at BEFORE UPDATE ON steam_accounts \
FOR EACH ROW EXECUTE PROCEDURE update_updated_at_steam_account();";

    let view_sql = "\
CREATE OR REPLACE VIEW player_ban_per_match AS \
WITH match_steam_ids_with_date AS (\
  SELECT matches.checksum, matches.date AS match_date, players.steam_id \
  FROM matches LEFT JOIN players ON matches.checksum = players.match_checksum\
) \
SELECT checksum AS match_checksum, \
SUM(CASE WHEN steam_accounts.last_ban_date IS NULL THEN 0 ELSE 1 END) AS player_ban_count \
FROM match_steam_ids_with_date \
LEFT JOIN steam_accounts ON steam_accounts.steam_id = match_steam_ids_with_date.steam_id \
WHERE steam_accounts.last_ban_date >= match_steam_ids_with_date.match_date \
AND steam_accounts.steam_id NOT IN (SELECT steam_id FROM ignored_steam_accounts) \
GROUP BY match_steam_ids_with_date.checksum";

    Migration::new(
        1,
        "create_steam_accounts_table",
        vec![
            SqlQuery::ddl(table_sql),
            SqlQuery::ddl(cleanup_fn),
            SqlQuery::ddl(delete_trigger),
            SqlQuery::ddl(update_fn),
            SqlQuery::ddl(update_trigger),
            SqlQuery::ddl(view_sql),
        ],
    )
}

pub fn create_tags_table() -> Migration {
    let table_sql = CreateTableDef::new("tags", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("name", "varchar").not_null().unique())
        .column(ColumnDef::new("color", "varchar").not_null())
        .to_sql();
    let cleanup_fn = "\
CREATE OR REPLACE FUNCTION delete_checksum_tag_relation() \
RETURNS trigger LANGUAGE PLPGSQL AS $$ \
BEGIN DELETE FROM checksum_tags WHERE tag_id IN(OLD.id); RETURN OLD; END; $$";
    let delete_trigger = "\
CREATE TRIGGER tag_deleted BEFORE DELETE ON tags \
FOR EACH ROW EXECUTE PROCEDURE delete_checksum_tag_relation();";
    Migration::new(
        1,
        "create_tags_table",
        vec![
            SqlQuery::ddl(table_sql),
            SqlQuery::ddl(cleanup_fn),
            SqlQuery::ddl(delete_trigger),
        ],
    )
}

pub fn create_teams_table() -> Migration {
    let sql = CreateTableDef::new("teams", true)
        .column(ColumnDef::new("id", "bigserial").primary_key().not_null())
        .column(ColumnDef::new("match_checksum", "varchar").not_null())
        .foreign_key(match_fk("teams_match_checksum_fk"))
        .column(ColumnDef::new("name", "varchar").not_null())
        .column(ColumnDef::new("current_side", "int2").not_null())
        .column(ColumnDef::new("score", "integer").not_null())
        .column(ColumnDef::new("score_first_half", "integer").not_null())
        .column(ColumnDef::new("score_second_half", "integer").not_null())
        .column(ColumnDef::new("letter", "varchar").not_null())
        .to_sql();
    Migration::new(1, "create_teams_table", vec![SqlQuery::ddl(sql)])
}

pub fn create_timestamps_table() -> Migration {
    let sql = CreateTableDef::new("timestamps", true)
        .column(ColumnDef::new("name", "varchar").not_null().unique().primary_key())
        .column(ColumnDef::new("date", "timestamptz").not_null().default_to("now()"))
        .to_sql();
    Migration::new(1, "create_timestamps_table", vec![SqlQuery::ddl(sql)])
}

pub fn v1_c_migrations() -> Vec<Migration> {
    vec![
        create_maps_table(),
        create_matches_table(),
        create_player_blinds_table(),
        create_player_buys_table(),
        create_player_comments_table(),
        create_player_economies_table(),
        create_player_positions_table(),
        create_players_table(),
        create_rounds_table(),
        create_shots_table(),
        create_smokes_start_table(),
        create_steam_accounts_table(),
        create_tags_table(),
        create_teams_table(),
        create_timestamps_table(),
    ]
}
