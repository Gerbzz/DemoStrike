use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::super::types::{DemoSource, DemoType, Game, GameMode, GameType, TeamNumber};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchRow {
    pub checksum: String,
    pub demo_path: String,
    pub game_type: GameType,
    pub game_mode: i32,
    pub game_mode_str: GameMode,
    pub is_ranked: bool,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub shot_count: i32,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub analyze_date: DateTime<Utc>,
    pub overtime_count: i32,
    pub max_rounds: i32,
    pub has_vac_live_ban: bool,
    pub map_geometry_checksum: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-table-row.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchTableRow {
    pub checksum: String,
    pub name: String,
    pub game: Game,
    pub source: DemoSource,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
    pub date: DateTime<Utc>,
    pub network_protocol: i32,
    pub build_number: i32,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i32,
    pub tickrate: i32,
    pub framerate: f64,
    pub duration: f64,
    pub map_name: String,
    pub share_code: Option<String>,
    pub demo_path: String,
    pub game_type: GameType,
    pub game_mode: i32,
    pub game_mode_str: GameMode,
    pub is_ranked: bool,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub shot_count: i32,
    pub winner_name: String,
    pub winner_side: TeamNumber,
    pub analyze_date: DateTime<Utc>,
    pub overtime_count: i32,
    pub max_rounds: i32,
    pub has_vac_live_ban: bool,
    pub banned_player_count: Option<i32>,
    pub comment: Option<String>,
    #[serde(rename = "teamAName")]
    pub team_a_name: String,
    #[serde(rename = "teamAScore")]
    pub team_a_score: i32,
    #[serde(rename = "teamBName")]
    pub team_b_name: String,
    #[serde(rename = "teamBScore")]
    pub team_b_score: i32,
    #[serde(rename = "fiveKillCount")]
    pub five_kill_count: i32,
    #[serde(rename = "fourKillCount")]
    pub four_kill_count: i32,
    #[serde(rename = "threeKillCount")]
    pub three_kill_count: i32,
    #[serde(rename = "hltvRating2")]
    pub hltv_rating_2: f64,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/matches/match-insertion.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertOptions {
    pub output_folder_path: String,
    pub demo_name: String,
}

pub fn get_output_folder_path() -> PathBuf {
    std::env::temp_dir().join("cs-demo-manager")
}

pub fn get_demo_name_from_path(demo_path: &str) -> String {
    Path::new(demo_path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn get_csv_file_path(output_folder_path: &str, demo_name: &str, csv_file_suffix: &str) -> PathBuf {
    Path::new(output_folder_path).join(format!("{demo_name}{csv_file_suffix}"))
}

/// Removes all `.csv` files directly inside `output_folder_path` (matching upstream `glob('*.csv')`).
pub fn delete_csv_files_in_output_folder(output_folder_path: &Path) -> std::io::Result<usize> {
    if !output_folder_path.exists() {
        return Ok(0);
    }
    let mut removed = 0;
    for entry in std::fs::read_dir(output_folder_path)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
        {
            std::fs::remove_file(&path)?;
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_insertion_path_helpers() {
        assert_eq!(get_demo_name_from_path("/demos/match_01.dem"), "match_01");
        let p = get_csv_file_path("/tmp/out", "match_01", "_kills.csv");
        assert!(p.ends_with("match_01_kills.csv"));
        assert!(get_output_folder_path().ends_with("cs-demo-manager"));
    }
}
