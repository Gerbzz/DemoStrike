// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/json/export-matches-to-json.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/json/match-json.ts

use std::fs;
use std::io;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use super::types::{DemoSource, DemoType, Game, GameMode, TeamNumber};

/// Ported from `common/types/grenade-projectile-destroy.ts` (used by `match-json.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrenadeProjectileDestroy {
    pub id: String,
    pub match_checksum: String,
    pub round_number: u32,
    pub tick: i64,
    pub frame: i64,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_team_name: String,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
    pub thrower_side: TeamNumber,
}

/// Team summary embedded in `MatchJson`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchTeamJson {
    pub name: String,
    pub letter: String,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
}

/// Ported from `node/json/match-json.ts` (`Match & { grenadeDestroyed: GrenadeProjectileDestroy[] }`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchJson {
    pub checksum: String,
    pub demo_file_path: String,
    pub game: Game,
    pub name: String,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub server_name: String,
    pub client_name: String,
    pub network_protocol: i32,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub game_mode: GameMode,
    pub is_ranked: bool,
    pub map_name: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub collateral_kill_count: u32,
    pub shot_count: u32,
    #[serde(default)]
    pub players: Vec<Value>,
    #[serde(default)]
    pub rounds: Vec<Value>,
    #[serde(default)]
    pub kills: Vec<Value>,
    #[serde(default)]
    pub blinds: Vec<Value>,
    #[serde(default)]
    pub clutches: Vec<Value>,
    #[serde(default)]
    pub shots: Vec<Value>,
    #[serde(default)]
    pub bombs_planted: Vec<Value>,
    #[serde(default)]
    pub bombs_defused: Vec<Value>,
    #[serde(default)]
    pub bombs_exploded: Vec<Value>,
    #[serde(default)]
    pub hostages_rescued: Vec<Value>,
    #[serde(default)]
    pub chat_messages: Vec<Value>,
    #[serde(default)]
    pub players_economies: Vec<Value>,
    #[serde(default)]
    pub grenade_buys: Vec<Value>,
    #[serde(default)]
    pub player_positions: Vec<Value>,
    #[serde(default)]
    pub grenade_positions: Vec<Value>,
    #[serde(default)]
    pub chicken_positions: Vec<Value>,
    #[serde(default)]
    pub chicken_deaths: Vec<Value>,
    pub team_a: MatchTeamJson,
    pub team_b: MatchTeamJson,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub max_rounds: u32,
    pub date: String,
    pub comment: String,
    pub analyze_date: String,
    #[serde(default)]
    pub damages: Vec<Value>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub has_vac_live_ban: bool,
    pub map_geometry_checksum: Option<String>,
    #[serde(default)]
    pub teams_economy_stats: Vec<Value>,
    #[serde(default)]
    pub grenade_destroyed: Vec<GrenadeProjectileDestroy>,
}

/// Ported from `Options` in `node/json/export-matches-to-json.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchesToJsonOptions {
    pub output_folder_path: PathBuf,
    pub checksums: Vec<String>,
    pub minify: bool,
}

/// Formats a `MatchJson` payload using either compact (minified) JSON or 2-space pretty JSON,
/// matching `minify ? JSON.stringify(match) : JSON.stringify(match, null, 2)`.
pub fn format_match_json(match_data: &MatchJson, minify: bool) -> Result<String, serde_json::Error> {
    if minify {
        serde_json::to_string(match_data)
    } else {
        serde_json::to_string_pretty(match_data)
    }
}

/// Builds the output file path for a match export: `<outputFolderPath>/<match.name>.json`.
pub fn build_match_json_output_path(output_folder_path: &std::path::Path, match_name: &str) -> PathBuf {
    output_folder_path.join(format!("{match_name}.json"))
}

/// Ported from `exportMatchesToJson` in `node/json/export-matches-to-json.ts`.
/// Writes one `<match.name>.json` file per match into `options.output_folder_path` and returns the written paths.
pub fn export_matches_to_json(
    matches: &[MatchJson],
    options: &ExportMatchesToJsonOptions,
) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(&options.output_folder_path)?;

    let mut written_paths = Vec::new();
    for match_data in matches {
        if !options.checksums.is_empty() && !options.checksums.contains(&match_data.checksum) {
            continue;
        }
        let output_file_path = build_match_json_output_path(&options.output_folder_path, &match_data.name);
        let json = format_match_json(match_data, options.minify)
            .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
        fs::write(&output_file_path, json)?;
        written_paths.push(output_file_path);
    }

    Ok(written_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{TEAM_CT, TEAM_T};

    fn sample_match_json() -> MatchJson {
        MatchJson {
            checksum: "abc123".to_string(),
            demo_file_path: "/demos/mirage.dem".to_string(),
            game: Game::Cs2,
            name: "mirage-match-1".to_string(),
            source: DemoSource::FaceIt,
            demo_type: DemoType::Gotv,
            server_name: "FACEIT EU".to_string(),
            client_name: "GOTV Demo".to_string(),
            network_protocol: 13980,
            tick_count: 120_000,
            tickrate: 64.0,
            frame_rate: 64.0,
            duration: 1875.0,
            game_mode: GameMode::Competitive,
            is_ranked: true,
            map_name: "de_mirage".to_string(),
            kill_count: 145,
            death_count: 145,
            assist_count: 30,
            collateral_kill_count: 1,
            shot_count: 2500,
            players: vec![],
            rounds: vec![],
            kills: vec![],
            blinds: vec![],
            clutches: vec![],
            shots: vec![],
            bombs_planted: vec![],
            bombs_defused: vec![],
            bombs_exploded: vec![],
            hostages_rescued: vec![],
            chat_messages: vec![],
            players_economies: vec![],
            grenade_buys: vec![],
            player_positions: vec![],
            grenade_positions: vec![],
            chicken_positions: vec![],
            chicken_deaths: vec![],
            team_a: MatchTeamJson {
                name: "Team Alpha".to_string(),
                letter: "A".to_string(),
                score: 13,
                score_first_half: 7,
                score_second_half: 6,
            },
            team_b: MatchTeamJson {
                name: "Team Beta".to_string(),
                letter: "B".to_string(),
                score: 9,
                score_first_half: 5,
                score_second_half: 4,
            },
            winner_name: "Team Alpha".to_string(),
            winner_side: TEAM_CT,
            max_rounds: 24,
            date: "2026-01-15T18:30:00.000Z".to_string(),
            comment: String::new(),
            analyze_date: "2026-01-15T19:00:00.000Z".to_string(),
            damages: vec![],
            tag_ids: vec!["1".to_string()],
            share_code: "CSGO-abc".to_string(),
            has_vac_live_ban: false,
            map_geometry_checksum: None,
            teams_economy_stats: vec![],
            grenade_destroyed: vec![GrenadeProjectileDestroy {
                id: "1".to_string(),
                match_checksum: "abc123".to_string(),
                round_number: 3,
                tick: 12_345,
                frame: 12_345,
                grenade_id: "g1".to_string(),
                projectile_id: "p1".to_string(),
                grenade_name: "Smoke Grenade".to_string(),
                x: 100.0,
                y: 200.0,
                z: 10.0,
                thrower_steam_id: "76561198000000001".to_string(),
                thrower_name: "PlayerOne".to_string(),
                thrower_team_name: "Team Alpha".to_string(),
                thrower_velocity_x: 0.0,
                thrower_velocity_y: 0.0,
                thrower_velocity_z: 0.0,
                thrower_yaw: 90.0,
                thrower_pitch: -15.0,
                thrower_side: TEAM_T,
            }],
        }
    }

    #[test]
    fn json_export_formats_minified_and_pretty_identically_to_upstream() {
        let match_data = sample_match_json();

        let minified = format_match_json(&match_data, true).expect("minify");
        assert!(!minified.contains('\n'));
        assert!(minified.contains("\"grenadeDestroyed\""));
        assert!(minified.contains("\"demoFilePath\":\"/demos/mirage.dem\""));
        assert!(minified.contains("\"type\":\"GOTV\""));

        let pretty = format_match_json(&match_data, false).expect("pretty");
        assert!(pretty.contains("\n  \"checksum\": \"abc123\""));
        assert!(pretty.contains("\n  \"grenadeDestroyed\": ["));

        let roundtrip: MatchJson = serde_json::from_str(&pretty).expect("roundtrip");
        assert_eq!(roundtrip, match_data);
    }

    #[test]
    fn export_matches_to_json_writes_files_to_disk() {
        let temp_dir = std::env::temp_dir().join(format!(
            "csdm-json-export-test-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);

        let match_data = sample_match_json();
        let options = ExportMatchesToJsonOptions {
            output_folder_path: temp_dir.clone(),
            checksums: vec!["abc123".to_string()],
            minify: true,
        };

        let paths = export_matches_to_json(&[match_data], &options).expect("export");
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], temp_dir.join("mirage-match-1.json"));

        let written = fs::read_to_string(&paths[0]).expect("read written json");
        assert!(!written.contains('\n'));
        let parsed: MatchJson = serde_json::from_str(&written).expect("parse");
        assert_eq!(parsed.checksum, "abc123");
        assert_eq!(parsed.grenade_destroyed.len(), 1);

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
