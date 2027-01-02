// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/valve-match.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{int_enum, Game, TeamNumber};
use super::download_status::DownloadStatus;

int_enum! {
    pub enum ValveMatchResult {
        Tied = 0,
        /// The team as T at the end of the match won.
        TWon = 1,
        /// The team as CT at the end of the match won.
        CTWon = 2,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: i32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub headshot_count: u32,
    pub mvp_count: u32,
    pub has_won: bool,
    pub team_number: TeamNumber,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayer {
    pub start_match_team_number: TeamNumber,
    pub steam_id: String,
    pub name: String,
    pub avatar: String,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub score: i32,
    pub mvp: u32,
    pub headshot_count: u32,
    pub rounds: Vec<ValvePlayerRound>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    /// It's the demo/match checksum used as unique identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: f64,
    #[serde(rename = "scoreTeamStartedCT")]
    pub score_team_started_ct: i32,
    #[serde(rename = "scoreTeamStartedT")]
    pub score_team_started_t: i32,
    pub result: ValveMatchResult,
    #[serde(rename = "teamNameStartedCT")]
    pub team_name_started_ct: String,
    #[serde(rename = "teamNameStartedT")]
    pub team_name_started_t: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    /// Original protobuf message bytes.
    pub protobuf_bytes: Vec<u8>,
}
