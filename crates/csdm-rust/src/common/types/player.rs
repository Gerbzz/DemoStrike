// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/player.ts
use serde::{Deserialize, Serialize};

use super::counter_strike::{CompetitiveRank, PremierRank};
use super::external_types::{EconomyBan, PlayerOpeningDuelsStats, PlayerUtilityStats};

/// Aggregated player statistics combining core stats with `PlayerUtilityStats` (deduplicated
/// on `steamId` for lossless JSON serialization).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub match_count: u32,
    pub premier_rank: PremierRank,
    pub competitive_rank: CompetitiveRank,
    pub comment: String,
    pub lost_match_count: u32,
    pub tied_match_count: u32,
    pub won_match_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub kill_count: u32,
    pub death_count: u32,
    pub assist_count: u32,
    pub damage_health: i32,
    pub damage_armor: i32,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub mvp_count: u32,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub bomb_planted_count: u32,
    pub bomb_defused_count: u32,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub utility_damage: i32,
    pub trade_kill_count: u32,
    pub trade_death_count: u32,
    pub first_trade_kill_count: u32,
    pub first_trade_death_count: u32,
    pub one_kill_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub hostage_rescued_count: u32,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub wins_count: u32,
    pub last_ban_date: Option<String>,
    pub vac_ban_count: u32,
    pub game_ban_count: u32,
    pub is_community_banned: bool,
    pub economy_ban: EconomyBan,
    pub has_private_profile: bool,
    pub inspect_weapon_count: u32,
    /// Milliseconds, `None` when not available.
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub death_while_inspecting_weapon_count: u32,
    pub opening_duels_stats: PlayerOpeningDuelsStats,
    // Merged from `PlayerUtilityStats`
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

impl Player {
    pub fn utility_stats(&self) -> PlayerUtilityStats {
        PlayerUtilityStats {
            steam_id: self.steam_id.clone(),
            average_blind_time: self.average_blind_time,
            average_enemies_flashed: self.average_enemies_flashed,
            average_he_grenade_damage: self.average_he_grenade_damage,
            average_smokes_thrown_per_match: self.average_smokes_thrown_per_match,
        }
    }
}
