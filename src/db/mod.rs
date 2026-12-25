//! SQLite persistence. Versioned migrations via PRAGMA user_version.

pub mod legacy_import;
pub mod queries;

use crate::error::{AppError, AppResult};
use rusqlite::Connection;
use std::path::{Path, PathBuf};

/// Current canonical SQLite schema version (`PRAGMA user_version`).
pub const SCHEMA_VERSION: i64 = 14;
/// Number of non-export automatic backups retained by `prune_backups`.
pub const DEFAULT_BACKUP_KEEP: usize = 10;

const MIGRATIONS: &[&str] = &[
    // v1 — initial schema
    r#"
    CREATE TABLE matches (
        id INTEGER PRIMARY KEY,
        file_path TEXT NOT NULL UNIQUE,
        file_name TEXT NOT NULL,
        map_name TEXT NOT NULL,
        tick_rate REAL NOT NULL,
        duration_ticks INTEGER NOT NULL DEFAULT 0,
        rounds_count INTEGER NOT NULL DEFAULT 0,
        score_ct INTEGER NOT NULL DEFAULT 0,
        score_t INTEGER NOT NULL DEFAULT 0,
        imported_at TEXT NOT NULL
    );

    CREATE TABLE players (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        steamid TEXT NOT NULL,
        name TEXT NOT NULL,
        PRIMARY KEY (match_id, steamid)
    );

    CREATE TABLE rounds (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        start_tick INTEGER,
        freeze_end_tick INTEGER,
        end_tick INTEGER,
        winner TEXT,
        end_reason TEXT,
        ct_equip_value INTEGER,
        t_equip_value INTEGER,
        PRIMARY KEY (match_id, round_number)
    );

    CREATE TABLE utility_events (
        id INTEGER PRIMARY KEY,
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        utility_type TEXT NOT NULL,
        thrower_steamid TEXT NOT NULL,
        thrower_name TEXT NOT NULL,
        thrower_team TEXT NOT NULL,
        throw_tick INTEGER NOT NULL,
        throw_time REAL NOT NULL DEFAULT 0,
        throw_x REAL NOT NULL, throw_y REAL NOT NULL, throw_z REAL NOT NULL,
        detonate_tick INTEGER,
        detonate_x REAL, detonate_y REAL, detonate_z REAL,
        land_x REAL, land_y REAL, land_z REAL,
        trajectory TEXT NOT NULL DEFAULT '[]',
        bounces TEXT NOT NULL DEFAULT '[]',
        blind_enemy_duration REAL NOT NULL DEFAULT 0,
        blind_team_duration REAL NOT NULL DEFAULT 0,
        enemies_blinded INTEGER NOT NULL DEFAULT 0,
        teammates_blinded INTEGER NOT NULL DEFAULT 0,
        damage_enemy INTEGER NOT NULL DEFAULT 0,
        damage_team INTEGER NOT NULL DEFAULT 0,
        kills INTEGER NOT NULL DEFAULT 0,
        flash_assists INTEGER NOT NULL DEFAULT 0,
        nearby_players TEXT NOT NULL DEFAULT '[]',
        round_winner TEXT,
        favorite INTEGER NOT NULL DEFAULT 0
    );
    CREATE INDEX idx_events_match ON utility_events(match_id);
    CREATE INDEX idx_events_type ON utility_events(utility_type);
    CREATE INDEX idx_events_thrower ON utility_events(thrower_steamid);
    CREATE INDEX idx_events_round ON utility_events(round_number);
    CREATE INDEX idx_events_favorite ON utility_events(favorite);

    CREATE TABLE tags (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE COLLATE NOCASE
    );
    CREATE TABLE event_tags (
        event_id INTEGER NOT NULL REFERENCES utility_events(id) ON DELETE CASCADE,
        tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
        PRIMARY KEY (event_id, tag_id)
    );

    CREATE TABLE collections (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL,
        created_at TEXT NOT NULL
    );
    CREATE TABLE collection_events (
        collection_id INTEGER NOT NULL REFERENCES collections(id) ON DELETE CASCADE,
        event_id INTEGER NOT NULL REFERENCES utility_events(id) ON DELETE CASCADE,
        position INTEGER NOT NULL DEFAULT 0,
        PRIMARY KEY (collection_id, event_id)
    );

    CREATE TABLE render_jobs (
        id INTEGER PRIMARY KEY,
        status TEXT NOT NULL DEFAULT 'queued',
        progress REAL NOT NULL DEFAULT 0,
        settings TEXT NOT NULL,
        output_dir TEXT NOT NULL,
        error TEXT,
        created_at TEXT NOT NULL
    );
    CREATE TABLE render_job_events (
        job_id INTEGER NOT NULL REFERENCES render_jobs(id) ON DELETE CASCADE,
        event_id INTEGER NOT NULL REFERENCES utility_events(id) ON DELETE CASCADE,
        position INTEGER NOT NULL DEFAULT 0,
        PRIMARY KEY (job_id, event_id)
    );
    "#,
    // v2 — real CS2 POV capture needs the spectator slot from the demo.
    r#"
    ALTER TABLE utility_events ADD COLUMN observer_slot INTEGER;
    "#,
    // v3 - a grenade-only import must never masquerade as full combat/economy facts.
    r#"
    ALTER TABLE matches ADD COLUMN parser_capability TEXT NOT NULL DEFAULT 'reference-raw-facts';
    "#,
    // v4 - source bytes identify copies at different paths without replacing annotations.
    // Legacy imports have NULL until explicitly reimported; their paths remain intact.
    r#"
    ALTER TABLE matches ADD COLUMN source_sha256 TEXT;
    CREATE UNIQUE INDEX matches_source_sha256_unique ON matches(source_sha256)
        WHERE source_sha256 IS NOT NULL;
    "#,
    // v5 - public SQL read surface: unavailable native combat and flash facts
    // are NULL, including rows written by older builds with storage defaults.
    r#"
    CREATE VIEW utility_events_supported AS
    SELECT e.id, e.match_id, m.parser_capability, e.round_number, e.utility_type,
           e.thrower_steamid, e.thrower_name, e.thrower_team, e.observer_slot,
           e.throw_tick, e.throw_time, e.throw_x, e.throw_y, e.throw_z,
           e.detonate_tick, e.detonate_x, e.detonate_y, e.detonate_z,
           e.land_x, e.land_y, e.land_z, e.trajectory, e.bounces,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.blind_enemy_duration END AS blind_enemy_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.blind_team_duration END AS blind_team_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.enemies_blinded END AS enemies_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.teammates_blinded END AS teammates_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.damage_enemy END AS damage_enemy,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.damage_team END AS damage_team,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.kills END AS kills,
           CASE WHEN m.parser_capability = 'grenade-only-v1' THEN NULL ELSE e.flash_assists END AS flash_assists,
           e.nearby_players, e.round_winner, e.favorite
    FROM utility_events e JOIN matches m ON m.id = e.match_id;
    "#,
    // v6 - old independently attributed totals are not trustworthy. Keep
    // storage and annotations, but mask them until a versioned global pass
    // records complete or ambiguous attribution per metric category.
    r#"
    ALTER TABLE matches ADD COLUMN effect_attribution_version INTEGER;
    ALTER TABLE utility_events ADD COLUMN projectile_entity_id INTEGER;
    ALTER TABLE utility_events ADD COLUMN blind_attribution_complete INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE utility_events ADD COLUMN damage_attribution_complete INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE utility_events ADD COLUMN kill_attribution_complete INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE utility_events ADD COLUMN assist_attribution_complete INTEGER NOT NULL DEFAULT 0;
    CREATE TABLE raw_effect_facts (
        id INTEGER PRIMARY KEY,
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        fact_kind TEXT NOT NULL,
        source_index INTEGER NOT NULL,
        raw_json TEXT NOT NULL,
        resolution TEXT NOT NULL CHECK (resolution IN ('matched','ambiguous','unresolved')),
        assigned_event_id INTEGER REFERENCES utility_events(id) ON DELETE SET NULL,
        candidate_event_ids TEXT NOT NULL,
        UNIQUE(match_id, fact_kind, source_index)
    );
    CREATE INDEX raw_effect_facts_match_resolution ON raw_effect_facts(match_id, resolution);
    DROP VIEW utility_events_supported;
    CREATE VIEW utility_events_supported AS
    SELECT e.id, e.match_id, m.parser_capability, m.effect_attribution_version,
           e.round_number, e.utility_type, e.thrower_steamid, e.thrower_name, e.thrower_team,
           e.observer_slot, e.throw_tick, e.throw_time, e.throw_x, e.throw_y, e.throw_z,
           e.detonate_tick, e.detonate_x, e.detonate_y, e.detonate_z,
           e.land_x, e.land_y, e.land_z, e.trajectory, e.bounces, e.projectile_entity_id,
           e.blind_attribution_complete, e.damage_attribution_complete,
           e.kill_attribution_complete, e.assist_attribution_complete,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.blind_enemy_duration END AS blind_enemy_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.blind_team_duration END AS blind_team_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.enemies_blinded END AS enemies_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.teammates_blinded END AS teammates_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.damage_attribution_complete != 1 THEN NULL ELSE e.damage_enemy END AS damage_enemy,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.damage_attribution_complete != 1 THEN NULL ELSE e.damage_team END AS damage_team,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.kill_attribution_complete != 1 THEN NULL ELSE e.kills END AS kills,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.assist_attribution_complete != 1 THEN NULL ELSE e.flash_assists END AS flash_assists,
           e.nearby_players, e.round_winner, e.favorite
    FROM utility_events e JOIN matches m ON m.id = e.match_id;
    "#,
    // v7 - complete native combat is independent of utility attribution.
    // Nullable metrics preserve unknown side attribution. Older imported
    // matches remain unchanged and cannot claim this coverage version.
    r#"
    CREATE TABLE player_round_combat (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        steamid TEXT NOT NULL,
        side TEXT CHECK (side IN ('CT','T') OR side IS NULL),
        enemy_kills INTEGER,
        deaths INTEGER NOT NULL,
        enemy_assists INTEGER,
        enemy_health_damage INTEGER,
        PRIMARY KEY (match_id, round_number, steamid)
    );
    CREATE INDEX player_round_combat_player ON player_round_combat(match_id, steamid);
    "#,
    // v8 - keep event-level combat for future original CSDM workflows.
    // Additive tables leave prior matches, utility annotations, and render
    // references untouched; old imports do not acquire invented event rows.
    r#"
    CREATE TABLE raw_combat_hurts (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        source_index INTEGER NOT NULL,
        event_order INTEGER,
        tick INTEGER NOT NULL,
        round_number INTEGER NOT NULL,
        weapon TEXT,
        attacker_steamid TEXT,
        attacker_side TEXT,
        victim_steamid TEXT NOT NULL,
        victim_side TEXT,
        raw_dmg_health INTEGER NOT NULL,
        PRIMARY KEY (match_id, source_index)
    );
    CREATE INDEX raw_combat_hurts_timeline ON raw_combat_hurts(match_id, tick, event_order);
    CREATE TABLE raw_combat_deaths (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        source_index INTEGER NOT NULL,
        event_order INTEGER,
        tick INTEGER NOT NULL,
        round_number INTEGER NOT NULL,
        weapon TEXT,
        attacker_steamid TEXT,
        attacker_side TEXT,
        victim_steamid TEXT NOT NULL,
        victim_side TEXT,
        assister_steamid TEXT,
        assister_side TEXT,
        PRIMARY KEY (match_id, source_index)
    );
    CREATE INDEX raw_combat_deaths_timeline ON raw_combat_deaths(match_id, tick, event_order);
    "#,
    // v9 - preserve effective HP alongside the raw source value. Existing
    // imports remain unknown; migration never fabricates health or team facts.
    r#"
    ALTER TABLE raw_combat_hurts ADD COLUMN post_health INTEGER;
    ALTER TABLE raw_combat_hurts ADD COLUMN start_health INTEGER;
    ALTER TABLE raw_combat_hurts ADD COLUMN effective_health_damage INTEGER
        CHECK (effective_health_damage >= 0 OR effective_health_damage IS NULL);
    ALTER TABLE player_round_combat ADD COLUMN effective_enemy_health_damage INTEGER
        CHECK (effective_enemy_health_damage >= 0 OR effective_enemy_health_damage IS NULL);
    ALTER TABLE rounds ADD COLUMN team_a_side TEXT CHECK (team_a_side IN ('CT','T') OR team_a_side IS NULL);
    ALTER TABLE rounds ADD COLUMN team_b_side TEXT CHECK (team_b_side IN ('CT','T') OR team_b_side IS NULL);
    ALTER TABLE player_round_combat ADD COLUMN stable_team TEXT
        CHECK (stable_team IN ('A','B') OR stable_team IS NULL);
    "#,
    // v10 - absolute-tick frame samples for the bounded native 2D viewer.
    // Older rows remain unavailable; migration never infers a trajectory.
    r#"
    ALTER TABLE matches ADD COLUMN viewer_position_version INTEGER;
    CREATE TABLE viewer_player_positions (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        tick INTEGER NOT NULL,
        steamid TEXT NOT NULL,
        name TEXT NOT NULL,
        side TEXT,
        x REAL NOT NULL, y REAL NOT NULL, z REAL NOT NULL,
        is_alive INTEGER,
        health INTEGER,
        yaw REAL,
        PRIMARY KEY (match_id, round_number, tick, steamid)
    );
    CREATE INDEX viewer_player_tick ON viewer_player_positions(match_id, round_number, tick);
    CREATE TABLE viewer_grenade_positions (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        tick INTEGER NOT NULL,
        trajectory_index INTEGER NOT NULL,
        entity_id INTEGER NOT NULL,
        grenade_type TEXT,
        thrower_steamid TEXT,
        x REAL NOT NULL, y REAL NOT NULL, z REAL NOT NULL,
        PRIMARY KEY (match_id, trajectory_index, tick)
    );
    CREATE INDEX viewer_grenade_tick ON viewer_grenade_positions(match_id, round_number, tick);
    "#,
    // v11 - exact observed bomb game events for the original viewer timeline.
    // Legacy imports retain an empty stream until reimported; no site or
    // position is inferred by migration.
    r#"
    ALTER TABLE matches ADD COLUMN viewer_bomb_version INTEGER;
    CREATE TABLE viewer_bomb_events (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        source_index INTEGER NOT NULL,
        round_number INTEGER NOT NULL,
        kind TEXT NOT NULL CHECK (kind IN ('bomb_planted','bomb_defused','bomb_exploded')),
        tick INTEGER NOT NULL,
        actor_steamid TEXT,
        actor_name TEXT,
        site_id INTEGER,
        x REAL, y REAL, z REAL,
        PRIMARY KEY (match_id, source_index)
    );
    CREATE INDEX viewer_bomb_tick ON viewer_bomb_events(match_id, round_number, tick);
    "#,
    // v12 - unified match/round/utility extensions, throw kinematics, callouts,
    // and derived-demo provenance. Trap T-10: create maps, teams, and callouts
    // BEFORE any ALTER TABLE columns reference them so foreign_keys=ON never fails.
    r#"
    CREATE TABLE IF NOT EXISTS maps (
        id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        competitive_status TEXT NOT NULL DEFAULT 'other'
            CHECK (competitive_status IN ('active','recent','other')),
        pos_x REAL NOT NULL,
        pos_y REAL NOT NULL,
        scale REAL NOT NULL,
        radar_size INTEGER NOT NULL DEFAULT 1024,
        radar_layers_json TEXT NOT NULL DEFAULT '[]'
    );

    CREATE TABLE IF NOT EXISTS teams (
        id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        aliases_json TEXT NOT NULL DEFAULT '[]'
    );

    CREATE TABLE IF NOT EXISTS callouts (
        id TEXT PRIMARY KEY,
        map_id TEXT NOT NULL REFERENCES maps(id),
        place_name TEXT NOT NULL,
        display_name TEXT NOT NULL,
        broad_area TEXT,
        UNIQUE (map_id, place_name)
    );

    ALTER TABLE matches ADD COLUMN csdm_checksum TEXT;
    ALTER TABLE matches ADD COLUMN game_type TEXT;
    ALTER TABLE matches ADD COLUMN source_platform TEXT;
    ALTER TABLE matches ADD COLUMN match_date TEXT;
    ALTER TABLE matches ADD COLUMN team_a_name TEXT;
    ALTER TABLE matches ADD COLUMN team_b_name TEXT;
    ALTER TABLE matches ADD COLUMN team_a_id TEXT REFERENCES teams(id);
    ALTER TABLE matches ADD COLUMN team_b_id TEXT REFERENCES teams(id);
    ALTER TABLE matches ADD COLUMN team_a_score INTEGER;
    ALTER TABLE matches ADD COLUMN team_b_score INTEGER;
    ALTER TABLE matches ADD COLUMN map_geometry_checksum TEXT;
    ALTER TABLE matches ADD COLUMN match_slug TEXT;
    ALTER TABLE matches ADD COLUMN map_order INTEGER;
    ALTER TABLE matches ADD COLUMN series_part INTEGER;
    ALTER TABLE matches ADD COLUMN parent_demo_sha256 TEXT;
    ALTER TABLE matches ADD COLUMN upgrade_tool TEXT;
    CREATE UNIQUE INDEX matches_csdm_checksum_unique ON matches(csdm_checksum)
        WHERE csdm_checksum IS NOT NULL;

    ALTER TABLE players ADD COLUMN stable_team TEXT
        CHECK (stable_team IN ('A','B') OR stable_team IS NULL);
    ALTER TABLE players ADD COLUMN clan_name TEXT;
    ALTER TABLE players ADD COLUMN avatar_url TEXT;

    ALTER TABLE rounds ADD COLUMN team_a_score INTEGER;
    ALTER TABLE rounds ADD COLUMN team_b_score INTEGER;
    ALTER TABLE rounds ADD COLUMN team_a_economy_type TEXT;
    ALTER TABLE rounds ADD COLUMN team_b_economy_type TEXT;
    ALTER TABLE rounds ADD COLUMN bomb_planted_tick INTEGER;
    ALTER TABLE rounds ADD COLUMN bomb_site TEXT;

    ALTER TABLE utility_events ADD COLUMN stable_event_key TEXT;
    ALTER TABLE utility_events ADD COLUMN throw_pitch REAL;
    ALTER TABLE utility_events ADD COLUMN throw_yaw REAL;
    ALTER TABLE utility_events ADD COLUMN throw_vel_x REAL;
    ALTER TABLE utility_events ADD COLUMN throw_vel_y REAL;
    ALTER TABLE utility_events ADD COLUMN throw_vel_z REAL;
    ALTER TABLE utility_events ADD COLUMN throw_is_ducking INTEGER;
    ALTER TABLE utility_events ADD COLUMN throw_is_airborne INTEGER;
    ALTER TABLE utility_events ADD COLUMN enemies_flashed_facing INTEGER;
    ALTER TABLE utility_events ADD COLUMN throw_callout_id TEXT REFERENCES callouts(id);
    ALTER TABLE utility_events ADD COLUMN landing_callout_id TEXT REFERENCES callouts(id);
    ALTER TABLE utility_events ADD COLUMN utility_score REAL;
    CREATE INDEX idx_events_stable_key ON utility_events(stable_event_key)
        WHERE stable_event_key IS NOT NULL;

    DROP VIEW utility_events_supported;
    CREATE VIEW utility_events_supported AS
    SELECT e.id, e.match_id, m.parser_capability, m.effect_attribution_version,
           e.stable_event_key,
           e.round_number, e.utility_type, e.thrower_steamid, e.thrower_name, e.thrower_team,
           e.observer_slot, e.throw_tick, e.throw_time, e.throw_x, e.throw_y, e.throw_z,
           e.throw_pitch, e.throw_yaw, e.throw_vel_x, e.throw_vel_y, e.throw_vel_z,
           e.throw_is_ducking, e.throw_is_airborne,
           e.throw_callout_id, e.landing_callout_id, e.utility_score,
           e.detonate_tick, e.detonate_x, e.detonate_y, e.detonate_z,
           e.land_x, e.land_y, e.land_z, e.trajectory, e.bounces, e.projectile_entity_id,
           e.blind_attribution_complete, e.damage_attribution_complete,
           e.kill_attribution_complete, e.assist_attribution_complete,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.blind_enemy_duration END AS blind_enemy_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.blind_team_duration END AS blind_team_duration,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.enemies_blinded END AS enemies_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.enemies_flashed_facing END AS enemies_flashed_facing,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.blind_attribution_complete != 1 THEN NULL ELSE e.teammates_blinded END AS teammates_blinded,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.damage_attribution_complete != 1 THEN NULL ELSE e.damage_enemy END AS damage_enemy,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.damage_attribution_complete != 1 THEN NULL ELSE e.damage_team END AS damage_team,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.kill_attribution_complete != 1 THEN NULL ELSE e.kills END AS kills,
           CASE WHEN m.parser_capability = 'grenade-only-v1' OR m.effect_attribution_version IS NOT 2 OR e.assist_attribution_complete != 1 THEN NULL ELSE e.flash_assists END AS flash_assists,
           e.nearby_players, e.round_winner, e.favorite
    FROM utility_events e JOIN matches m ON m.id = e.match_id;
    "#,
    // v13 - packed 2D positions (little-endian v1 blobs), shots, grenade buys,
    // player_match_stats rollup, and unified import_jobs with unique active path (Trap T-49).
    r#"
    CREATE TABLE packed_player_positions (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        steamid TEXT NOT NULL,
        name TEXT NOT NULL,
        format_version INTEGER NOT NULL DEFAULT 1,
        sample_count INTEGER NOT NULL,
        ticks_blob BLOB NOT NULL,
        x_blob BLOB NOT NULL,
        y_blob BLOB NOT NULL,
        z_blob BLOB NOT NULL,
        yaw_blob BLOB NOT NULL,
        flags_blob BLOB NOT NULL,
        state_ticks_blob BLOB NOT NULL,
        state_blob BLOB NOT NULL,
        PRIMARY KEY (match_id, round_number, steamid)
    );

    CREATE TABLE packed_grenade_positions (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        trajectory_index INTEGER NOT NULL,
        entity_id INTEGER NOT NULL,
        grenade_type TEXT,
        thrower_steamid TEXT,
        format_version INTEGER NOT NULL DEFAULT 1,
        sample_count INTEGER NOT NULL,
        ticks_blob BLOB NOT NULL,
        xyz_blob BLOB NOT NULL,
        PRIMARY KEY (match_id, round_number, trajectory_index)
    );

    CREATE TABLE shots (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        tick INTEGER NOT NULL,
        shooter_steamid TEXT NOT NULL,
        weapon TEXT NOT NULL,
        fire_mode INTEGER NOT NULL DEFAULT -1,
        x REAL, y REAL, z REAL,
        pitch REAL, yaw REAL
    );
    CREATE INDEX idx_shots_match_round ON shots(match_id, round_number, tick);

    CREATE TABLE grenade_buys (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        round_number INTEGER NOT NULL,
        steamid TEXT NOT NULL,
        utility_type TEXT NOT NULL,
        count INTEGER NOT NULL DEFAULT 0,
        PRIMARY KEY (match_id, round_number, steamid, utility_type)
    );

    CREATE TABLE player_match_stats (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        steamid TEXT NOT NULL,
        stable_team TEXT CHECK (stable_team IN ('A','B') OR stable_team IS NULL),
        kills INTEGER,
        deaths INTEGER,
        assists INTEGER,
        adr REAL,
        kast REAL,
        hs_pct REAL,
        opening_kills INTEGER,
        opening_deaths INTEGER,
        trade_kills INTEGER,
        clutches_won INTEGER,
        avg_time_to_damage_ms REAL,
        avg_time_to_kill_ms REAL,
        rating_version TEXT,
        rating_value REAL,
        PRIMARY KEY (match_id, steamid)
    );

    CREATE TABLE IF NOT EXISTS import_jobs (
        id INTEGER PRIMARY KEY,
        demo_path TEXT NOT NULL,
        state TEXT NOT NULL CHECK(state IN ('queued','running','completed','failed','cancelled')),
        recovered INTEGER NOT NULL DEFAULT 0,
        receipt TEXT,
        error TEXT,
        created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
    );
    CREATE UNIQUE INDEX IF NOT EXISTS idx_import_jobs_active_path
        ON import_jobs(demo_path)
        WHERE state IN ('queued','running');
    "#,
    // v14 - DailyCsNades & publishing domain tables. maps, teams, and callouts
    // already exist from v12 so FK checks never fail on intermediate versions.
    r#"
    CREATE TABLE IF NOT EXISTS maps (
        id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        competitive_status TEXT NOT NULL DEFAULT 'other'
            CHECK (competitive_status IN ('active','recent','other')),
        pos_x REAL NOT NULL,
        pos_y REAL NOT NULL,
        scale REAL NOT NULL,
        radar_size INTEGER NOT NULL DEFAULT 1024,
        radar_layers_json TEXT NOT NULL DEFAULT '[]'
    );

    CREATE TABLE IF NOT EXISTS teams (
        id TEXT PRIMARY KEY,
        display_name TEXT NOT NULL,
        aliases_json TEXT NOT NULL DEFAULT '[]'
    );

    CREATE TABLE IF NOT EXISTS callouts (
        id TEXT PRIMARY KEY,
        map_id TEXT NOT NULL REFERENCES maps(id),
        place_name TEXT NOT NULL,
        display_name TEXT NOT NULL,
        broad_area TEXT,
        UNIQUE (map_id, place_name)
    );

    CREATE TABLE player_teams (
        match_id INTEGER NOT NULL REFERENCES matches(id) ON DELETE CASCADE,
        steamid TEXT NOT NULL,
        team_id TEXT REFERENCES teams(id),
        source TEXT NOT NULL CHECK (source IN ('demo-clan','manual','capture-audit','side-cluster','match-opponent','override','unresolved')),
        PRIMARY KEY (match_id, steamid)
    );

    CREATE TABLE capture_clips (
        id INTEGER PRIMARY KEY,
        event_id INTEGER NOT NULL REFERENCES utility_events(id) ON DELETE CASCADE,
        stable_event_key TEXT NOT NULL,
        set_id TEXT,
        camera_role TEXT NOT NULL CHECK (camera_role IN ('player_pov','projectile','third_person_reference','radar_pip','composite')),
        finalized_segment_relpath TEXT,
        segment_sha256 TEXT,
        duration_seconds REAL,
        qc_status TEXT NOT NULL DEFAULT 'pending' CHECK (qc_status IN ('pending','approved','rejected')),
        created_at TEXT NOT NULL
    );
    CREATE INDEX idx_capture_clips_event ON capture_clips(event_id);

    CREATE TABLE published_videos (
        id TEXT PRIMARY KEY,
        youtube_id TEXT UNIQUE,
        format TEXT NOT NULL CHECK (format IN ('longform','short')),
        title TEXT NOT NULL,
        player_steamid TEXT NOT NULL,
        player_name TEXT NOT NULL,
        primary_match_id INTEGER NOT NULL REFERENCES matches(id),
        match_ids_json TEXT NOT NULL DEFAULT '[]',
        map_id TEXT NOT NULL REFERENCES maps(id),
        team_id TEXT REFERENCES teams(id),
        published_at TEXT,
        approval_state TEXT NOT NULL DEFAULT 'draft'
            CHECK (approval_state IN ('draft','approved','published','unlisted','archived')),
        longform_project_sha256 TEXT,
        planned_duration_seconds REAL,
        intro_duration_seconds REAL NOT NULL DEFAULT 0,
        outro_duration_seconds REAL NOT NULL DEFAULT 0
    );

    CREATE TABLE published_video_events (
        video_id TEXT NOT NULL REFERENCES published_videos(id) ON DELETE CASCADE,
        event_id INTEGER NOT NULL REFERENCES utility_events(id) ON DELETE CASCADE,
        sequence_order INTEGER NOT NULL,
        start_offset_seconds INTEGER NOT NULL,
        rendered_duration_seconds REAL NOT NULL,
        PRIMARY KEY (video_id, event_id)
    );
    "#,
];

pub fn open(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let existed = path.is_file();
    let conn = Connection::open(path)?;
    configure(&conn)?;
    if existed {
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > 0 && version < MIGRATIONS.len() as i64 {
            let backup_dir = path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("backups");
            let reason = format!("pre-migrate-v{version}-to-v{}", MIGRATIONS.len());
            let _ = backup_database(&conn, &backup_dir, &reason)?;
            let _ = prune_backups(&backup_dir, DEFAULT_BACKUP_KEEP)?;
        }
    }
    migrate(&conn)?;
    Ok(conn)
}

/// Write a dated, consistent SQLite snapshot using `VACUUM INTO` (Trap T-61).
pub fn backup_database(conn: &Connection, backup_dir: &Path, reason: &str) -> AppResult<PathBuf> {
    std::fs::create_dir_all(backup_dir)?;
    let safe_reason: String = reason
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let mut candidate = backup_dir.join(format!("demostrike-{stamp}-{safe_reason}.sqlite"));
    let mut suffix = 1_u32;
    while candidate.exists() {
        candidate = backup_dir.join(format!("demostrike-{stamp}-{safe_reason}-{suffix}.sqlite"));
        suffix += 1;
    }
    let target = candidate.to_string_lossy().replace('\'', "''");
    conn.execute(&format!("VACUUM INTO '{target}'"), [])?;
    Ok(candidate)
}

/// Keep the newest `keep_last` automatic backups. Export snapshots (filenames
/// containing `export`) are never deleted by automatic pruning (Trap T-61).
pub fn prune_backups(backup_dir: &Path, keep_last: usize) -> AppResult<usize> {
    if !backup_dir.is_dir() {
        return Ok(0);
    }
    let mut entries: Vec<(String, PathBuf)> = std::fs::read_dir(backup_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter_map(|p| {
            let name = p.file_name()?.to_string_lossy().into_owned();
            if name.starts_with("demostrike-")
                && name.ends_with(".sqlite")
                && !name.to_ascii_lowercase().contains("export")
            {
                Some((name, p))
            } else {
                None
            }
        })
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0));
    let mut removed = 0usize;
    for (_, path) in entries.into_iter().skip(keep_last) {
        std::fs::remove_file(path)?;
        removed += 1;
    }
    Ok(removed)
}

/// Restore a backup snapshot into `target_path` by replacing the live file after
/// verifying the backup opens cleanly with SQLite.
pub fn restore_backup(backup_path: &Path, target_path: &Path) -> AppResult<()> {
    if !backup_path.is_file() {
        return Err(AppError::NotFound(format!(
            "backup file not found: {}",
            backup_path.display()
        )));
    }
    let check = Connection::open_with_flags(backup_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let integrity: String = check.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
    if !integrity.eq_ignore_ascii_case("ok") {
        return Err(AppError::Invalid(format!(
            "backup failed quick_check: {integrity}"
        )));
    }
    drop(check);
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", target_path.display()));
        if sidecar.exists() {
            let _ = std::fs::remove_file(sidecar);
        }
    }
    std::fs::copy(backup_path, target_path)?;
    Ok(())
}

#[cfg(test)]
pub fn open_in_memory() -> AppResult<Connection> {
    let conn = Connection::open_in_memory()?;
    configure(&conn)?;
    migrate(&conn)?;
    Ok(conn)
}

fn configure(conn: &Connection) -> AppResult<()> {
    // journal_mode returns a row, so it can't go through execute_batch.
    let _mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    conn.execute_batch("PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;")?;
    Ok(())
}

fn migrate(conn: &Connection) -> AppResult<()> {
    let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if version > MIGRATIONS.len() as i64 {
        return Err(AppError::Invalid(format!(
            "DemoStrike database schema {version} is newer than this build supports"
        )));
    }
    for (i, sql) in MIGRATIONS.iter().enumerate() {
        let target = (i + 1) as i64;
        if version < target {
            let tx = conn.unchecked_transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", target)?;
            tx.commit()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod capability_migration_tests {
    use super::*;

    #[test]
    fn newer_database_schema_is_not_opened_as_an_older_one() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA user_version = 99;").unwrap();
        assert!(migrate(&conn).unwrap_err().to_string().contains("newer"));
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, 99);
    }

    #[test]
    fn v2_match_and_annotation_survive_capability_migration() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn).unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(MIGRATIONS[1]).unwrap();
        conn.execute_batch("PRAGMA user_version = 2;").unwrap();
        conn.execute("INSERT INTO matches (id,file_path,file_name,map_name,tick_rate,imported_at) VALUES (7,'C:/old.dem','old.dem','de_train',64,'2026-10-08')", []).unwrap();
        conn.execute("INSERT INTO utility_events (id,match_id,round_number,utility_type,thrower_steamid,thrower_name,thrower_team,throw_tick,throw_x,throw_y,throw_z,favorite) VALUES (9,7,1,'smoke','123','player','CT',100,1,2,3,1)", []).unwrap();
        migrate(&conn).unwrap();
        let capability: String = conn
            .query_row(
                "SELECT parser_capability FROM matches WHERE id=7",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let source_hash: Option<String> = conn
            .query_row("SELECT source_sha256 FROM matches WHERE id=7", [], |r| {
                r.get(0)
            })
            .unwrap();
        let favorite: i64 = conn
            .query_row("SELECT favorite FROM utility_events WHERE id=9", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(capability, "reference-raw-facts");
        assert_eq!(source_hash, None);
        assert_eq!(favorite, 1);
        let events = queries::query_events(&conn, &Default::default()).unwrap();
        assert_eq!(
            events[0].parser_capability,
            crate::domain::ParserCapabilities::ReferenceRawFacts
        );
        assert_eq!(events[0].damage_enemy, None);
        let legacy_damage: Option<i64> = conn
            .query_row(
                "SELECT damage_enemy FROM utility_events_supported WHERE id=9",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(legacy_damage, None);
        conn.execute(
            "UPDATE matches SET parser_capability='grenade-only-v1' WHERE id=7",
            [],
        )
        .unwrap();
        let native_damage: Option<i64> = conn
            .query_row(
                "SELECT damage_enemy FROM utility_events_supported WHERE id=9",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(native_damage, None);
        conn.execute(
            "UPDATE matches SET parser_capability='native-combat-flash-v1' WHERE id=7",
            [],
        )
        .unwrap();
        let measured_damage: Option<i64> = conn
            .query_row(
                "SELECT damage_enemy FROM utility_events_supported WHERE id=9",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(measured_damage, None);
        let detail = queries::get_event_detail(&conn, 9).unwrap();
        assert_eq!(detail.damage_team, None);
        assert_eq!(detail.ct_equip_value, None);
    }

    #[test]
    fn v8_combat_migrates_without_inventing_effective_hp_or_team() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn).unwrap();
        for sql in &MIGRATIONS[..8] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 8).unwrap();
        conn.execute_batch("INSERT INTO matches
            (id,file_path,file_name,map_name,tick_rate,imported_at,parser_capability)
            VALUES (7,'C:/old.dem','old.dem','de_mirage',64,'2026-10-08','native-combat-full-v2');
            INSERT INTO rounds (match_id,round_number,start_tick) VALUES (7,1,100);
            INSERT INTO player_round_combat
            (match_id,round_number,steamid,side,enemy_kills,deaths,enemy_assists,enemy_health_damage)
            VALUES (7,1,'s1','CT',1,0,0,140);
            INSERT INTO raw_combat_hurts
            (match_id,source_index,tick,round_number,victim_steamid,raw_dmg_health)
            VALUES (7,0,200,1,'s2',140);").unwrap();
        migrate(&conn).unwrap();
        let damage: (i64, Option<i64>, Option<i64>) = conn.query_row(
            "SELECT raw_dmg_health, effective_health_damage, post_health FROM raw_combat_hurts WHERE match_id=7",
            [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?))).unwrap();
        let totals: (i64, Option<i64>, Option<String>) = conn
            .query_row(
                "SELECT enemy_health_damage, effective_enemy_health_damage, stable_team
             FROM player_round_combat WHERE match_id=7",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        let team_a: Option<String> = conn
            .query_row(
                "SELECT team_a_side FROM rounds WHERE match_id=7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let viewer_version: Option<i64> = conn
            .query_row(
                "SELECT viewer_position_version FROM matches WHERE id=7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let viewer_rows: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM viewer_player_positions WHERE match_id=7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(damage, (140, None, None));
        assert_eq!(totals, (140, None, None));
        assert_eq!(team_a, None);
        assert_eq!(viewer_version, None);
        assert_eq!(viewer_rows, 0);
    }

    #[test]
    fn v6_import_migrates_without_inventing_combat_or_replacing_annotations() {
        let conn = Connection::open_in_memory().unwrap();
        configure(&conn).unwrap();
        for sql in &MIGRATIONS[..6] {
            conn.execute_batch(sql).unwrap();
        }
        conn.pragma_update(None, "user_version", 6).unwrap();
        conn.execute("INSERT INTO matches (id,file_path,file_name,map_name,tick_rate,imported_at,parser_capability)
            VALUES (7,'C:/old.dem','old.dem','de_train',64,'2026-10-08','native-combat-flash-v1')", []).unwrap();
        conn.execute(
            "INSERT INTO players (match_id,steamid,name) VALUES (7,'s1','preserved')",
            [],
        )
        .unwrap();
        conn.execute_batch(
            "INSERT INTO utility_events
            (id,match_id,round_number,utility_type,thrower_steamid,thrower_name,thrower_team,
             throw_tick,throw_x,throw_y,throw_z,favorite)
            VALUES (9,7,1,'smoke','s1','preserved','CT',100,1,2,3,1);
            INSERT INTO tags (id,name) VALUES (3,'approved');
            INSERT INTO event_tags (event_id,tag_id) VALUES (9,3);
            INSERT INTO collections (id,name,created_at) VALUES (4,'Guide','2026-10-08');
            INSERT INTO collection_events (collection_id,event_id,position) VALUES (4,9,0);
            INSERT INTO render_jobs (id,status,settings,output_dir,created_at)
              VALUES (5,'queued','{}','C:/output','2026-10-08');
            INSERT INTO render_job_events (job_id,event_id,position) VALUES (5,9,0);",
        )
        .unwrap();
        migrate(&conn).unwrap();
        let version: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        let player: String = conn
            .query_row("SELECT name FROM players WHERE match_id=7", [], |row| {
                row.get(0)
            })
            .unwrap();
        let combat: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM player_round_combat WHERE match_id=7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let raw_combat: i64 = conn
            .query_row(
                "SELECT (SELECT COUNT(*) FROM raw_combat_hurts WHERE match_id=7)
            + (SELECT COUNT(*) FROM raw_combat_deaths WHERE match_id=7)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let bomb_capability: Option<i64> = conn
            .query_row(
                "SELECT viewer_bomb_version FROM matches WHERE id=7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let annotations: (i64, i64, i64, i64) = conn
            .query_row(
                "SELECT e.favorite,
                (SELECT COUNT(*) FROM event_tags WHERE event_id=e.id),
                (SELECT COUNT(*) FROM collection_events WHERE event_id=e.id),
                (SELECT COUNT(*) FROM render_job_events WHERE event_id=e.id)
             FROM utility_events e WHERE e.id=9",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .unwrap();
        assert_eq!(version, 14);
        assert_eq!(bomb_capability, None);
        assert_eq!(player, "preserved");
        assert_eq!(combat, 0);
        assert_eq!(raw_combat, 0);
        assert_eq!(annotations, (1, 1, 1, 1));
    }

    #[test]
    fn v10_and_v11_migrate_to_v14_and_matches_insert_delete_work_with_fk_on() {
        for start_ver in [10_usize, 11_usize] {
            let conn = Connection::open_in_memory().unwrap();
            configure(&conn).unwrap();
            for sql in &MIGRATIONS[..start_ver] {
                conn.execute_batch(sql).unwrap();
            }
            conn.pragma_update(None, "user_version", start_ver as i64)
                .unwrap();
            conn.execute(
                "INSERT INTO matches (id,file_path,file_name,map_name,tick_rate,imported_at)
                 VALUES (42,'C:/legacy.dem','legacy.dem','de_inferno',64,'2026-10-08')",
                [],
            )
            .unwrap();
            migrate(&conn).unwrap();
            let version: i64 = conn
                .pragma_query_value(None, "user_version", |r| r.get(0))
                .unwrap();
            assert_eq!(version, SCHEMA_VERSION);

            // Trap T-10: insert + delete into matches must succeed with foreign_keys = ON.
            conn.execute(
                "INSERT INTO matches (id,file_path,file_name,map_name,tick_rate,imported_at,parent_demo_sha256,upgrade_tool)
                 VALUES (1005,'C:/derived.dem','derived.dem','de_inferno',64,'2026-12-25','abc','cs2-demo-upgrade-1.1.1')",
                [],
            )
            .unwrap();
            let deleted = conn.execute("DELETE FROM matches WHERE id = 1005", []).unwrap();
            assert_eq!(deleted, 1);
            let legacy_exists: i64 = conn
                .query_row("SELECT COUNT(*) FROM matches WHERE id = 42", [], |r| r.get(0))
                .unwrap();
            assert_eq!(legacy_exists, 1);

            // capture_clips allows radar_pip camera role.
            conn.execute(
                "INSERT INTO utility_events (id,match_id,round_number,utility_type,thrower_steamid,thrower_name,thrower_team,throw_tick,throw_x,throw_y,throw_z)
                 VALUES (1000001,42,1,'smoke','s1','p','CT',100,1,2,3)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO capture_clips (event_id,stable_event_key,camera_role,created_at)
                 VALUES (1000001,'key:1:100:s1:smoke','radar_pip','2026-12-25')",
                [],
            )
            .unwrap();
            // Deleting match cascades cleanly through FK constraints.
            conn.execute("DELETE FROM matches WHERE id = 42", []).unwrap();
        }
    }

    #[test]
    fn id_floor_starts_new_matches_at_1001_and_events_at_1000001() {
        let mut conn = open_in_memory().unwrap();
        let analyzed = crate::analysis::build_match(&serde_json::from_value(serde_json::json!({
            "version": 1,
            "header": {"mapName": "de_inferno", "serverName": null, "demoTicks": 6400, "playbackTime": 100.0},
            "players": [{"steamid": "76561198000000001", "name": "Alice"}],
            "roundEvents": [
                {"kind": "round_start", "tick": 100, "round": 1},
                {"kind": "round_freeze_end", "tick": 200, "round": 1},
                {"kind": "round_end", "tick": 2000, "round": 1, "winner": "CT"}
            ],
            "throws": [{
                "tick": 500, "round": 1, "utility": "smoke",
                "steamid": "76561198000000001", "name": "Alice", "team": "CT",
                "observerSlot": 1, "x": 10.0, "y": 20.0, "z": 30.0,
                "throwPitch": -12.5, "throwYaw": 84.25,
                "throwVelX": 1.0, "throwVelY": 2.0, "throwVelZ": 3.0,
                "throwIsDucking": true, "throwIsAirborne": false,
                "lastPlaceName": "Banana"
            }],
            "detonations": [{"kind": "smoke", "tick": 700, "round": 1, "entityId": 42, "steamid": "76561198000000001", "x": 100.0, "y": 200.0, "z": 30.0}],
            "trajectories": [{"entityId": 42, "type": "smoke", "steamid": "76561198000000001", "name": "Alice", "points": [[500.0, 10.0, 20.0, 30.0], [700.0, 100.0, 200.0, 30.0]]}]
        })).unwrap());
        let match_id = queries::insert_match_with_source_hash(
            &mut conn,
            "C:/demos/floor.dem",
            &analyzed,
            "native-combat-full-v2",
            Some(&"a".repeat(64)),
            || false,
            || Ok(()),
        )
        .unwrap();
        assert_eq!(match_id, queries::MIN_NEW_MATCH_ID);
        let events = queries::query_events(&conn, &Default::default()).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, queries::MIN_NEW_EVENT_ID);
        let detail = queries::get_event_detail(&conn, events[0].id).unwrap();
        assert_eq!(detail.throw_pitch, Some(-12.5));
        assert_eq!(detail.throw_yaw, Some(84.25));
        assert_eq!(detail.throw_is_ducking, Some(true));
        assert_eq!(detail.throw_is_airborne, Some(false));
        assert_eq!(detail.throw_callout_id.as_deref(), Some("de_inferno:banana"));
        assert!(detail
            .stable_event_key
            .as_deref()
            .unwrap()
            .starts_with("aaaaaaaaaaaaaaaa:1:500:76561198000000001:smoke"));
    }

    #[test]
    fn dated_vacuum_into_backup_restores_and_preserves_export_snapshots() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("demostrike.sqlite");
        let backup_dir = dir.path().join("backups");
        let mut conn = open(&db_path).unwrap();
        let analyzed = crate::analysis::build_match(&serde_json::from_value(serde_json::json!({
            "version": 1,
            "header": {"mapName": "de_mirage", "serverName": null, "demoTicks": 6400, "playbackTime": 100.0},
            "players": [{"steamid": "s1", "name": "Bob"}],
            "roundEvents": [{"kind": "round_start", "tick": 10, "round": 1}, {"kind": "round_end", "tick": 500, "round": 1, "winner": "T"}]
        })).unwrap());
        let match_id = queries::insert_match(&mut conn, "C:/demos/m.dem", &analyzed).unwrap();
        let export_backup = backup_database(&conn, &backup_dir, "dcn-export").unwrap();
        let mut auto_backups = Vec::new();
        for i in 0..12 {
            auto_backups.push(backup_database(&conn, &backup_dir, &format!("import-{i:02}")).unwrap());
        }
        let pruned = prune_backups(&backup_dir, DEFAULT_BACKUP_KEEP).unwrap();
        assert_eq!(pruned, 2);
        assert!(export_backup.is_file(), "export snapshots must never be pruned");

        let restored_path = dir.path().join("restored.sqlite");
        restore_backup(auto_backups.last().unwrap(), &restored_path).unwrap();
        let restored = open(&restored_path).unwrap();
        let restored_ids: Vec<i64> = restored
            .prepare("SELECT id FROM matches")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(restored_ids, vec![match_id]);
    }

    #[test]
    fn csthrowback_import_and_in_place_enrichment_keep_ids_and_reject_wrong_demo() {
        let dir = tempfile::tempdir().unwrap();
        let legacy_path = dir.path().join("csthrowback.db");
        let legacy = Connection::open(&legacy_path).unwrap();
        legacy.execute_batch(MIGRATIONS[0]).unwrap();
        legacy.pragma_update(None, "user_version", 1).unwrap();
        legacy.execute_batch(
            "INSERT INTO matches (id,file_path,file_name,map_name,tick_rate,duration_ticks,rounds_count,score_ct,score_t,imported_at)
             VALUES (1,'C:/old/inferno.dem','inferno.dem','de_inferno',64,6400,1,1,0,'2026-07-01');
             INSERT INTO players (match_id,steamid,name) VALUES (1,'76561198000000001','Alice');
             INSERT INTO rounds (match_id,round_number,start_tick,end_tick,winner) VALUES (1,1,100,2000,'CT');
             INSERT INTO utility_events (id,match_id,round_number,utility_type,thrower_steamid,thrower_name,thrower_team,throw_tick,throw_x,throw_y,throw_z,trajectory,bounces,favorite)
             VALUES (1,1,1,'smoke','76561198000000001','Alice','CT',500,10,20,30,'[]','[]',1);
             INSERT INTO tags (id,name) VALUES (1,'exec');
             INSERT INTO event_tags (event_id,tag_id) VALUES (1,1);",
        ).unwrap();
        drop(legacy);

        let mut target = open_in_memory().unwrap();
        let imported = legacy_import::import_csthrowback_db(&legacy_path, &mut target).unwrap();
        assert_eq!(imported.matches_imported, vec![(1, 1001)]);
        assert_eq!(imported.events_imported, 1);
        let events = queries::query_events(&target, &Default::default()).unwrap();
        assert_eq!(events[0].id, 1_000_001);
        assert!(events[0].favorite);
        assert_eq!(events[0].tags, vec!["exec"]);
        assert!(!events[0].has_trajectory);

        // Wrong demo (different map) must be refused without modifying existing match.
        let wrong = crate::analysis::build_match(&serde_json::from_value(serde_json::json!({
            "version": 1,
            "header": {"mapName": "de_mirage", "serverName": null, "demoTicks": 6400, "playbackTime": 100.0},
            "players": [{"steamid": "76561198000000001", "name": "Alice"}]
        })).unwrap());
        assert!(legacy_import::enrich_match_in_place(
            &mut target, 1001, &"b".repeat(64), "native-combat-full-v2", &wrong
        ).is_err());

        // Matching demo enriches event 1_000_001 in place within 32 ticks with zero duplicates.
        let matching = crate::analysis::build_match(&serde_json::from_value(serde_json::json!({
            "version": 1,
            "header": {"mapName": "de_inferno", "serverName": null, "demoTicks": 6400, "playbackTime": 100.0},
            "players": [{"steamid": "76561198000000001", "name": "Alice"}],
            "roundEvents": [
                {"kind": "round_start", "tick": 100, "round": 1},
                {"kind": "round_end", "tick": 2000, "round": 1, "winner": "CT"}
            ],
            "throws": [{
                "tick": 506, "round": 1, "utility": "smoke",
                "steamid": "76561198000000001", "name": "Alice", "team": "CT",
                "observerSlot": 3, "x": 10.0, "y": 20.0, "z": 30.0,
                "throwPitch": -8.0, "throwYaw": 42.0, "lastPlaceName": "Mid"
            }],
            "detonations": [{"kind": "smoke", "tick": 706, "round": 1, "entityId": 99, "steamid": "76561198000000001", "x": 200.0, "y": 300.0, "z": 30.0}],
            "trajectories": [{"entityId": 99, "type": "smoke", "steamid": "76561198000000001", "name": "Alice", "points": [[506.0, 10.0, 20.0, 30.0], [706.0, 200.0, 300.0, 30.0]]}]
        })).unwrap());
        let report = legacy_import::enrich_match_in_place(
            &mut target, 1001, &"c".repeat(64), "native-combat-full-v2", &matching
        ).unwrap();
        assert_eq!(report.matched_count, 1);
        assert!(report.unmatched_existing_ids.is_empty());
        assert_eq!(queries::query_events(&target, &Default::default()).unwrap().len(), 1);
        let detail = queries::get_event_detail(&target, 1_000_001).unwrap();
        assert_eq!(detail.trajectory.len(), 2);
        assert_eq!(detail.observer_slot, Some(3));
        assert_eq!(detail.throw_pitch, Some(-8.0));
        assert_eq!(detail.throw_callout_id.as_deref(), Some("de_inferno:mid"));
        assert!(detail.summary.favorite);
        assert_eq!(detail.summary.tags, vec!["exec"]);
        let hash: String = target
            .query_row("SELECT source_sha256 FROM matches WHERE id = 1001", [], |r| r.get(0))
            .unwrap();
        assert_eq!(hash, "c".repeat(64));
    }
}
