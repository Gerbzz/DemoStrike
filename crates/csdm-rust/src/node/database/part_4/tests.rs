use std::collections::{HashMap, HashSet};
use chrono::{DateTime, Duration, Utc};
use super::PORTED_SOURCE_FILES;
use super::errors::DatabaseDomainError;
use super::players::*;
use super::renown_account::*;
use super::rounds::*;
use super::search::*;
use super::shots::*;
use super::smoke_started::*;
use super::sql_builder::{MatchFilters, SqlParam, rebase_placeholders};
use super::steam_accounts::*;
use super::tags::*;
use super::team::*;
use super::teams::*;
use super::timestamps::*;
use super::types::*;
use super::watch::*;
use super::xlsx::*;

fn sample_dt(secs: i64) -> DateTime<Utc> {
    DateTime::<Utc>::from_timestamp(secs, 0).expect("valid timestamp")
}

fn sample_kill_row(id: i64, checksum: &str, round: i32, tick: i32, ttk: i32) -> KillTableRow {
    KillTableRow {
        id: ColumnId::Number(id),
        match_checksum: checksum.to_owned(),
        tick,
        round_number: round,
        killer_steam_id: "76561198000000001".to_owned(),
        killer_name: "s1mple".to_owned(),
        killer_side: TEAM_CT,
        killer_team_name: Some("NAVI".to_owned()),
        is_killer_controlling_bot: false,
        is_victim_controlling_bot: false,
        is_assister_controlling_bot: false,
        penetrated_objects: 1,
        victim_steam_id: "76561198000000002".to_owned(),
        victim_name: "ZywOo".to_owned(),
        victim_side: TEAM_T,
        victim_team_name: None,
        assister_steam_id: "76561198000000003".to_owned(),
        assister_name: None,
        assister_side: TEAM_CT,
        assister_team_name: None,
        is_headshot: true,
        is_assisted_flash: false,
        killer_x: 1.0,
        killer_y: 2.0,
        killer_z: 3.0,
        is_killer_airborne: false,
        is_killer_blinded: false,
        victim_x: 4.0,
        victim_y: 5.0,
        victim_z: 6.0,
        is_victim_airborne: false,
        is_victim_blinded: false,
        is_victim_inspecting_weapon: false,
        assister_x: 0.0,
        assister_y: 0.0,
        assister_z: 0.0,
        weapon_name: "AK-47".to_owned(),
        weapon_type: WeaponType::Rifle,
        is_trade_kill: false,
        is_trade_death: false,
        is_through_smoke: false,
        is_no_scope: false,
        distance: 25.5,
        time_to_kill: ttk,
    }
}

fn sample_round_row() -> RoundRow {
    RoundRow {
        id: ColumnId::Number(10),
        match_checksum: "abc123".to_owned(),
        number: 1,
        start_tick: 100,
        freeze_time_end_tick: 500,
        end_tick: 2500,
        end_officially_tick: 2700,
        team_a_name: "NAVI".to_owned(),
        team_b_name: "FaZe".to_owned(),
        team_a_score: 1,
        team_b_score: 0,
        team_a_side: TEAM_CT,
        team_b_side: TEAM_T,
        team_a_start_money: 4000,
        team_b_start_money: 4000,
        team_a_equipment_value: 3500,
        team_b_equipment_value: 3200,
        team_a_money_spent: 3500,
        team_b_money_spent: 3200,
        team_a_economy_type: EconomyType::Pistol,
        team_b_economy_type: EconomyType::Pistol,
        duration: 37.5,
        end_reason: 7,
        winner_name: "NAVI".to_owned(),
        winner_side: TEAM_CT,
        overtime_number: 0,
    }
}

#[test]
fn manifest_has_106_unique_paths() {
    assert_eq!(PORTED_SOURCE_FILES.len(), 106);
    let unique: HashSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 106);
}

#[test]
fn schema_error_codes_and_reset_queries() {
    assert_eq!(DATABASE_SCHEMA_TABLES.len(), 57);
    assert!(DATABASE_SCHEMA_TABLES.contains(&"5eplay_accounts"));
    assert!(DATABASE_SCHEMA_TABLES.contains(&"renown_accounts"));
    assert_eq!(
        PostgresqlErrorCode::from_code("23505"),
        Some(PostgresqlErrorCode::UniqueViolation)
    );
    assert_eq!(PostgresqlErrorCode::from_code("99999"), None);
    let reset = reset_database_queries();
    assert_eq!(reset[0].sql, "DROP SCHEMA public CASCADE");
    assert_eq!(reset[1].sql, "CREATE SCHEMA public");
    assert_eq!(reset[2].sql, "GRANT ALL ON SCHEMA public TO public");
    assert_eq!(rebase_placeholders("a = $1 AND b = '$2' AND c = $2", 3), "a = $4 AND b = '$2' AND c = $5");
}

#[test]
fn players_queries_and_merges() {
    let ids = vec!["76561198000000001".to_owned(), "76561198000000002".to_owned()];
    let mf = MatchFilters {
        start_date: Some("2025-01-01".to_owned()),
        end_date: Some("2025-12-31".to_owned()),
        ranking: Some(RankingFilter::Ranked),
        demo_sources: vec![DemoSource::FaceIt],
        tag_ids: vec!["1".to_owned()],
        ..Default::default()
    };

    let q_maps = build_players_maps_global_stats_query(&ids, Some(&mf));
    assert!(q_maps.sql.contains("FILTER (WHERE matches.winner_name = players.team_name)"));
    assert!(q_maps.sql.contains("LEFT JOIN checksum_tags"));
    assert!(q_maps.sql.contains("matches.is_ranked = $"));

    let q_rounds_maps = build_players_maps_rounds_query(&ids, None);
    assert!(q_rounds_maps.sql.contains("roundWinCountAsCt"));

    let merged_maps = merge_player_maps_stats(
        &[PlayerGlobalMapStats {
            steam_id: ids[0].clone(),
            map_name: "de_mirage".to_owned(),
            match_count: 5,
            win_count: 3,
            lost_count: 2,
            tied_count: 0,
            kill_death_ratio: 1.25,
            average_damages_per_round: 88.0,
            kast: 74.0,
            headshot_percentage: 51.0,
        }],
        &[PlayerRoundMapStats {
            steam_id: ids[0].clone(),
            map_name: "de_mirage".to_owned(),
            round_count: 100,
            round_count_as_ct: 50,
            round_count_as_t: 50,
            round_win_count: 55,
            round_lost_count: 45,
            round_win_count_as_ct: 30,
            round_win_count_as_t: 25,
        }],
    );
    assert_eq!(merged_maps.len(), 1);
    assert_eq!(merged_maps[0].round_win_count, 55);

    let q_rc = build_fetch_players_round_count_stats_query(&ids, None);
    assert!(q_rc.sql.contains("roundCountAsCt") && q_rc.sql.contains("roundCountAsT"));

    let table_q = build_fetch_players_stats_query(&PlayersTableFilter {
        bans: vec![BanFilter::None, BanFilter::VacBanned],
        start_date: Some("2025-01-01".to_owned()),
        end_date: Some("2025-02-01".to_owned()),
        tag_ids: vec!["42".to_owned()],
    });
    assert!(table_q.sql.contains("INNER JOIN steam_accounts"));
    assert!(table_q.sql.contains("vac_ban_count > 0"));

    let mut avgs = HashMap::new();
    avgs.insert(
        ids[0].clone(),
        PlayerAverageTimesToDamage {
            average_time_to_damage: Some(210.5),
            average_time_to_kill: Some(340.0),
        },
    );
    let built = build_players_table(
        vec![PlayersStatsResult {
            steam_id: ids[0].clone(),
            kill_count: 100,
            assist_count: 20,
            death_count: 80,
            headshot_count: 50,
            mvp_count: 10,
            headshot_percentage: 50.0,
            utility_damage: 300,
            average_damage_per_round: 85.0,
            utility_damage_per_round: 6.0,
            kill_death_ratio: 1.25,
            kast: 72.0,
            match_count: 5,
            three_kill_count: 4,
            four_kill_count: 1,
            five_kill_count: 0,
            hltv_rating: 1.2,
            hltv_rating_2: 1.25,
            comment: None,
        }],
        &[LastPlayersData {
            steam_id: ids[0].clone(),
            name: "s1mple".to_owned(),
            last_known_name: Some("s1mple-override".to_owned()),
            avatar: None,
            rank: 18,
            game: Game::Cs2,
            wins_count: 42,
            vac_ban_count: Some(0),
            game_ban_count: Some(1),
            is_community_banned: Some(false),
            last_ban_date: Some(sample_dt(1_700_000_000)),
            last_match_date: Some(sample_dt(1_710_000_000)),
        }],
        &[SteamAccountTagRow {
            steam_id: ids[0].clone(),
            tag_id: ColumnId::Number(7),
        }],
        &avgs,
    );
    assert_eq!(built.len(), 1);
    assert_eq!(built[0].name, "s1mple-override");
    assert!(built[0].is_game_banned && !built[0].is_vac_banned);
    assert_eq!(built[0].tag_ids, vec!["7"]);

    assert!(build_players_average_blind_time_query(&ids, Some(&mf)).sql.contains("WITH max_durations"));
    let ef_q = build_players_average_enemies_flashed_query(&ids, None);
    assert!(ef_q.sql.contains("matches.game_mode_str !="));
    assert!(ef_q.params.contains(&SqlParam::from("scrimcomp2v2")));
    assert!(ef_q.params.contains(&SqlParam::from("Flashbang")));
    let he_q = build_players_average_he_grenade_damage_query(&ids, None);
    assert!(he_q.sql.contains("he_grenades_damages_done"));
    assert!(he_q.params.contains(&SqlParam::from("HE Grenade")));
    let smk_q = build_players_average_smokes_thrown_per_match_query(&ids, None);
    assert!(smk_q.sql.contains("smokes_thrown"));
    assert!(smk_q.params.contains(&SqlParam::from("Smoke Grenade")));
    assert!(build_fetch_players_weapon_inspections_stats_query(&["chk".to_owned()], &ids).sql.contains("is_victim_inspecting_weapon"));

    let mut blind = HashMap::new();
    blind.insert(ids[0].clone(), 2.3);
    let util = merge_player_utility_stats(&ids, &blind, &HashMap::new(), &HashMap::new(), &HashMap::new());
    assert_eq!(util[0].average_blind_time, 2.3);
    assert_eq!(util[1].average_blind_time, 0.0);
}

#[test]
fn renown_rounds_shots_smokes_and_timestamps() {
    let acc = build_renown_account_from_dto(
        RenownAccountDto {
            steam_id: "123".to_owned(),
            nickname: "niko".to_owned(),
            steam_avatar: "https://example.com/a.png".to_owned(),
        },
        &[],
    );
    assert!(acc.is_current);
    assert!(build_add_renown_account_query(&acc).sql.contains("INSERT INTO renown_accounts"));
    assert!(build_delete_renown_account_query("123").sql.contains("DELETE FROM renown_accounts"));
    assert!(build_delete_renown_followup_queries(&[acc.clone()]).is_some());
    assert!(build_fetch_current_renown_account_query().sql.contains("is_current = $1"));
    assert!(build_fetch_renown_accounts_query().sql.contains("ORDER BY nickname"));
    let mapped_acc = renown_account_row_to_renown_account(RenownAccountRow {
        steam_id: "123".to_owned(),
        nickname: "niko".to_owned(),
        avatar_url: "u".to_owned(),
        is_current: true,
    });
    let json = serde_json::to_string(&mapped_acc).expect("serialize");
    let roundtrip: RenownAccount = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(roundtrip, mapped_acc);

    let (rq, tq) = build_fetch_round_queries("abc123", 1);
    assert!(rq.sql.contains("FROM rounds") && tq.sql.contains("FROM round_tags"));
    assert_eq!(
        assemble_round(None, &[]).unwrap_err(),
        DatabaseDomainError::RoundNotFound
    );
    assert_eq!(DatabaseDomainError::RoundNotFound.code(), 403);
    let rounds = assemble_rounds(
        vec![sample_round_row()],
        &[RoundTagRow {
            checksum: "abc123".to_owned(),
            round_number: 1,
            tag_id: ColumnId::Number(9),
        }],
        &[RoundCommentEntry {
            number: 1,
            comment: "eco win".to_owned(),
        }],
    );
    assert_eq!(rounds[0].comment, "eco win");
    assert_eq!(rounds[0].tag_ids, vec!["9"]);
    let rjson = serde_json::to_string(&rounds[0]).expect("round serialize");
    assert_eq!(serde_json::from_str::<Round>(&rjson).expect("round deser"), rounds[0]);

    let sq = build_fetch_shots_query(&FetchShotsParameters {
        checksum: "abc".to_owned(),
        round_number: Some(2),
        weapon_names: Some(vec!["AK-47".to_owned()]),
    });
    assert!(sq.sql.contains("steam_account_overrides"));
    let shot = shot_row_to_shot(ShotRow {
        id: ColumnId::Number(1),
        tick: 500,
        round_number: 2,
        weapon_name: "AK-47".to_owned(),
        weapon_id: "w1".to_owned(),
        projectile_id: String::new(),
        x: 1.0,
        y: 2.0,
        z: 3.0,
        player_name: "p".to_owned(),
        player_steam_id: "s".to_owned(),
        player_team_name: "T".to_owned(),
        player_side: TEAM_T,
        is_player_controlling_bot: false,
        player_velocity_x: 10.0,
        player_velocity_y: 20.0,
        player_velocity_z: 30.0,
        player_yaw: 90.0,
        player_pitch: -5.0,
        recoil_index: 1.5,
        fire_mode: 0,
        aim_punch_angle_x: 0.0,
        aim_punch_angle_y: 0.0,
        view_punch_angle_x: 0.0,
        view_punch_angle_y: 0.0,
        match_checksum: "abc".to_owned(),
    });
    assert_eq!(shot.player_velocity_z, 30.0);

    let smoke_q = build_fetch_smokes_start_query("abc", 3);
    assert!(smoke_q.sql.contains("FROM smokes_start"));
    let smoke = smoke_start_row_to_smoke_start(SmokeStartRow {
        id: ColumnId::Number(2),
        round_number: 3,
        tick: 900,
        grenade_id: "g1".to_owned(),
        projectile_id: "pr1".to_owned(),
        x: 0.0,
        y: 0.0,
        z: 0.0,
        thrower_steam_id: "s".to_owned(),
        thrower_name: "p".to_owned(),
        thrower_side: TEAM_CT,
        thrower_team_name: "CT".to_owned(),
        thrower_velocity_x: 0.0,
        thrower_velocity_y: 0.0,
        thrower_velocity_z: 0.0,
        thrower_yaw: 0.0,
        thrower_pitch: 0.0,
        match_checksum: "abc".to_owned(),
    });
    assert_eq!(smoke.grenade_id, "g1");

    assert!(build_fetch_timestamp_query(TimestampName::SyncWithSteam).sql.contains("timestamps"));
    assert!(build_update_timestamp_query(TimestampName::HlaeUpdate).sql.contains("ON CONFLICT (name)"));
    assert!(is_timestamp_expired_at(None, 1000, None));
    let ts = TimestampRow {
        name: TimestampName::FfmpegUpdate,
        date: sample_dt(1_700_000_000),
    };
    assert!(!is_timestamp_expired_at(Some(&ts), ts.date.timestamp_millis() + 1000, None));
    assert!(is_timestamp_expired_at(
        Some(&ts),
        ts.date.timestamp_millis() + DEFAULT_TIMESTAMP_EXPIRATION_MS,
        None
    ));
}

#[test]
fn search_queries_and_grouping() {
    let base = SearchFilter {
        steam_ids: vec!["s1".to_owned()],
        victim_steam_ids: vec!["s2".to_owned()],
        map_names: vec!["de_inferno".to_owned()],
        start_date: Some("2025-01-01".to_owned()),
        end_date: Some("2025-06-01".to_owned()),
        demo_sources: vec![DemoSource::Valve],
        weapon_names: vec!["AWP".to_owned()],
        round_tag_ids: vec!["rt1".to_owned()],
        match_tag_ids: vec!["mt1".to_owned()],
    };

    let clutch_q = build_search_clutches_query(&SearchClutchesFilter {
        base: base.clone(),
        opponent_count: 3,
    });
    assert!(clutch_q.sql.contains("opponent_count = $1") && clutch_q.sql.contains("round_tags"));

    let kill_q = build_search_kills_query(&SearchKillsFilter {
        base: base.clone(),
        headshot: TriStateFilter::Yes,
        no_scope: TriStateFilter::No,
        wallbang: TriStateFilter::Yes,
        jump: TriStateFilter::All,
        through_smoke: TriStateFilter::Yes,
        team_kill: TriStateFilter::Yes,
        collateral_kill: TriStateFilter::Yes,
    });
    assert!(kill_q.sql.contains("INNER JOIN kills AS k2"));
    assert!(kill_q.sql.contains("HAVING COUNT(*) > $"));

    let grouped_kills = group_kill_search_rows(vec![
        KillSearchRow {
            kill: sample_kill_row(1, "m1", 2, 1000, 120),
            map_name: "de_mirage".to_owned(),
            date: sample_dt(1_700_000_000),
            demo_path: "d.dem".to_owned(),
            game: Game::Cs2,
            comment: None,
        },
        KillSearchRow {
            kill: sample_kill_row(2, "m1", 2, 1000, -1),
            map_name: "de_mirage".to_owned(),
            date: sample_dt(1_700_000_000),
            demo_path: "d.dem".to_owned(),
            game: Game::Cs2,
            comment: None,
        },
    ]);
    assert_eq!(grouped_kills.len(), 1);
    assert_eq!(grouped_kills[0].kills.len(), 2);
    assert_eq!(grouped_kills[0].kills[0].time_to_kill, Some(120));
    assert_eq!(grouped_kills[0].kills[1].time_to_kill, None);

    let mk_q = build_search_multi_kills_query(&SearchMultiKillsFilter {
        base: base.clone(),
        kill_count: 5,
    });
    assert!(mk_q.sql.contains("EXISTS (SELECT kv.id"));
    assert!(mk_q.sql.contains("EXISTS (SELECT kw.id"));

    let grouped_mk = group_multi_kill_search_rows(vec![
        MultiKillSearchRow {
            kill: sample_kill_row(1, "m1", 5, 2000, 100),
            map_name: "de_nuke".to_owned(),
            date: sample_dt(1_700_000_000),
            demo_path: "n.dem".to_owned(),
            game: Game::Cs2,
            tickrate: 64.0,
            comment: Some("ace".to_owned()),
        },
        MultiKillSearchRow {
            kill: sample_kill_row(2, "m1", 5, 2100, 110),
            map_name: "de_nuke".to_owned(),
            date: sample_dt(1_700_000_000),
            demo_path: "n.dem".to_owned(),
            game: Game::Cs2,
            tickrate: 64.0,
            comment: Some("ace".to_owned()),
        },
    ]);
    assert_eq!(grouped_mk.len(), 1);
    assert_eq!(grouped_mk[0].kills.len(), 2);

    assert!(build_search_map_names_query(&MapNamesFilter {
        name: "mir".to_owned(),
        ignored_names: vec!["de_dust2".to_owned()],
    }).sql.contains("DISTINCT ON (demos.map_name)"));
    assert!(build_search_ninja_defuse_query(&base).sql.contains("bombs_defused.t_alive_count > $"));
    assert!(build_search_players_query(&PlayersSearchFilter {
        steam_id_or_name: "s1m".to_owned(),
        ignored_steam_ids: vec!["999".to_owned()],
    }).sql.contains("ILIKE"));
    assert!(build_search_rounds_query(&base).sql.contains("ARRAY_AGG(DISTINCT round_tags.tag_id)"));
}

#[test]
fn steam_accounts_and_tags_validation_and_queries() {
    let now = sample_dt(1_720_000_000);
    assert!(is_numeric_steam_identifier("76561198000000001"));
    assert!(!is_numeric_steam_identifier("https://steamcommunity.com/id/test"));
    assert_eq!(
        map_ignored_steam_account_pg_error("23505"),
        Some(DatabaseDomainError::SteamAccountAlreadyIgnored)
    );

    let accounts = build_steam_accounts_from_dtos(
        &["s1".to_owned()],
        &[SteamUserSummaryDto {
            steamid: "s1".to_owned(),
            personaname: "alpha".to_owned(),
            avatarfull: "av".to_owned(),
            communityvisibilitystate: 3,
            timecreated: Some(1_600_000_000),
        }],
        &[SteamUserBanDto {
            steam_id: "s1".to_owned(),
            community_banned: false,
            economy_ban: EconomyBan::Probation,
            days_since_last_ban: 5,
            number_of_game_bans: 0,
            number_of_vac_bans: 1,
        }],
        now,
    );
    assert_eq!(accounts.len(), 1);
    assert!(!accounts[0].has_private_profile);
    assert_eq!(accounts[0].economy_ban, EconomyBan::Probation);
    assert!(build_insert_steam_accounts_queries(&accounts)[0].sql.contains("ON CONFLICT (steam_id)"));
    assert!(build_missing_steam_account_ids_query().sql.contains("NOT EXISTS"));
    assert!(build_fetch_banned_steam_accounts_query(true).sql.contains("last_ban_date >= demos.date"));
    assert!(build_fetch_banned_account_age_stats_query(true).sql.contains("percentile_cont(0.5)"));
    assert!(build_fetch_ignored_steam_accounts_query(None).sql.contains("INNER JOIN steam_accounts"));
    assert!(build_fetch_steam_accounts_query(&["s1".to_owned()]).sql.contains("IN ($1)"));
    assert!(build_add_ignored_steam_account_query("s1").sql.contains("ignored_steam_accounts"));
    assert!(build_delete_ignored_steam_account_query("s1").sql.contains("DELETE FROM"));

    assert!(matches!(
        plan_update_steam_account_name("s1", "  ").expect("delete plan"),
        UpdateSteamAccountNamePlan::DeleteOverride { .. }
    ));
    assert_eq!(
        plan_update_steam_account_name("s1", &"x".repeat(33)).unwrap_err(),
        DatabaseDomainError::SteamAccountNameTooLong
    );
    let plan = plan_steam_accounts_refresh(
        &[SteamAccountTableRow {
            steam_id: "s1".to_owned(),
            is_community_banned: false,
            has_private_profile: false,
            vac_ban_count: 0,
            last_ban_date: None,
            game_ban_count: 0,
            economy_ban: EconomyBan::None,
            avatar: "old".to_owned(),
            name: "old".to_owned(),
            creation_date: None,
            created_at: now - Duration::days(30),
            updated_at: now - Duration::days(10),
        }],
        &[SteamUserSummaryDto {
            steamid: "s1".to_owned(),
            personaname: "new".to_owned(),
            avatarfull: "new".to_owned(),
            communityvisibilitystate: 1,
            timecreated: None,
        }],
        &[SteamUserBanDto {
            steam_id: "s1".to_owned(),
            community_banned: true,
            economy_ban: EconomyBan::Banned,
            days_since_last_ban: 2,
            number_of_game_bans: 1,
            number_of_vac_bans: 0,
        }],
        now,
    );
    assert_eq!(plan.new_banned_steam_ids, vec!["s1"]);
    assert_eq!(plan.updates.len(), 1);
    assert!(build_fetch_steam_accounts_for_update_query(&["skip".to_owned()]).sql.contains("NOT IN"));

    assert_eq!(assert_valid_tag("", "#112233"), Err(DatabaseDomainError::TagNameTooShort));
    assert_eq!(
        assert_valid_tag(&"a".repeat(41), "#112233"),
        Err(DatabaseDomainError::TagNameTooLong)
    );
    assert_eq!(assert_valid_tag("ok", "112233"), Err(DatabaseDomainError::InvalidTagColor));
    assert!(assert_valid_tag("Clutch", "#AbCd12").is_ok());
    assert_eq!(
        map_tag_pg_error("23505"),
        Some(DatabaseDomainError::TagNameAlreadyTaken)
    );
    assert!(build_insert_default_tags_query().sql.contains("ON CONFLICT (name) DO NOTHING"));
    assert!(build_insert_tag_query(&InsertableTag { name: "Ace".to_owned(), color: "#ffffff".to_owned() }).is_ok());
    assert!(build_update_tag_query(&Tag { id: "1".to_owned(), name: "Ace".to_owned(), color: "#000000".to_owned() }).is_ok());
    assert!(build_delete_tag_query("1").sql.contains("DELETE FROM tags"));
    assert!(build_fetch_players_tag_ids_query(&[]).is_none());
    let grouped_tags = group_players_tag_ids(&[
        PlayerTagIdRow { steam_id: "s1".to_owned(), tag_id: ColumnId::Number(1) },
        PlayerTagIdRow { steam_id: "s1".to_owned(), tag_id: ColumnId::Number(2) },
    ]);
    assert_eq!(grouped_tags["s1"], vec!["1", "2"]);
    assert!(!build_fetch_round_tags_query("c", Some(0)).sql.contains("round_number ="));
    assert!(build_fetch_round_tags_query("c", Some(4)).sql.contains("round_number ="));
    assert!(build_update_checksums_tags_queries(&["c1".to_owned()], &["1".to_owned(), "1".to_owned()]).is_some());
    assert!(build_update_players_tags_queries(&["s1".to_owned()], &["1".to_owned()]).is_some());
    assert!(build_update_round_tags_queries("c1", 2, &["1".to_owned()]).is_some());
    assert!(build_update_round_tags_queries("c1", 2, &[]).is_none());
    assert_eq!(tag_row_to_tag(TagRow { id: ColumnId::Number(5), name: "X".to_owned(), color: "#abcdef".to_owned() }).id, "5");
}

#[test]
fn team_teams_watch_and_xlsx() {
    let tf = TeamFilters {
        name: "NAVI".to_owned(),
        match_filters: MatchFilters {
            games: vec![Game::Cs2],
            ..Default::default()
        },
    };
    let bombs_q = build_fetch_team_bombs_stats_query(&tf);
    assert!(bombs_q.sql.contains("roundsWonDueToBombExplosion"));
    assert!(bombs_q.sql.contains("bomb_plants_enemy"));
    assert!(build_fetch_team_clutches_query(&tf).sql.contains("FROM clutches"));
    assert!(build_fetch_team_collateral_kill_count_query(&tf).sql.contains("collateral_kills"));
    let econ_q = build_fetch_team_economy_stats_query(&tf);
    assert!(econ_q.sql.contains("force-buy") && econ_q.sql.contains("pistolWonAsCtCount"));
    assert_eq!(resolve_team_economy_stats("NAVI", vec![]).team_name, "NAVI");
    assert!(build_fetch_team_last_matches_query("NAVI").sql.contains("LIMIT 8"));
    let (mq, sq, rq) = build_team_maps_queries(&tf);
    assert!(mq.sql.contains("winCount") && sq.sql.contains("killDeathRatio") && rq.sql.contains("roundWinCount"));
    let (w, l, t) = build_team_match_count_stats_queries(&tf);
    assert!(w.sql.contains("winner_name = teams.name") && l.sql.contains("IS NOT NULL") && t.sql.contains("IS NULL"));
    assert!(build_fetch_team_match_side_stats_query(&tf).sql.contains("matchWonCountStartedAsCt"));
    assert!(build_fetch_team_round_count_query(&tf).sql.contains("roundCountAsT"));
    assert!(build_fetch_team_query(&tf).sql.contains("WITH wallbangs AS"));
    assert_eq!(
        assemble_team_profile(
            None,
            TeamProfileParts {
                match_count_stats: TeamMatchCountStats::default(),
                last_matches: vec![],
                round_count: TeamRoundCount::default(),
                matches: vec![],
                collateral_kill_count: 0,
                clutches: vec![],
                maps_stats: vec![],
                economy_stats: TeamEconomyStats::empty("NAVI"),
                side_stats: TeamMatchSideStats::default(),
                bombs_stats: TeamBombsStats::default(),
            }
        )
        .unwrap_err(),
        DatabaseDomainError::TeamNotFound
    );

    let team_dto = team_row_to_team(TeamRow {
        id: ColumnId::Number(1),
        match_checksum: "c".to_owned(),
        current_side: TEAM_CT,
        name: "NAVI".to_owned(),
        letter: TeamLetter::A,
        score: 13,
        score_first_half: 8,
        score_second_half: 5,
    });
    assert_eq!(team_dto.letter, TeamLetter::A);
    assert_eq!(duplicate_team_name_error("NAVI").code(), 507);
    assert!(build_fetch_teams_table_query(&TeamsTableFilter {
        start_date: Some("2025-01-01".to_owned()),
        end_date: Some("2025-02-01".to_owned()),
    }).sql.contains("BETWEEN"));

    let kq = build_fetch_playback_kills_query("chk", WatchType::Highlights, Some("s1"));
    let dq = build_fetch_playback_damages_query("chk", WatchType::Lowlights, None);
    assert!(kq.sql.contains("killer_side AS playerSide"));
    assert!(dq.sql.contains("health_damage >= $") && dq.sql.contains("attacker_side <> victim_side"));
    assert!(build_fetch_playback_demo_query("chk").sql.contains("tick_count AS tickCount"));
    let merged_actions = merge_playback_actions(
        vec![PlaybackAction {
            tick: 200,
            round_number: 1,
            player_slot: Some(1),
            player_steam_id: Some("s1".to_owned()),
            opponent_slot: Some(2),
            opponent_steam_id: Some("s2".to_owned()),
            player_side: TEAM_CT,
        }],
        Some(vec![PlaybackAction {
            tick: 100,
            round_number: 1,
            player_slot: Some(1),
            player_steam_id: Some("s1".to_owned()),
            opponent_slot: Some(2),
            opponent_steam_id: Some("s2".to_owned()),
            player_side: TEAM_CT,
        }]),
    );
    assert_eq!(merged_actions[0].tick, 100);
    let pm = assemble_playback_match(
        Some(PlaybackDemoRow {
            checksum: "chk".to_owned(),
            tickrate: 64.0,
            tick_count: 50000,
        }),
        "demo.dem",
        merged_actions,
    )
    .expect("playback match");
    assert_eq!(pm.actions.len(), 2);
    assert_eq!(MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS, 15);

    let chks = vec!["chk1".to_owned()];
    assert!(build_fetch_clutches_rows_query(&chks).sql.contains("clutcher_kill_count AS killCount"));
    assert!(build_fetch_kills_rows_query(&chks).sql.contains("NULLIF(time_to_kill, -1) AS timeToKill"));
    assert!(build_fetch_matches_rows_query(&chks).sql.contains("COUNT(DISTINCT clutches.id) AS clutchCount"));
    assert!(build_fetch_xlsx_players_query(&XlsxPlayersFilters {
        checksums: Some(chks.clone()),
        steam_ids: Some(vec!["s1".to_owned()]),
    }).sql.contains("GROUP BY steam_id, team_name"));
    assert!(build_fetch_rounds_rows_query(&chks).sql.contains("team_a_start_money AS startMoneyTeamA"));
    let wq = build_fetch_weapons_rows_query(&chks);
    assert!(wq.sql.contains("COUNT(DISTINCT (damages.match_checksum, damages.attacker_steam_id, damages.tick))"));
    assert_eq!(wq.params, vec![SqlParam::from("chk1"), SqlParam::from("chk1"), SqlParam::from("chk1")]);

    let assembled = assemble_xlsx_player_rows(
        vec![XlsxPlayerAggregateRow {
            steam_id: "s1".to_owned(),
            team_name: Some("NAVI".to_owned()),
            match_count: 2,
            kill_count: 40,
            assist_count: 8,
            death_count: 25,
            kill_death_ratio: 1.6,
            headshot_count: 20,
            headshot_percentage: 50.0,
            hltv_rating: 1.3,
            hltv_rating_2: 1.35,
            kast: 78.0,
            damage_health: 4000,
            damage_armor: 800,
            first_kill_count: 6,
            first_death_count: 3,
            average_damage_per_round: 92.0,
            average_kills_per_round: 0.9,
            average_deaths_per_round: 0.6,
            one_kill_count: 10,
            two_kill_count: 6,
            three_kill_count: 2,
            four_kill_count: 1,
            five_kill_count: 0,
            bomb_planted_count: 3,
            bomb_defused_count: 1,
            hostage_rescued_count: 0,
            utility_damage: 150,
            average_utility_damage_per_round: 3.5,
            score: 90,
            mvp_count: 5,
            inspect_weapon_count: Some(12),
        }],
        &[LastPlayersData {
            steam_id: "s1".to_owned(),
            name: "s1mple".to_owned(),
            last_known_name: None,
            avatar: None,
            rank: 18,
            game: Game::Cs2,
            wins_count: 100,
            vac_ban_count: None,
            game_ban_count: None,
            is_community_banned: None,
            last_ban_date: None,
            last_match_date: None,
        }],
        &[],
        &[],
        &[],
        &HashMap::new(),
    )
    .expect("xlsx player rows");
    assert_eq!(assembled[0].inspect_weapon_count, 12);
    assert_eq!(assembled[0].death_while_inspecting_weapon_count, 0);
    assert_eq!(assembled[0].team_name, "NAVI");
}
