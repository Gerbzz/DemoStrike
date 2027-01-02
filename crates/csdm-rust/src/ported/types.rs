// Ported from: rust-candidate/ported/csdm-types.ts
// Ported from: rust-candidate/ported/match-data.ts
// Ported from: rust-candidate/ported/components/get-team-score-class-name.ts
// Ported from: rust-candidate/ported/components/TeamScore.tsx

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const LIBRARY_PATH_KEY: &str = "csdm-port-selected-library";

// ---------------------------------------------------------------------------
// `components/get-team-score-class-name.ts` & `components/TeamScore.tsx`
// ---------------------------------------------------------------------------

pub fn get_team_score_class_name(score: i32, opposite_score: i32) -> &'static str {
    if score == opposite_score {
        "text-blue-400"
    } else if score > opposite_score {
        "text-green-400"
    } else {
        "text-red-400"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScoreRelation {
    Tied,
    Leading,
    Trailing,
}

impl ScoreRelation {
    pub fn from_scores(team_score: i32, opposite_score: i32) -> Self {
        if team_score == opposite_score {
            Self::Tied
        } else if team_score > opposite_score {
            Self::Leading
        } else {
            Self::Trailing
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tied => "tied",
            Self::Leading => "leading",
            Self::Trailing => "trailing",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamScoreViewModel {
    pub team_name: String,
    pub team_score: i32,
    pub score_opposite_team: i32,
    pub relation: ScoreRelation,
}

impl TeamScoreViewModel {
    pub fn new(team_name: impl Into<String>, team_score: i32, score_opposite_team: i32) -> Self {
        Self {
            team_name: team_name.into(),
            team_score,
            score_opposite_team,
            relation: ScoreRelation::from_scores(team_score, score_opposite_team),
        }
    }

    pub fn score_class_name(&self) -> &'static str {
        get_team_score_class_name(self.team_score, self.score_opposite_team)
    }

    pub fn aria_label(&self) -> String {
        format!(
            "{}: {}, {}",
            self.team_name,
            self.team_score,
            self.relation.as_str()
        )
    }
}

// ---------------------------------------------------------------------------
// `match-data.ts`
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSummary {
    pub id: i64,
    pub file_name: String,
    pub demo_file_path: Option<String>,
    pub map_name: String,
    pub score_ct: i32,
    pub score_t: i32,
    pub imported_at: String,
    pub parser_capability: String,
    pub source_sha256: Option<String>,
    pub tick_rate: Option<f64>,
    pub duration_ticks: Option<i64>,
    pub player_count: usize,
    pub round_count: usize,
    pub utility_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySnapshot {
    pub path: String,
    pub matches: Vec<MatchSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundDeath {
    pub source_index: i64,
    pub event_order: Option<i64>,
    pub tick: i64,
    pub weapon: Option<String>,
    pub attacker_steamid: Option<String>,
    pub attacker_side: Option<String>,
    pub victim_steamid: String,
    pub victim_side: Option<String>,
    pub assister_steamid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundHurt {
    pub source_index: i64,
    pub event_order: Option<i64>,
    pub tick: i64,
    pub weapon: Option<String>,
    pub attacker_steamid: Option<String>,
    pub attacker_side: Option<String>,
    pub victim_steamid: String,
    pub victim_side: Option<String>,
    pub raw_damage: i32,
    pub effective_damage: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundCombatSummary {
    pub ct_players: usize,
    pub t_players: usize,
    pub unassigned_players: usize,
    pub enemy_kills: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedRound {
    pub round_number: i32,
    pub winner: Option<String>,
    pub start_tick: Option<i64>,
    pub freeze_end_tick: Option<i64>,
    pub end_tick: Option<i64>,
    pub end_reason: Option<String>,
    pub team_a_side: Option<String>,
    pub team_b_side: Option<String>,
    pub ct_equip_value: Option<i32>,
    pub t_equip_value: Option<i32>,
    pub combat: Option<RoundCombatSummary>,
    pub deaths: Option<Vec<RoundDeath>>,
    pub hurts: Option<Vec<RoundHurt>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedDuelEvent {
    pub round_number: i32,
    pub death: RoundDeath,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedDuelPair {
    pub attacker_steamid: String,
    pub victim_steamid: String,
    pub events: Vec<ObservedDuelEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundCombat {
    pub round_number: i32,
    pub side: Option<String>,
    pub stable_team: Option<String>,
    pub enemy_kills: Option<i32>,
    pub deaths: i32,
    pub enemy_assists: Option<i32>,
    pub enemy_health_damage: Option<i32>,
    pub effective_enemy_health_damage: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerCombatStats {
    pub stable_team: Option<String>,
    pub enemy_kills: Option<i32>,
    pub deaths: i32,
    pub enemy_assists: Option<i32>,
    pub enemy_health_damage: Option<i32>,
    pub effective_enemy_health_damage: Option<i32>,
    pub rounds: Vec<PlayerRoundCombat>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailPlayer {
    pub steamid: String,
    pub name: String,
    pub combat: Option<PlayerCombatStats>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetailUtilityEvent {
    pub id: i64,
    pub round_number: i32,
    pub utility_type: String,
    pub thrower_name: String,
    pub thrower_team: String,
    pub throw_tick: i64,
    pub enemies_blinded: Option<i32>,
    pub damage_enemy: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchDetail {
    pub observed_duels: Option<Vec<ObservedDuelPair>>,
    pub summary: MatchSummary,
    pub full_combat_coverage: bool,
    pub rounds: Vec<RecordedRound>,
    pub players: Vec<MatchDetailPlayer>,
    pub utility_events: Vec<MatchDetailUtilityEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ObservedBombSelection {
    pub plant_index: Option<usize>,
    pub explosion_index: Option<usize>,
    pub defusal_index: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerUtilityEvent {
    pub id: i64,
    pub utility_type: String,
    pub throw_tick: i64,
    pub detonate_tick: Option<i64>,
    pub detonate_x: Option<f64>,
    pub detonate_y: Option<f64>,
    pub detonate_z: Option<f64>,
    pub projectile_entity_id: Option<i64>,
    pub observed_trajectory_index: Option<i64>,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_side: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerBombEvent {
    pub source_index: i64,
    pub kind: String,
    pub tick: i64,
    pub actor_steamid: Option<String>,
    pub actor_name: Option<String>,
    pub site_id: Option<i32>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub z: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerRoundMeta {
    pub observed_bomb_selection: Option<ObservedBombSelection>,
    pub round_number: i32,
    pub start_tick: Option<i64>,
    pub end_tick: Option<i64>,
    pub tick_rate: Option<f64>,
    pub map_name: String,
    pub positions_available: bool,
    pub player_sample_count: usize,
    pub grenade_sample_count: usize,
    pub utility_events: Vec<ViewerUtilityEvent>,
    pub bomb_events: Vec<ViewerBombEvent>,
    pub bomb_events_available: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerPlayerFrame {
    pub tick: i64,
    pub steamid: String,
    pub name: String,
    pub side: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub is_alive: Option<bool>,
    pub health: Option<i32>,
    pub yaw: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerGrenadeFrame {
    pub tick: i64,
    pub trajectory_index: i64,
    pub entity_id: i64,
    pub grenade_type: Option<String>,
    pub thrower_steamid: Option<String>,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViewerFrameChunk {
    pub start_tick: i64,
    pub end_tick: i64,
    pub players: Vec<ViewerPlayerFrame>,
    pub grenades: Vec<ViewerGrenadeFrame>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinderThrow {
    pub id: i64,
    pub round_number: i32,
    pub utility_type: String,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_side: String,
    pub throw_tick: i64,
    pub throw_position: [f64; 3],
    pub detonate_tick: Option<i64>,
    pub detonate_position: Option<[f64; 3]>,
    pub trajectory: Vec<[f64; 4]>,
}

pub fn match_route_key(id: i64) -> String {
    format!("local-{id}")
}

pub fn match_id_from_route(key: Option<&str>) -> Option<i64> {
    let raw = key?;
    let suffix = raw.strip_prefix("local-")?;
    if suffix.is_empty()
        || suffix.starts_with('0')
        || !suffix.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    suffix.parse::<i64>().ok().filter(|&id| id > 0)
}

pub fn duration_seconds(summary: &MatchSummary) -> Option<i64> {
    let rate = summary.tick_rate?;
    let ticks = summary.duration_ticks?;
    if rate.is_finite() && rate > 0.0 && ticks >= 0 {
        Some(((ticks as f64) / rate).round() as i64)
    } else {
        None
    }
}

pub fn format_duration(seconds: Option<i64>) -> String {
    match seconds {
        Some(secs) if secs >= 0 => format!("{}m {}s", secs / 60, secs % 60),
        _ => "—".to_string(),
    }
}

// ---------------------------------------------------------------------------
// `csdm-types.ts`
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeamEconomyStats {
    pub match_checksum: String,
    pub team_name: String,
    pub pistol_count: i32,
    pub pistol_won_count: i32,
    pub pistol_lost_count: i32,
    pub eco_count: i32,
    pub eco_won_count: i32,
    pub eco_lost_count: i32,
    pub semi_count: i32,
    pub semi_won_count: i32,
    pub semi_lost_count: i32,
    pub force_buy_count: i32,
    pub force_buy_won_count: i32,
    pub force_buy_lost_count: i32,
    pub full_count: i32,
    pub full_won_count: i32,
    pub full_lost_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeam {
    pub id: String,
    pub match_checksum: String,
    pub name: String,
    pub letter: String,
    pub score: i32,
    pub score_first_half: i32,
    pub score_second_half: i32,
    pub current_side: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchPlayer {
    pub id: String,
    pub match_checksum: String,
    pub steam_id: String,
    pub index: usize,
    pub team_name: String,
    pub name: String,
    pub kill_count: i32,
    pub death_count: i32,
    pub assist_count: i32,
    pub kill_death_ratio: f64,
    pub headshot_count: i32,
    pub headshot_percentage: f64,
    pub damage_health: i32,
    pub damage_armor: i32,
    pub first_kill_count: i32,
    pub first_death_count: i32,
    pub mvp_count: i32,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub utility_damage_per_round: f64,
    pub rank_type: i32,
    pub rank: i32,
    pub old_rank: i32,
    pub wins_count: i32,
    pub bomb_planted_count: i32,
    pub bomb_defused_count: i32,
    pub hostage_rescued_count: i32,
    pub score: i32,
    pub kast: f64,
    pub utility_damage: i32,
    pub trade_kill_count: i32,
    pub trade_death_count: i32,
    pub first_trade_kill_count: i32,
    pub first_trade_death_count: i32,
    pub one_kill_count: i32,
    pub two_kill_count: i32,
    pub three_kill_count: i32,
    pub four_kill_count: i32,
    pub five_kill_count: i32,
    pub hltv_rating: f64,
    pub hltv_rating_2: f64,
    pub crosshair_share_code: Option<String>,
    pub color: i32,
    pub inspect_weapon_count: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmRound {
    pub id: String,
    pub match_checksum: String,
    pub number: i32,
    pub start_tick: i64,
    pub start_frame: i64,
    pub freeze_time_end_tick: i64,
    pub freeze_time_end_frame: i64,
    pub end_tick: i64,
    pub end_frame: i64,
    pub end_officially_tick: i64,
    pub end_officially_frame: i64,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub team_a_side: i32,
    pub team_b_side: i32,
    pub team_a_start_money: i32,
    pub team_b_start_money: i32,
    pub team_a_money_spent: i32,
    pub team_b_money_spent: i32,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
    pub team_a_economy_type: String,
    pub team_b_economy_type: String,
    pub duration: f64,
    pub end_reason: i32,
    pub winner_team_name: String,
    pub winner_side: i32,
    pub overtime_number: i32,
    pub tags_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmKill {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i32,
    pub weapon_type: String,
    pub weapon_name: String,
    pub killer_name: String,
    pub killer_side: i32,
    pub killer_team_name: String,
    pub victim_name: String,
    pub victim_side: i32,
    pub victim_team_name: String,
    pub assister_name: String,
    pub assister_side: i32,
    pub assister_team_name: String,
    pub killer_steam_id: String,
    pub victim_steam_id: String,
    pub assister_steam_id: String,
    pub is_headshot: bool,
    pub penetrated_objects: i32,
    pub is_assisted_flash: bool,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub is_victim_airborne: bool,
    pub is_victim_blinded: bool,
    pub is_victim_inspecting_weapon: bool,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmDamage {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i64,
    pub frame: i64,
    pub health_damage: i32,
    pub armor_damage: i32,
    pub victim_new_health: i32,
    pub victim_new_armor: i32,
    pub victim_health: i32,
    pub victim_armor: i32,
    pub is_attacker_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub attacker_side: i32,
    pub attacker_steam_id: String,
    pub attacker_team_name: String,
    pub victim_side: i32,
    pub victim_steam_id: String,
    pub victim_team_name: String,
    pub weapon_name: String,
    pub weapon_type: String,
    pub hitgroup: i32,
    pub weapon_unique_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmShot {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i32,
    pub weapon_name: String,
    pub weapon_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: i32,
    pub is_player_controlling_bot: bool,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub recoil_index: f64,
    pub aim_punch_angle_x: f64,
    pub aim_punch_angle_y: f64,
    pub view_punch_angle_x: f64,
    pub view_punch_angle_y: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerEconomy {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: i32,
    pub start_money: i32,
    pub money_spent: i32,
    pub equipment_value: i32,
    #[serde(rename = "type")]
    pub economy_type: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeBuySummary {
    pub round_number: i32,
    pub player_name: String,
    pub steam_id: String,
    pub utility_type: String,
    pub bought_count: i32,
    pub thrown_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmChatMessage {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i64,
    pub frame: i64,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_steam_id: String,
    pub sender_name: String,
    pub sender_side: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatch {
    pub checksum: String,
    pub game: String,
    pub demo_file_path: String,
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub match_type: String,
    pub map_name: String,
    pub tick_count: i64,
    pub date: String,
    pub duration: f64,
    pub tickrate: f64,
    pub framerate: f64,
    pub server_name: String,
    pub client_name: String,
    pub analyze_date: String,
    pub game_mode_str: String,
    pub is_ranked: bool,
    pub kill_count: usize,
    pub death_count: usize,
    pub assist_count: usize,
    pub shot_count: usize,
    pub comment: String,
    pub share_code: String,
    pub tag_ids: Vec<String>,
    pub team_a: CsdmTeam,
    pub team_b: CsdmTeam,
    pub teams_economy_stats: Vec<CsdmTeamEconomyStats>,
    pub players: Vec<CsdmMatchPlayer>,
    pub rounds: Vec<CsdmRound>,
    pub kills: Vec<CsdmKill>,
    pub clutches: Vec<Value>,
    pub bombs_planted: Vec<Value>,
    pub bombs_defused: Vec<Value>,
    pub bombs_exploded: Vec<Value>,
    pub bombs_plant_start: Vec<Value>,
    pub bombs_defuse_start: Vec<Value>,
    pub players_flashed: Vec<Value>,
    pub shots: Vec<CsdmShot>,
    pub damages: Vec<CsdmDamage>,
    pub blinds: Vec<Value>,
    pub players_economies: Vec<CsdmPlayerEconomy>,
    pub chat_messages: Vec<CsdmChatMessage>,
    pub hostages_pick_up_start: Vec<Value>,
    pub hostages_picked_up: Vec<Value>,
    pub hostages_rescued: Vec<Value>,
    pub weapon_inspections: Vec<Value>,
    pub chicken_deaths: Vec<Value>,
    pub grenade_buys: Vec<CsdmGrenadeBuySummary>,
    pub shots_recorded: bool,
    pub economy_recorded: bool,
    pub positions_recorded: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedSourceMatch {
    pub library_path: String,
    pub match_id: i64,
    pub canonical_checksum: String,
    pub writable: bool,
    pub detail: MatchDetail,
    pub csdm_match: CsdmMatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityTagRecord {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityCollectionRecord {
    pub id: i64,
    pub name: String,
    pub created_at: String,
    pub event_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityNearbyPlayer {
    pub steamid: String,
    pub name: String,
    pub team: String,
    pub distance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityEventSummaryRecord {
    pub id: i64,
    pub match_id: i64,
    pub map_name: String,
    pub round_number: i32,
    pub utility_type: String,
    pub thrower_steamid: String,
    pub thrower_name: String,
    pub thrower_team: String,
    pub throw_tick: i64,
    pub throw_time: f64,
    pub blind_enemy_duration: Option<f64>,
    pub damage_enemy: Option<i32>,
    pub kills: Option<i32>,
    pub effect_attribution_status: String,
    pub favorite: bool,
    pub round_winner: Option<String>,
    pub has_trajectory: bool,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsThrowBackUtilityDetail {
    #[serde(flatten)]
    pub summary: UtilityEventSummaryRecord,
    pub detonate_tick: Option<i64>,
    pub trajectory: Vec<[f64; 4]>,
    pub bounces: Vec<[f64; 4]>,
    pub blind_team_duration: Option<f64>,
    pub enemies_blinded: Option<i32>,
    pub teammates_blinded: Option<i32>,
    pub damage_team: Option<i32>,
    pub flash_assists: Option<i32>,
    pub nearby_players: Vec<UtilityNearbyPlayer>,
    pub round_end_reason: Option<String>,
    pub ct_equip_value: Option<i32>,
    pub t_equip_value: Option<i32>,
    pub tick_rate: f64,
    pub demo_path: String,
    pub observer_slot: Option<i32>,
    pub stable_event_key: Option<String>,
    pub throw_pitch: Option<f64>,
    pub throw_yaw: Option<f64>,
    pub throw_vel_x: Option<f64>,
    pub throw_vel_y: Option<f64>,
    pub throw_vel_z: Option<f64>,
    pub throw_is_ducking: Option<bool>,
    pub throw_is_airborne: Option<bool>,
    pub throw_callout_id: Option<String>,
    pub landing_callout_id: Option<String>,
    pub enemies_flashed_facing: Option<i32>,
    pub throw_callout_name: Option<String>,
    pub landing_callout_name: Option<String>,
    pub collection_ids: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedCaptureJobReceipt {
    pub job_id: i64,
    pub event_ids: Vec<i64>,
    pub requested_event_ids: Vec<i64>,
    pub status: String,
    pub output_dir: String,
    pub writable_library: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderJobRecord {
    pub id: i64,
    pub status: String,
    pub progress: f64,
    pub event_ids: Vec<i64>,
    pub output_dir: String,
    pub error: Option<String>,
    pub created_at: String,
}
