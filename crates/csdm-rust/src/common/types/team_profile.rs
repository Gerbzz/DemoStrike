// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/team-profile.ts
use serde::{Deserialize, Serialize};

use super::clutch::Clutch;
use super::last_match::LastMatch;
use super::map_stats::MapStats;
use super::match_table::MatchTable;
use super::team_bombs_stats::TeamBombsStats;
use super::team_economy_stats::TeamEconomyStats;
use super::team_match_side_stats::TeamMatchSideStats;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamProfile {
    pub name: String,
    pub assist_count: u32,
    pub average_damage_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_kills_per_round: f64,
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub death_count: u32,
    pub five_kill_count: u32,
    pub four_kill_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub hostage_rescued_count: u32,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub kill_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub kill_death_ratio: f64,
    pub lost_match_count: u32,
    pub match_count: u32,
    pub one_kill_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub three_kill_count: u32,
    pub tied_match_count: u32,
    pub two_kill_count: u32,
    pub won_match_count: u32,
    pub clutches: Vec<Clutch>,
    pub maps_stats: Vec<MapStats>,
    pub last_matches: Vec<LastMatch>,
    pub matches: Vec<MatchTable>,
    pub economy_stats: TeamEconomyStats,
    pub side_stats: TeamMatchSideStats,
    pub bombs_stats: TeamBombsStats,
}
