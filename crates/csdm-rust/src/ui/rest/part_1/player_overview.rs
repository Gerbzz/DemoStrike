//! Pure-Rust port of `ui/player/overview/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/matchmaking-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-clutches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-comment-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-last-matches.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-multi-kills-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-objectives-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-opening-duels-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-overview.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-utilities-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-weapon-inspections.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/player-win-rate-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/overview/vac-panel.tsx

use serde::{Deserialize, Serialize};

use super::types::{
    Clutch, CompetitiveRank, EconomyBan, LastMatch, PlayerOpeningDuelsStats, PlayerProfile,
    PremierRank,
};

/// `MatchmakingPanel` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchmakingPanelView {
    pub competitive_rank: CompetitiveRank,
    pub premier_rank: PremierRank,
    pub wins_count: u32,
    pub min_width: u32,
}

/// `PlayerWinRatePanel` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerWinRatePanelView {
    pub match_count: u32,
    pub won_match_count: u32,
    pub lost_match_count: u32,
    pub tied_match_count: u32,
}

/// `PlayerMultiKillsPanel` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerMultiKillsPanelView {
    pub one_kill_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
}

/// `PlayerObjectivesPanel` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerObjectivesPanelView {
    pub bomb_defused_count: u32,
    pub bomb_planted_count: u32,
    pub hostage_rescued_count: u32,
}

/// `PlayerOpeningDuelsStats` view model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerOpeningDuelsPanelView {
    pub win_rate_text: String,
    pub traded_text: String,
    pub best_weapon: String,
    pub display_best_weapon_dash: bool,
}

/// `PlayerUtilitiesPanel` view model.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerUtilitiesPanelView {
    pub average_blind_time: f64,
    pub average_blind_time_label: String,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

/// `PlayerWeaponInspections` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerWeaponInspectionsView {
    pub inspection_count: u32,
    pub death_while_inspecting_count: u32,
}

/// `PlayerCommentInput` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerCommentInputView {
    pub steam_id: String,
    pub current_comment: String,
    pub is_resizable: bool,
}

/// `VacPanel` view model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VacPanelView {
    pub vac_ban_count: u32,
    pub game_ban_count: u32,
    pub last_ban_date: Option<String>,
    pub is_banned: bool,
    pub economy_ban: EconomyBan,
    pub economy_ban_label: &'static str,
    pub is_community_banned: bool,
    pub has_private_profile: bool,
    pub profile_visibility_label: &'static str,
    pub min_width: u32,
}

/// Aggregated `PlayerOverview` view model covering all 12 files in `ui/player/overview/`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerOverviewView {
    pub matchmaking: MatchmakingPanelView,
    pub win_rate: PlayerWinRatePanelView,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub kast: f64,
    pub average_time_to_damage_ms: Option<f64>,
    pub average_time_to_kill_ms: Option<f64>,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub headshot_percentage: f64,
    pub headshot_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub collateral_kill_count: u32,
    pub wallbang_kill_count: u32,
    pub utilities: PlayerUtilitiesPanelView,
    pub opening_duels: PlayerOpeningDuelsPanelView,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub multi_kills: PlayerMultiKillsPanelView,
    pub weapon_inspections: PlayerWeaponInspectionsView,
    pub objectives: PlayerObjectivesPanelView,
    pub vac: VacPanelView,
    pub clutches: Vec<Clutch>,
    pub last_matches: Vec<LastMatch>,
    pub comment_input: PlayerCommentInputView,
}

pub fn build_matchmaking_panel(player: &PlayerProfile) -> MatchmakingPanelView {
    MatchmakingPanelView {
        competitive_rank: player.competitive_rank,
        premier_rank: player.premier_rank,
        wins_count: player.wins_count,
        min_width: 200,
    }
}

pub fn build_win_rate_panel(player: &PlayerProfile) -> PlayerWinRatePanelView {
    PlayerWinRatePanelView {
        match_count: player.match_count,
        won_match_count: player.won_match_count,
        lost_match_count: player.lost_match_count,
        tied_match_count: player.tied_match_count,
    }
}

pub fn build_multi_kills_panel(player: &PlayerProfile) -> PlayerMultiKillsPanelView {
    PlayerMultiKillsPanelView {
        one_kill_count: player.one_kill_count,
        two_kill_count: player.two_kill_count,
        three_kill_count: player.three_kill_count,
        four_kill_count: player.four_kill_count,
        five_kill_count: player.five_kill_count,
    }
}

pub fn build_objectives_panel(player: &PlayerProfile) -> PlayerObjectivesPanelView {
    PlayerObjectivesPanelView {
        bomb_defused_count: player.bomb_defused_count,
        bomb_planted_count: player.bomb_planted_count,
        hostage_rescued_count: player.hostage_rescued_count,
    }
}

pub fn build_opening_duels_panel(stats: &PlayerOpeningDuelsStats) -> PlayerOpeningDuelsPanelView {
    let is_unknown = stats.best_weapon.is_empty() || stats.best_weapon == "unknown";
    PlayerOpeningDuelsPanelView {
        win_rate_text: format!("{}%", stats.success_percentage),
        traded_text: format!("{}%", stats.trade_percentage),
        best_weapon: stats.best_weapon.clone(),
        display_best_weapon_dash: is_unknown,
    }
}

pub fn build_utilities_panel(
    average_blind_time: f64,
    average_enemies_flashed: f64,
    average_he_grenade_damage: f64,
    average_smokes_thrown_per_match: f64,
) -> PlayerUtilitiesPanelView {
    PlayerUtilitiesPanelView {
        average_blind_time,
        average_blind_time_label: format!("{average_blind_time}s"),
        average_enemies_flashed,
        average_he_grenade_damage,
        average_smokes_thrown_per_match,
    }
}

pub fn build_weapon_inspections_panel(player: &PlayerProfile) -> PlayerWeaponInspectionsView {
    PlayerWeaponInspectionsView {
        inspection_count: player.inspect_weapon_count,
        death_while_inspecting_count: player.death_while_inspecting_weapon_count,
    }
}

pub fn build_comment_input(player: &PlayerProfile) -> PlayerCommentInputView {
    PlayerCommentInputView {
        steam_id: player.steam_id.clone(),
        current_comment: player.comment.clone(),
        is_resizable: true,
    }
}

pub fn build_vac_panel(player: &PlayerProfile) -> VacPanelView {
    VacPanelView {
        vac_ban_count: player.vac_ban_count,
        game_ban_count: player.game_ban_count,
        last_ban_date: player.last_ban_date.clone(),
        is_banned: player.last_ban_date.is_some(),
        economy_ban: player.economy_ban,
        economy_ban_label: player.economy_ban.label(),
        is_community_banned: player.is_community_banned,
        has_private_profile: player.has_private_profile,
        profile_visibility_label: if player.has_private_profile {
            "Private"
        } else {
            "Public"
        },
        min_width: 220,
    }
}

pub fn build_player_overview(player: &PlayerProfile) -> PlayerOverviewView {
    PlayerOverviewView {
        matchmaking: build_matchmaking_panel(player),
        win_rate: build_win_rate_panel(player),
        hltv_rating: player.hltv_rating,
        hltv_rating_2: player.hltv_rating_2,
        kast: player.kast,
        average_time_to_damage_ms: player.average_time_to_damage,
        average_time_to_kill_ms: player.average_time_to_kill,
        kill_death_ratio: player.kill_death_ratio,
        average_damage_per_round: player.average_damage_per_round,
        average_kills_per_round: player.average_kills_per_round,
        average_deaths_per_round: player.average_deaths_per_round,
        headshot_percentage: player.headshot_percentage,
        headshot_count: player.headshot_count,
        kill_count: player.kill_count,
        assist_count: player.assist_count,
        death_count: player.death_count,
        collateral_kill_count: player.collateral_kill_count,
        wallbang_kill_count: player.wallbang_kill_count,
        utilities: build_utilities_panel(
            player.average_blind_time,
            player.average_enemies_flashed,
            player.average_he_grenade_damage,
            player.average_smokes_thrown_per_match,
        ),
        opening_duels: build_opening_duels_panel(&player.opening_duels_stats),
        round_count: player.round_count,
        round_count_as_ct: player.round_count_as_ct,
        round_count_as_t: player.round_count_as_t,
        multi_kills: build_multi_kills_panel(player),
        weapon_inspections: build_weapon_inspections_panel(player),
        objectives: build_objectives_panel(player),
        vac: build_vac_panel(player),
        clutches: player.clutches.clone(),
        last_matches: player.last_matches.clone(),
        comment_input: build_comment_input(player),
    }
}
