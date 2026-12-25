use std::fs;
use std::process::Command;

#[test]
fn inspects_demo_header_without_claiming_event_import() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("fixture.dem");
    fs::write(&path, b"PBDEMS2\0fixture").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("inspect-demo").arg(&path).output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("CS2 PBDEMS2 header"));
    assert!(text.contains("events not parsed"));
}

#[test]
fn native_probe_rejects_a_truncated_cs2_header_without_crashing() {
    let dir = tempfile::TempDir::new().unwrap();
    let path = dir.path().join("truncated.dem");
    fs::write(&path, b"PBDEMS2\0").unwrap();
    for command in ["probe-demo", "probe-grenades"] {
        let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
            .arg(command).arg(&path).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("truncated CS2 demo header"));
    }
}

#[test]
fn analyzes_existing_raw_facts_from_command_line() {
    let dir = tempfile::TempDir::new().unwrap();
    let raw_path = dir.path().join("raw.json");
    fs::write(
        &raw_path,
        br#"{
        "version": 1,
        "header": {"mapName": "de_mirage", "serverName": null,
            "demoTicks": 6400, "playbackTime": 100.0}
    }"#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("analyze")
        .arg(&raw_path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("de_mirage"));
    assert!(text.contains("0 utility events"));
}

#[test]
fn packages_existing_clip_from_draft_without_changing_source() {
    let dir = tempfile::TempDir::new().unwrap();
    let source = dir.path().join("source.mp4");
    fs::write(&source, b"abc").unwrap();
    let draft = dir.path().join("draft.json");
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let value = serde_json::json!({
        "package_id": "pilot-002",
        "inputs": [{
            "source_path": source,
            "clip": {
                "clip_id": "clip-1", "relative_path": "", "sha256": "",
                "demo_sha256": hash, "event_id": "event-1",
                "player_steamid64": "76561198000000001", "map": "de_mirage",
                "round": 4, "utility_type": "smoke", "start_tick": 1000,
                "end_tick": 1100, "camera_role": "projectile", "duration_ms": 1000,
                "width": 1920, "height": 1080, "fps_num": 60, "fps_den": 1,
                "audio": {"source": "hlae_wav", "channels": 2,
                    "sample_rate": 48000, "verified": true},
                "qc_status": "accepted", "group_order": 1
            }
        }]
    });
    fs::write(&draft, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    let destination = dir.path().join("package");
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("package-structural")
        .arg(&draft)
        .arg(&destination)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(destination.join("manifest.json").is_file());
    assert_eq!(fs::read(source).unwrap(), b"abc");
    assert!(String::from_utf8_lossy(&output.stdout).contains("STRUCTURAL ONLY"));
}

#[test]
fn relative_source_uses_draft_directory_not_process_directory() {
    let dir = tempfile::TempDir::new().unwrap();
    let draft_dir = dir.path().join("drafts");
    let decoy_dir = dir.path().join("decoy");
    fs::create_dir_all(&draft_dir).unwrap();
    fs::create_dir_all(&decoy_dir).unwrap();
    fs::write(draft_dir.join("source.mp4"), b"abc").unwrap();
    fs::write(decoy_dir.join("source.mp4"), b"wrong source").unwrap();
    let draft = draft_dir.join("draft.json");
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let value = serde_json::json!({"package_id":"relative-source","inputs":[{
        "source_path":"source.mp4","clip":{
            "clip_id":"clip-1","relative_path":"","sha256":"",
            "demo_sha256":hash,"event_id":"event-1","player_steamid64":"76561198000000001",
            "map":"de_mirage","round":4,"utility_type":"smoke","start_tick":1000,"end_tick":1100,
            "camera_role":"projectile","duration_ms":1000,"width":1920,"height":1080,
            "fps_num":60,"fps_den":1,"audio":{"source":"hlae_wav","channels":2,
                "sample_rate":48000,"verified":true},"qc_status":"accepted","group_order":1
        }
    }]});
    fs::write(&draft, serde_json::to_vec(&value).unwrap()).unwrap();
    let destination = dir.path().join("package");
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .current_dir(&decoy_dir)
        .arg("package-structural").arg(&draft).arg(&destination).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read(destination.join("clips/clip-1.mp4")).unwrap(), b"abc");
    assert_eq!(fs::read(decoy_dir.join("source.mp4")).unwrap(), b"wrong source");
}

#[test]
fn package_command_does_not_accept_a_fake_mp4_as_audio_proof() {
    let dir = tempfile::TempDir::new().unwrap();
    let source = dir.path().join("fake.mp4");
    fs::write(&source, b"abc").unwrap();
    let draft = dir.path().join("draft.json");
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let value = serde_json::json!({"package_id":"pilot-003","inputs":[{
        "source_path":source,"clip":{
            "clip_id":"clip-1","relative_path":"","sha256":"",
            "demo_sha256":hash,"event_id":"event-1","player_steamid64":"76561198000000001",
            "map":"de_mirage","round":4,"utility_type":"smoke","start_tick":1000,"end_tick":1100,
            "camera_role":"projectile","duration_ms":1000,"width":1920,"height":1080,
            "fps_num":60,"fps_den":1,"audio":{"source":"hlae_wav","channels":2,
                "sample_rate":48000,"verified":true},"qc_status":"accepted","group_order":1
        }
    }]});
    fs::write(&draft, serde_json::to_vec(&value).unwrap()).unwrap();
    let destination = dir.path().join("package");
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("package")
        .arg(&draft)
        .arg(&destination)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!destination.exists());
}

#[test]
fn export_dcn_handoff_cli_produces_validated_snapshot_manifests_and_path_b_catalog() {
    use demostrike::analysis::{AnalyzedEvent, AnalyzedMatch, AnalyzedRound};
    use demostrike::callouts::{Aabb, ConvexHull, EXPECTED_VRF_LABEL, MapPlaceIndex, PlaceVolume};
    use demostrike::db::{open, queries::insert_match};
    use demostrike::dcn_export::{
        PublicCatalog, dcn_map_pool, scan_blocked_brand_terms, scan_local_path_leaks,
    };
    use demostrike::domain::{UtilityType, Vec3};
    use demostrike::filmstrike_locator::sha256_file;
    use demostrike::parser::raw::RawPlayer;
    use std::collections::BTreeMap;

    let dir = tempfile::TempDir::new().unwrap();
    let db_path = dir.path().join("demostrike.sqlite");
    let mut conn = open(&db_path).unwrap();

    let mut players = Vec::new();
    let mut orgs = BTreeMap::new();
    for i in 1..=10 {
        let sid = format!("765611988000000{:02}", i);
        let name = if i == 1 {
            "KSCERATO".to_string()
        } else {
            format!("Player{i}")
        };
        players.push(RawPlayer {
            steamid: sid.clone(),
            name,
        });
        orgs.insert(
            sid,
            if i <= 5 {
                "FURIA".to_string()
            } else {
                "FALCONS".to_string()
            },
        );
    }

    let analyzed = AnalyzedMatch {
        map_name: "de_inferno".into(),
        tick_rate: 64.0,
        duration_ticks: 100_000,
        players,
        rounds: vec![AnalyzedRound {
            round_number: 4,
            start_tick: Some(1000),
            freeze_end_tick: Some(2000),
            end_tick: Some(8000),
            winner: Some("CT".into()),
            end_reason: Some("ct_win_elimination".into()),
            team_a_side: Some("CT".into()),
            team_b_side: Some("T".into()),
            team_a_score: None,
            team_b_score: None,
            team_a_economy_type: None,
            team_b_economy_type: None,
            ct_equip_value: None,
            t_equip_value: None,
        }],
        events: vec![AnalyzedEvent {
            round_number: 4,
            utility_type: UtilityType::Smoke,
            thrower_steamid: "76561198800000001".into(),
            thrower_name: "KSCERATO".into(),
            thrower_team: "CT".into(),
            observer_slot: Some(1),
            throw_tick: 3000,
            throw_time: 15.0,
            throw_pos: Vec3 {
                x: -350.0,
                y: -100.0,
                z: 254.0,
            },
            detonate_tick: Some(3200),
            detonate_pos: Some(Vec3 {
                x: 2000.0,
                y: 400.0,
                z: 160.0,
            }),
            land_pos: Some(Vec3 {
                x: 2000.0,
                y: 400.0,
                z: 160.0,
            }),
            throw_pitch: None,
            throw_yaw: None,
            throw_vel_x: None,
            throw_vel_y: None,
            throw_vel_z: None,
            throw_is_ducking: None,
            throw_is_airborne: None,
            last_place_name: Some("Bridge".into()),
            trajectory: vec![],
            bounces: vec![],
            projectile_entity_id: Some(77),
            blind_enemy_duration: 0.0,
            blind_team_duration: 0.0,
            enemies_blinded: 0,
            enemies_flashed_facing: None,
            teammates_blinded: 0,
            damage_enemy: 0,
            damage_team: 0,
            kills: 0,
            flash_assists: 0,
            blind_attribution_complete: true,
            damage_attribution_complete: true,
            kill_attribution_complete: true,
            assist_attribution_complete: true,
            nearby_players: vec![],
        }],
        effect_facts: vec![],
        player_round_combat: vec![],
        raw_combat_hurts: vec![],
        raw_combat_deaths: vec![],
        bomb_events: vec![],
        bomb_event_stream_available: false,
        position_stream_available: false,
        viewer_positions: vec![],
        viewer_trajectories: vec![],
        shots: vec![],
        grenade_buys: vec![],
        player_match_stats: vec![],
        score_ct: 13,
        score_t: 8,
    };

    let match_id = insert_match(&mut conn, "raw-unnormalized-inferno.dem", &analyzed).unwrap();
    let event_id: i64 = conn
        .query_row(
            "SELECT id FROM utility_events WHERE match_id = ?1",
            [match_id],
            |r| r.get(0),
        )
        .unwrap();
    drop(conn);

    // Scratch copy of Path B baseline catalog (uses archived catalog-release-20261029.json when
    // available on host, or a synthetic baseline in isolated CI).
    let baseline_path = dir.path().join("baseline-catalog.json");
    let archive_candidates = [
        std::env::var_os("DCN_BASELINE_CATALOG_PATH").map(std::path::PathBuf::from),
        Some(std::path::PathBuf::from(
            r"C:\Dev\archive\catalogs\catalog-release-20261029.json",
        )),
        Some(std::path::PathBuf::from(
            r"C:\Dev\archive\catalog-release-20261029.json",
        )),
    ];
    let using_real_archive = if let Some(src) = archive_candidates
        .into_iter()
        .flatten()
        .find(|p| p.is_file())
    {
        fs::copy(src, &baseline_path).unwrap();
        true
    } else {
        let synthetic = PublicCatalog {
            generated_at: "2026-10-18T20:52:27.978Z".into(),
            channel_id: Some("UCEC4IiWQg2-Ft1U1sZG9vnQ".into()),
            maps: dcn_map_pool()
                .into_iter()
                .filter(|m| m.id != "de_cbble")
                .map(|m| serde_json::to_value(m).unwrap())
                .collect(),
            teams: vec![serde_json::json!({ "id": "faze", "name": "FaZe" })],
            players: vec![],
            player_teams: vec![],
            matches: vec![serde_json::json!({
                "id": 1,
                "slug": "faze-vs-betboom-m1-cache",
                "mapId": "de_cache",
                "displayName": "FaZe vs BetBoom",
                "mapOrder": 1,
                "teamAId": "faze",
                "teamBId": "betboom",
                "rounds": 16,
                "scoreCt": 10,
                "scoreT": 5,
                "importedAt": "2026-07-20T00:24:41Z"
            })],
            callouts: vec![],
            utility_events: vec![serde_json::json!({
                "id": 1,
                "matchId": 1,
                "mapId": "de_cache",
                "round": 1,
                "utilityType": "smoke",
                "playerId": "76561198146207066",
                "playerName": "Boombl4",
                "teamId": "betboom",
                "side": "T",
                "throwPosition": [1315.96875, 1587.945556640625, 1704.03125],
                "landingPosition": [-65.5625, 1372.0625, 1868.1875],
                "landingSource": "landing",
                "throwMinimap": [0.58877, 0.29511],
                "landingMinimap": [0.34347, 0.33344],
                "throwCalloutId": null,
                "landingCalloutId": null,
                "roundWinner": null,
                "hasClip": false,
                "videoIds": []
            })],
            videos: vec![serde_json::json!({
                "id": "boombl4-faze-vs-betboom-m1-cache",
                "youtubeId": "BaseCliVid01",
                "url": "https://www.youtube.com/watch?v=BaseCliVid01",
                "thumbnail": "https://i.ytimg.com/vi/BaseCliVid01/maxresdefault.jpg",
                "format": "longform",
                "publishedAt": null,
                "title": "Boombl4 — every utility on Cache",
                "playerId": "76561198146207066",
                "playerName": "Boombl4",
                "matchId": 1,
                "matchIds": [1],
                "mapId": "de_cache",
                "teamId": "betboom",
                "eventIds": [1],
                "eventStarts": { "1": 4 },
                "utilityCounts": { "smoke": 1 },
                "approvalState": "published"
            })],
        };
        fs::write(&baseline_path, serde_json::to_vec_pretty(&synthetic).unwrap()).unwrap();
        false
    };

    let mp4_path = dir.path().join("guide.mp4");
    fs::write(&mp4_path, b"cli-test-guide-mp4").unwrap();
    let mp4_hash = sha256_file(&mp4_path).unwrap();

    let longform_path = dir.path().join("longform-project.json");
    fs::write(
        &longform_path,
        serde_json::to_vec_pretty(&serde_json::json!({
            "player": "KSCERATO",
            "map": "de_inferno",
            "match": "FURIA vs FALCONS",
            "cards": { "introDuration": 4.0, "outroDuration": 2.0 },
            "events": [{ "eventId": event_id, "renderedDurationSeconds": 8.0 }],
            "output": { "sha256": mp4_hash, "plannedDurationSeconds": 14.0 }
        }))
        .unwrap(),
    )
    .unwrap();

    let places = MapPlaceIndex {
        map_id: "de_inferno".into(),
        extractor: EXPECTED_VRF_LABEL.into(),
        places: vec![PlaceVolume {
            place_name: "BombsiteA".into(),
            display_name: "A Site".into(),
            broad_area: Some("A".into()),
            origin: Vec3 {
                x: 2000.0,
                y: 400.0,
                z: 160.0,
            },
            angles: [0.0, 0.0, 0.0],
            scales: [1.0, 1.0, 1.0],
            model_path: None,
            hulls: vec![ConvexHull {
                bounds: Aabb {
                    min: Vec3 {
                        x: -200.0,
                        y: -200.0,
                        z: -100.0,
                    },
                    max: Vec3 {
                        x: 200.0,
                        y: 200.0,
                        z: 100.0,
                    },
                },
                planes: vec![],
            }],
            world_bounds: None,
        }],
    };

    let mut finalized_segments = BTreeMap::new();
    finalized_segments.insert(event_id, "clips/r4-smoke.mp4");

    let config_path = dir.path().join("handoff-config.json");
    fs::write(
        &config_path,
        serde_json::to_vec_pretty(&serde_json::json!({
            "baselineCatalogPath": baseline_path,
            "includeDeCbbleInMapPool": true,
            "matches": [{
                "matchId": match_id,
                "teamA": "FURIA",
                "teamB": "FALCONS",
                "mapOrder": 3,
                "playerOrganizations": orgs,
                "placeIndex": places,
                "finalizedSegments": finalized_segments,
                "requireFullTenPlayers": true,
                "requireAllLandingsResolved": true
            }],
            "guides": [{
                "longformProjectPath": longform_path,
                "publish": {
                    "youtubeVideoId": "CliGuideVid01",
                    "privacyStatus": "public",
                    "durationClass": "long",
                    "contentClass": "utility",
                    "selectedTitle": "KSCERATO — Inferno Utility Guide",
                    "publishedAt": "2026-12-25T18:00:00Z",
                    "teamAtMatchId": "furia",
                    "verifyMp4Path": mp4_path,
                    "visible": true
                }
            }]
        }))
        .unwrap(),
    )
    .unwrap();

    let out_dir = dir.path().join("dcn-handoff-out");
    let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("export-dcn-handoff")
        .arg(&db_path)
        .arg(&config_path)
        .arg(&out_dir)
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("exported DCN handoff"));
    assert!(stdout.contains("de_cbble=true"));
    assert!(stdout.contains("brand_leaks=0"));
    assert!(stdout.contains("path_leaks=0"));

    assert!(
        out_dir
            .join("work/furia-vs-falcons/callout-audit-m3-inferno.json")
            .is_file()
    );
    assert!(
        out_dir
            .join("outputs/furia-vs-falcons-m3-inferno/capture-manifest-furia-vs-falcons-m3-inferno.json")
            .is_file()
    );
    assert!(
        out_dir
            .join("outputs/longform/kscerato/furia-vs-falcons-m3-inferno/longform-project.json")
            .is_file()
    );

    let catalog_text = fs::read_to_string(out_dir.join("public/catalog/catalog.json")).unwrap();
    assert!(scan_blocked_brand_terms(&catalog_text).is_empty());
    assert!(scan_local_path_leaks(&catalog_text).is_empty());
    let catalog: PublicCatalog = serde_json::from_str(&catalog_text).unwrap();
    if using_real_archive {
        assert_eq!(catalog.matches.len(), 19);
        assert_eq!(catalog.utility_events.len(), 7311);
        assert_eq!(catalog.videos.len(), 36);
    } else {
        assert_eq!(catalog.matches.len(), 2);
        assert_eq!(catalog.utility_events.len(), 2);
        assert_eq!(catalog.videos.len(), 2);
    }
}

#[test]
fn cli_help_and_version_exit_cleanly() {
    for flag in ["--help", "-h", "help"] {
        let output = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
            .arg(flag)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{flag} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("usage: demostrike-cli"));
    }

    let version = Command::new(env!("CARGO_BIN_EXE_demostrike-cli"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("demostrike-cli "));
}
