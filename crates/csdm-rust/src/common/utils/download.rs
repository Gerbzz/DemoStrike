// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/download/build-download-from-valve-match.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/download/download-types.ts

use super::counter_strike::{Game, TeamNumber};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadSource {
    #[serde(rename = "valve")]
    Valve,
    #[serde(rename = "faceit")]
    Faceit,
    #[serde(rename = "5eplay")]
    FiveEPlay,
    #[serde(rename = "renown")]
    Renown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DownloadStatus {
    #[serde(rename = "not-downloaded")]
    NotDownloaded,
    #[serde(rename = "downloaded")]
    Downloaded,
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "corrupted")]
    Corrupted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ValveMatchResult {
    Tied = 0,
    /// The team as T at the end of the match won.
    TWon = 1,
    /// The team as CT at the end of the match won.
    CTWon = 2,
}

impl ValveMatchResult {
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(Self::Tied),
            1 => Some(Self::TWon),
            2 => Some(Self::CTWon),
            _ => None,
        }
    }
}

impl Serialize for ValveMatchResult {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u8(self.as_u8())
    }
}

impl<'de> Deserialize<'de> for ValveMatchResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = u8::deserialize(deserializer)?;
        Self::from_u8(v)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown ValveMatchResult: {v}")))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValvePlayerRound {
    pub number: u32,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveMatch {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_checksum: Option<String>,
    pub name: String,
    pub game: Game,
    pub map_name: String,
    pub date: String,
    pub duration_in_seconds: u64,
    #[serde(rename = "scoreTeamStartedCT")]
    pub score_team_started_ct: u32,
    pub score_team_started_t: u32,
    pub result: ValveMatchResult,
    #[serde(rename = "teamNameStartedCT")]
    pub team_name_started_ct: String,
    pub team_name_started_t: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub players: Vec<ValvePlayer>,
    pub demo_url: String,
    pub sharecode: String,
    pub download_status: DownloadStatus,
    pub protobuf_bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitPlayer {
    pub id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_id: String,
    pub team_name: String,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitTeam {
    pub id: String,
    pub name: String,
    pub score: u32,
    pub first_half_score: u32,
    pub second_half_score: u32,
    pub overtime_score: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u64,
    pub demo_url: String,
    pub map_name: String,
    pub game_mode: String,
    pub url: String,
    pub players: Vec<FaceitPlayer>,
    pub teams: Vec<FaceitTeam>,
    pub winner_id: String,
    pub winner_name: String,
    pub download_status: DownloadStatus,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayPlayer {
    pub id: String,
    pub domain_id: String,
    pub uid: i64,
    pub name: String,
    pub avatar_url: String,
    pub has_won: bool,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub kill_death_ratio: f64,
    pub kill_per_round: f64,
    pub kast: f64,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub average_damage_per_round: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayTeam {
    pub name: String,
    pub score: u32,
    pub first_half_score: u32,
    pub second_half_score: u32,
    pub player_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub players: Vec<FiveEPlayPlayer>,
    pub teams: Vec<FiveEPlayTeam>,
    pub download_status: DownloadStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownTeam {
    pub name: String,
    pub score: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownPlayer {
    pub steam_id: String,
    pub name: String,
    pub avatar_url: String,
    pub team_name: String,
    pub adr: f64,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub kill_death_ratio: f64,
    pub mvp_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub damage_dealt: u32,
    pub utility_damage: u32,
    pub elo_before: Option<f64>,
    pub elo_change: Option<f64>,
    pub leetify_rating: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownMatch {
    pub id: String,
    pub game: Game,
    pub date: String,
    pub duration_in_seconds: u64,
    pub demo_url: String,
    pub map_name: String,
    pub url: String,
    pub download_status: DownloadStatus,
    pub players: Vec<RenownPlayer>,
    pub team1: RenownTeam,
    pub team2: RenownTeam,
    pub winner_team_name: String,
    pub leetify_match_url: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/download/download-types.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoProgressPayload {
    pub match_id: String,
    pub progress: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadDemoSuccess {
    pub download: Download,
    pub demo_checksum: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValveDownload {
    pub source: DownloadSource,
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: ValveMatch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaceitDownload {
    pub source: DownloadSource,
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FaceitMatch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiveEPlayDownload {
    pub source: DownloadSource,
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: FiveEPlayMatch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenownDownload {
    pub source: DownloadSource,
    pub game: Game,
    pub match_id: String,
    pub file_name: String,
    pub demo_url: String,
    #[serde(rename = "match")]
    pub match_data: RenownMatch,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Download {
    Valve(ValveDownload),
    Faceit(FaceitDownload),
    FiveEPlay(FiveEPlayDownload),
    Renown(RenownDownload),
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/download/build-download-from-valve-match.ts
pub fn build_download_from_valve_match(valve_match: ValveMatch) -> ValveDownload {
    ValveDownload {
        source: DownloadSource::Valve,
        game: valve_match.game,
        match_id: valve_match.id.clone(),
        demo_url: valve_match.demo_url.clone(),
        file_name: valve_match.name.clone(),
        match_data: valve_match,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valve_download_from_match() {
        let valve_match = ValveMatch {
            id: "match-123".into(),
            demo_checksum: Some("abc123".into()),
            name: "match730_0036_de_mirage".into(),
            game: Game::CS2,
            map_name: "de_mirage".into(),
            date: "2025-01-01T12:00:00Z".into(),
            duration_in_seconds: 2400,
            score_team_started_ct: 13,
            score_team_started_t: 9,
            result: ValveMatchResult::CTWon,
            team_name_started_ct: "CT".into(),
            team_name_started_t: "T".into(),
            kill_count: 140,
            assist_count: 42,
            death_count: 140,
            players: vec![],
            demo_url: "http://replay.valve.net/730/match.dem.bz2".into(),
            sharecode: "CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx".into(),
            download_status: DownloadStatus::NotDownloaded,
            protobuf_bytes: vec![1, 2, 3],
        };

        let download = build_download_from_valve_match(valve_match.clone());
        assert_eq!(download.source, DownloadSource::Valve);
        assert_eq!(download.game, Game::CS2);
        assert_eq!(download.match_id, "match-123");
        assert_eq!(download.file_name, "match730_0036_de_mirage");
        assert_eq!(download.demo_url, "http://replay.valve.net/730/match.dem.bz2");
        assert_eq!(download.match_data, valve_match);
    }
}
