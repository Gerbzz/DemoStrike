//! Typed Rust Tauri backend handlers for the CS Demo Manager React shell,
//! backed by DemoStrike's unified WAL `demostrike.sqlite` schema (v1..v14).
//! Unported online/mutating protocol requests fail explicitly with a
//! structured "Not available yet" error while preserving existing contracts.

use demostrike::capture_queue::{BatchEnqueueOptions, CaptureQueueStore};
use demostrike::db::queries;
use demostrike::domain::{
    Collection, EventFilter, RenderSettings, Tag as UtilityTag, UtilityEventDetail,
    UtilityEventSummary,
};
use demostrike::replay2d::maps::{MapCalibration, RADAR_SIZE, all_calibrated_maps};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

// ---------------------------------------------------------------------------
// CSDM protocol constants & enum mappings
// ---------------------------------------------------------------------------

const TEAM_UNASSIGNED: i64 = 0;
const TEAM_T: i64 = 2;
const TEAM_CT: i64 = 3;

fn side_to_team_number(side: Option<&str>) -> i64 {
    match side {
        Some("CT") => TEAM_CT,
        Some("T" | "TERRORIST") => TEAM_T,
        _ => TEAM_UNASSIGNED,
    }
}

fn round_end_reason_code(reason: Option<&str>) -> i64 {
    match reason {
        Some("bomb_exploded" | "target_bombed") => 1,
        Some("bomb_defused") => 7,
        Some("t_killed" | "t_win_elimination" | "terrorists_win") => 8,
        Some("ct_killed" | "ct_win_elimination" | "cts_win") => 9,
        Some("time_ran_out" | "target_saved" | "ct_win_time") => 12,
        Some("t_surrender" | "terrorists_surrender") => 17,
        Some("ct_surrender" | "cts_surrender") => 18,
        _ => 0,
    }
}

fn classify_economy_type(
    explicit: Option<&str>,
    round_number: i64,
    equip_value: Option<i64>,
) -> &'static str {
    if let Some(raw) = explicit {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pistol" => return "pistol",
            "eco" => return "eco",
            "semi" | "semi-buy" | "semi_buy" => return "semi",
            "force" | "force-buy" | "force_buy" | "forcebuy" => return "force-buy",
            "full" | "full-buy" | "full_buy" => return "full",
            _ => {}
        }
    }
    if round_number == 1 || round_number == 13 {
        return "pistol";
    }
    match equip_value {
        None => "eco",
        Some(v) if v < 5_000 => "eco",
        Some(v) if v < 10_000 => "semi",
        Some(v) if v < 20_000 => "force-buy",
        Some(_) => "full",
    }
}

fn utility_type_to_csdm_grenade(utility_type: &str) -> &'static str {
    match utility_type.trim().to_ascii_lowercase().as_str() {
        "smoke" | "smokegrenade" | "smoke grenade" => "Smoke Grenade",
        "flash" | "flashbang" => "Flashbang",
        "he" | "hegrenade" | "he grenade" => "HE Grenade",
        "molotov" => "Molotov",
        "incendiary" | "incgrenade" | "incendiary grenade" => "Incendiary Grenade",
        "decoy" | "decoy grenade" => "Decoy Grenade",
        _ => "Smoke Grenade",
    }
}

fn projectile_class_to_csdm_grenade(raw: Option<&str>, fallback: Option<&str>) -> &'static str {
    if let Some(kind) = raw {
        let lower = kind.to_ascii_lowercase();
        if lower.contains("smoke") {
            return "Smoke Grenade";
        }
        if lower.contains("flash") {
            return "Flashbang";
        }
        if lower.contains("hegrenade") || lower == "he" {
            return "HE Grenade";
        }
        if lower.contains("inc") {
            return "Incendiary Grenade";
        }
        if lower.contains("molotov") || lower.contains("inferno") {
            if let Some(fb) = fallback {
                return utility_type_to_csdm_grenade(fb);
            }
            return "Molotov";
        }
        if lower.contains("decoy") {
            return "Decoy Grenade";
        }
    }
    fallback
        .map(utility_type_to_csdm_grenade)
        .unwrap_or("Smoke Grenade")
}

/// Normalizes Source 2 internal weapon identifiers (and CSDM labels) to
/// `(WeaponName, WeaponType)` matching `@akiver/cs-demo-analyzer`.
pub fn normalize_csdm_weapon(raw: Option<&str>) -> (&'static str, &'static str) {
    let Some(w) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return ("Unknown", "unknown");
    };
    let normalized = w.strip_prefix("weapon_").unwrap_or(w).to_ascii_lowercase();
    match normalized.as_str() {
        "ak47" | "ak-47" => ("AK-47", "rifle"),
        "aug" => ("AUG", "rifle"),
        "awp" => ("AWP", "sniper"),
        "bizon" | "pp-bizon" => ("PP-Bizon", "smg"),
        "c4" | "bomb" | "planted_c4" => ("C4", "equipment"),
        "cz75a" | "cz75" | "cz75-auto" => ("CZ75-Auto", "pistol"),
        "deagle" | "desert eagle" => ("Desert Eagle", "pistol"),
        "decoy" | "decoy grenade" => ("Decoy Grenade", "grenade"),
        "defuser" | "defuse kit" => ("Defuse Kit", "equipment"),
        "elite" | "dual berettas" => ("Dual Berettas", "pistol"),
        "famas" => ("FAMAS", "rifle"),
        "fiveseven" | "five-seven" => ("Five-SeveN", "pistol"),
        "flashbang" | "flash" => ("Flashbang", "grenade"),
        "g3sg1" => ("G3SG1", "sniper"),
        "galilar" | "galil ar" | "galil" => ("Galil AR", "rifle"),
        "glock" | "glock-18" => ("Glock-18", "pistol"),
        "hegrenade" | "he" | "he grenade" => ("HE Grenade", "grenade"),
        "hkp2000" | "p2000" => ("P2000", "pistol"),
        "incgrenade" | "incendiary" | "incendiary grenade" => ("Incendiary Grenade", "grenade"),
        "inferno" | "molotov" => ("Molotov", "grenade"),
        "kevlar" => ("Kevlar", "equipment"),
        "assaultsuit" | "helmet" => ("Helmet", "equipment"),
        "m249" => ("M249", "machine_gun"),
        "m4a1_silencer" | "m4a1-s" => ("M4A1-S", "rifle"),
        "m4a1" | "m4a4" => ("M4A4", "rifle"),
        "mac10" | "mac-10" => ("MAC-10", "smg"),
        "mag7" | "mag-7" => ("MAG-7", "shotgun"),
        "mp5sd" | "mp5-sd" => ("MP5-SD", "smg"),
        "mp7" => ("MP7", "smg"),
        "mp9" => ("MP9", "smg"),
        "negev" => ("Negev", "machine_gun"),
        "nova" => ("Nova", "shotgun"),
        "p250" => ("P250", "pistol"),
        "p90" => ("P90", "smg"),
        "revolver" | "r8 revolver" => ("R8 Revolver", "pistol"),
        "sawedoff" | "sawed-off" => ("Sawed-Off", "shotgun"),
        "scar20" | "scar-20" => ("SCAR-20", "sniper"),
        "sg556" | "sg 553" | "sg553" => ("SG 553", "rifle"),
        "smokegrenade" | "smoke" | "smoke grenade" => ("Smoke Grenade", "grenade"),
        "ssg08" | "ssg 08" | "scout" => ("SSG 08", "sniper"),
        "taser" | "zeus x27" | "zeus" => ("Zeus x27", "equipment"),
        "tec9" | "tec-9" => ("Tec-9", "pistol"),
        "ump45" | "ump-45" => ("UMP-45", "smg"),
        "usp_silencer" | "usp-s" | "usp" => ("USP-S", "pistol"),
        "world" | "worldent" => ("World", "world"),
        "xm1014" => ("XM1014", "shotgun"),
        s if s.contains("knife") || s.contains("bayonet") || s.contains("karambit") => {
            ("Knife", "melee")
        }
        _ => ("Unknown", "unknown"),
    }
}

fn round1(v: f64) -> f64 {
    if !v.is_finite() {
        0.0
    } else {
        (v * 10.0).round() / 10.0
    }
}

fn round2(v: f64) -> f64 {
    if !v.is_finite() {
        0.0
    } else {
        (v * 100.0).round() / 100.0
    }
}

// ---------------------------------------------------------------------------
// Typed CSDM Request & Response Payloads
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMap {
    pub id: String,
    pub name: String,
    pub game: String,
    pub pos_x: f64,
    pub pos_y: f64,
    pub threshold_z: f64,
    pub scale: f64,
    pub radar_size: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radar_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lower_radar_file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail_file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeApplicationResponse {
    pub match_checksums: Vec<String>,
    pub maps: Vec<CsdmMap>,
    pub cameras: Vec<Value>,
    pub tags: Vec<CsdmTag>,
    pub settings: Value,
    pub faceit_accounts: Vec<Value>,
    pub five_e_play_accounts: Vec<Value>,
    pub renown_accounts: Vec<Value>,
    pub ignored_steam_accounts: Vec<Value>,
    pub analyses: Vec<Value>,
    pub downloads: Vec<Value>,
    pub videos: Vec<Value>,
    pub is_video_queue_paused: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FetchMatchesTablePayload {
    pub demo_sources: Vec<String>,
    pub games: Vec<String>,
    pub game_modes: Vec<String>,
    pub demo_types: Vec<String>,
    pub ranking: Option<String>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<i64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub steam_id: Option<String>,
    pub team_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchTablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchTable {
    pub checksum: String,
    pub game: String,
    pub assist_count: i64,
    pub demo_file_path: String,
    pub kill_count: i64,
    pub death_count: i64,
    pub collateral_kill_count: i64,
    pub name: String,
    pub map_name: String,
    pub source: String,
    pub r#type: String,
    pub client_name: String,
    pub duration: f64,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub server_name: String,
    pub analyze_date: String,
    pub game_mode: String,
    pub is_ranked: bool,
    pub comment: String,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub date: String,
    pub banned_player_count: i64,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i64,
    pub team_b_score: i64,
    pub five_kill_count: i64,
    pub four_kill_count: i64,
    pub three_kill_count: i64,
    pub hltv_rating2: f64,
    pub players: Vec<CsdmMatchTablePlayer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeam {
    pub id: String,
    pub match_checksum: String,
    pub current_side: i64,
    pub name: String,
    pub letter: String,
    pub score: i64,
    pub score_first_half: i64,
    pub score_second_half: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmRound {
    pub id: String,
    pub match_checksum: String,
    pub number: i64,
    pub start_tick: i64,
    pub start_frame: i64,
    pub freezetime_end_tick: i64,
    pub freezetime_end_frame: i64,
    // The ported renderer and upstream CSDM spell "freeze time" differently.
    pub freeze_time_end_tick: i64,
    pub freeze_time_end_frame: i64,
    pub end_tick: i64,
    pub end_frame: i64,
    pub end_officially_tick: i64,
    pub end_officially_frame: i64,
    pub team_a_score: i64,
    pub team_b_score: i64,
    pub team_a_side: i64,
    pub team_b_side: i64,
    pub team_a_start_money: i64,
    pub team_b_start_money: i64,
    pub team_a_money_spent: i64,
    pub team_b_money_spent: i64,
    pub team_a_equipment_value: i64,
    pub team_b_equipment_value: i64,
    pub team_a_economy_type: String,
    pub team_b_economy_type: String,
    pub duration: i64,
    pub end_reason: i64,
    pub winner_team_name: String,
    pub winner_side: i64,
    pub tag_ids: Vec<String>,
    pub tags_ids: Vec<String>,
    pub comment: String,
    pub economy_available: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatchPlayer {
    pub id: String,
    pub match_checksum: String,
    pub index: usize,
    pub utility_damage_per_round: f64,
    pub steam_id: String,
    pub name: String,
    pub kill_count: i64,
    pub death_count: i64,
    pub assist_count: i64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub mvp_count: i64,
    pub first_kill_count: i64,
    pub first_death_count: i64,
    pub rank_type: i64,
    pub rank: i64,
    pub old_rank: i64,
    pub wins_count: i64,
    pub vs_one_count: i64,
    pub vs_two_count: i64,
    pub vs_three_count: i64,
    pub vs_four_count: i64,
    pub vs_five_count: i64,
    pub vs_one_lost_count: i64,
    pub vs_two_lost_count: i64,
    pub vs_three_lost_count: i64,
    pub vs_four_lost_count: i64,
    pub vs_five_lost_count: i64,
    pub vs_one_won_count: i64,
    pub vs_two_won_count: i64,
    pub vs_three_won_count: i64,
    pub vs_four_won_count: i64,
    pub vs_five_won_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub kill_death_ratio: f64,
    pub score: i64,
    pub team_name: String,
    pub kast: f64,
    pub utility_damage: i64,
    pub trade_kill_count: i64,
    pub trade_death_count: i64,
    pub first_trade_kill_count: i64,
    pub first_trade_death_count: i64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub collateral_kill_count: i64,
    pub wallbang_kill_count: i64,
    pub no_scope_kill_count: i64,
    pub avatar: Option<String>,
    pub hostage_rescued_count: i64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub last_ban_date: Option<String>,
    pub crosshair_share_code: Option<String>,
    pub inspect_weapon_count: i64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub death_while_inspecting_weapon_count: i64,
    pub color: i64,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmKill {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: i64,
    pub killer_team_name: String,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub has_positions: bool,
    pub is_killer_airborne: bool,
    pub is_killer_blinded: bool,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: i64,
    pub victim_team_name: String,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub is_victim_airborne: bool,
    pub is_victim_blinded: bool,
    pub assister_steam_id: String,
    pub assister_name: String,
    pub assister_side: i64,
    pub assister_team_name: String,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
    pub is_headshot: bool,
    pub penetrated_objects: i64,
    pub is_assisted_flash: bool,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_through_smoke: bool,
    pub is_no_scope: bool,
    pub distance: f64,
    pub weapon_name: String,
    pub weapon_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmDamage {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub health_damage: i64,
    pub raw_health_damage: i64,
    pub armor_damage: i64,
    pub victim_health: i64,
    pub victim_new_health: i64,
    pub victim_armor: i64,
    pub victim_new_armor: i64,
    pub is_victim_controlling_bot: bool,
    pub hitgroup: i64,
    pub weapon_name: String,
    pub weapon_type: String,
    pub attacker_steam_id: String,
    pub attacker_side: i64,
    pub attacker_team_name: String,
    pub is_attacker_controlling_bot: bool,
    pub victim_steam_id: String,
    pub victim_side: i64,
    pub victim_team_name: String,
    pub weapon_unique_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmShot {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub weapon_name: String,
    pub weapon_id: String,
    pub projectile_id: String,
    pub fire_mode: i64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_team_name: String,
    pub player_side: i64,
    pub is_player_controlling_bot: bool,
    pub player_velocity_x: f64,
    pub player_velocity_y: f64,
    pub player_velocity_z: f64,
    pub player_yaw: f64,
    pub player_pitch: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmBombPlanted {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmBombDefused {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub site: String,
    pub defuser_steam_id: String,
    pub defuser_name: String,
    pub is_defuser_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub ct_alive_count: i64,
    pub t_alive_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmBombExploded {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub site: String,
    pub planter_steam_id: String,
    pub planter_name: String,
    pub is_planter_controlling_bot: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerEconomy {
    pub id: String,
    pub match_checksum: String,
    pub round_number: i64,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_side: i64,
    pub start_money: i64,
    pub money_spent: i64,
    pub equipment_value: i64,
    pub r#type: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CsdmTeamEconomyStats {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_checksum: Option<String>,
    pub team_name: String,
    pub pistol_count: i64,
    pub pistol_won_count: i64,
    pub pistol_lost_count: i64,
    pub pistol_won_as_ct_count: i64,
    pub pistol_lost_as_ct_count: i64,
    pub pistol_won_as_t_count: i64,
    pub pistol_lost_as_t_count: i64,
    pub eco_count: i64,
    pub eco_won_count: i64,
    pub eco_lost_count: i64,
    pub eco_won_as_ct_count: i64,
    pub eco_lost_as_ct_count: i64,
    pub eco_won_as_t_count: i64,
    pub eco_lost_as_t_count: i64,
    pub semi_count: i64,
    pub semi_won_count: i64,
    pub semi_lost_count: i64,
    pub semi_won_as_ct_count: i64,
    pub semi_lost_as_ct_count: i64,
    pub semi_won_as_t_count: i64,
    pub semi_lost_as_t_count: i64,
    pub force_buy_count: i64,
    pub force_buy_won_count: i64,
    pub force_buy_lost_count: i64,
    pub force_buy_won_as_ct_count: i64,
    pub force_buy_lost_as_ct_count: i64,
    pub force_buy_won_as_t_count: i64,
    pub force_buy_lost_as_t_count: i64,
    pub full_count: i64,
    pub full_won_count: i64,
    pub full_lost_count: i64,
    pub full_won_as_ct_count: i64,
    pub full_lost_as_ct_count: i64,
    pub full_won_as_t_count: i64,
    pub full_lost_as_t_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeBuySummary {
    pub round_number: i64,
    pub steam_id: String,
    pub player_name: String,
    pub utility_type: String,
    pub bought_count: i64,
    pub thrown_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerPosition {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub is_alive: bool,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub flash_duration_remaining: f64,
    pub side: i64,
    pub money: i64,
    pub health: i64,
    pub armor: i64,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub has_defuse_kit: bool,
    pub is_ducking: bool,
    pub is_airborne: bool,
    pub is_scoping: bool,
    pub is_defusing: bool,
    pub is_planting: bool,
    pub is_grabbing_hostage: bool,
    pub active_weapon_name: String,
    pub equipments: String,
    pub grenades: String,
    pub pistols: String,
    pub smgs: String,
    pub rifles: String,
    pub heavy: String,
    pub player_steam_id: String,
    pub player_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadePosition {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub grenade_id: String,
    pub projectile_id: String,
    pub grenade_name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_name: String,
    pub thrower_steam_id: String,
    pub thrower_team_name: String,
    pub thrower_side: i64,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeEventPoint {
    pub id: String,
    pub match_checksum: String,
    pub tick: i64,
    pub frame: i64,
    pub round_number: i64,
    pub grenade_id: String,
    pub projectile_id: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_team_name: String,
    pub thrower_side: i64,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMatch {
    pub framerate: f64,
    pub game_mode_str: String,
    pub match_id: i64,
    pub parser_capability: String,
    pub shots_recorded: bool,
    pub economy_recorded: bool,
    pub positions_recorded: bool,
    pub grenade_buys: Vec<CsdmGrenadeBuySummary>,
    pub checksum: String,
    pub demo_file_path: String,
    pub game: String,
    pub name: String,
    pub source: String,
    pub r#type: String,
    pub server_name: String,
    pub client_name: String,
    pub tick_count: i64,
    pub tickrate: f64,
    pub frame_rate: f64,
    pub duration: f64,
    pub game_mode: String,
    pub is_ranked: bool,
    pub map_name: String,
    pub kill_count: i64,
    pub death_count: i64,
    pub assist_count: i64,
    pub collateral_kill_count: i64,
    pub shot_count: i64,
    pub players: Vec<CsdmMatchPlayer>,
    pub rounds: Vec<CsdmRound>,
    pub kills: Vec<CsdmKill>,
    pub blinds: Vec<Value>,
    pub clutches: Vec<Value>,
    pub shots: Vec<CsdmShot>,
    pub bombs_planted: Vec<CsdmBombPlanted>,
    pub bombs_defused: Vec<CsdmBombDefused>,
    pub bombs_exploded: Vec<CsdmBombExploded>,
    pub chat_messages: Vec<Value>,
    pub players_economies: Vec<CsdmPlayerEconomy>,
    pub player_positions: Vec<CsdmPlayerPosition>,
    pub grenade_positions: Vec<CsdmGrenadePosition>,
    pub chicken_positions: Vec<Value>,
    pub chicken_deaths: Vec<Value>,
    pub team_a: CsdmTeam,
    pub team_b: CsdmTeam,
    pub winner_name: String,
    pub winner_side: i64,
    pub max_rounds: i64,
    pub date: String,
    pub comment: String,
    pub analyze_date: String,
    pub damages: Vec<CsdmDamage>,
    pub tag_ids: Vec<String>,
    pub share_code: String,
    pub has_vac_live_ban: bool,
    pub teams_economy_stats: Vec<CsdmTeamEconomyStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetch2dViewerDataPayload {
    pub checksum: String,
    pub round_number: i64,
    #[serde(default)]
    pub demo_file_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmViewer2dData {
    pub player_positions: Vec<CsdmPlayerPosition>,
    pub kills: Vec<CsdmKill>,
    pub round: Option<CsdmRound>,
    pub shots: Vec<CsdmShot>,
    pub grenade_positions: Vec<CsdmGrenadePosition>,
    pub inferno_positions: Vec<Value>,
    pub hostages_pick_up_start: Vec<Value>,
    pub hostages_picked_up: Vec<Value>,
    pub hostage_positions: Vec<Value>,
    pub bomb_exploded: Option<CsdmBombExploded>,
    pub bomb_planted: Option<CsdmBombPlanted>,
    pub bomb_defused: Option<CsdmBombDefused>,
    pub bombs_defuse_start: Vec<Value>,
    pub bombs_plant_start: Vec<Value>,
    pub chicken_positions: Vec<Value>,
    pub he_grenades_explode: Vec<CsdmGrenadeEventPoint>,
    pub flashbangs_explode: Vec<CsdmGrenadeEventPoint>,
    pub decoys_start: Vec<CsdmGrenadeEventPoint>,
    pub smokes_start: Vec<CsdmGrenadeEventPoint>,
    pub audio_file_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MatchHeatmapFilter {
    pub checksum: String,
    pub event: String,
    pub rounds: Vec<i64>,
    pub sides: Vec<i64>,
    pub steam_ids: Vec<String>,
    pub team_names: Vec<String>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerHeatmapFilter {
    pub steam_id: String,
    pub event: String,
    pub map_name: String,
    pub sides: Vec<i64>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TeamHeatmapFilter {
    pub team_name: String,
    pub event: String,
    pub map_name: String,
    pub sides: Vec<i64>,
    pub radar_level: Option<String>,
    pub threshold_z: Option<f64>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HeatmapPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmGrenadeThrow {
    pub id: String,
    pub tick: i64,
    pub round_number: i64,
    pub projectile_id: String,
    pub grenade_name: String,
    pub positions: Vec<Coordinates>,
    pub thrower_steam_id: String,
    pub thrower_name: String,
    pub thrower_side: i64,
    pub thrower_velocity_x: f64,
    pub thrower_velocity_y: f64,
    pub thrower_velocity_z: f64,
    pub thrower_yaw: f64,
    pub thrower_pitch: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayersTableFilter {
    pub bans: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerTable {
    pub steam_id: String,
    pub name: String,
    pub game: String,
    pub avatar: Option<String>,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub mvp_count: i64,
    pub headshot_percentage: f64,
    pub utility_damage: i64,
    pub average_damage_per_round: f64,
    pub utility_damage_per_round: f64,
    pub rank: i64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub last_match_date: String,
    pub last_ban_date: Option<String>,
    pub is_community_banned: bool,
    pub is_vac_banned: bool,
    pub is_game_banned: bool,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub comment: String,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchPlayerStatsPayload {
    pub steam_id: String,
    #[serde(flatten)]
    pub filters: FetchMatchesTablePayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmOpeningDuelsStats {
    pub success_percentage: f64,
    pub trade_percentage: f64,
    pub best_weapon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmMapStats {
    pub map_name: String,
    pub match_count: i64,
    pub win_count: i64,
    pub lost_count: i64,
    pub tied_count: i64,
    pub round_count: i64,
    pub round_count_as_t: i64,
    pub round_count_as_ct: i64,
    pub round_win_count: i64,
    pub round_lost_count: i64,
    pub round_win_count_as_ct: i64,
    pub round_win_count_as_t: i64,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmLastMatch {
    pub checksum: String,
    pub game: String,
    pub date: String,
    pub score_team_a: i64,
    pub score_team_b: i64,
    pub map_name: String,
    pub winner_name: String,
    pub focus_team_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerChartsData {
    pub match_date: String,
    pub kill_death_ratio: f64,
    pub average_damage_per_round: f64,
    pub headshot_percentage: f64,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub clutch_won_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmPlayerProfile {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<String>,
    pub match_count: i64,
    pub premier_rank: i64,
    pub competitive_rank: i64,
    pub comment: String,
    pub lost_match_count: i64,
    pub tied_match_count: i64,
    pub won_match_count: i64,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub kill_count: i64,
    pub death_count: i64,
    pub assist_count: i64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub mvp_count: i64,
    pub first_kill_count: i64,
    pub first_death_count: i64,
    pub bomb_planted_count: i64,
    pub bomb_defused_count: i64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub utility_damage: i64,
    pub trade_kill_count: i64,
    pub trade_death_count: i64,
    pub first_trade_kill_count: i64,
    pub first_trade_death_count: i64,
    pub one_kill_count: i64,
    pub two_kill_count: i64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub collateral_kill_count: i64,
    pub wallbang_kill_count: i64,
    pub hostage_rescued_count: i64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub wins_count: i64,
    pub last_ban_date: Option<String>,
    pub vac_ban_count: i64,
    pub game_ban_count: i64,
    pub is_community_banned: bool,
    pub economy_ban: String,
    pub has_private_profile: bool,
    pub inspect_weapon_count: i64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub death_while_inspecting_weapon_count: i64,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
    pub opening_duels_stats: CsdmOpeningDuelsStats,
    pub clutches: Vec<Value>,
    pub enemy_count_per_rank: BTreeMap<String, i64>,
    pub competitive_rank_history: Vec<Value>,
    pub premier_rank_history: Vec<Value>,
    pub maps_stats: Vec<CsdmMapStats>,
    pub last_matches: Vec<CsdmLastMatch>,
    pub matches: Vec<CsdmMatchTable>,
    pub charts_data: Vec<CsdmPlayerChartsData>,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TeamsTableFilter {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeamTable {
    pub name: String,
    pub match_count: i64,
    pub kill_count: i64,
    pub assist_count: i64,
    pub death_count: i64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub average_damage_per_round: f64,
    pub kill_death_ratio: f64,
    pub kast: f64,
    pub three_kill_count: i64,
    pub four_kill_count: i64,
    pub five_kill_count: i64,
    pub last_match_date: String,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamFiltersPayload {
    pub name: String,
    #[serde(flatten)]
    pub filters: FetchMatchesTablePayload,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CsdmTeamMatchSideStats {
    pub match_count: i64,
    pub match_count_started_as_t: i64,
    pub match_count_started_as_ct: i64,
    pub match_won_count_started_as_t: i64,
    pub match_won_count_started_as_ct: i64,
    pub match_tie_count_started_as_t: i64,
    pub match_tie_count_started_as_ct: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CsdmTeamBombsStats {
    pub plant_count: i64,
    pub plant_count_site_a: i64,
    pub plant_count_site_b: i64,
    pub rounds_won_due_to_bomb_explosion: i64,
    pub rounds_won_by_player_deaths: i64,
    pub rounds_lost_due_to_defusal: i64,
    pub rounds_lost_due_to_bomb_explosion: i64,
    pub rounds_won_due_to_defusal: i64,
    pub rounds_lost_due_to_player_deaths: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdmTeamProfile {
    pub name: String,
    pub assist_count: i64,
    pub average_damage_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_kills_per_round: f64,
    pub bomb_defused_count: i64,
    pub bomb_planted_count: i64,
    pub death_count: i64,
    pub five_kill_count: i64,
    pub four_kill_count: i64,
    pub headshot_count: i64,
    pub headshot_percentage: f64,
    pub hostage_rescued_count: i64,
    pub kast: f64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub kill_count: i64,
    pub collateral_kill_count: i64,
    pub wallbang_kill_count: i64,
    pub kill_death_ratio: f64,
    pub lost_match_count: i64,
    pub match_count: i64,
    pub one_kill_count: i64,
    pub round_count: i64,
    pub round_count_as_ct: i64,
    pub round_count_as_t: i64,
    pub three_kill_count: i64,
    pub tied_match_count: i64,
    pub two_kill_count: i64,
    pub won_match_count: i64,
    pub clutches: Vec<Value>,
    pub maps_stats: Vec<CsdmMapStats>,
    pub last_matches: Vec<CsdmLastMatch>,
    pub matches: Vec<CsdmMatchTable>,
    pub economy_stats: CsdmTeamEconomyStats,
    pub side_stats: CsdmTeamMatchSideStats,
    pub bombs_stats: CsdmTeamBombsStats,
}

// CsThrowBack utility inspector & Queue-for-Capture contracts
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityInspectorPayload {
    #[serde(flatten)]
    pub detail: UtilityEventDetail,
    pub throw_callout_name: Option<String>,
    pub landing_callout_name: Option<String>,
    pub collection_ids: Vec<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueuedCaptureJobReceipt {
    pub job_id: i64,
    pub job_ids: Vec<i64>,
    pub event_ids: Vec<i64>,
    pub requested_event_ids: Vec<i64>,
    pub status: String,
    pub output_dir: String,
    pub writable_library: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UtilityCaptureJob {
    pub id: i64,
    pub status: String,
    pub progress: f64,
    pub event_ids: Vec<i64>,
    pub output_dir: String,
    pub error: Option<String>,
    pub created_at: String,
    pub legacy_render_job_id: Option<i64>,
    pub settings: Option<RenderSettings>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedSourceMatch {
    pub library_path: String,
    pub match_id: i64,
    pub canonical_checksum: String,
    pub writable: bool,
    pub detail: crate::library::MatchDetail,
    pub csdm_match: CsdmMatch,
}

// ---------------------------------------------------------------------------
// Schema & Packed BLOB Helpers
// ---------------------------------------------------------------------------

fn table_exists(conn: &Connection, table: &str) -> Result<bool, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [table],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

fn view_or_table_exists(conn: &Connection, name: &str) -> Result<bool, String> {
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type IN ('table','view') AND name = ?1",
            [name],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    Ok(count > 0)
}

fn table_columns(conn: &Connection, table: &str) -> Result<HashSet<String>, String> {
    if !view_or_table_exists(conn, table)? {
        return Ok(HashSet::new());
    }
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({table})"))
        .map_err(|e| e.to_string())?;
    let cols = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?
        .collect::<Result<HashSet<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(cols)
}

fn opt_col(cols: &HashSet<String>, prefix: &str, col: &str) -> String {
    if cols.contains(col) {
        format!("{prefix}.{col}")
    } else {
        "NULL".to_owned()
    }
}

fn canonical_checksum(id: i64, csdm_checksum: Option<&str>, source_sha256: Option<&str>) -> String {
    csdm_checksum
        .filter(|s| !s.trim().is_empty())
        .or_else(|| source_sha256.filter(|s| !s.trim().is_empty()))
        .map(str::to_owned)
        .unwrap_or_else(|| format!("local-{id}"))
}

fn decode_packed_ticks(blob: &[u8], sample_count: usize) -> Vec<i64> {
    if sample_count == 0 {
        return Vec::new();
    }
    if blob.len() == sample_count * 4 {
        blob.chunks_exact(4)
            .map(|c| i64::from(i32::from_le_bytes([c[0], c[1], c[2], c[3]])))
            .collect()
    } else if blob.len() == sample_count * 8 {
        blob.chunks_exact(8)
            .map(|c| i64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
            .collect()
    } else {
        Vec::new()
    }
}

const PACKED_POSITION_COORD_SCALE: f64 = 256.0;
const PACKED_YAW_ANGLE_SCALE: f64 = 100.0;
const PACKED_FLAG_ALIVE_KNOWN: u8 = 1 << 0;
const PACKED_FLAG_ALIVE_VALUE: u8 = 1 << 1;
const PACKED_FLAG_YAW_KNOWN: u8 = 1 << 2;
const PACKED_FLAG_HEALTH_KNOWN: u8 = 1 << 3;
const PACKED_FLAG_SIDE_SHIFT: u8 = 4;
const PACKED_FLAG_SIDE_MASK: u8 = 0b11 << PACKED_FLAG_SIDE_SHIFT;

fn zigzag_decode_u64(value: u64) -> i64 {
    ((value >> 1) as i64) ^ (-((value & 1) as i64))
}

fn read_packed_varint_i64(bytes: &[u8], cursor: &mut usize) -> Result<i64, String> {
    let mut result = 0_u64;
    let mut shift = 0_u32;
    loop {
        if *cursor >= bytes.len() {
            return Err("unexpected end of packed varint stream".into());
        }
        let byte = bytes[*cursor];
        *cursor += 1;
        if shift >= 64 || (shift == 63 && (byte & 0x7e) != 0) {
            return Err("varint overflow in packed position stream".into());
        }
        result |= u64::from(byte & 0x7f) << shift;
        if (byte & 0x80) == 0 {
            return Ok(zigzag_decode_u64(result));
        }
        shift += 7;
    }
}

fn decode_delta_i64_stream(bytes: &[u8], count: usize) -> Result<Vec<i64>, String> {
    if count == 0 && bytes.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::with_capacity(count);
    let mut cursor = 0_usize;
    let mut prev = 0_i64;
    for _ in 0..count {
        let delta = read_packed_varint_i64(bytes, &mut cursor)?;
        prev = prev.wrapping_add(delta);
        out.push(prev);
    }
    if cursor != bytes.len() {
        return Err(format!(
            "trailing {} byte(s) in packed delta stream",
            bytes.len() - cursor
        ));
    }
    Ok(out)
}

fn decode_packed_side_code(code: u8, fallback: i64) -> i64 {
    match code {
        1 => TEAM_CT,
        2 => TEAM_T,
        _ => fallback,
    }
}

fn decode_packed_scalars(blob: &[u8], sample_count: usize) -> Vec<f64> {
    if sample_count == 0 {
        return Vec::new();
    }
    if blob.len() == sample_count * 4 {
        blob.chunks_exact(4)
            .map(|c| f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]])))
            .collect()
    } else if blob.len() == sample_count * 8 {
        blob.chunks_exact(8)
            .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
            .collect()
    } else {
        Vec::new()
    }
}

fn decode_packed_xyz(blob: &[u8], sample_count: usize) -> Vec<(f64, f64, f64)> {
    if sample_count == 0 {
        return Vec::new();
    }
    if blob.len() == sample_count * 12 {
        blob.chunks_exact(12)
            .map(|c| {
                let x = f64::from(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
                let y = f64::from(f32::from_le_bytes([c[4], c[5], c[6], c[7]]));
                let z = f64::from(f32::from_le_bytes([c[8], c[9], c[10], c[11]]));
                (x, y, z)
            })
            .collect()
    } else if blob.len() == sample_count * 24 {
        blob.chunks_exact(24)
            .map(|c| {
                let x = f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]);
                let y = f64::from_le_bytes([c[8], c[9], c[10], c[11], c[12], c[13], c[14], c[15]]);
                let z =
                    f64::from_le_bytes([c[16], c[17], c[18], c[19], c[20], c[21], c[22], c[23]]);
                (x, y, z)
            })
            .collect()
    } else {
        Vec::new()
    }
}

#[derive(Clone, Debug)]
struct RawMatchRow {
    id: i64,
    file_path: Option<String>,
    file_name: String,
    map_name: String,
    tick_rate: f64,
    duration_ticks: i64,
    score_ct: i64,
    score_t: i64,
    imported_at: String,
    parser_capability: String,
    source_sha256: Option<String>,
    csdm_checksum: Option<String>,
    game_type: Option<String>,
    source_platform: Option<String>,
    match_date: Option<String>,
    team_a_name: Option<String>,
    team_b_name: Option<String>,
    team_a_id: Option<String>,
    team_b_id: Option<String>,
    team_a_score: Option<i64>,
    team_b_score: Option<i64>,
    game_mode: Option<String>,
    is_ranked: Option<bool>,
    max_rounds: Option<i64>,
}

impl RawMatchRow {
    fn source(&self) -> &str {
        self.source_platform
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("unknown")
    }

    fn matches_filter(&self, filter: &FetchMatchesTablePayload) -> bool {
        let accepts = |values: &[String], actual: Option<&str>| {
            values.is_empty()
                || actual.is_some_and(|a| values.iter().any(|v| v.eq_ignore_ascii_case(a)))
        };
        // A missing observation cannot satisfy an explicit filter. In particular
        // the managed library has utility tags, not CSDM match tags.
        date_matches_range(
            &self.effective_date(),
            filter.start_date.as_deref(),
            filter.end_date.as_deref(),
        ) && accepts(&filter.games, Some("CS2"))
            && accepts(&filter.demo_sources, Some(self.source()))
            && accepts(&filter.demo_types, self.game_type.as_deref())
            && accepts(&filter.game_modes, self.game_mode.as_deref())
            && (filter.max_rounds.is_empty()
                || self
                    .max_rounds
                    .is_some_and(|n| filter.max_rounds.contains(&n)))
            && filter.tag_ids.is_empty()
            && match filter.ranking.as_deref() {
                Some("ranked") => self.is_ranked == Some(true),
                Some("unranked") => self.is_ranked == Some(false),
                _ => true,
            }
    }

    fn checksum(&self) -> String {
        canonical_checksum(
            self.id,
            self.csdm_checksum.as_deref(),
            self.source_sha256.as_deref(),
        )
    }

    fn effective_date(&self) -> String {
        self.match_date
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&self.imported_at)
            .to_owned()
    }

    fn safe_tickrate(&self) -> f64 {
        if self.tick_rate.is_finite() && self.tick_rate > 0.0 {
            self.tick_rate
        } else {
            64.0
        }
    }

    fn duration_seconds(&self) -> f64 {
        if self.duration_ticks > 0 && self.tick_rate.is_finite() && self.tick_rate > 0.0 {
            round1(self.duration_ticks as f64 / self.tick_rate)
        } else {
            0.0
        }
    }
}

fn load_match_rows(conn: &Connection) -> Result<Vec<RawMatchRow>, String> {
    if !table_exists(conn, "matches")? {
        return Ok(Vec::new());
    }
    let cols = table_columns(conn, "matches")?;
    let team_join =
        if table_exists(conn, "teams")? && cols.contains("team_a_id") && cols.contains("team_b_id")
        {
            "LEFT JOIN teams ta ON ta.id = m.team_a_id LEFT JOIN teams tb ON tb.id = m.team_b_id"
        } else {
            ""
        };
    let ta_expr = if !team_join.is_empty() && cols.contains("team_a_name") {
        "COALESCE(m.team_a_name, ta.display_name)".to_owned()
    } else {
        opt_col(&cols, "m", "team_a_name")
    };
    let tb_expr = if !team_join.is_empty() && cols.contains("team_b_name") {
        "COALESCE(m.team_b_name, tb.display_name)".to_owned()
    } else {
        opt_col(&cols, "m", "team_b_name")
    };

    let sql = format!(
        "SELECT m.id,
                {},
                m.file_name,
                m.map_name,
                COALESCE({}, 64.0),
                COALESCE({}, 0),
                COALESCE(m.score_ct, 0),
                COALESCE(m.score_t, 0),
                m.imported_at,
                COALESCE({}, 'reference-raw-facts'),
                {},
                {},
                {},
                {},
                {},
                {},
                {},
                {},
                {},
                {},
                {}, {}, {}, {}
         FROM matches m {team_join}
         ORDER BY m.imported_at DESC, m.id DESC",
        opt_col(&cols, "m", "file_path"),
        opt_col(&cols, "m", "tick_rate"),
        opt_col(&cols, "m", "duration_ticks"),
        opt_col(&cols, "m", "parser_capability"),
        opt_col(&cols, "m", "source_sha256"),
        opt_col(&cols, "m", "csdm_checksum"),
        opt_col(&cols, "m", "game_type"),
        opt_col(&cols, "m", "source_platform"),
        opt_col(&cols, "m", "match_date"),
        ta_expr,
        tb_expr,
        opt_col(&cols, "m", "team_a_id"),
        opt_col(&cols, "m", "team_b_id"),
        opt_col(&cols, "m", "team_a_score"),
        opt_col(&cols, "m", "team_b_score"),
        opt_col(
            &cols,
            "m",
            if cols.contains("game_mode_str") {
                "game_mode_str"
            } else {
                "game_mode"
            }
        ),
        opt_col(&cols, "m", "is_ranked"),
        opt_col(&cols, "m", "max_rounds"),
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(RawMatchRow {
                id: r.get(0)?,
                file_path: r.get(1)?,
                file_name: r.get(2)?,
                map_name: r.get(3)?,
                tick_rate: r.get::<_, Option<f64>>(4)?.unwrap_or(64.0),
                duration_ticks: r.get::<_, Option<i64>>(5)?.unwrap_or(0),
                score_ct: r.get(6)?,
                score_t: r.get(7)?,
                imported_at: r.get(8)?,
                parser_capability: r.get(9)?,
                source_sha256: r.get(10)?,
                csdm_checksum: r.get(11)?,
                game_type: r.get(12)?,
                source_platform: r.get(13)?,
                match_date: r.get(14)?,
                team_a_name: r.get(15)?,
                team_b_name: r.get(16)?,
                team_a_id: r.get(17)?,
                team_b_id: r.get(18)?,
                team_a_score: r.get(19)?,
                team_b_score: r.get(20)?,
                game_mode: r.get(21)?,
                is_ranked: r.get(22)?,
                max_rounds: r.get(23)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn find_match_by_checksum(
    conn: &Connection,
    checksum: &str,
) -> Result<Option<RawMatchRow>, String> {
    let trimmed = checksum.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let parsed_local_id = trimmed
        .strip_prefix("local-")
        .and_then(|s| s.parse::<i64>().ok())
        .or_else(|| trimmed.parse::<i64>().ok());

    for row in load_match_rows(conn)? {
        if row.csdm_checksum.as_deref() == Some(trimmed)
            || row.source_sha256.as_deref() == Some(trimmed)
            || row.checksum() == trimmed
            || parsed_local_id == Some(row.id)
        {
            return Ok(Some(row));
        }
    }
    Ok(None)
}

fn date_matches_range(date: &str, start_date: Option<&str>, end_date: Option<&str>) -> bool {
    if let Some(s) = start_date.map(str::trim).filter(|s| !s.is_empty()) {
        if date < s {
            return false;
        }
    }
    if let Some(e) = end_date.map(str::trim).filter(|s| !s.is_empty()) {
        let prefix = date.get(..e.len()).unwrap_or(date);
        if prefix > e {
            return false;
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Store & SQLite Connection Management
// ---------------------------------------------------------------------------

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn canonical_db_path(&self) -> PathBuf {
        self.root.join("demostrike.sqlite")
    }

    fn is_managed_path(&self, path: &Path) -> bool {
        let managed = self.canonical_db_path();
        if path == managed {
            return true;
        }
        match (fs::canonicalize(path), fs::canonicalize(&managed)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }

    pub fn settings(&self, defaults: Value) -> Result<Value, String> {
        fs::create_dir_all(&self.root).map_err(|error| error.to_string())?;
        let path = self.root.join("csdm-settings.json");
        if path.exists() {
            return serde_json::from_slice(&fs::read(path).map_err(|error| error.to_string())?)
                .map_err(|error| format!("Could not read saved settings: {error}"));
        }
        if defaults.is_null() {
            return Err("Settings have not been initialized for this profile.".into());
        }
        self.save_settings(&defaults)?;
        Ok(defaults)
    }

    pub fn save_settings(&self, settings: &Value) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|error| error.to_string())?;
        let path = self.root.join("csdm-settings.json");
        let bytes = serde_json::to_vec_pretty(settings).map_err(|error| error.to_string())?;
        fs::write(path, bytes).map_err(|error| error.to_string())
    }

    pub fn database(&self) -> Result<Connection, String> {
        fs::create_dir_all(&self.root).map_err(|error| error.to_string())?;
        let connection = demostrike::db::open(&self.canonical_db_path())
            .map_err(|error| format!("Could not open the local library: {error}"))?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS csdm_maps (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_cameras (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_tags (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_faceit_accounts (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_five_eplay_accounts (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_renown_accounts (payload TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS csdm_ignored_steam_accounts (payload TEXT NOT NULL);",
            )
            .map_err(|error| format!("Could not initialize CSDM metadata tables: {error}"))?;
        Ok(connection)
    }

    /// Opens either an external read-only SQLite library (leaving its bytes
    /// untouched) or DemoStrike's managed unified WAL `demostrike.sqlite`.
    pub(crate) fn open_for_read(
        &self,
        library_path: Option<&str>,
    ) -> Result<(Connection, PathBuf, bool), String> {
        if let Some(raw) = library_path.map(str::trim).filter(|s| !s.is_empty()) {
            let candidate = PathBuf::from(raw);
            if !self.is_managed_path(&candidate) {
                if !candidate.is_file() {
                    return Err(
                        "The library file was not found. Check the path and try again.".into(),
                    );
                }
                let conn =
                    Connection::open_with_flags(&candidate, OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .map_err(|e| format!("Could not read the library: {e}"))?;
                return Ok((conn, candidate, false));
            }
        }
        let conn = self.database()?;
        Ok((conn, self.canonical_db_path(), true))
    }

    pub(crate) fn open_for_write(
        &self,
        library_path: Option<&str>,
    ) -> Result<(Connection, PathBuf), String> {
        if let Some(raw) = library_path.map(str::trim).filter(|s| !s.is_empty()) {
            let candidate = PathBuf::from(raw);
            if !self.is_managed_path(&candidate) {
                return Err(
                    "External SQLite libraries open in read-only mode. Import the demo into DemoStrike's managed library to save tags, collections, or capture queue jobs."
                        .into(),
                );
            }
        }
        let conn = self.database()?;
        Ok((conn, self.canonical_db_path()))
    }

    fn payloads(connection: &Connection, table: &str) -> Result<Vec<Value>, String> {
        if !table_exists(connection, table)? {
            return Ok(Vec::new());
        }
        let mut statement = connection
            .prepare(&format!("SELECT payload FROM {table}"))
            .map_err(|error| error.to_string())?;
        let rows = statement
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|error| error.to_string())?;
        rows.map(|row| {
            let payload = row.map_err(|error| error.to_string())?;
            serde_json::from_str(&payload).map_err(|error| error.to_string())
        })
        .collect()
    }

    fn load_maps(connection: &Connection) -> Result<Vec<CsdmMap>, String> {
        let mut by_name: BTreeMap<String, CsdmMap> = BTreeMap::new();
        for (name, cal) in all_calibrated_maps() {
            by_name.insert((*name).to_owned(), map_from_calibration(name, cal));
        }
        if table_exists(connection, "maps")? {
            let cols = table_columns(connection, "maps")?;
            let radar_size = if cols.contains("radar_size") {
                "COALESCE(radar_size, 1024)"
            } else {
                "1024"
            };
            let sql = format!("SELECT id, pos_x, pos_y, scale, {radar_size} FROM maps ORDER BY id");
            let mut stmt = connection.prepare(&sql).map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    let id: String = r.get(0)?;
                    let threshold = demostrike::replay2d::maps::calibration_for(&id)
                        .and_then(|c| c.threshold_z)
                        .unwrap_or(0.0);
                    Ok(CsdmMap {
                        name: id.clone(),
                        id,
                        game: "CS2".into(),
                        pos_x: r.get(1)?,
                        pos_y: r.get(2)?,
                        threshold_z: threshold,
                        scale: r.get(3)?,
                        radar_size: r.get(4)?,
                        radar_file_path: None,
                        lower_radar_file_path: None,
                        thumbnail_file_path: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let m = row.map_err(|e| e.to_string())?;
                by_name.insert(m.name.clone(), m);
            }
        }
        for custom in Self::payloads(connection, "csdm_maps")? {
            if let Ok(m) = serde_json::from_value::<CsdmMap>(custom) {
                by_name.insert(format!("{}:{}", m.game, m.name), m);
            }
        }
        Ok(by_name.into_values().collect())
    }

    fn load_tags(connection: &Connection) -> Result<Vec<CsdmTag>, String> {
        const PALETTE: &[&str] = &[
            "#f97316", "#3b82f6", "#10b981", "#eab308", "#a855f7", "#ec4899", "#06b6d4",
        ];
        let mut out = Vec::new();
        if table_exists(connection, "tags")? {
            let mut stmt = connection
                .prepare("SELECT id, name FROM tags ORDER BY name")
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (id, name) = row.map_err(|e| e.to_string())?;
                let color = PALETTE[(id.unsigned_abs() as usize) % PALETTE.len()];
                out.push(CsdmTag {
                    id: id.to_string(),
                    name,
                    color: color.to_owned(),
                });
            }
        }
        for custom in Self::payloads(connection, "csdm_tags")? {
            if let Ok(tag) = serde_json::from_value::<CsdmTag>(custom) {
                if !out.iter().any(|t| t.id == tag.id) {
                    out.push(tag);
                }
            }
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 1. init-application
    // -----------------------------------------------------------------------
    pub fn init_application(
        &self,
        settings: Value,
        library_path: Option<&str>,
    ) -> Result<InitializeApplicationResponse, String> {
        let (connection, _, _) = self.open_for_read(library_path)?;
        let checksums = load_match_rows(&connection)?
            .into_iter()
            .map(|m| m.checksum())
            .collect();
        Ok(InitializeApplicationResponse {
            match_checksums: checksums,
            maps: Self::load_maps(&connection)?,
            cameras: Self::payloads(&connection, "csdm_cameras")?,
            tags: Self::load_tags(&connection)?,
            settings,
            // Online third-party account integrations are intentionally hidden (PROJECT.md Wave 4C).
            faceit_accounts: Vec::new(),
            five_e_play_accounts: Vec::new(),
            renown_accounts: Vec::new(),
            ignored_steam_accounts: Self::payloads(&connection, "csdm_ignored_steam_accounts")?,
            analyses: Vec::new(),
            downloads: Vec::new(),
            videos: Vec::new(),
            is_video_queue_paused: false,
        })
    }

    // -----------------------------------------------------------------------
    // 2. fetch-matches-table
    // -----------------------------------------------------------------------
    pub fn fetch_matches_table(
        &self,
        filter: Option<FetchMatchesTablePayload>,
        library_path: Option<&str>,
    ) -> Result<Vec<CsdmMatchTable>, String> {
        let (connection, _, _) = self.open_for_read(library_path)?;
        let filter = filter.unwrap_or_default();
        self.build_matches_table(&connection, &filter, &load_match_rows(&connection)?)
    }

    fn build_matches_table(
        &self,
        conn: &Connection,
        filter: &FetchMatchesTablePayload,
        rows: &[RawMatchRow],
    ) -> Result<Vec<CsdmMatchTable>, String> {
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let has_players = table_exists(conn, "players")?;
        let has_pms = table_exists(conn, "player_match_stats")?;
        let has_prc = table_exists(conn, "player_round_combat")?;
        let has_deaths = table_exists(conn, "raw_combat_deaths")?;

        let mut out = Vec::new();
        for row in rows {
            if !row.matches_filter(filter) {
                continue;
            }
            let date = row.effective_date();

            let (team_a_name, team_b_name, team_a_score, team_b_score) =
                resolve_match_teams_and_scores(conn, row)?;

            let players = if has_players {
                let pcols = table_columns(conn, "players")?;
                let st_col = opt_col(&pcols, "players", "stable_team");
                let clan_col = opt_col(&pcols, "players", "clan_name");
                let sql = format!(
                    "SELECT steamid, name, {st_col}, {clan_col} FROM players WHERE match_id = ?1 ORDER BY name COLLATE NOCASE"
                );
                let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
                stmt.query_map([row.id], |r| {
                    let steam_id: String = r.get(0)?;
                    let name: String = r.get(1)?;
                    let stable_team: Option<String> = r.get(2)?;
                    let clan_name: Option<String> = r.get(3)?;
                    let team_name = match stable_team.as_deref() {
                        Some("A") => team_a_name.clone(),
                        Some("B") => team_b_name.clone(),
                        _ => clan_name.unwrap_or_else(|| team_a_name.clone()),
                    };
                    Ok(CsdmMatchTablePlayer {
                        steam_id,
                        name,
                        team_name,
                    })
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
            } else {
                Vec::new()
            };

            if let Some(target_steam) = filter.steam_id.as_deref().filter(|s| !s.is_empty()) {
                if !players.iter().any(|p| p.steam_id == target_steam) {
                    continue;
                }
            }

            if let Some(target_team) = filter.team_name.as_deref().filter(|s| !s.is_empty()) {
                if !team_a_name.eq_ignore_ascii_case(target_team)
                    && !team_b_name.eq_ignore_ascii_case(target_team)
                {
                    continue;
                }
            }

            let (mut kills, mut deaths, mut assists, mut rating2) = (0_i64, 0_i64, 0_i64, 0.0_f64);
            let mut loaded_stats = false;
            if has_pms {
                let pms_row: Option<(i64, i64, i64, i64, Option<f64>)> = conn
                    .query_row(
                        "SELECT COUNT(*), COALESCE(SUM(kills),0), COALESCE(SUM(deaths),0), COALESCE(SUM(assists),0), AVG(rating_value)
                         FROM player_match_stats WHERE match_id = ?1",
                        [row.id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                    )
                    .optional()
                    .map_err(|e| e.to_string())?;
                if let Some((cnt, k, d, a, r2)) = pms_row {
                    if cnt > 0 {
                        kills = k;
                        deaths = d;
                        assists = a;
                        rating2 = round2(r2.unwrap_or(0.0));
                        loaded_stats = true;
                    }
                }
            }
            if !loaded_stats && has_prc {
                let prc_row: (i64, i64, i64, i64) = conn
                    .query_row(
                        "SELECT COUNT(*), COALESCE(SUM(enemy_kills),0), COALESCE(SUM(deaths),0), COALESCE(SUM(enemy_assists),0)
                         FROM player_round_combat WHERE match_id = ?1",
                        [row.id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                    )
                    .map_err(|e| e.to_string())?;
                if prc_row.0 > 0 {
                    kills = prc_row.1;
                    deaths = prc_row.2;
                    assists = prc_row.3;
                    loaded_stats = true;
                }
            }
            if !loaded_stats && has_deaths {
                let d_cnt: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM raw_combat_deaths WHERE match_id = ?1",
                        [row.id],
                        |r| r.get(0),
                    )
                    .map_err(|e| e.to_string())?;
                deaths = d_cnt;
                kills = d_cnt;
            }

            let (three_k, four_k, five_k) = if has_prc {
                conn.query_row(
                    "SELECT
                        COALESCE(SUM(CASE WHEN enemy_kills = 3 THEN 1 ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN enemy_kills = 4 THEN 1 ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN enemy_kills >= 5 THEN 1 ELSE 0 END), 0)
                     FROM player_round_combat WHERE match_id = ?1",
                    [row.id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .map_err(|e| e.to_string())?
            } else {
                (0, 0, 0)
            };

            let tickrate = row.safe_tickrate();
            let source = row.source().to_owned();
            let demo_type = row
                .game_type
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "GOTV".into());

            out.push(CsdmMatchTable {
                checksum: row.checksum(),
                game: "CS2".into(),
                assist_count: assists,
                demo_file_path: row.file_path.clone().unwrap_or_default(),
                kill_count: kills,
                death_count: deaths,
                collateral_kill_count: 0,
                name: row.file_name.clone(),
                map_name: row.map_name.clone(),
                source,
                r#type: demo_type,
                client_name: String::new(),
                duration: row.duration_seconds(),
                tick_count: row.duration_ticks,
                tickrate,
                frame_rate: tickrate,
                server_name: String::new(),
                analyze_date: row.imported_at.clone(),
                game_mode: row.game_mode.clone().unwrap_or_default(),
                is_ranked: row.is_ranked.unwrap_or_default(),
                comment: String::new(),
                tag_ids: Vec::new(),
                share_code: String::new(),
                date,
                banned_player_count: 0,
                team_a_name,
                team_b_name,
                team_a_score,
                team_b_score,
                five_kill_count: five_k,
                four_kill_count: four_k,
                three_kill_count: three_k,
                hltv_rating2: rating2,
                players,
            });
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 3. fetch-match-by-checksum
    // -----------------------------------------------------------------------
    pub fn fetch_match_by_checksum(
        &self,
        checksum: &str,
        library_path: Option<&str>,
    ) -> Result<CsdmMatch, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let Some(row) = find_match_by_checksum(&conn, checksum)? else {
            return Err(format!("Match '{checksum}' not found (ErrorCode 405)."));
        };
        build_full_csdm_match(&conn, &row)
    }

    // -----------------------------------------------------------------------
    // 4. fetch-2d-viewer-data
    // -----------------------------------------------------------------------
    pub fn fetch_2d_viewer_data(
        &self,
        payload: Fetch2dViewerDataPayload,
        library_path: Option<&str>,
    ) -> Result<CsdmViewer2dData, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let Some(row) = find_match_by_checksum(&conn, &payload.checksum)? else {
            return Err(format!(
                "Match '{}' not found (ErrorCode 405).",
                payload.checksum
            ));
        };
        let full = build_full_csdm_match(&conn, &row)?;
        let round = full
            .rounds
            .iter()
            .find(|r| r.number == payload.round_number)
            .cloned();
        if round.is_none() {
            return Err(format!(
                "Round {} not found (ErrorCode 403).",
                payload.round_number
            ));
        }

        let canonical = row.checksum();
        let side_by_steam: HashMap<String, i64> =
            load_round_player_sides(&conn, row.id, payload.round_number)?;
        let player_positions = load_round_player_positions(
            &conn,
            row.id,
            &canonical,
            payload.round_number,
            &side_by_steam,
        )?;
        let grenade_positions =
            load_round_grenade_positions(&conn, row.id, &canonical, payload.round_number)?;

        let kills: Vec<CsdmKill> = full
            .kills
            .into_iter()
            .filter(|k| k.round_number == payload.round_number)
            .collect();
        let shots: Vec<CsdmShot> = full
            .shots
            .into_iter()
            .filter(|s| s.round_number == payload.round_number)
            .collect();
        let bomb_planted = full
            .bombs_planted
            .into_iter()
            .find(|b| b.round_number == payload.round_number);
        let bomb_defused = full
            .bombs_defused
            .into_iter()
            .find(|b| b.round_number == payload.round_number);
        let bomb_exploded = full
            .bombs_exploded
            .into_iter()
            .find(|b| b.round_number == payload.round_number);

        let (he_grenades_explode, flashbangs_explode, smokes_start, decoys_start) =
            load_round_grenade_detonation_events(&conn, row.id, &canonical, payload.round_number)?;

        Ok(CsdmViewer2dData {
            player_positions,
            kills,
            round,
            shots,
            grenade_positions,
            inferno_positions: Vec::new(),
            hostages_pick_up_start: Vec::new(),
            hostages_picked_up: Vec::new(),
            hostage_positions: Vec::new(),
            bomb_exploded,
            bomb_planted,
            bomb_defused,
            bombs_defuse_start: Vec::new(),
            bombs_plant_start: Vec::new(),
            chicken_positions: Vec::new(),
            he_grenades_explode,
            flashbangs_explode,
            decoys_start,
            smokes_start,
            audio_file_path: None,
        })
    }

    // -----------------------------------------------------------------------
    // 5. fetch-match-heatmap-points (+ player / team heatmap points)
    // -----------------------------------------------------------------------
    pub fn fetch_match_heatmap_points(
        &self,
        filter: MatchHeatmapFilter,
        library_path: Option<&str>,
    ) -> Result<Vec<HeatmapPoint>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let Some(row) = find_match_by_checksum(&conn, &filter.checksum)? else {
            return Err(format!(
                "Match '{}' not found (ErrorCode 405).",
                filter.checksum
            ));
        };
        collect_match_heatmap_points(&conn, &row, &filter)
    }

    pub fn fetch_player_heatmap_points(
        &self,
        filter: PlayerHeatmapFilter,
        library_path: Option<&str>,
    ) -> Result<Vec<HeatmapPoint>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        if filter.map_name.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for row in load_match_rows(&conn)? {
            if row.map_name != filter.map_name {
                continue;
            }
            if !date_matches_range(
                &row.effective_date(),
                filter.start_date.as_deref(),
                filter.end_date.as_deref(),
            ) {
                continue;
            }
            let mf = MatchHeatmapFilter {
                checksum: row.checksum(),
                event: filter.event.clone(),
                rounds: Vec::new(),
                sides: filter.sides.clone(),
                steam_ids: vec![filter.steam_id.clone()],
                team_names: Vec::new(),
                radar_level: filter.radar_level.clone(),
                threshold_z: filter.threshold_z,
            };
            out.extend(collect_match_heatmap_points(&conn, &row, &mf)?);
        }
        Ok(out)
    }

    pub fn fetch_team_heatmap_points(
        &self,
        filter: TeamHeatmapFilter,
        library_path: Option<&str>,
    ) -> Result<Vec<HeatmapPoint>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        if filter.map_name.trim().is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for row in load_match_rows(&conn)? {
            if row.map_name != filter.map_name {
                continue;
            }
            if !date_matches_range(
                &row.effective_date(),
                filter.start_date.as_deref(),
                filter.end_date.as_deref(),
            ) {
                continue;
            }
            let mf = MatchHeatmapFilter {
                checksum: row.checksum(),
                event: filter.event.clone(),
                rounds: Vec::new(),
                sides: filter.sides.clone(),
                steam_ids: Vec::new(),
                team_names: vec![filter.team_name.clone()],
                radar_level: filter.radar_level.clone(),
                threshold_z: filter.threshold_z,
            };
            out.extend(collect_match_heatmap_points(&conn, &row, &mf)?);
        }
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 6. fetch-match-grenades-throw
    // -----------------------------------------------------------------------
    pub fn fetch_match_grenades_throw(
        &self,
        checksum: &str,
        library_path: Option<&str>,
    ) -> Result<Vec<CsdmGrenadeThrow>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let Some(row) = find_match_by_checksum(&conn, checksum)? else {
            return Err(format!("Match '{checksum}' not found (ErrorCode 405)."));
        };
        if !table_exists(&conn, "utility_events")? {
            return Ok(Vec::new());
        }
        let cols = table_columns(&conn, "utility_events")?;
        let sql = format!(
            "SELECT id,
                    round_number,
                    utility_type,
                    COALESCE({}, ''),
                    thrower_name,
                    thrower_team,
                    throw_tick,
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0),
                    {},
                    {},
                    {},
                    {},
                    {},
                    {},
                    COALESCE({}, '[]'),
                    COALESCE({}, '[]'),
                    {},
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0),
                    COALESCE({}, 0.0)
             FROM utility_events
             WHERE match_id = ?1
             ORDER BY round_number, throw_tick, id",
            opt_col(&cols, "utility_events", "thrower_steamid"),
            opt_col(&cols, "utility_events", "throw_x"),
            opt_col(&cols, "utility_events", "throw_y"),
            opt_col(&cols, "utility_events", "throw_z"),
            opt_col(&cols, "utility_events", "detonate_x"),
            opt_col(&cols, "utility_events", "detonate_y"),
            opt_col(&cols, "utility_events", "detonate_z"),
            opt_col(&cols, "utility_events", "land_x"),
            opt_col(&cols, "utility_events", "land_y"),
            opt_col(&cols, "utility_events", "land_z"),
            opt_col(&cols, "utility_events", "trajectory"),
            opt_col(&cols, "utility_events", "bounces"),
            opt_col(&cols, "utility_events", "projectile_entity_id"),
            opt_col(&cols, "utility_events", "throw_vel_x"),
            opt_col(&cols, "utility_events", "throw_vel_y"),
            opt_col(&cols, "utility_events", "throw_vel_z"),
            opt_col(&cols, "utility_events", "throw_yaw"),
            opt_col(&cols, "utility_events", "throw_pitch"),
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let throws = stmt
            .query_map([row.id], |r| {
                let id: i64 = r.get(0)?;
                let round_number: i64 = r.get(1)?;
                let utility_type: String = r.get(2)?;
                let thrower_steam_id: String = r.get(3)?;
                let thrower_name: String = r.get(4)?;
                let thrower_team: String = r.get(5)?;
                let tick: i64 = r.get(6)?;
                let tx: f64 = r.get(7)?;
                let ty: f64 = r.get(8)?;
                let tz: f64 = r.get(9)?;
                let dx: Option<f64> = r.get(10)?;
                let dy: Option<f64> = r.get(11)?;
                let dz: Option<f64> = r.get(12)?;
                let lx: Option<f64> = r.get(13)?;
                let ly: Option<f64> = r.get(14)?;
                let lz: Option<f64> = r.get(15)?;
                let traj_json: String = r.get(16)?;
                let bounces_json: String = r.get(17)?;
                let proj_id: Option<i64> = r.get(18)?;

                let traj_points: Vec<[f64; 4]> =
                    serde_json::from_str::<Vec<[f64; 4]>>(&traj_json).unwrap_or_default();
                let mut positions: Vec<Coordinates> = traj_points
                    .into_iter()
                    .filter(|p| p.iter().all(|v| v.is_finite()))
                    .map(|p| Coordinates {
                        x: p[1],
                        y: p[2],
                        z: p[3],
                    })
                    .collect();

                if positions.len() < 2 {
                    positions.clear();
                    if [tx, ty, tz].iter().all(|v| v.is_finite()) {
                        positions.push(Coordinates {
                            x: tx,
                            y: ty,
                            z: tz,
                        });
                    }
                    let bounce_pts: Vec<[f64; 4]> =
                        serde_json::from_str::<Vec<[f64; 4]>>(&bounces_json).unwrap_or_default();
                    for bp in bounce_pts {
                        if bp.iter().all(|v| v.is_finite()) {
                            positions.push(Coordinates {
                                x: bp[1],
                                y: bp[2],
                                z: bp[3],
                            });
                        }
                    }
                    if let (Some(x), Some(y)) = (dx.or(lx), dy.or(ly)) {
                        let z = dz.or(lz).unwrap_or(tz);
                        if [x, y, z].iter().all(|v| v.is_finite()) {
                            positions.push(Coordinates { x, y, z });
                        }
                    }
                }

                Ok(CsdmGrenadeThrow {
                    id: id.to_string(),
                    tick,
                    round_number,
                    projectile_id: proj_id
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| format!("event-{id}")),
                    grenade_name: utility_type_to_csdm_grenade(&utility_type).to_owned(),
                    positions,
                    thrower_steam_id,
                    thrower_name,
                    thrower_side: side_to_team_number(Some(&thrower_team)),
                    thrower_velocity_x: r.get(19)?,
                    thrower_velocity_y: r.get(20)?,
                    thrower_velocity_z: r.get(21)?,
                    thrower_yaw: r.get(22)?,
                    thrower_pitch: r.get(23)?,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        Ok(throws)
    }

    // -----------------------------------------------------------------------
    // 7. fetch-players-table
    // -----------------------------------------------------------------------
    pub fn fetch_players_table(
        &self,
        filter: Option<PlayersTableFilter>,
        library_path: Option<&str>,
    ) -> Result<Vec<CsdmPlayerTable>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let filter = filter.unwrap_or_default();
        if !table_exists(&conn, "players")? {
            return Ok(Vec::new());
        }
        let matches = load_match_rows(&conn)?
            .into_iter()
            .filter(|m| {
                date_matches_range(
                    &m.effective_date(),
                    filter.start_date.as_deref(),
                    filter.end_date.as_deref(),
                )
            })
            .collect::<Vec<_>>();
        if matches.is_empty() {
            return Ok(Vec::new());
        }

        let mut steam_ids: BTreeMap<String, (String, Option<String>, String)> = BTreeMap::new();
        let mut played = HashMap::<String, Vec<RawMatchRow>>::new();
        let player_cols = table_columns(&conn, "players")?;
        let avatar_expr = opt_col(&player_cols, "players", "avatar_url");
        let mut p_stmt = conn
            .prepare(&format!(
                "SELECT steamid, name, {avatar_expr} FROM players WHERE match_id = ?1"
            ))
            .map_err(|e| e.to_string())?;
        for m in &matches {
            let date = m.effective_date();
            let rows = p_stmt
                .query_map([m.id], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, Option<String>>(2)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                let (sid, name, avatar) = row.map_err(|e| e.to_string())?;
                played.entry(sid.clone()).or_default().push(m.clone());
                steam_ids
                    .entry(sid)
                    .and_modify(|entry| {
                        if date > entry.2 {
                            *entry = (
                                name.clone(),
                                avatar.clone().or(entry.1.clone()),
                                date.clone(),
                            );
                        }
                    })
                    .or_insert((name, avatar, date.clone()));
            }
        }

        let mut table = Vec::with_capacity(steam_ids.len());
        for (steam_id, (latest_name, avatar, last_match_date)) in steam_ids {
            let profile = self.compute_player_profile(
                &conn,
                &steam_id,
                Some(&latest_name),
                avatar,
                false,
                &played.remove(&steam_id).unwrap_or_default(),
            )?;
            table.push(CsdmPlayerTable {
                steam_id: profile.steam_id,
                name: profile.name,
                game: "CS2".into(),
                avatar: profile.avatar,
                match_count: profile.match_count,
                kill_count: profile.kill_count,
                assist_count: profile.assist_count,
                death_count: profile.death_count,
                headshot_count: profile.headshot_count,
                mvp_count: profile.mvp_count,
                headshot_percentage: profile.headshot_percentage,
                utility_damage: profile.utility_damage,
                average_damage_per_round: profile.average_damage_per_round,
                utility_damage_per_round: profile.average_utility_damage_per_round,
                rank: 0,
                kill_death_ratio: profile.kill_death_ratio,
                kast: profile.kast,
                three_kill_count: profile.three_kill_count,
                four_kill_count: profile.four_kill_count,
                five_kill_count: profile.five_kill_count,
                last_match_date,
                last_ban_date: None,
                is_community_banned: false,
                is_vac_banned: false,
                is_game_banned: false,
                hltv_rating: profile.hltv_rating,
                hltv_rating2: profile.hltv_rating2,
                average_time_to_damage: profile.average_time_to_damage,
                average_time_to_kill: profile.average_time_to_kill,
                comment: profile.comment,
                tag_ids: Vec::new(),
            });
        }
        table.sort_by(|a, b| {
            b.match_count
                .cmp(&a.match_count)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        Ok(table)
    }

    // -----------------------------------------------------------------------
    // 8. fetch-player-stats
    // -----------------------------------------------------------------------
    pub fn fetch_player_stats(
        &self,
        payload: FetchPlayerStatsPayload,
        library_path: Option<&str>,
    ) -> Result<CsdmPlayerProfile, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        if !table_exists(&conn, "players")? {
            return Err("Player not found (ErrorCode 406).".into());
        }
        let player_cols = table_columns(&conn, "players")?;
        let avatar_expr = opt_col(&player_cols, "p", "avatar_url");
        let meta: Option<(String, Option<String>)> = conn
            .query_row(
                &format!(
                    "SELECT p.name, {avatar_expr}
                     FROM players p JOIN matches m ON m.id = p.match_id
                     WHERE p.steamid = ?1
                     ORDER BY m.imported_at DESC, m.id DESC LIMIT 1"
                ),
                [&payload.steam_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let Some((name, avatar)) = meta else {
            return Err(format!(
                "Player '{}' not found (ErrorCode 406).",
                payload.steam_id
            ));
        };

        let matches = load_match_rows(&conn)?
            .into_iter()
            .filter(|m| m.matches_filter(&payload.filters))
            .collect::<Vec<_>>();
        self.compute_player_profile(
            &conn,
            &payload.steam_id,
            Some(&name),
            avatar,
            true,
            &matches,
        )
    }

    fn compute_player_profile(
        &self,
        conn: &Connection,
        steam_id: &str,
        fallback_name: Option<&str>,
        avatar: Option<String>,
        include_match_table: bool,
        candidate_matches: &[RawMatchRow],
    ) -> Result<CsdmPlayerProfile, String> {
        let mut played_matches: Vec<(RawMatchRow, CsdmMatch)> = Vec::new();
        for m in candidate_matches {
            let exists: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM players WHERE match_id = ?1 AND steamid = ?2",
                    params![m.id, steam_id],
                    |r| r.get(0),
                )
                .map_err(|e| e.to_string())?;
            if exists > 0 {
                let full = build_full_csdm_match(conn, m)?;
                played_matches.push((m.clone(), full));
            }
        }

        let name = played_matches
            .first()
            .and_then(|(_, fm)| {
                fm.players
                    .iter()
                    .find(|p| p.steam_id == steam_id)
                    .map(|p| p.name.clone())
            })
            .or_else(|| fallback_name.map(str::to_owned))
            .unwrap_or_else(|| steam_id.to_owned());

        let mut match_count = 0_i64;
        let mut won_matches = 0_i64;
        let mut lost_matches = 0_i64;
        let mut tied_matches = 0_i64;
        let mut round_count = 0_i64;
        let mut round_ct = 0_i64;
        let mut round_t = 0_i64;
        let mut kills = 0_i64;
        let mut deaths = 0_i64;
        let mut assists = 0_i64;
        let mut damage_health = 0_i64;
        let mut utility_damage = 0_i64;
        let mut hs_count = 0_i64;
        let mut first_kills = 0_i64;
        let mut first_deaths = 0_i64;
        let mut trade_kills = 0_i64;
        let mut bomb_plants = 0_i64;
        let mut bomb_defuses = 0_i64;
        let mut one_k = 0_i64;
        let mut two_k = 0_i64;
        let mut three_k = 0_i64;
        let mut four_k = 0_i64;
        let mut five_k = 0_i64;
        let mut kast_sum = 0.0_f64;
        let mut kast_n = 0_i64;
        let mut rating_sum = 0.0_f64;
        let mut rating_n = 0_i64;
        let mut opening_won = 0_i64;
        let mut opening_total = 0_i64;
        let mut opening_weapons: HashMap<String, i64> = HashMap::new();
        let mut map_acc: BTreeMap<String, CsdmMapStats> = BTreeMap::new();
        let mut last_matches = Vec::new();
        let mut charts_data = Vec::new();

        let has_prc = table_exists(conn, "player_round_combat")?;

        for (raw, full) in &played_matches {
            let Some(mp) = full.players.iter().find(|p| p.steam_id == steam_id) else {
                continue;
            };
            match_count += 1;
            kills += mp.kill_count;
            deaths += mp.death_count;
            assists += mp.assist_count;
            damage_health += mp.damage_health;
            utility_damage += mp.utility_damage;
            hs_count += mp.headshot_count;
            first_kills += mp.first_kill_count;
            first_deaths += mp.first_death_count;
            trade_kills += mp.trade_kill_count;
            bomb_plants += mp.bomb_planted_count;
            bomb_defuses += mp.bomb_defused_count;
            one_k += mp.one_kill_count;
            two_k += mp.two_kill_count;
            three_k += mp.three_kill_count;
            four_k += mp.four_kill_count;
            five_k += mp.five_kill_count;
            if mp.kast > 0.0 {
                kast_sum += mp.kast;
                kast_n += 1;
            }
            if mp.hltv_rating2 > 0.0 {
                rating_sum += mp.hltv_rating2;
                rating_n += 1;
            }

            let mut m_rounds = 0_i64;
            let mut m_ct = 0_i64;
            let mut m_t = 0_i64;
            let mut m_r_won = 0_i64;
            let mut m_r_lost = 0_i64;
            let mut m_r_won_ct = 0_i64;
            let mut m_r_won_t = 0_i64;
            if has_prc {
                let mut stmt = conn
                    .prepare(
                        "SELECT prc.round_number, prc.side, r.winner
                         FROM player_round_combat prc
                         LEFT JOIN rounds r ON r.match_id = prc.match_id AND r.round_number = prc.round_number
                         WHERE prc.match_id = ?1 AND prc.steamid = ?2",
                    )
                    .map_err(|e| e.to_string())?;
                let r_rows = stmt
                    .query_map(params![raw.id, steam_id], |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                        ))
                    })
                    .map_err(|e| e.to_string())?;
                for r_row in r_rows {
                    let (_, side, winner) = r_row.map_err(|e| e.to_string())?;
                    m_rounds += 1;
                    if side.as_deref() == Some("CT") {
                        m_ct += 1;
                    } else if side.as_deref() == Some("T") {
                        m_t += 1;
                    }
                    if let (Some(s), Some(w)) = (side.as_deref(), winner.as_deref()) {
                        if s == w {
                            m_r_won += 1;
                            if s == "CT" {
                                m_r_won_ct += 1;
                            } else if s == "T" {
                                m_r_won_t += 1;
                            }
                        } else {
                            m_r_lost += 1;
                        }
                    }
                }
            }
            if m_rounds == 0 {
                m_rounds = full.rounds.len() as i64;
            }
            round_count += m_rounds;
            round_ct += m_ct;
            round_t += m_t;

            // Match outcome for this player's team
            let outcome = if mp.team_name == full.team_a.name {
                full.team_a.score.cmp(&full.team_b.score)
            } else if mp.team_name == full.team_b.name {
                full.team_b.score.cmp(&full.team_a.score)
            } else {
                std::cmp::Ordering::Equal
            };
            match outcome {
                std::cmp::Ordering::Greater => won_matches += 1,
                std::cmp::Ordering::Less => lost_matches += 1,
                std::cmp::Ordering::Equal => tied_matches += 1,
            }

            // Opening duels per round
            let mut seen_rounds = HashSet::new();
            for k in &full.kills {
                if !seen_rounds.insert(k.round_number) {
                    continue;
                }
                if k.killer_steam_id == steam_id {
                    opening_won += 1;
                    opening_total += 1;
                    *opening_weapons.entry(k.weapon_name.clone()).or_insert(0) += 1;
                } else if k.victim_steam_id == steam_id {
                    opening_total += 1;
                }
            }

            let map_entry = map_acc
                .entry(full.map_name.clone())
                .or_insert_with(|| CsdmMapStats {
                    map_name: full.map_name.clone(),
                    match_count: 0,
                    win_count: 0,
                    lost_count: 0,
                    tied_count: 0,
                    round_count: 0,
                    round_count_as_t: 0,
                    round_count_as_ct: 0,
                    round_win_count: 0,
                    round_lost_count: 0,
                    round_win_count_as_ct: 0,
                    round_win_count_as_t: 0,
                    kill_death_ratio: 0.0,
                    average_damages_per_round: 0.0,
                    kast: 0.0,
                    headshot_percentage: 0.0,
                });
            map_entry.match_count += 1;
            match outcome {
                std::cmp::Ordering::Greater => map_entry.win_count += 1,
                std::cmp::Ordering::Less => map_entry.lost_count += 1,
                std::cmp::Ordering::Equal => map_entry.tied_count += 1,
            }
            map_entry.round_count += m_rounds;
            map_entry.round_count_as_ct += m_ct;
            map_entry.round_count_as_t += m_t;
            map_entry.round_win_count += m_r_won;
            map_entry.round_lost_count += m_r_lost;
            map_entry.round_win_count_as_ct += m_r_won_ct;
            map_entry.round_win_count_as_t += m_r_won_t;

            last_matches.push(CsdmLastMatch {
                checksum: full.checksum.clone(),
                game: "CS2".into(),
                date: full.date.clone(),
                score_team_a: full.team_a.score,
                score_team_b: full.team_b.score,
                map_name: full.map_name.clone(),
                winner_name: full.winner_name.clone(),
                focus_team_name: mp.team_name.clone(),
            });

            charts_data.push(CsdmPlayerChartsData {
                match_date: full.date.clone(),
                kill_death_ratio: mp.kill_death_ratio,
                average_damage_per_round: mp.average_damage_per_round,
                headshot_percentage: mp.headshot_percentage,
                kast: mp.kast,
                hltv_rating: mp.hltv_rating,
                hltv_rating2: mp.hltv_rating2,
                clutch_won_percentage: 0.0,
            });
        }

        charts_data.sort_by(|a, b| a.match_date.cmp(&b.match_date));

        let kd = if deaths > 0 {
            round2(kills as f64 / deaths as f64)
        } else {
            kills as f64
        };
        let adr = if round_count > 0 {
            round1(damage_health as f64 / round_count as f64)
        } else {
            0.0
        };
        let kpr = if round_count > 0 {
            round2(kills as f64 / round_count as f64)
        } else {
            0.0
        };
        let dpr = if round_count > 0 {
            round2(deaths as f64 / round_count as f64)
        } else {
            0.0
        };
        let udpr = if round_count > 0 {
            round1(utility_damage as f64 / round_count as f64)
        } else {
            0.0
        };
        let hs_pct = if kills > 0 {
            round1((hs_count as f64 / kills as f64) * 100.0)
        } else {
            0.0
        };
        let avg_kast = if kast_n > 0 {
            round1(kast_sum / kast_n as f64)
        } else {
            0.0
        };
        let avg_rating2 = if rating_n > 0 {
            round2(rating_sum / rating_n as f64)
        } else {
            0.0
        };

        for ms in map_acc.values_mut() {
            ms.kill_death_ratio = kd;
            ms.average_damages_per_round = adr;
            ms.kast = avg_kast;
            ms.headshot_percentage = hs_pct;
        }

        // Utility rollups from utility_events_supported / utility_events
        let (avg_blind, avg_flashed, avg_he_dmg, avg_smokes) =
            compute_player_utility_rollups(conn, steam_id, match_count)?;

        let (average_time_to_damage, average_time_to_kill) =
            if table_exists(conn, "player_match_stats")? {
                let pms_cols = table_columns(conn, "player_match_stats")?;
                if pms_cols.contains("time_to_damage_ms") && pms_cols.contains("time_to_kill_ms") {
                    let mut ttd_sum = 0.0_f64;
                    let mut ttd_n = 0_i64;
                    let mut ttk_sum = 0.0_f64;
                    let mut ttk_n = 0_i64;
                    for (raw, _) in &played_matches {
                        let res: Option<(Option<f64>, Option<f64>)> = conn
                            .query_row(
                                "SELECT time_to_damage_ms, time_to_kill_ms
                                 FROM player_match_stats
                                 WHERE match_id = ?1 AND steamid = ?2",
                                params![raw.id, steam_id],
                                |r| Ok((r.get(0)?, r.get(1)?)),
                            )
                            .optional()
                            .map_err(|e| e.to_string())?;
                        if let Some((ttd, ttk)) = res {
                            if let Some(v) = ttd.filter(|v| v.is_finite() && *v > 0.0) {
                                ttd_sum += v;
                                ttd_n += 1;
                            }
                            if let Some(v) = ttk.filter(|v| v.is_finite() && *v > 0.0) {
                                ttk_sum += v;
                                ttk_n += 1;
                            }
                        }
                    }
                    (
                        (ttd_n > 0).then(|| round1(ttd_sum / ttd_n as f64)),
                        (ttk_n > 0).then(|| round1(ttk_sum / ttk_n as f64)),
                    )
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            };

        let best_weapon = opening_weapons
            .into_iter()
            .max_by_key(|(_, c)| *c)
            .map(|(w, _)| w)
            .unwrap_or_else(|| "Unknown".into());
        let opening_pct = if opening_total > 0 {
            round1((opening_won as f64 / opening_total as f64) * 100.0)
        } else {
            0.0
        };

        let match_tables = if include_match_table {
            self.build_matches_table(
                conn,
                &FetchMatchesTablePayload {
                    steam_id: Some(steam_id.to_owned()),
                    ..Default::default()
                },
                candidate_matches,
            )?
        } else {
            Vec::new()
        };

        let comment = read_player_comment(conn, steam_id).unwrap_or_default();
        Ok(CsdmPlayerProfile {
            steam_id: steam_id.to_owned(),
            name,
            avatar,
            match_count,
            premier_rank: 0,
            competitive_rank: 0,
            comment,
            lost_match_count: lost_matches,
            tied_match_count: tied_matches,
            won_match_count: won_matches,
            round_count,
            round_count_as_ct: round_ct,
            round_count_as_t: round_t,
            kill_count: kills,
            death_count: deaths,
            assist_count: assists,
            damage_health,
            damage_armor: 0,
            average_damage_per_round: adr,
            average_kills_per_round: kpr,
            average_deaths_per_round: dpr,
            average_utility_damage_per_round: udpr,
            headshot_count: hs_count,
            headshot_percentage: hs_pct,
            mvp_count: 0,
            first_kill_count: first_kills,
            first_death_count: first_deaths,
            bomb_planted_count: bomb_plants,
            bomb_defused_count: bomb_defuses,
            kill_death_ratio: kd,
            kast: avg_kast,
            utility_damage,
            trade_kill_count: trade_kills,
            trade_death_count: 0,
            first_trade_kill_count: 0,
            first_trade_death_count: 0,
            one_kill_count: one_k,
            two_kill_count: two_k,
            three_kill_count: three_k,
            four_kill_count: four_k,
            five_kill_count: five_k,
            collateral_kill_count: 0,
            wallbang_kill_count: 0,
            hostage_rescued_count: 0,
            hltv_rating: avg_rating2,
            hltv_rating2: avg_rating2,
            wins_count: won_matches,
            last_ban_date: None,
            vac_ban_count: 0,
            game_ban_count: 0,
            is_community_banned: false,
            economy_ban: "none".into(),
            has_private_profile: false,
            inspect_weapon_count: 0,
            average_time_to_damage,
            average_time_to_kill,
            death_while_inspecting_weapon_count: 0,
            average_blind_time: avg_blind,
            average_enemies_flashed: avg_flashed,
            average_he_grenade_damage: avg_he_dmg,
            average_smokes_thrown_per_match: avg_smokes,
            opening_duels_stats: CsdmOpeningDuelsStats {
                success_percentage: opening_pct,
                trade_percentage: 0.0,
                best_weapon,
            },
            clutches: Vec::new(),
            enemy_count_per_rank: BTreeMap::new(),
            competitive_rank_history: Vec::new(),
            premier_rank_history: Vec::new(),
            maps_stats: map_acc.into_values().collect(),
            last_matches,
            matches: match_tables,
            charts_data,
            tag_ids: Vec::new(),
        })
    }

    // -----------------------------------------------------------------------
    // 9. fetch-teams-table
    // -----------------------------------------------------------------------
    pub fn fetch_teams_table(
        &self,
        filter: Option<TeamsTableFilter>,
        library_path: Option<&str>,
    ) -> Result<Vec<CsdmTeamTable>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let filter = filter.unwrap_or_default();
        let matches = load_match_rows(&conn)?
            .into_iter()
            .filter(|m| {
                date_matches_range(
                    &m.effective_date(),
                    filter.start_date.as_deref(),
                    filter.end_date.as_deref(),
                )
            })
            .collect::<Vec<_>>();
        // Build profiles from the team's own matches. Scanning every match for
        // every team multiplies full match decoding by the size of the library.
        let mut team_names = BTreeMap::<String, (String, Vec<RawMatchRow>)>::new();
        for m in &matches {
            let (ta, tb, _, _) = resolve_match_teams_and_scores(&conn, m)?;
            let same_team = ta.eq_ignore_ascii_case(&tb);
            for t in std::iter::once(ta).chain((!same_team).then_some(tb)) {
                if !t.is_empty() && t != "CT" && t != "T" {
                    team_names
                        .entry(t.to_lowercase())
                        .or_insert_with(|| (t, Vec::new()))
                        .1
                        .push(m.clone());
                }
            }
        }

        let mut out = Vec::new();
        for (team_name, played) in team_names.into_values() {
            let profile = self.compute_team_profile(&conn, &team_name, &played)?;
            if profile.match_count > 0 {
                let last_date = profile
                    .matches
                    .first()
                    .map(|m| m.date.clone())
                    .unwrap_or_default();
                out.push(CsdmTeamTable {
                    name: profile.name,
                    match_count: profile.match_count,
                    kill_count: profile.kill_count,
                    assist_count: profile.assist_count,
                    death_count: profile.death_count,
                    headshot_count: profile.headshot_count,
                    headshot_percentage: profile.headshot_percentage,
                    average_damage_per_round: profile.average_damage_per_round,
                    kill_death_ratio: profile.kill_death_ratio,
                    kast: profile.kast,
                    three_kill_count: profile.three_kill_count,
                    four_kill_count: profile.four_kill_count,
                    five_kill_count: profile.five_kill_count,
                    last_match_date: last_date,
                    hltv_rating: profile.hltv_rating,
                    hltv_rating2: profile.hltv_rating2,
                });
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(out)
    }

    // -----------------------------------------------------------------------
    // 10. fetch-team
    // -----------------------------------------------------------------------
    pub fn fetch_team(
        &self,
        payload: TeamFiltersPayload,
        library_path: Option<&str>,
    ) -> Result<CsdmTeamProfile, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let matches = load_match_rows(&conn)?
            .into_iter()
            .filter(|m| m.matches_filter(&payload.filters))
            .collect::<Vec<_>>();
        self.compute_team_profile(&conn, &payload.name, &matches)
    }

    fn compute_team_profile(
        &self,
        conn: &Connection,
        team_name: &str,
        candidate_matches: &[RawMatchRow],
    ) -> Result<CsdmTeamProfile, String> {
        let target = team_name.trim();
        if target.is_empty() {
            return Err("Team not found (ErrorCode 424).".into());
        }
        let mut canonical_name = target.to_owned();
        let mut matched: Vec<CsdmMatch> = Vec::new();
        for m in candidate_matches {
            let (a, b, _, _) = resolve_match_teams_and_scores(conn, m)?;
            if !a.eq_ignore_ascii_case(target) && !b.eq_ignore_ascii_case(target) {
                continue;
            }
            let full = build_full_csdm_match(conn, m)?;
            if full.team_a.name.eq_ignore_ascii_case(target) {
                canonical_name = full.team_a.name.clone();
                matched.push(full);
            } else if full.team_b.name.eq_ignore_ascii_case(target) {
                canonical_name = full.team_b.name.clone();
                matched.push(full);
            }
        }
        if matched.is_empty() {
            return Err(format!("Team '{target}' not found (ErrorCode 424)."));
        }

        let mut kills = 0_i64;
        let mut deaths = 0_i64;
        let mut assists = 0_i64;
        let mut damage = 0_i64;
        let mut hs_count = 0_i64;
        let mut one_k = 0_i64;
        let mut two_k = 0_i64;
        let mut three_k = 0_i64;
        let mut four_k = 0_i64;
        let mut five_k = 0_i64;
        let mut bomb_plants = 0_i64;
        let mut bomb_defuses = 0_i64;
        let mut kast_sum = 0.0_f64;
        let mut kast_n = 0_i64;
        let mut rating_sum = 0.0_f64;
        let mut rating_n = 0_i64;
        let mut won_matches = 0_i64;
        let mut lost_matches = 0_i64;
        let mut tied_matches = 0_i64;
        let mut round_count = 0_i64;
        let mut round_ct = 0_i64;
        let mut round_t = 0_i64;
        let mut side_stats = CsdmTeamMatchSideStats::default();
        let mut bombs_stats = CsdmTeamBombsStats::default();
        let mut eco_acc = CsdmTeamEconomyStats {
            team_name: canonical_name.clone(),
            ..Default::default()
        };
        let mut map_acc: BTreeMap<String, CsdmMapStats> = BTreeMap::new();
        let mut last_matches = Vec::new();

        for full in &matched {
            let is_a = full.team_a.name.eq_ignore_ascii_case(&canonical_name);
            let (our_team, opp_team) = if is_a {
                (&full.team_a, &full.team_b)
            } else {
                (&full.team_b, &full.team_a)
            };
            let outcome = our_team.score.cmp(&opp_team.score);
            match outcome {
                std::cmp::Ordering::Greater => won_matches += 1,
                std::cmp::Ordering::Less => lost_matches += 1,
                std::cmp::Ordering::Equal => tied_matches += 1,
            }
            side_stats.match_count += 1;
            if let Some(r1) = full.rounds.first() {
                let start_side = if is_a { r1.team_a_side } else { r1.team_b_side };
                if start_side == TEAM_CT {
                    side_stats.match_count_started_as_ct += 1;
                    match outcome {
                        std::cmp::Ordering::Greater => {
                            side_stats.match_won_count_started_as_ct += 1
                        }
                        std::cmp::Ordering::Equal => side_stats.match_tie_count_started_as_ct += 1,
                        _ => {}
                    }
                } else if start_side == TEAM_T {
                    side_stats.match_count_started_as_t += 1;
                    match outcome {
                        std::cmp::Ordering::Greater => side_stats.match_won_count_started_as_t += 1,
                        std::cmp::Ordering::Equal => side_stats.match_tie_count_started_as_t += 1,
                        _ => {}
                    }
                }
            }

            let mut m_r_ct = 0_i64;
            let mut m_r_t = 0_i64;
            let mut m_r_won = 0_i64;
            let mut m_r_lost = 0_i64;
            let mut m_r_won_ct = 0_i64;
            let mut m_r_won_t = 0_i64;
            for r in &full.rounds {
                round_count += 1;
                let our_side = if is_a { r.team_a_side } else { r.team_b_side };
                if our_side == TEAM_CT {
                    round_ct += 1;
                    m_r_ct += 1;
                } else if our_side == TEAM_T {
                    round_t += 1;
                    m_r_t += 1;
                }
                if r.winner_side != TEAM_UNASSIGNED && our_side != TEAM_UNASSIGNED {
                    if r.winner_side == our_side {
                        m_r_won += 1;
                        if our_side == TEAM_CT {
                            m_r_won_ct += 1;
                        } else if our_side == TEAM_T {
                            m_r_won_t += 1;
                        }
                    } else {
                        m_r_lost += 1;
                    }
                }
            }

            for p in full
                .players
                .iter()
                .filter(|p| p.team_name.eq_ignore_ascii_case(&canonical_name))
            {
                kills += p.kill_count;
                deaths += p.death_count;
                assists += p.assist_count;
                damage += p.damage_health;
                hs_count += p.headshot_count;
                one_k += p.one_kill_count;
                two_k += p.two_kill_count;
                three_k += p.three_kill_count;
                four_k += p.four_kill_count;
                five_k += p.five_kill_count;
                bomb_plants += p.bomb_planted_count;
                bomb_defuses += p.bomb_defused_count;
                if p.kast > 0.0 {
                    kast_sum += p.kast;
                    kast_n += 1;
                }
                if p.hltv_rating2 > 0.0 {
                    rating_sum += p.hltv_rating2;
                    rating_n += 1;
                }
            }

            bombs_stats.plant_count += bomb_plants;
            if let Some(te) = full
                .teams_economy_stats
                .iter()
                .find(|e| e.team_name.eq_ignore_ascii_case(&canonical_name))
            {
                accumulate_team_economy(&mut eco_acc, te);
            }

            let map_entry = map_acc
                .entry(full.map_name.clone())
                .or_insert_with(|| CsdmMapStats {
                    map_name: full.map_name.clone(),
                    match_count: 0,
                    win_count: 0,
                    lost_count: 0,
                    tied_count: 0,
                    round_count: 0,
                    round_count_as_t: 0,
                    round_count_as_ct: 0,
                    round_win_count: 0,
                    round_lost_count: 0,
                    round_win_count_as_ct: 0,
                    round_win_count_as_t: 0,
                    kill_death_ratio: 0.0,
                    average_damages_per_round: 0.0,
                    kast: 0.0,
                    headshot_percentage: 0.0,
                });
            map_entry.match_count += 1;
            match outcome {
                std::cmp::Ordering::Greater => map_entry.win_count += 1,
                std::cmp::Ordering::Less => map_entry.lost_count += 1,
                std::cmp::Ordering::Equal => map_entry.tied_count += 1,
            }
            map_entry.round_count += full.rounds.len() as i64;
            map_entry.round_count_as_ct += m_r_ct;
            map_entry.round_count_as_t += m_r_t;
            map_entry.round_win_count += m_r_won;
            map_entry.round_lost_count += m_r_lost;
            map_entry.round_win_count_as_ct += m_r_won_ct;
            map_entry.round_win_count_as_t += m_r_won_t;

            last_matches.push(CsdmLastMatch {
                checksum: full.checksum.clone(),
                game: "CS2".into(),
                date: full.date.clone(),
                score_team_a: full.team_a.score,
                score_team_b: full.team_b.score,
                map_name: full.map_name.clone(),
                winner_name: full.winner_name.clone(),
                focus_team_name: canonical_name.clone(),
            });
        }

        let kd = if deaths > 0 {
            round2(kills as f64 / deaths as f64)
        } else {
            kills as f64
        };
        let adr = if round_count > 0 {
            round1(damage as f64 / (round_count as f64 * 5.0).max(1.0))
        } else {
            0.0
        };
        let kpr = if round_count > 0 {
            round2(kills as f64 / round_count as f64)
        } else {
            0.0
        };
        let dpr = if round_count > 0 {
            round2(deaths as f64 / round_count as f64)
        } else {
            0.0
        };
        let hs_pct = if kills > 0 {
            round1((hs_count as f64 / kills as f64) * 100.0)
        } else {
            0.0
        };
        let avg_kast = if kast_n > 0 {
            round1(kast_sum / kast_n as f64)
        } else {
            0.0
        };
        let avg_rating2 = if rating_n > 0 {
            round2(rating_sum / rating_n as f64)
        } else {
            0.0
        };
        for ms in map_acc.values_mut() {
            ms.kill_death_ratio = kd;
            ms.average_damages_per_round = adr;
            ms.kast = avg_kast;
            ms.headshot_percentage = hs_pct;
        }

        let match_tables = self.build_matches_table(
            conn,
            &FetchMatchesTablePayload {
                team_name: Some(canonical_name.clone()),
                ..Default::default()
            },
            candidate_matches,
        )?;

        Ok(CsdmTeamProfile {
            name: canonical_name,
            assist_count: assists,
            average_damage_per_round: adr,
            average_deaths_per_round: dpr,
            average_kills_per_round: kpr,
            bomb_defused_count: bomb_defuses,
            bomb_planted_count: bomb_plants,
            death_count: deaths,
            five_kill_count: five_k,
            four_kill_count: four_k,
            headshot_count: hs_count,
            headshot_percentage: hs_pct,
            hostage_rescued_count: 0,
            kast: avg_kast,
            hltv_rating: avg_rating2,
            hltv_rating2: avg_rating2,
            kill_count: kills,
            collateral_kill_count: 0,
            wallbang_kill_count: 0,
            kill_death_ratio: kd,
            lost_match_count: lost_matches,
            match_count: matched.len() as i64,
            one_kill_count: one_k,
            round_count,
            round_count_as_ct: round_ct,
            round_count_as_t: round_t,
            three_kill_count: three_k,
            tied_match_count: tied_matches,
            two_kill_count: two_k,
            won_match_count: won_matches,
            clutches: Vec::new(),
            maps_stats: map_acc.into_values().collect(),
            last_matches,
            matches: match_tables,
            economy_stats: eco_acc,
            side_stats,
            bombs_stats,
        })
    }

    // -----------------------------------------------------------------------
    // Unified protocol router (`csdm_request`)
    // -----------------------------------------------------------------------
    pub fn request(
        &self,
        name: &str,
        payload: Option<Value>,
        settings: Value,
    ) -> Result<Value, String> {
        self.request_with_library(name, payload, settings, None)
    }

    pub fn request_with_library(
        &self,
        name: &str,
        payload: Option<Value>,
        settings: Value,
        library_path: Option<&str>,
    ) -> Result<Value, String> {
        match name {
            "connect-database" => {
                if payload.is_some_and(|value| !value.is_null()) {
                    return Err(
                        "External CS Demo Manager database settings are not supported by this Tauri port."
                            .to_owned(),
                    );
                }
                self.database()?;
                Ok(Value::Null)
            }
            "init-application" => {
                serde_json::to_value(self.init_application(settings, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-matches-table" => {
                let parsed = match payload {
                    Some(v) if !v.is_null() => Some(
                        serde_json::from_value::<FetchMatchesTablePayload>(v)
                            .map_err(|e| format!("Invalid fetch-matches-table payload: {e}"))?,
                    ),
                    _ => None,
                };
                serde_json::to_value(self.fetch_matches_table(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-match-by-checksum" => {
                let checksum = extract_checksum_arg(payload)?;
                serde_json::to_value(self.fetch_match_by_checksum(&checksum, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-2d-viewer-data" => {
                let parsed: Fetch2dViewerDataPayload =
                    serde_json::from_value(payload.ok_or("Missing fetch-2d-viewer-data payload")?)
                        .map_err(|e| format!("Invalid fetch-2d-viewer-data payload: {e}"))?;
                serde_json::to_value(self.fetch_2d_viewer_data(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-match-heatmap-points" => {
                let parsed: MatchHeatmapFilter = serde_json::from_value(
                    payload.ok_or("Missing fetch-match-heatmap-points payload")?,
                )
                .map_err(|e| format!("Invalid fetch-match-heatmap-points payload: {e}"))?;
                serde_json::to_value(self.fetch_match_heatmap_points(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-player-heatmap-points" => {
                let parsed: PlayerHeatmapFilter = serde_json::from_value(
                    payload.ok_or("Missing fetch-player-heatmap-points payload")?,
                )
                .map_err(|e| format!("Invalid fetch-player-heatmap-points payload: {e}"))?;
                serde_json::to_value(self.fetch_player_heatmap_points(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-team-heatmap-points" => {
                let parsed: TeamHeatmapFilter = serde_json::from_value(
                    payload.ok_or("Missing fetch-team-heatmap-points payload")?,
                )
                .map_err(|e| format!("Invalid fetch-team-heatmap-points payload: {e}"))?;
                serde_json::to_value(self.fetch_team_heatmap_points(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-match-grenades-throw" => {
                let checksum = extract_checksum_arg(payload)?;
                serde_json::to_value(self.fetch_match_grenades_throw(&checksum, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-players-table" => {
                let parsed = match payload {
                    Some(v) if !v.is_null() => Some(
                        serde_json::from_value::<PlayersTableFilter>(v)
                            .map_err(|e| format!("Invalid fetch-players-table payload: {e}"))?,
                    ),
                    _ => None,
                };
                serde_json::to_value(self.fetch_players_table(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-player-stats" => {
                let parsed: FetchPlayerStatsPayload =
                    serde_json::from_value(payload.ok_or("Missing fetch-player-stats payload")?)
                        .map_err(|e| format!("Invalid fetch-player-stats payload: {e}"))?;
                serde_json::to_value(self.fetch_player_stats(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-teams-table" => {
                let parsed = match payload {
                    Some(v) if !v.is_null() => Some(
                        serde_json::from_value::<TeamsTableFilter>(v)
                            .map_err(|e| format!("Invalid fetch-teams-table payload: {e}"))?,
                    ),
                    _ => None,
                };
                serde_json::to_value(self.fetch_teams_table(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "fetch-team" => {
                let parsed: TeamFiltersPayload =
                    serde_json::from_value(payload.ok_or("Missing fetch-team payload")?)
                        .map_err(|e| format!("Invalid fetch-team payload: {e}"))?;
                serde_json::to_value(self.fetch_team(parsed, library_path)?)
                    .map_err(|e| e.to_string())
            }
            "update-player-comment" => {
                let obj = payload
                    .as_ref()
                    .and_then(Value::as_object)
                    .ok_or("Missing update-player-comment payload")?;
                let steam_id = obj
                    .get("steamId")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or("Missing steamId in update-player-comment payload")?;
                let comment = obj
                    .get("comment")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let (conn, _) = self.open_for_write(library_path)?;
                save_player_comment(&conn, steam_id, comment)?;
                Ok(Value::Null)
            }
            "search-players" => {
                let obj = payload.as_ref().and_then(Value::as_object);
                let query = obj
                    .and_then(|m| m.get("steamIdOrName"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let ignored: std::collections::HashSet<String> = obj
                    .and_then(|m| m.get("ignoredSteamIds"))
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .map(ToOwned::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let (conn, _, _) = self.open_for_read(library_path)?;
                let results = search_local_players(&conn, query, &ignored)?;
                serde_json::to_value(results).map_err(|e| e.to_string())
            }
            "write-base64-file" => {
                let obj = payload
                    .as_ref()
                    .and_then(Value::as_object)
                    .ok_or("Missing write-base64-file payload")?;
                let file_path = obj
                    .get("filePath")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .ok_or("Missing filePath in write-base64-file payload")?;
                let data = obj
                    .get("data")
                    .and_then(Value::as_str)
                    .ok_or("Missing data in write-base64-file payload")?;
                let bytes = decode_base64_bytes(data)?;
                let target = Path::new(file_path);
                if let Some(parent) = target.parent()
                    && !parent.as_os_str().is_empty()
                {
                    fs::create_dir_all(parent)
                        .map_err(|e| format!("Could not create export folder: {e}"))?;
                }
                fs::write(target, &bytes)
                    .map_err(|e| format!("Could not write exported file: {e}"))?;
                Ok(Value::Null)
            }
            "fetch-player-sprays" => Err(
                "Spray analysis requires weapon recoil samples that this library does not record."
                    .into(),
            ),
            _ => Err(format!(
                "Not available yet: CS Demo Manager request '{name}' has not been ported to the Rust backend."
            )),
        }
    }

    // -----------------------------------------------------------------------
    // CsThrowBack Grenade Tools & Queue-for-Capture
    // -----------------------------------------------------------------------
    pub fn resolve_source_match(
        &self,
        checksum: &str,
        library_path: Option<&str>,
    ) -> Result<ResolvedSourceMatch, String> {
        let (conn, path_buf, writable) = self.open_for_read(library_path)?;
        let Some(row) = find_match_by_checksum(&conn, checksum)? else {
            return Err(format!("Match '{checksum}' was not found in this library."));
        };
        let path_str = path_buf.to_string_lossy().into_owned();
        let detail =
            crate::library::get_match_detail(&path_str, row.id).map_err(|e| e.to_string())?;
        let csdm_match = build_full_csdm_match(&conn, &row)?;
        Ok(ResolvedSourceMatch {
            library_path: path_str,
            match_id: row.id,
            canonical_checksum: row.checksum(),
            writable,
            detail,
            csdm_match,
        })
    }

    pub fn utility_events(
        &self,
        filter: &EventFilter,
        library_path: Option<&str>,
    ) -> Result<Vec<UtilityEventSummary>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        if !view_or_table_exists(&conn, "utility_events_supported")?
            || !table_columns(&conn, "utility_events")?.contains("thrower_steamid")
        {
            return Ok(Vec::new());
        }
        queries::query_events(&conn, filter).map_err(|e| e.to_string())
    }

    pub fn utility_inspector_detail(
        &self,
        event_id: i64,
        library_path: Option<&str>,
    ) -> Result<UtilityInspectorPayload, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let detail = queries::get_event_detail(&conn, event_id).map_err(|e| e.to_string())?;

        let lookup_callout = |cid: Option<&str>| -> Result<Option<String>, String> {
            let Some(id) = cid else {
                return Ok(None);
            };
            if !table_exists(&conn, "callouts")? {
                return Ok(Some(id.to_owned()));
            }
            let found: Option<String> = conn
                .query_row(
                    "SELECT display_name FROM callouts WHERE id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            Ok(found.or_else(|| Some(id.to_owned())))
        };

        let throw_callout_name = lookup_callout(detail.throw_callout_id.as_deref())?;
        let landing_callout_name = lookup_callout(detail.landing_callout_id.as_deref())?;

        let collection_ids = if table_exists(&conn, "collection_events")? {
            let mut stmt = conn
                .prepare("SELECT collection_id FROM collection_events WHERE event_id = ?1 ORDER BY collection_id")
                .map_err(|e| e.to_string())?;
            stmt.query_map([event_id], |r| r.get::<_, i64>(0))
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?
        } else {
            Vec::new()
        };

        Ok(UtilityInspectorPayload {
            detail,
            throw_callout_name,
            landing_callout_name,
            collection_ids,
        })
    }

    pub fn queue_utility_for_capture(
        &self,
        event_ids: Vec<i64>,
        group_utility_sets: bool,
        utility_set_window: Option<f64>,
        output_dir: Option<String>,
        library_path: Option<&str>,
    ) -> Result<QueuedCaptureJobReceipt, String> {
        let (conn, db) = self.open_for_write(library_path)?;
        if event_ids.is_empty() {
            return Err("Select at least one grenade throw to queue for capture.".into());
        }
        let window_secs = utility_set_window.unwrap_or(12.0).clamp(0.0, 60.0);
        let final_ids = if group_utility_sets {
            queries::expand_utility_set_event_ids(&conn, &event_ids, window_secs)
                .map_err(|e| e.to_string())?
        } else {
            let mut seen = HashSet::new();
            event_ids
                .iter()
                .copied()
                .filter(|id| seen.insert(*id))
                .collect()
        };
        drop(conn);
        let resolved_output = output_dir
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| self.root.join("captures").to_string_lossy().into_owned());

        let jobs = CaptureQueueStore::open(&db)?.enqueue_event_ids(
            &db,
            &final_ids,
            Default::default(),
            &BatchEnqueueOptions {
                batch_root: PathBuf::from(&resolved_output),
                runtime_tier: Default::default(),
                demo_network_protocol: None,
                keep_raw_on_crash: true,
            },
        )?;
        let job_id = jobs.first().ok_or("No capture jobs were created.")?.id;

        Ok(QueuedCaptureJobReceipt {
            job_id,
            job_ids: jobs.iter().map(|job| job.id).collect(),
            event_ids: final_ids,
            requested_event_ids: event_ids,
            status: "queued".into(),
            output_dir: resolved_output,
            writable_library: true,
        })
    }

    pub fn utility_capture_jobs(
        &self,
        library_path: Option<&str>,
    ) -> Result<Vec<UtilityCaptureJob>, String> {
        let (conn, _, _) = self.open_for_read(library_path)?;
        let mut jobs = Vec::new();
        if table_exists(&conn, "capture_jobs")? && table_exists(&conn, "capture_queue_items")? {
            let mut stmt = conn
                .prepare(
                    "SELECT j.id,j.status,j.job_root,j.last_error,j.created_at,
                    AVG(CASE WHEN i.status IN ('captured','qc_passed') THEN 1.0 ELSE 0.0 END),
                    json_group_array(DISTINCT i.event_id)
                 FROM capture_jobs j JOIN capture_queue_items i ON i.job_id=j.id
                 GROUP BY j.id ORDER BY j.id DESC LIMIT 100",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    let ids: String = r.get(6)?;
                    let event_ids = serde_json::from_str(&ids).map_err(|e| {
                        rusqlite::Error::FromSqlConversionFailure(
                            6,
                            rusqlite::types::Type::Text,
                            Box::new(e),
                        )
                    })?;
                    Ok(UtilityCaptureJob {
                        id: r.get(0)?,
                        status: r.get(1)?,
                        output_dir: r.get(2)?,
                        error: r.get(3)?,
                        created_at: r.get(4)?,
                        progress: r.get(5)?,
                        event_ids,
                        legacy_render_job_id: None,
                        settings: None,
                    })
                })
                .map_err(|e| e.to_string())?;
            jobs = rows.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
        }
        // Preserve pre-batch history without mapping its IDs to unrelated live jobs.
        if table_exists(&conn, "render_jobs")? {
            for job in queries::list_render_jobs(&conn).map_err(|e| e.to_string())? {
                jobs.push(UtilityCaptureJob {
                    id: job.id.saturating_neg(),
                    legacy_render_job_id: Some(job.id),
                    status: job.status,
                    progress: job.progress,
                    event_ids: job.event_ids,
                    output_dir: job.output_dir,
                    error: job.error,
                    created_at: job.created_at,
                    settings: Some(job.settings),
                });
            }
        }
        Ok(jobs)
    }
}

// ---------------------------------------------------------------------------
// Internal Builders for Match / Positions / Heatmap / Rollups
// ---------------------------------------------------------------------------

fn map_from_calibration(name: &str, cal: &MapCalibration) -> CsdmMap {
    CsdmMap {
        id: name.to_owned(),
        name: name.to_owned(),
        game: "CS2".into(),
        pos_x: cal.pos_x,
        pos_y: cal.pos_y,
        threshold_z: cal.threshold_z.unwrap_or(0.0),
        scale: cal.scale,
        radar_size: RADAR_SIZE as i64,
        radar_file_path: None,
        lower_radar_file_path: None,
        thumbnail_file_path: None,
    }
}

fn extract_checksum_arg(payload: Option<Value>) -> Result<String, String> {
    match payload {
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(s),
        Some(Value::Object(mut map)) => map
            .remove("checksum")
            .and_then(|v| v.as_str().map(str::to_owned))
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| "Missing match checksum".into()),
        _ => Err("Missing match checksum".into()),
    }
}

fn resolve_match_teams_and_scores(
    conn: &Connection,
    row: &RawMatchRow,
) -> Result<(String, String, i64, i64), String> {
    let mut name_a = row.team_a_name.clone().filter(|s| !s.trim().is_empty());
    let mut name_b = row.team_b_name.clone().filter(|s| !s.trim().is_empty());

    // Check players.clan_name + stable_team or player_teams if team names are unset
    let player_cols = table_columns(conn, "players")?;
    let has_stable = player_cols.contains("stable_team");
    if (name_a.is_none() || name_b.is_none()) && has_stable && player_cols.contains("clan_name") {
        let mut stmt = conn
            .prepare(
                "SELECT stable_team, clan_name FROM players
                 WHERE match_id = ?1 AND stable_team IN ('A','B') AND clan_name IS NOT NULL AND TRIM(clan_name) != ''",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (letter, clan) = item.map_err(|e| e.to_string())?;
            if letter == "A" && name_a.is_none() {
                name_a = Some(clan);
            } else if letter == "B" && name_b.is_none() {
                name_b = Some(clan);
            }
        }
    }

    let has_prc_stable = table_columns(conn, "player_round_combat")?.contains("stable_team")
        && conn
            .query_row(
                "SELECT COUNT(*) FROM player_round_combat WHERE match_id = ?1 AND stable_team IN ('A','B')",
                [row.id],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0)
            > 0;

    let round_cols = table_columns(conn, "rounds")?;
    let has_round_ab = round_cols.contains("team_a_side") && round_cols.contains("team_b_side");
    let mut calc_a_score = None;
    let mut calc_b_score = None;
    if has_round_ab {
        let mut stmt = conn
            .prepare("SELECT winner, team_a_side, team_b_side FROM rounds WHERE match_id = ?1")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, Option<String>>(0)?,
                    r.get::<_, Option<String>>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let (mut sa, mut sb, mut seen_any) = (0_i64, 0_i64, false);
        for item in rows {
            let (winner, a_side, b_side) = item.map_err(|e| e.to_string())?;
            if a_side.is_some() || b_side.is_some() {
                seen_any = true;
            }
            if let Some(w) = winner.as_deref() {
                if a_side.as_deref() == Some(w) {
                    sa += 1;
                } else if b_side.as_deref() == Some(w) {
                    sb += 1;
                }
            }
        }
        if seen_any {
            calc_a_score = Some(sa);
            calc_b_score = Some(sb);
        }
    }

    let final_a_name = name_a.unwrap_or_else(|| {
        if has_prc_stable || calc_a_score.is_some() {
            "Team A".into()
        } else {
            "CT".into()
        }
    });
    let final_b_name = name_b.unwrap_or_else(|| {
        if has_prc_stable || calc_b_score.is_some() {
            "Team B".into()
        } else {
            "T".into()
        }
    });
    let final_a_score = row.team_a_score.or(calc_a_score).unwrap_or(row.score_ct);
    let final_b_score = row.team_b_score.or(calc_b_score).unwrap_or(row.score_t);
    Ok((final_a_name, final_b_name, final_a_score, final_b_score))
}

fn load_round_player_sides(
    conn: &Connection,
    match_id: i64,
    round_number: i64,
) -> Result<HashMap<String, i64>, String> {
    let mut out = HashMap::new();
    if table_exists(conn, "player_round_combat")? {
        let mut stmt = conn
            .prepare(
                "SELECT steamid, side FROM player_round_combat WHERE match_id = ?1 AND round_number = ?2",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_id, round_number], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for row in rows {
            let (sid, side) = row.map_err(|e| e.to_string())?;
            out.insert(sid, side_to_team_number(side.as_deref()));
        }
    }
    Ok(out)
}

fn load_round_player_positions(
    conn: &Connection,
    match_id: i64,
    checksum: &str,
    round_number: i64,
    side_by_steam: &HashMap<String, i64>,
) -> Result<Vec<CsdmPlayerPosition>, String> {
    // 1. Prefer v13/Wave 4A packed_player_positions little-endian BLOBs when populated
    if table_exists(conn, "packed_player_positions")? {
        let cols = table_columns(conn, "packed_player_positions")?;
        let fmt_col = if cols.contains("format_version") {
            "COALESCE(format_version, 1)"
        } else {
            "1"
        };
        let st_ticks_col = if cols.contains("state_ticks_blob") {
            "COALESCE(state_ticks_blob, X'')"
        } else {
            "X''"
        };
        let st_blob_col = if cols.contains("state_blob") {
            "COALESCE(state_blob, X'')"
        } else {
            "X''"
        };
        let sql = format!(
            "SELECT steamid, name, {fmt_col}, sample_count, ticks_blob, x_blob, y_blob, z_blob, yaw_blob, flags_blob, {st_ticks_col}, {st_blob_col}
             FROM packed_player_positions
             WHERE match_id = ?1 AND round_number = ?2
             ORDER BY steamid"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_id, round_number], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Vec<u8>>(4)?,
                    r.get::<_, Vec<u8>>(5)?,
                    r.get::<_, Vec<u8>>(6)?,
                    r.get::<_, Vec<u8>>(7)?,
                    r.get::<_, Vec<u8>>(8)?,
                    r.get::<_, Vec<u8>>(9)?,
                    r.get::<_, Vec<u8>>(10)?,
                    r.get::<_, Vec<u8>>(11)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut packed = Vec::new();
        for row in rows {
            let (
                steamid,
                name,
                format_version,
                count_i64,
                ticks_b,
                x_b,
                y_b,
                z_b,
                yaw_b,
                flags_b,
                state_ticks_b,
                state_b,
            ) = row.map_err(|e| e.to_string())?;
            let count = usize::try_from(count_i64.max(0)).unwrap_or(0);
            if count == 0 {
                continue;
            }
            let default_side = side_by_steam
                .get(&steamid)
                .copied()
                .unwrap_or(TEAM_UNASSIGNED);

            // Try Wave 4A format_version = 1 zigzag+LEB128 delta streams first
            let varint_decoded =
                if format_version == 1 && flags_b.len() == count && state_b.len() % 4 == 0 {
                    let state_count = state_b.len() / 4;
                    match (
                        decode_delta_i64_stream(&ticks_b, count),
                        decode_delta_i64_stream(&x_b, count),
                        decode_delta_i64_stream(&y_b, count),
                        decode_delta_i64_stream(&z_b, count),
                        decode_delta_i64_stream(&yaw_b, count),
                        decode_delta_i64_stream(&state_ticks_b, state_count),
                    ) {
                        (Ok(ticks), Ok(xs), Ok(ys), Ok(zs), Ok(yaws), Ok(st_ticks)) => {
                            Some((ticks, xs, ys, zs, yaws, st_ticks))
                        }
                        _ => None,
                    }
                } else {
                    None
                };

            if let Some((ticks, xs_q, ys_q, zs_q, yaws_q, st_ticks)) = varint_decoded {
                let mut states = Vec::with_capacity(st_ticks.len());
                for (idx, chunk) in state_b.chunks_exact(4).enumerate() {
                    let sflags = chunk[0];
                    let side_code = chunk[1];
                    let health_raw = i16::from_le_bytes([chunk[2], chunk[3]]);
                    let st_alive = ((sflags & PACKED_FLAG_ALIVE_KNOWN) != 0)
                        .then_some((sflags & PACKED_FLAG_ALIVE_VALUE) != 0);
                    let st_health =
                        ((sflags & PACKED_FLAG_HEALTH_KNOWN) != 0).then_some(i64::from(health_raw));
                    states.push((st_ticks[idx], st_alive, st_health, side_code));
                }
                let mut state_idx = 0_usize;
                for i in 0..count {
                    let tick = ticks[i];
                    while state_idx + 1 < states.len() && states[state_idx + 1].0 <= tick {
                        state_idx += 1;
                    }
                    let flags = flags_b[i];
                    let alive_from_flags = ((flags & PACKED_FLAG_ALIVE_KNOWN) != 0)
                        .then_some((flags & PACKED_FLAG_ALIVE_VALUE) != 0);
                    let side_code_flags = (flags & PACKED_FLAG_SIDE_MASK) >> PACKED_FLAG_SIDE_SHIFT;
                    let (alive_opt, health_opt, side_val) =
                        if let Some(&(_, st_alive, st_health, st_side)) = states.get(state_idx) {
                            let side = if side_code_flags != 0 {
                                decode_packed_side_code(side_code_flags, default_side)
                            } else {
                                decode_packed_side_code(st_side, default_side)
                            };
                            let health = if (flags & PACKED_FLAG_HEALTH_KNOWN) != 0 {
                                st_health
                            } else {
                                None
                            };
                            (alive_from_flags.or(st_alive), health, side)
                        } else {
                            (
                                alive_from_flags,
                                None,
                                decode_packed_side_code(side_code_flags, default_side),
                            )
                        };
                    let is_alive = alive_opt.unwrap_or(true);
                    let health = health_opt.unwrap_or(if is_alive { 100 } else { 0 });
                    let yaw = if (flags & PACKED_FLAG_YAW_KNOWN) != 0 {
                        yaws_q[i] as f64 / PACKED_YAW_ANGLE_SCALE
                    } else {
                        0.0
                    };
                    packed.push(CsdmPlayerPosition {
                        id: format!("{tick}-{steamid}"),
                        match_checksum: checksum.to_owned(),
                        tick,
                        frame: tick,
                        round_number,
                        is_alive,
                        x: xs_q[i] as f64 / PACKED_POSITION_COORD_SCALE,
                        y: ys_q[i] as f64 / PACKED_POSITION_COORD_SCALE,
                        z: zs_q[i] as f64 / PACKED_POSITION_COORD_SCALE,
                        yaw,
                        flash_duration_remaining: 0.0,
                        side: side_val,
                        money: 0,
                        health,
                        armor: 0,
                        has_helmet: false,
                        has_bomb: false,
                        has_defuse_kit: false,
                        is_ducking: false,
                        is_airborne: false,
                        is_scoping: false,
                        is_defusing: false,
                        is_planting: false,
                        is_grabbing_hostage: false,
                        active_weapon_name: "World".into(),
                        equipments: String::new(),
                        grenades: String::new(),
                        pistols: String::new(),
                        smgs: String::new(),
                        rifles: String::new(),
                        heavy: String::new(),
                        player_steam_id: steamid.clone(),
                        player_name: name.clone(),
                    });
                }
                continue;
            }

            // Fallback: fixed-width little-endian i32/i64 ticks + f32/f64 coordinate arrays
            let ticks = decode_packed_ticks(&ticks_b, count);
            let xs = decode_packed_scalars(&x_b, count);
            let ys = decode_packed_scalars(&y_b, count);
            let zs = decode_packed_scalars(&z_b, count);
            let yaws = decode_packed_scalars(&yaw_b, count);
            if ticks.len() != count || xs.len() != count || ys.len() != count || zs.len() != count {
                continue;
            }
            for i in 0..count {
                let flag = flags_b.get(i).copied().unwrap_or(1);
                let is_alive = (flag & 0x01) != 0;
                let is_ducking = (flag & 0x02) != 0;
                let is_airborne = (flag & 0x04) != 0;
                let flag_side = match (flag >> 3) & 0x03 {
                    1 => TEAM_T,
                    2 => TEAM_CT,
                    _ => default_side,
                };
                let tick = ticks[i];
                packed.push(CsdmPlayerPosition {
                    id: format!("{tick}-{steamid}"),
                    match_checksum: checksum.to_owned(),
                    tick,
                    frame: tick,
                    round_number,
                    is_alive,
                    x: xs[i],
                    y: ys[i],
                    z: zs[i],
                    yaw: yaws.get(i).copied().unwrap_or(0.0),
                    flash_duration_remaining: 0.0,
                    side: flag_side,
                    money: 0,
                    health: if is_alive { 100 } else { 0 },
                    armor: 0,
                    has_helmet: false,
                    has_bomb: false,
                    has_defuse_kit: false,
                    is_ducking,
                    is_airborne,
                    is_scoping: false,
                    is_defusing: false,
                    is_planting: false,
                    is_grabbing_hostage: false,
                    active_weapon_name: "World".into(),
                    equipments: String::new(),
                    grenades: String::new(),
                    pistols: String::new(),
                    smgs: String::new(),
                    rifles: String::new(),
                    heavy: String::new(),
                    player_steam_id: steamid.clone(),
                    player_name: name.clone(),
                });
            }
        }
        if !packed.is_empty() {
            packed.sort_by(|a, b| {
                a.tick
                    .cmp(&b.tick)
                    .then_with(|| a.player_steam_id.cmp(&b.player_steam_id))
            });
            return Ok(packed);
        }
    }

    // 2. Fallback to v10 viewer_player_positions
    if table_exists(conn, "viewer_player_positions")? {
        let mut stmt = conn
            .prepare(
                "SELECT tick, steamid, name, side, x, y, z, is_alive, health, yaw
                 FROM viewer_player_positions
                 WHERE match_id = ?1 AND round_number = ?2
                 ORDER BY tick, steamid",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_id, round_number], |r| {
                let tick: i64 = r.get(0)?;
                let steamid: String = r.get(1)?;
                let name: String = r.get(2)?;
                let side: Option<String> = r.get(3)?;
                let is_alive: Option<i64> = r.get(7)?;
                let health: Option<i64> = r.get(8)?;
                let yaw: Option<f64> = r.get(9)?;
                Ok(CsdmPlayerPosition {
                    id: format!("{tick}-{steamid}"),
                    match_checksum: checksum.to_owned(),
                    tick,
                    frame: tick,
                    round_number,
                    is_alive: is_alive.unwrap_or(1) != 0,
                    x: r.get(4)?,
                    y: r.get(5)?,
                    z: r.get(6)?,
                    yaw: yaw.unwrap_or(0.0),
                    flash_duration_remaining: 0.0,
                    side: side_to_team_number(side.as_deref()),
                    money: 0,
                    health: health.unwrap_or(100),
                    armor: 0,
                    has_helmet: false,
                    has_bomb: false,
                    has_defuse_kit: false,
                    is_ducking: false,
                    is_airborne: false,
                    is_scoping: false,
                    is_defusing: false,
                    is_planting: false,
                    is_grabbing_hostage: false,
                    active_weapon_name: "World".into(),
                    equipments: String::new(),
                    grenades: String::new(),
                    pistols: String::new(),
                    smgs: String::new(),
                    rifles: String::new(),
                    heavy: String::new(),
                    player_steam_id: steamid,
                    player_name: name,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        return Ok(rows);
    }

    Ok(Vec::new())
}

fn load_round_grenade_positions(
    conn: &Connection,
    match_id: i64,
    checksum: &str,
    round_number: i64,
) -> Result<Vec<CsdmGrenadePosition>, String> {
    if table_exists(conn, "packed_grenade_positions")? {
        let mut stmt = conn
            .prepare(
                "SELECT trajectory_index, entity_id, grenade_type, thrower_steamid, sample_count, ticks_blob, xyz_blob
                 FROM packed_grenade_positions
                 WHERE match_id = ?1 AND round_number = ?2
                 ORDER BY trajectory_index",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_id, round_number], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, Vec<u8>>(5)?,
                    r.get::<_, Vec<u8>>(6)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        let mut packed = Vec::new();
        for row in rows {
            let (traj_idx, entity_id, gtype, thrower, count_i64, ticks_b, xyz_b) =
                row.map_err(|e| e.to_string())?;
            let count = usize::try_from(count_i64.max(0)).unwrap_or(0);
            let ticks = decode_delta_i64_stream(&ticks_b, count)
                .unwrap_or_else(|_| decode_packed_ticks(&ticks_b, count));
            let xyzs = decode_packed_xyz(&xyz_b, count);
            if ticks.len() != count || xyzs.len() != count {
                continue;
            }
            let gname = projectile_class_to_csdm_grenade(gtype.as_deref(), None).to_owned();
            for i in 0..count {
                let tick = ticks[i];
                let (x, y, z) = xyzs[i];
                packed.push(CsdmGrenadePosition {
                    id: format!("{traj_idx}-{tick}"),
                    match_checksum: checksum.to_owned(),
                    tick,
                    frame: tick,
                    round_number,
                    grenade_id: entity_id.to_string(),
                    projectile_id: traj_idx.to_string(),
                    grenade_name: gname.clone(),
                    x,
                    y,
                    z,
                    thrower_name: String::new(),
                    thrower_steam_id: thrower.clone().unwrap_or_default(),
                    thrower_team_name: String::new(),
                    thrower_side: TEAM_UNASSIGNED,
                    thrower_velocity_x: 0.0,
                    thrower_velocity_y: 0.0,
                    thrower_velocity_z: 0.0,
                    thrower_yaw: 0.0,
                    thrower_pitch: 0.0,
                });
            }
        }
        if !packed.is_empty() {
            packed.sort_by(|a, b| {
                a.tick
                    .cmp(&b.tick)
                    .then_with(|| a.projectile_id.cmp(&b.projectile_id))
            });
            return Ok(packed);
        }
    }

    if table_exists(conn, "viewer_grenade_positions")? {
        let mut stmt = conn
            .prepare(
                "SELECT tick, trajectory_index, entity_id, grenade_type, thrower_steamid, x, y, z
                 FROM viewer_grenade_positions
                 WHERE match_id = ?1 AND round_number = ?2
                 ORDER BY tick, trajectory_index",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map(params![match_id, round_number], |r| {
                let tick: i64 = r.get(0)?;
                let traj_idx: i64 = r.get(1)?;
                let entity_id: i64 = r.get(2)?;
                let gtype: Option<String> = r.get(3)?;
                let thrower: Option<String> = r.get(4)?;
                Ok(CsdmGrenadePosition {
                    id: format!("{traj_idx}-{tick}"),
                    match_checksum: checksum.to_owned(),
                    tick,
                    frame: tick,
                    round_number,
                    grenade_id: entity_id.to_string(),
                    projectile_id: traj_idx.to_string(),
                    grenade_name: projectile_class_to_csdm_grenade(gtype.as_deref(), None)
                        .to_owned(),
                    x: r.get(5)?,
                    y: r.get(6)?,
                    z: r.get(7)?,
                    thrower_name: String::new(),
                    thrower_steam_id: thrower.unwrap_or_default(),
                    thrower_team_name: String::new(),
                    thrower_side: TEAM_UNASSIGNED,
                    thrower_velocity_x: 0.0,
                    thrower_velocity_y: 0.0,
                    thrower_velocity_z: 0.0,
                    thrower_yaw: 0.0,
                    thrower_pitch: 0.0,
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        return Ok(rows);
    }

    Ok(Vec::new())
}

fn load_round_grenade_detonation_events(
    conn: &Connection,
    match_id: i64,
    checksum: &str,
    round_number: i64,
) -> Result<
    (
        Vec<CsdmGrenadeEventPoint>,
        Vec<CsdmGrenadeEventPoint>,
        Vec<CsdmGrenadeEventPoint>,
        Vec<CsdmGrenadeEventPoint>,
    ),
    String,
> {
    let mut he = Vec::new();
    let mut flash = Vec::new();
    let mut smoke = Vec::new();
    let mut decoy = Vec::new();
    if !table_exists(conn, "utility_events")? {
        return Ok((he, flash, smoke, decoy));
    }
    let cols = table_columns(conn, "utility_events")?;
    if !cols.contains("detonate_tick") || !cols.contains("detonate_x") {
        return Ok((he, flash, smoke, decoy));
    }
    let sql = format!(
        "SELECT id, utility_type, detonate_tick, detonate_x, detonate_y, detonate_z,
                COALESCE({}, ''), thrower_name, thrower_team, {}
         FROM utility_events
         WHERE match_id = ?1 AND round_number = ?2
           AND detonate_tick IS NOT NULL AND detonate_x IS NOT NULL AND detonate_y IS NOT NULL
         ORDER BY detonate_tick, id",
        opt_col(&cols, "utility_events", "thrower_steamid"),
        opt_col(&cols, "utility_events", "projectile_entity_id"),
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![match_id, round_number], |r| {
            let id: i64 = r.get(0)?;
            let kind: String = r.get(1)?;
            let tick: i64 = r.get(2)?;
            let x: f64 = r.get(3)?;
            let y: f64 = r.get(4)?;
            let z: f64 = r.get::<_, Option<f64>>(5)?.unwrap_or(0.0);
            let steam_id: String = r.get(6)?;
            let name: String = r.get(7)?;
            let team: String = r.get(8)?;
            let proj: Option<i64> = r.get(9)?;
            Ok((
                kind,
                CsdmGrenadeEventPoint {
                    id: format!("utility-{id}"),
                    match_checksum: checksum.to_owned(),
                    tick,
                    frame: tick,
                    round_number,
                    grenade_id: proj.unwrap_or(id).to_string(),
                    projectile_id: proj.unwrap_or(id).to_string(),
                    x,
                    y,
                    z,
                    thrower_steam_id: steam_id,
                    thrower_name: name,
                    thrower_team_name: String::new(),
                    thrower_side: side_to_team_number(Some(&team)),
                    thrower_velocity_x: 0.0,
                    thrower_velocity_y: 0.0,
                    thrower_velocity_z: 0.0,
                    thrower_yaw: 0.0,
                    thrower_pitch: 0.0,
                },
            ))
        })
        .map_err(|e| e.to_string())?;

    for row in rows {
        let (kind, pt) = row.map_err(|e| e.to_string())?;
        match kind.as_str() {
            "he" => he.push(pt),
            "flash" => flash.push(pt),
            "smoke" => smoke.push(pt),
            "decoy" => decoy.push(pt),
            _ => {}
        }
    }
    Ok((he, flash, smoke, decoy))
}

/// Nearest observed player position sample within 32 ticks for kill/death pin coordinates.
fn lookup_player_xyz_at_tick(
    conn: &Connection,
    match_id: i64,
    round_number: i64,
    steam_id: &str,
    target_tick: i64,
    packed_cache: &HashMap<(i64, String), Vec<(i64, f64, f64, f64)>>,
) -> Option<(f64, f64, f64)> {
    if steam_id.is_empty() {
        return None;
    }
    if let Some(samples) = packed_cache.get(&(round_number, steam_id.to_owned())) {
        return samples
            .iter()
            .filter(|(t, _, _, _)| (*t - target_tick).abs() <= 32)
            .min_by_key(|(t, _, _, _)| (*t - target_tick).abs())
            .map(|(_, x, y, z)| (*x, *y, *z));
    }
    if table_exists(conn, "viewer_player_positions").unwrap_or(false) {
        return conn
            .query_row(
                "SELECT x, y, z FROM viewer_player_positions
                 WHERE match_id = ?1 AND round_number = ?2 AND steamid = ?3
                   AND tick BETWEEN ?4 AND ?5
                 ORDER BY ABS(tick - ?6) ASC LIMIT 1",
                params![
                    match_id,
                    round_number,
                    steam_id,
                    target_tick - 32,
                    target_tick + 32,
                    target_tick
                ],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()
            .ok()
            .flatten();
    }
    None
}

fn preload_packed_xyz_cache(
    conn: &Connection,
    match_id: i64,
) -> Result<HashMap<(i64, String), Vec<(i64, f64, f64, f64)>>, String> {
    let mut cache = HashMap::new();
    if !table_exists(conn, "packed_player_positions")? {
        return Ok(cache);
    }
    let mut stmt = conn
        .prepare(
            "SELECT round_number, steamid, sample_count, ticks_blob, x_blob, y_blob, z_blob
             FROM packed_player_positions WHERE match_id = ?1",
        )
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([match_id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Vec<u8>>(3)?,
                r.get::<_, Vec<u8>>(4)?,
                r.get::<_, Vec<u8>>(5)?,
                r.get::<_, Vec<u8>>(6)?,
            ))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (rn, sid, cnt_i64, tb, xb, yb, zb) = row.map_err(|e| e.to_string())?;
        let cnt = usize::try_from(cnt_i64.max(0)).unwrap_or(0);
        let ts = decode_packed_ticks(&tb, cnt);
        let xs = decode_packed_scalars(&xb, cnt);
        let ys = decode_packed_scalars(&yb, cnt);
        let zs = decode_packed_scalars(&zb, cnt);
        if ts.len() == cnt && xs.len() == cnt && ys.len() == cnt && zs.len() == cnt {
            let samples = (0..cnt).map(|i| (ts[i], xs[i], ys[i], zs[i])).collect();
            cache.insert((rn, sid), samples);
        }
    }
    Ok(cache)
}

fn build_full_csdm_match(conn: &Connection, row: &RawMatchRow) -> Result<CsdmMatch, String> {
    let checksum = row.checksum();
    let tickrate = row.safe_tickrate();
    let (team_a_name, team_b_name, team_a_score, team_b_score) =
        resolve_match_teams_and_scores(conn, row)?;

    // Players & team assignments
    let mut player_names: HashMap<String, String> = HashMap::new();
    let mut player_avatars: HashMap<String, Option<String>> = HashMap::new();
    let mut player_stable: HashMap<String, String> = HashMap::new();
    if table_exists(conn, "players")? {
        let pcols = table_columns(conn, "players")?;
        let sql = format!(
            "SELECT steamid, name, {}, {} FROM players WHERE match_id = ?1 ORDER BY name COLLATE NOCASE",
            opt_col(&pcols, "players", "avatar_url"),
            opt_col(&pcols, "players", "stable_team"),
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (sid, name, avatar, stable) = item.map_err(|e| e.to_string())?;
            player_names.insert(sid.clone(), name);
            player_avatars.insert(sid.clone(), avatar);
            if let Some(st) = stable {
                player_stable.insert(sid, st);
            }
        }
    }

    if table_exists(conn, "player_round_combat")? {
        let prc_cols = table_columns(conn, "player_round_combat")?;
        if prc_cols.contains("stable_team") {
            let mut stmt = conn
                .prepare(
                    "SELECT DISTINCT steamid, stable_team FROM player_round_combat
                     WHERE match_id = ?1 AND stable_team IN ('A','B')",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([row.id], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })
                .map_err(|e| e.to_string())?;
            for item in rows {
                let (sid, st) = item.map_err(|e| e.to_string())?;
                player_stable.entry(sid).or_insert(st);
            }
        } else {
            // Infer initial side when stable_team isn't populated
            let mut stmt = conn
                .prepare(
                    "SELECT steamid, side FROM player_round_combat
                     WHERE match_id = ?1 AND round_number = 1 AND side IN ('CT','T')",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([row.id], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })
                .map_err(|e| e.to_string())?;
            for item in rows {
                let (sid, side) = item.map_err(|e| e.to_string())?;
                player_stable
                    .entry(sid)
                    .or_insert_with(|| if side == "CT" { "A".into() } else { "B".into() });
            }
        }
    }

    let team_name_for_steam = |sid: &str, side_hint: Option<&str>| -> String {
        match player_stable.get(sid).map(String::as_str) {
            Some("A") => team_a_name.clone(),
            Some("B") => team_b_name.clone(),
            _ => match side_hint {
                Some("CT") => team_a_name.clone(),
                Some("T" | "TERRORIST") => team_b_name.clone(),
                _ => team_a_name.clone(),
            },
        }
    };

    // Rounds & economy
    let mut rounds = Vec::new();
    let mut economy_recorded = false;
    let mut eco_a = CsdmTeamEconomyStats {
        match_checksum: Some(checksum.clone()),
        team_name: team_a_name.clone(),
        ..Default::default()
    };
    let mut eco_b = CsdmTeamEconomyStats {
        match_checksum: Some(checksum.clone()),
        team_name: team_b_name.clone(),
        ..Default::default()
    };
    let mut players_economies = Vec::new();
    let mut score_a_running = 0_i64;
    let mut score_b_running = 0_i64;
    let mut first_half_a = 0_i64;
    let mut first_half_b = 0_i64;
    let mut second_half_a = 0_i64;
    let mut second_half_b = 0_i64;
    let mut round_boundaries: Vec<(i64, Option<i64>, Option<i64>)> = Vec::new();

    if table_exists(conn, "rounds")? {
        let rcols = table_columns(conn, "rounds")?;
        let sql = format!(
            "SELECT round_number, {}, {}, {}, winner, {}, {}, {}, {}, {}, {}, {}, {}, {}
             FROM rounds WHERE match_id = ?1 ORDER BY round_number",
            opt_col(&rcols, "rounds", "start_tick"),
            opt_col(&rcols, "rounds", "freeze_end_tick"),
            opt_col(&rcols, "rounds", "end_tick"),
            opt_col(&rcols, "rounds", "end_reason"),
            opt_col(&rcols, "rounds", "ct_equip_value"),
            opt_col(&rcols, "rounds", "t_equip_value"),
            opt_col(&rcols, "rounds", "team_a_side"),
            opt_col(&rcols, "rounds", "team_b_side"),
            opt_col(&rcols, "rounds", "team_a_score"),
            opt_col(&rcols, "rounds", "team_b_score"),
            opt_col(&rcols, "rounds", "team_a_economy_type"),
            opt_col(&rcols, "rounds", "team_b_economy_type"),
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let r_rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, Option<i64>>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<i64>>(6)?,
                    r.get::<_, Option<i64>>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                    r.get::<_, Option<i64>>(11)?,
                    r.get::<_, Option<String>>(12)?,
                    r.get::<_, Option<String>>(13)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for item in r_rows {
            let (
                rn,
                start_tick,
                freeze_tick,
                end_tick,
                winner,
                end_reason,
                ct_eq,
                t_eq,
                ta_side_str,
                tb_side_str,
                ta_sc,
                tb_sc,
                ta_eco_raw,
                tb_eco_raw,
            ) = item.map_err(|e| e.to_string())?;
            round_boundaries.push((rn, start_tick, end_tick));

            let default_a_ct = rn <= 12 || (rn > 24 && ((rn - 25) / 3) % 2 == 0);
            let a_side = match ta_side_str.as_deref() {
                Some("CT") => TEAM_CT,
                Some("T") => TEAM_T,
                _ => {
                    if default_a_ct {
                        TEAM_CT
                    } else {
                        TEAM_T
                    }
                }
            };
            let b_side = match tb_side_str.as_deref() {
                Some("CT") => TEAM_CT,
                Some("T") => TEAM_T,
                _ => {
                    if a_side == TEAM_CT {
                        TEAM_T
                    } else {
                        TEAM_CT
                    }
                }
            };

            let winner_side = side_to_team_number(winner.as_deref());
            if winner_side != TEAM_UNASSIGNED {
                if winner_side == a_side {
                    score_a_running += 1;
                    if rn <= 12 {
                        first_half_a += 1;
                    } else {
                        second_half_a += 1;
                    }
                } else if winner_side == b_side {
                    score_b_running += 1;
                    if rn <= 12 {
                        first_half_b += 1;
                    } else {
                        second_half_b += 1;
                    }
                }
            }
            let winner_team_name = if winner_side == a_side && winner_side != TEAM_UNASSIGNED {
                team_a_name.clone()
            } else if winner_side == b_side && winner_side != TEAM_UNASSIGNED {
                team_b_name.clone()
            } else {
                String::new()
            };

            let round_has_eco =
                ct_eq.is_some() || t_eq.is_some() || ta_eco_raw.is_some() || tb_eco_raw.is_some();
            if round_has_eco {
                economy_recorded = true;
            }

            let a_equip_opt = if a_side == TEAM_CT { ct_eq } else { t_eq };
            let b_equip_opt = if b_side == TEAM_CT { ct_eq } else { t_eq };
            let a_equip = a_equip_opt.unwrap_or(0);
            let b_equip = b_equip_opt.unwrap_or(0);
            let a_eco = classify_economy_type(ta_eco_raw.as_deref(), rn, a_equip_opt);
            let b_eco = classify_economy_type(tb_eco_raw.as_deref(), rn, b_equip_opt);

            if round_has_eco && winner_side != TEAM_UNASSIGNED {
                record_economy_outcome(&mut eco_a, a_eco, a_side, winner_side == a_side);
                record_economy_outcome(&mut eco_b, b_eco, b_side, winner_side == b_side);
            }

            let st = start_tick.unwrap_or(0);
            let ft = freeze_tick.unwrap_or(st);
            let et = end_tick.unwrap_or(st);
            let duration_ms = if et > st {
                (((et - st) as f64 / tickrate) * 1000.0).round() as i64
            } else {
                0
            };

            rounds.push(CsdmRound {
                id: format!("{}-{rn}", row.id),
                match_checksum: checksum.clone(),
                number: rn,
                start_tick: st,
                start_frame: st,
                freezetime_end_tick: ft,
                freezetime_end_frame: ft,
                freeze_time_end_tick: ft,
                freeze_time_end_frame: ft,
                end_tick: et,
                end_frame: et,
                end_officially_tick: et,
                end_officially_frame: et,
                team_a_score: ta_sc.unwrap_or(score_a_running),
                team_b_score: tb_sc.unwrap_or(score_b_running),
                team_a_side: a_side,
                team_b_side: b_side,
                team_a_start_money: a_equip,
                team_b_start_money: b_equip,
                team_a_money_spent: a_equip,
                team_b_money_spent: b_equip,
                team_a_equipment_value: a_equip,
                team_b_equipment_value: b_equip,
                team_a_economy_type: a_eco.to_owned(),
                team_b_economy_type: b_eco.to_owned(),
                duration: duration_ms,
                end_reason: round_end_reason_code(end_reason.as_deref()),
                winner_team_name,
                winner_side,
                tag_ids: Vec::new(),
                tags_ids: Vec::new(),
                comment: String::new(),
                economy_available: round_has_eco,
            });
        }
    }

    // Populate playersEconomies per round when team equipment values exist
    if economy_recorded {
        for r in &rounds {
            if !r.economy_available {
                continue;
            }
            for (sid, pname) in &player_names {
                let is_a = player_stable.get(sid).map(String::as_str) != Some("B");
                let (side, eq, eco_t) = if is_a {
                    (
                        r.team_a_side,
                        r.team_a_equipment_value / 5,
                        &r.team_a_economy_type,
                    )
                } else {
                    (
                        r.team_b_side,
                        r.team_b_equipment_value / 5,
                        &r.team_b_economy_type,
                    )
                };
                players_economies.push(CsdmPlayerEconomy {
                    id: format!("{}-{}-{sid}", row.id, r.number),
                    match_checksum: checksum.clone(),
                    round_number: r.number,
                    player_name: pname.clone(),
                    player_steam_id: sid.clone(),
                    player_side: side,
                    start_money: eq,
                    money_spent: eq,
                    equipment_value: eq,
                    r#type: eco_t.clone(),
                });
            }
        }
    }

    // Kills (raw_combat_deaths + optional position lookup)
    let packed_cache = preload_packed_xyz_cache(conn, row.id)?;
    let positions_recorded = !packed_cache.is_empty()
        || (table_exists(conn, "viewer_player_positions")?
            && conn
                .query_row(
                    "SELECT COUNT(*) FROM viewer_player_positions WHERE match_id = ?1",
                    [row.id],
                    |r| r.get::<_, i64>(0),
                )
                .unwrap_or(0)
                > 0);

    let mut kills = Vec::new();
    let mut first_kill_by_player: HashMap<String, i64> = HashMap::new();
    let mut first_death_by_player: HashMap<String, i64> = HashMap::new();
    if table_exists(conn, "raw_combat_deaths")? {
        let mut stmt = conn
            .prepare(
                "SELECT source_index, event_order, tick, round_number, weapon,
                        attacker_steamid, attacker_side, victim_steamid, victim_side, assister_steamid
                 FROM raw_combat_deaths
                 WHERE match_id = ?1
                 ORDER BY tick, event_order, source_index",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, Option<i64>>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, Option<String>>(8)?,
                    r.get::<_, Option<String>>(9)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut opening_seen_rounds = HashSet::new();
        for item in rows {
            let (idx, _, tick, raw_rn, weapon, att_sid, att_side, vic_sid, vic_side, ass_sid) =
                item.map_err(|e| e.to_string())?;
            let Some(rn) = reconcile_round_for_tick(raw_rn, tick, &round_boundaries) else {
                continue;
            };
            let killer_sid = att_sid.unwrap_or_default();
            let killer_name = if killer_sid.is_empty() {
                "World".into()
            } else {
                player_names
                    .get(&killer_sid)
                    .cloned()
                    .unwrap_or_else(|| killer_sid.clone())
            };
            let victim_name = player_names
                .get(&vic_sid)
                .cloned()
                .unwrap_or_else(|| vic_sid.clone());
            let assister_sid = ass_sid.unwrap_or_default();
            let assister_name = if assister_sid.is_empty() {
                String::new()
            } else {
                player_names
                    .get(&assister_sid)
                    .cloned()
                    .unwrap_or_else(|| assister_sid.clone())
            };

            let k_xyz =
                lookup_player_xyz_at_tick(conn, row.id, rn, &killer_sid, tick, &packed_cache);
            let v_xyz = lookup_player_xyz_at_tick(conn, row.id, rn, &vic_sid, tick, &packed_cache);
            let has_pos = k_xyz.is_some() && v_xyz.is_some();
            let (kx, ky, kz) = k_xyz.unwrap_or((0.0, 0.0, 0.0));
            let (vx, vy, vz) = v_xyz.unwrap_or((0.0, 0.0, 0.0));
            let distance = if has_pos {
                round1(((kx - vx).powi(2) + (ky - vy).powi(2) + (kz - vz).powi(2)).sqrt())
            } else {
                0.0
            };

            let k_side = side_to_team_number(att_side.as_deref());
            let v_side = side_to_team_number(vic_side.as_deref());
            if !killer_sid.is_empty()
                && killer_sid != vic_sid
                && k_side != TEAM_UNASSIGNED
                && v_side != TEAM_UNASSIGNED
                && k_side != v_side
                && opening_seen_rounds.insert(rn)
            {
                *first_kill_by_player.entry(killer_sid.clone()).or_insert(0) += 1;
                *first_death_by_player.entry(vic_sid.clone()).or_insert(0) += 1;
            }

            let (w_name, w_type) = normalize_csdm_weapon(weapon.as_deref());
            kills.push(CsdmKill {
                id: format!("{}-{idx}", row.id),
                match_checksum: checksum.clone(),
                tick,
                frame: tick,
                round_number: rn,
                killer_steam_id: killer_sid.clone(),
                killer_name,
                killer_side: k_side,
                killer_team_name: if killer_sid.is_empty() {
                    String::new()
                } else {
                    team_name_for_steam(&killer_sid, att_side.as_deref())
                },
                killer_x: kx,
                killer_y: ky,
                killer_z: kz,
                has_positions: has_pos,
                is_killer_airborne: false,
                is_killer_blinded: false,
                victim_steam_id: vic_sid.clone(),
                victim_name,
                victim_side: v_side,
                victim_team_name: team_name_for_steam(&vic_sid, vic_side.as_deref()),
                victim_x: vx,
                victim_y: vy,
                victim_z: vz,
                is_victim_airborne: false,
                is_victim_blinded: false,
                assister_steam_id: assister_sid.clone(),
                assister_name,
                assister_side: TEAM_UNASSIGNED,
                assister_team_name: String::new(),
                assister_x: 0.0,
                assister_y: 0.0,
                assister_z: 0.0,
                is_headshot: false,
                penetrated_objects: 0,
                is_assisted_flash: false,
                is_killer_controlling_bot: false,
                is_victim_controlling_bot: false,
                is_assister_controlling_bot: false,
                is_trade_kill: false,
                is_trade_death: false,
                is_through_smoke: false,
                is_no_scope: false,
                distance,
                weapon_name: w_name.to_owned(),
                weapon_type: w_type.to_owned(),
            });
        }
    }

    // Damages (raw_combat_hurts)
    let mut damages = Vec::new();
    if table_exists(conn, "raw_combat_hurts")? {
        let hcols = table_columns(conn, "raw_combat_hurts")?;
        let sql = format!(
            "SELECT source_index, tick, round_number, weapon,
                    attacker_steamid, attacker_side, victim_steamid, victim_side,
                    raw_dmg_health, {}, {}, {}
             FROM raw_combat_hurts
             WHERE match_id = ?1
             ORDER BY tick, event_order, source_index",
            opt_col(&hcols, "raw_combat_hurts", "effective_health_damage"),
            opt_col(&hcols, "raw_combat_hurts", "start_health"),
            opt_col(&hcols, "raw_combat_hurts", "post_health"),
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, i64>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, Option<String>>(7)?,
                    r.get::<_, i64>(8)?,
                    r.get::<_, Option<i64>>(9)?,
                    r.get::<_, Option<i64>>(10)?,
                    r.get::<_, Option<i64>>(11)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        for item in rows {
            let (
                idx,
                tick,
                raw_rn,
                weapon,
                att_sid,
                att_side,
                vic_sid,
                vic_side,
                raw_dmg,
                eff,
                sh,
                ph,
            ) = item.map_err(|e| e.to_string())?;
            let Some(rn) = reconcile_round_for_tick(raw_rn, tick, &round_boundaries) else {
                continue;
            };
            let attacker_sid = att_sid.unwrap_or_default();
            let health_dmg = eff.unwrap_or(raw_dmg.min(100));
            let start_h = sh.unwrap_or(100);
            let post_h = ph.unwrap_or_else(|| (start_h - health_dmg).max(0));
            let (w_name, w_type) = normalize_csdm_weapon(weapon.as_deref());
            damages.push(CsdmDamage {
                id: format!("{}-{idx}", row.id),
                match_checksum: checksum.clone(),
                tick,
                frame: tick,
                round_number: rn,
                health_damage: health_dmg,
                raw_health_damage: raw_dmg,
                armor_damage: 0,
                victim_health: start_h,
                victim_new_health: post_h,
                victim_armor: 0,
                victim_new_armor: 0,
                is_victim_controlling_bot: false,
                hitgroup: 0,
                weapon_name: w_name.to_owned(),
                weapon_type: w_type.to_owned(),
                attacker_steam_id: attacker_sid.clone(),
                attacker_side: side_to_team_number(att_side.as_deref()),
                attacker_team_name: if attacker_sid.is_empty() {
                    String::new()
                } else {
                    team_name_for_steam(&attacker_sid, att_side.as_deref())
                },
                is_attacker_controlling_bot: false,
                victim_steam_id: vic_sid.clone(),
                victim_side: side_to_team_number(vic_side.as_deref()),
                victim_team_name: team_name_for_steam(&vic_sid, vic_side.as_deref()),
                weapon_unique_id: w_name.to_owned(),
            });
        }
    }

    // Shots (v13 `shots` table)
    let mut shots = Vec::new();
    let mut shots_recorded = false;
    if table_exists(conn, "shots")? {
        let mut stmt = conn
            .prepare(
                "SELECT round_number, tick, shooter_steamid, weapon, fire_mode,
                        COALESCE(x, 0.0), COALESCE(y, 0.0), COALESCE(z, 0.0),
                        COALESCE(pitch, 0.0), COALESCE(yaw, 0.0)
                 FROM shots WHERE match_id = ?1 ORDER BY round_number, tick",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, f64>(5)?,
                    r.get::<_, f64>(6)?,
                    r.get::<_, f64>(7)?,
                    r.get::<_, f64>(8)?,
                    r.get::<_, f64>(9)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for (idx, item) in rows.enumerate() {
            let (rn, tick, sid, weapon, fire_mode, x, y, z, pitch, yaw) =
                item.map_err(|e| e.to_string())?;
            shots_recorded = true;
            let (w_name, _) = normalize_csdm_weapon(Some(&weapon));
            let pname = player_names
                .get(&sid)
                .cloned()
                .unwrap_or_else(|| sid.clone());
            shots.push(CsdmShot {
                id: format!("shot-{}-{idx}", row.id),
                match_checksum: checksum.clone(),
                tick,
                frame: tick,
                round_number: rn,
                weapon_name: w_name.to_owned(),
                weapon_id: w_name.to_owned(),
                projectile_id: String::new(),
                fire_mode,
                x,
                y,
                z,
                player_name: pname,
                player_steam_id: sid.clone(),
                player_team_name: team_name_for_steam(&sid, None),
                player_side: TEAM_UNASSIGNED,
                is_player_controlling_bot: false,
                player_velocity_x: 0.0,
                player_velocity_y: 0.0,
                player_velocity_z: 0.0,
                player_yaw: yaw,
                player_pitch: pitch,
            });
        }
    }

    // Bomb events
    let mut bombs_planted = Vec::new();
    let mut bombs_defused = Vec::new();
    let mut bombs_exploded = Vec::new();
    let mut plant_count_by_player: HashMap<String, i64> = HashMap::new();
    let mut defuse_count_by_player: HashMap<String, i64> = HashMap::new();
    if table_exists(conn, "viewer_bomb_events")? {
        let mut stmt = conn
            .prepare(
                "SELECT source_index, round_number, kind, tick, actor_steamid, actor_name,
                        COALESCE(x, 0.0), COALESCE(y, 0.0), COALESCE(z, 0.0)
                 FROM viewer_bomb_events WHERE match_id = ?1 ORDER BY tick, source_index",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, Option<String>>(4)?,
                    r.get::<_, Option<String>>(5)?,
                    r.get::<_, f64>(6)?,
                    r.get::<_, f64>(7)?,
                    r.get::<_, f64>(8)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (idx, rn, kind, tick, actor_sid, actor_name, x, y, z) =
                item.map_err(|e| e.to_string())?;
            let sid = actor_sid.unwrap_or_default();
            let aname = actor_name
                .or_else(|| player_names.get(&sid).cloned())
                .unwrap_or_default();
            match kind.as_str() {
                "bomb_planted" => {
                    if !sid.is_empty() {
                        *plant_count_by_player.entry(sid.clone()).or_insert(0) += 1;
                    }
                    bombs_planted.push(CsdmBombPlanted {
                        id: format!("bomb-{}-{idx}", row.id),
                        match_checksum: checksum.clone(),
                        tick,
                        frame: tick,
                        round_number: rn,
                        site: "?".into(),
                        planter_steam_id: sid,
                        planter_name: aname,
                        is_planter_controlling_bot: false,
                        x,
                        y,
                        z,
                    });
                }
                "bomb_defused" => {
                    if !sid.is_empty() {
                        *defuse_count_by_player.entry(sid.clone()).or_insert(0) += 1;
                    }
                    bombs_defused.push(CsdmBombDefused {
                        id: format!("bomb-{}-{idx}", row.id),
                        match_checksum: checksum.clone(),
                        tick,
                        frame: tick,
                        round_number: rn,
                        site: "?".into(),
                        defuser_steam_id: sid,
                        defuser_name: aname,
                        is_defuser_controlling_bot: false,
                        x,
                        y,
                        z,
                        ct_alive_count: 0,
                        t_alive_count: 0,
                    });
                }
                "bomb_exploded" => {
                    bombs_exploded.push(CsdmBombExploded {
                        id: format!("bomb-{}-{idx}", row.id),
                        match_checksum: checksum.clone(),
                        tick,
                        frame: tick,
                        round_number: rn,
                        site: "?".into(),
                        planter_steam_id: sid,
                        planter_name: aname,
                        is_planter_controlling_bot: false,
                        x,
                        y,
                        z,
                    });
                }
                _ => {}
            }
        }
    }

    // Grenade buys vs thrown (v13 `grenade_buys` + `utility_events`)
    let mut grenade_buys = Vec::new();
    if table_exists(conn, "grenade_buys")? {
        let mut thrown_counts: HashMap<(i64, String, String), i64> = HashMap::new();
        if table_exists(conn, "utility_events")?
            && table_columns(conn, "utility_events")?.contains("thrower_steamid")
        {
            let mut stmt = conn
                .prepare(
                    "SELECT round_number, thrower_steamid, utility_type, COUNT(*)
                     FROM utility_events WHERE match_id = ?1
                     GROUP BY round_number, thrower_steamid, utility_type",
                )
                .map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([row.id], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for item in rows {
                let (rn, sid, ut, cnt) = item.map_err(|e| e.to_string())?;
                thrown_counts.insert((rn, sid, ut), cnt);
            }
        }
        let mut stmt = conn
            .prepare(
                "SELECT round_number, steamid, utility_type, count
                 FROM grenade_buys WHERE match_id = ?1
                 ORDER BY round_number, steamid, utility_type",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (rn, sid, ut, bought) = item.map_err(|e| e.to_string())?;
            let thrown = thrown_counts
                .get(&(rn, sid.clone(), ut.clone()))
                .copied()
                .unwrap_or(0);
            grenade_buys.push(CsdmGrenadeBuySummary {
                round_number: rn,
                player_name: player_names
                    .get(&sid)
                    .cloned()
                    .unwrap_or_else(|| sid.clone()),
                steam_id: sid,
                utility_type: ut,
                bought_count: bought,
                thrown_count: thrown,
            });
        }
    }

    // Build MatchPlayer list (merging player_match_stats + player_round_combat + utility_events_supported)
    let mut pms_by_steam: HashMap<
        String,
        (
            Option<i64>,
            Option<i64>,
            Option<i64>,
            Option<f64>,
            Option<f64>,
            Option<f64>,
            Option<i64>,
            Option<i64>,
            Option<i64>,
            Option<f64>,
        ),
    > = HashMap::new();
    let mut ttd_ttk_by_steam: HashMap<String, (Option<f64>, Option<f64>)> = HashMap::new();
    if table_exists(conn, "player_match_stats")? {
        let pms_cols = table_columns(conn, "player_match_stats")?;
        let ttd_expr = if pms_cols.contains("time_to_damage_ms") {
            "time_to_damage_ms"
        } else {
            "NULL"
        };
        let ttk_expr = if pms_cols.contains("time_to_kill_ms") {
            "time_to_kill_ms"
        } else {
            "NULL"
        };
        let sql = format!(
            "SELECT steamid, kills, deaths, assists, adr, kast, hs_pct,
                    opening_kills, opening_deaths, trade_kills, rating_value,
                    {ttd_expr}, {ttk_expr}
             FROM player_match_stats WHERE match_id = ?1"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    (
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                        r.get(10)?,
                    ),
                    (r.get::<_, Option<f64>>(11)?, r.get::<_, Option<f64>>(12)?),
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (sid, tup, timing) = item.map_err(|e| e.to_string())?;
            pms_by_steam.insert(sid.clone(), tup);
            ttd_ttk_by_steam.insert(sid, timing);
        }
    }

    let mut util_dmg_by_steam: HashMap<String, i64> = HashMap::new();
    if view_or_table_exists(conn, "utility_events_supported")?
        && table_columns(conn, "utility_events_supported")?.contains("thrower_steamid")
        && table_columns(conn, "utility_events_supported")?.contains("damage_enemy")
    {
        let mut stmt = conn
            .prepare(
                "SELECT thrower_steamid, COALESCE(SUM(damage_enemy), 0)
                 FROM utility_events_supported
                 WHERE match_id = ?1 AND damage_enemy IS NOT NULL
                 GROUP BY thrower_steamid",
            )
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (sid, dmg) = item.map_err(|e| e.to_string())?;
            util_dmg_by_steam.insert(sid, dmg);
        }
    }

    let mut prc_by_steam: HashMap<String, (i64, i64, i64, i64, i64, i64, i64, i64, i64)> =
        HashMap::new();
    if table_exists(conn, "player_round_combat")? {
        let pcols = table_columns(conn, "player_round_combat")?;
        let dmg_expr = if pcols.contains("effective_enemy_health_damage") {
            "COALESCE(effective_enemy_health_damage, enemy_health_damage, 0)"
        } else {
            "COALESCE(enemy_health_damage, 0)"
        };
        let sql = format!(
            "SELECT steamid,
                    COALESCE(SUM(enemy_kills), 0),
                    COALESCE(SUM(deaths), 0),
                    COALESCE(SUM(enemy_assists), 0),
                    COALESCE(SUM({dmg_expr}), 0),
                    COALESCE(SUM(CASE WHEN enemy_kills = 1 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN enemy_kills = 2 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN enemy_kills = 3 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN enemy_kills = 4 THEN 1 ELSE 0 END), 0),
                    COALESCE(SUM(CASE WHEN enemy_kills >= 5 THEN 1 ELSE 0 END), 0)
             FROM player_round_combat
             WHERE match_id = ?1
             GROUP BY steamid"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([row.id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    (
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                        r.get(9)?,
                    ),
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (sid, tup) = item.map_err(|e| e.to_string())?;
            prc_by_steam.insert(sid, tup);
        }
    }

    let n_rounds = (rounds.len() as i64).max(1);
    let mut match_players = Vec::new();
    let mut sorted_steams: Vec<String> = player_names.keys().cloned().collect();
    sorted_steams.sort_by(|a, b| {
        player_names[a]
            .to_lowercase()
            .cmp(&player_names[b].to_lowercase())
    });

    for (idx, sid) in sorted_steams.into_iter().enumerate() {
        let pname = player_names
            .get(&sid)
            .cloned()
            .unwrap_or_else(|| sid.clone());
        let prc = prc_by_steam
            .get(&sid)
            .copied()
            .unwrap_or((0, 0, 0, 0, 0, 0, 0, 0, 0));
        let pms = pms_by_steam.get(&sid).cloned();

        let p_kills = pms.as_ref().and_then(|t| t.0).unwrap_or(prc.0);
        let p_deaths = pms.as_ref().and_then(|t| t.1).unwrap_or(prc.1);
        let p_assists = pms.as_ref().and_then(|t| t.2).unwrap_or(prc.2);
        let p_dmg = prc.3;
        let p_adr = pms
            .as_ref()
            .and_then(|t| t.3)
            .map(round1)
            .unwrap_or_else(|| round1(p_dmg as f64 / n_rounds as f64));
        let p_kast = pms.as_ref().and_then(|t| t.4).map(round1).unwrap_or(0.0);
        let p_hs_pct = pms.as_ref().and_then(|t| t.5).map(round1).unwrap_or(0.0);
        let p_hs_cnt = ((p_kills as f64) * (p_hs_pct / 100.0)).round() as i64;
        let p_fk = pms
            .as_ref()
            .and_then(|t| t.6)
            .unwrap_or_else(|| first_kill_by_player.get(&sid).copied().unwrap_or(0));
        let p_fd = pms
            .as_ref()
            .and_then(|t| t.7)
            .unwrap_or_else(|| first_death_by_player.get(&sid).copied().unwrap_or(0));
        let p_trade = pms.as_ref().and_then(|t| t.8).unwrap_or(0);
        let p_rating = pms.as_ref().and_then(|t| t.9).map(round2).unwrap_or(0.0);
        let p_udmg = util_dmg_by_steam.get(&sid).copied().unwrap_or(0);
        let p_kd = if p_deaths > 0 {
            round2(p_kills as f64 / p_deaths as f64)
        } else {
            p_kills as f64
        };

        let (average_time_to_damage, average_time_to_kill) =
            ttd_ttk_by_steam.get(&sid).copied().unwrap_or((None, None));
        let average_time_to_damage = average_time_to_damage
            .filter(|v| v.is_finite() && *v > 0.0)
            .map(round1);
        let average_time_to_kill = average_time_to_kill
            .filter(|v| v.is_finite() && *v > 0.0)
            .map(round1);

        match_players.push(CsdmMatchPlayer {
            id: format!("{checksum}-{sid}"),
            match_checksum: checksum.clone(),
            index: match_players.len(),
            utility_damage_per_round: round1(p_udmg as f64 / n_rounds as f64),
            steam_id: sid.clone(),
            name: pname,
            kill_count: p_kills,
            death_count: p_deaths,
            assist_count: p_assists,
            damage_health: p_dmg,
            damage_armor: 0,
            average_damage_per_round: p_adr,
            average_kills_per_round: round2(p_kills as f64 / n_rounds as f64),
            average_deaths_per_round: round2(p_deaths as f64 / n_rounds as f64),
            average_utility_damage_per_round: round1(p_udmg as f64 / n_rounds as f64),
            headshot_count: p_hs_cnt,
            headshot_percentage: p_hs_pct,
            mvp_count: 0,
            first_kill_count: p_fk,
            first_death_count: p_fd,
            rank_type: 0,
            rank: 0,
            old_rank: 0,
            wins_count: 0,
            vs_one_count: 0,
            vs_two_count: 0,
            vs_three_count: 0,
            vs_four_count: 0,
            vs_five_count: 0,
            vs_one_lost_count: 0,
            vs_two_lost_count: 0,
            vs_three_lost_count: 0,
            vs_four_lost_count: 0,
            vs_five_lost_count: 0,
            vs_one_won_count: 0,
            vs_two_won_count: 0,
            vs_three_won_count: 0,
            vs_four_won_count: 0,
            vs_five_won_count: 0,
            bomb_planted_count: plant_count_by_player.get(&sid).copied().unwrap_or(0),
            bomb_defused_count: defuse_count_by_player.get(&sid).copied().unwrap_or(0),
            kill_death_ratio: p_kd,
            score: p_kills * 2 + p_assists,
            team_name: team_name_for_steam(&sid, None),
            kast: p_kast,
            utility_damage: p_udmg,
            trade_kill_count: p_trade,
            trade_death_count: 0,
            first_trade_kill_count: 0,
            first_trade_death_count: 0,
            one_kill_count: prc.4,
            two_kill_count: prc.5,
            three_kill_count: prc.6,
            four_kill_count: prc.7,
            five_kill_count: prc.8,
            collateral_kill_count: 0,
            wallbang_kill_count: 0,
            no_scope_kill_count: 0,
            avatar: player_avatars.get(&sid).cloned().flatten(),
            hostage_rescued_count: 0,
            hltv_rating: p_rating,
            hltv_rating2: p_rating,
            last_ban_date: None,
            crosshair_share_code: None,
            inspect_weapon_count: 0,
            average_time_to_damage,
            average_time_to_kill,
            death_while_inspecting_weapon_count: 0,
            color: (idx % 5) as i64,
            tag_ids: Vec::new(),
        });
    }

    let total_kills: i64 = match_players.iter().map(|p| p.kill_count).sum();
    let total_deaths: i64 = match_players.iter().map(|p| p.death_count).sum();
    let total_assists: i64 = match_players.iter().map(|p| p.assist_count).sum();

    let last_a_side = rounds.last().map(|r| r.team_a_side).unwrap_or(TEAM_CT);
    let last_b_side = rounds.last().map(|r| r.team_b_side).unwrap_or(TEAM_T);
    let (winner_name, winner_side) = match team_a_score.cmp(&team_b_score) {
        std::cmp::Ordering::Greater => (team_a_name.clone(), last_a_side),
        std::cmp::Ordering::Less => (team_b_name.clone(), last_b_side),
        std::cmp::Ordering::Equal => (String::new(), TEAM_UNASSIGNED),
    };

    let team_a = CsdmTeam {
        id: row
            .team_a_id
            .clone()
            .unwrap_or_else(|| format!("{}-A", row.id)),
        match_checksum: checksum.clone(),
        current_side: last_a_side,
        name: team_a_name,
        letter: "A".into(),
        score: team_a_score,
        score_first_half: first_half_a,
        score_second_half: second_half_a,
    };
    let team_b = CsdmTeam {
        id: row
            .team_b_id
            .clone()
            .unwrap_or_else(|| format!("{}-B", row.id)),
        match_checksum: checksum.clone(),
        current_side: last_b_side,
        name: team_b_name,
        letter: "B".into(),
        score: team_b_score,
        score_first_half: first_half_b,
        score_second_half: second_half_b,
    };

    let source = row.source().to_owned();
    let demo_type = row
        .game_type
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "GOTV".into());

    Ok(CsdmMatch {
        framerate: tickrate,
        game_mode_str: row.game_mode.clone().unwrap_or_default(),
        match_id: row.id,
        parser_capability: row.parser_capability.clone(),
        shots_recorded,
        economy_recorded,
        positions_recorded,
        grenade_buys,
        checksum,
        demo_file_path: row.file_path.clone().unwrap_or_default(),
        game: "CS2".into(),
        name: row.file_name.clone(),
        source,
        r#type: demo_type,
        server_name: String::new(),
        client_name: String::new(),
        tick_count: row.duration_ticks,
        tickrate,
        frame_rate: tickrate,
        duration: row.duration_seconds(),
        game_mode: row.game_mode.clone().unwrap_or_default(),
        is_ranked: row.is_ranked.unwrap_or_default(),
        map_name: row.map_name.clone(),
        kill_count: total_kills.max(kills.len() as i64),
        death_count: total_deaths.max(kills.len() as i64),
        assist_count: total_assists,
        collateral_kill_count: 0,
        shot_count: shots.len() as i64,
        players: match_players,
        rounds,
        kills,
        blinds: Vec::new(),
        clutches: Vec::new(),
        shots,
        bombs_planted,
        bombs_defused,
        bombs_exploded,
        chat_messages: Vec::new(),
        players_economies,
        player_positions: Vec::new(),
        grenade_positions: Vec::new(),
        chicken_positions: Vec::new(),
        chicken_deaths: Vec::new(),
        team_a,
        team_b,
        winner_name,
        winner_side,
        max_rounds: row.max_rounds.unwrap_or_default(),
        date: row.effective_date(),
        comment: String::new(),
        analyze_date: row.imported_at.clone(),
        damages,
        tag_ids: Vec::new(),
        share_code: String::new(),
        has_vac_live_ban: false,
        teams_economy_stats: if economy_recorded {
            vec![eco_a, eco_b]
        } else {
            Vec::new()
        },
    })
}

fn reconcile_round_for_tick(
    raw_round: i64,
    tick: i64,
    boundaries: &[(i64, Option<i64>, Option<i64>)],
) -> Option<i64> {
    if boundaries.is_empty() {
        return Some(raw_round);
    }
    let (_, start, _) = boundaries.iter().find(|(n, _, _)| *n == raw_round)?;
    if start.is_some_and(|s| tick < s) {
        return boundaries
            .iter()
            .filter(|(n, _, end)| *n < raw_round && end.is_some_and(|e| e <= tick))
            .max_by_key(|(_, _, end)| *end)
            .map(|(n, _, _)| *n);
    }
    Some(raw_round)
}

fn record_economy_outcome(stats: &mut CsdmTeamEconomyStats, eco_type: &str, side: i64, won: bool) {
    let apply = |total: &mut i64,
                 w: &mut i64,
                 l: &mut i64,
                 w_ct: &mut i64,
                 l_ct: &mut i64,
                 w_t: &mut i64,
                 l_t: &mut i64| {
        *total += 1;
        if won {
            *w += 1;
            if side == TEAM_CT {
                *w_ct += 1;
            } else if side == TEAM_T {
                *w_t += 1;
            }
        } else {
            *l += 1;
            if side == TEAM_CT {
                *l_ct += 1;
            } else if side == TEAM_T {
                *l_t += 1;
            }
        }
    };
    match eco_type {
        "pistol" => apply(
            &mut stats.pistol_count,
            &mut stats.pistol_won_count,
            &mut stats.pistol_lost_count,
            &mut stats.pistol_won_as_ct_count,
            &mut stats.pistol_lost_as_ct_count,
            &mut stats.pistol_won_as_t_count,
            &mut stats.pistol_lost_as_t_count,
        ),
        "eco" => apply(
            &mut stats.eco_count,
            &mut stats.eco_won_count,
            &mut stats.eco_lost_count,
            &mut stats.eco_won_as_ct_count,
            &mut stats.eco_lost_as_ct_count,
            &mut stats.eco_won_as_t_count,
            &mut stats.eco_lost_as_t_count,
        ),
        "semi" => apply(
            &mut stats.semi_count,
            &mut stats.semi_won_count,
            &mut stats.semi_lost_count,
            &mut stats.semi_won_as_ct_count,
            &mut stats.semi_lost_as_ct_count,
            &mut stats.semi_won_as_t_count,
            &mut stats.semi_lost_as_t_count,
        ),
        "force-buy" => apply(
            &mut stats.force_buy_count,
            &mut stats.force_buy_won_count,
            &mut stats.force_buy_lost_count,
            &mut stats.force_buy_won_as_ct_count,
            &mut stats.force_buy_lost_as_ct_count,
            &mut stats.force_buy_won_as_t_count,
            &mut stats.force_buy_lost_as_t_count,
        ),
        _ => apply(
            &mut stats.full_count,
            &mut stats.full_won_count,
            &mut stats.full_lost_count,
            &mut stats.full_won_as_ct_count,
            &mut stats.full_lost_as_ct_count,
            &mut stats.full_won_as_t_count,
            &mut stats.full_lost_as_t_count,
        ),
    }
}

fn accumulate_team_economy(dst: &mut CsdmTeamEconomyStats, src: &CsdmTeamEconomyStats) {
    dst.pistol_count += src.pistol_count;
    dst.pistol_won_count += src.pistol_won_count;
    dst.pistol_lost_count += src.pistol_lost_count;
    dst.pistol_won_as_ct_count += src.pistol_won_as_ct_count;
    dst.pistol_lost_as_ct_count += src.pistol_lost_as_ct_count;
    dst.pistol_won_as_t_count += src.pistol_won_as_t_count;
    dst.pistol_lost_as_t_count += src.pistol_lost_as_t_count;
    dst.eco_count += src.eco_count;
    dst.eco_won_count += src.eco_won_count;
    dst.eco_lost_count += src.eco_lost_count;
    dst.eco_won_as_ct_count += src.eco_won_as_ct_count;
    dst.eco_lost_as_ct_count += src.eco_lost_as_ct_count;
    dst.eco_won_as_t_count += src.eco_won_as_t_count;
    dst.eco_lost_as_t_count += src.eco_lost_as_t_count;
    dst.semi_count += src.semi_count;
    dst.semi_won_count += src.semi_won_count;
    dst.semi_lost_count += src.semi_lost_count;
    dst.semi_won_as_ct_count += src.semi_won_as_ct_count;
    dst.semi_lost_as_ct_count += src.semi_lost_as_ct_count;
    dst.semi_won_as_t_count += src.semi_won_as_t_count;
    dst.semi_lost_as_t_count += src.semi_lost_as_t_count;
    dst.force_buy_count += src.force_buy_count;
    dst.force_buy_won_count += src.force_buy_won_count;
    dst.force_buy_lost_count += src.force_buy_lost_count;
    dst.force_buy_won_as_ct_count += src.force_buy_won_as_ct_count;
    dst.force_buy_lost_as_ct_count += src.force_buy_lost_as_ct_count;
    dst.force_buy_won_as_t_count += src.force_buy_won_as_t_count;
    dst.force_buy_lost_as_t_count += src.force_buy_lost_as_t_count;
    dst.full_count += src.full_count;
    dst.full_won_count += src.full_won_count;
    dst.full_lost_count += src.full_lost_count;
    dst.full_won_as_ct_count += src.full_won_as_ct_count;
    dst.full_lost_as_ct_count += src.full_lost_as_ct_count;
    dst.full_won_as_t_count += src.full_won_as_t_count;
    dst.full_lost_as_t_count += src.full_lost_as_t_count;
}

fn z_passes_radar_level(z: f64, threshold_z: Option<f64>, radar_level: Option<&str>) -> bool {
    let Some(thresh) = threshold_z.filter(|t| t.is_finite() && *t != 0.0) else {
        return true;
    };
    match radar_level {
        Some("lower") => z < thresh,
        Some("upper") => z >= thresh,
        _ => true,
    }
}

fn collect_match_heatmap_points(
    conn: &Connection,
    row: &RawMatchRow,
    filter: &MatchHeatmapFilter,
) -> Result<Vec<HeatmapPoint>, String> {
    let full = build_full_csdm_match(conn, row)?;
    let mut points = Vec::new();
    let check_round = |rn: i64| filter.rounds.is_empty() || filter.rounds.contains(&rn);
    let check_side = |s: i64| filter.sides.is_empty() || filter.sides.contains(&s);
    let check_steam =
        |sid: &str| filter.steam_ids.is_empty() || filter.steam_ids.iter().any(|x| x == sid);
    let check_team = |tname: &str| {
        filter.team_names.is_empty()
            || filter
                .team_names
                .iter()
                .any(|t| t.eq_ignore_ascii_case(tname))
    };

    match filter.event.as_str() {
        "kills" => {
            for k in &full.kills {
                if !k.has_positions {
                    continue;
                }
                if check_round(k.round_number)
                    && check_side(k.killer_side)
                    && check_steam(&k.killer_steam_id)
                    && check_team(&k.killer_team_name)
                    && z_passes_radar_level(
                        k.killer_z,
                        filter.threshold_z,
                        filter.radar_level.as_deref(),
                    )
                {
                    points.push(HeatmapPoint {
                        x: k.killer_x,
                        y: k.killer_y,
                    });
                }
            }
        }
        "deaths" => {
            for k in &full.kills {
                if !k.has_positions {
                    continue;
                }
                if check_round(k.round_number)
                    && check_side(k.victim_side)
                    && check_steam(&k.victim_steam_id)
                    && check_team(&k.victim_team_name)
                    && z_passes_radar_level(
                        k.victim_z,
                        filter.threshold_z,
                        filter.radar_level.as_deref(),
                    )
                {
                    points.push(HeatmapPoint {
                        x: k.victim_x,
                        y: k.victim_y,
                    });
                }
            }
        }
        "shots" => {
            if table_exists(conn, "shots")? {
                let mut stmt = conn
                    .prepare(
                        "SELECT round_number, shooter_steamid, x, y, COALESCE(z, 0.0)
                         FROM shots WHERE match_id = ?1 AND x IS NOT NULL AND y IS NOT NULL",
                    )
                    .map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([row.id], |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, f64>(2)?,
                            r.get::<_, f64>(3)?,
                            r.get::<_, f64>(4)?,
                        ))
                    })
                    .map_err(|e| e.to_string())?;
                let mut side_cache: HashMap<i64, HashMap<String, i64>> = HashMap::new();
                for item in rows {
                    let (rn, sid, x, y, z) = item.map_err(|e| e.to_string())?;
                    if !check_round(rn) || !check_steam(&sid) {
                        continue;
                    }
                    let sides = side_cache.entry(rn).or_insert_with(|| {
                        load_round_player_sides(conn, row.id, rn).unwrap_or_default()
                    });
                    let side = sides.get(&sid).copied().unwrap_or(TEAM_UNASSIGNED);
                    if !check_side(side) {
                        continue;
                    }
                    let tname = full
                        .players
                        .iter()
                        .find(|p| p.steam_id == sid)
                        .map(|p| p.team_name.as_str())
                        .unwrap_or("");
                    if !check_team(tname) {
                        continue;
                    }
                    if z_passes_radar_level(z, filter.threshold_z, filter.radar_level.as_deref()) {
                        points.push(HeatmapPoint { x, y });
                    }
                }
            }
        }
        "smoke" | "flashbang" | "heGrenade" | "molotov" | "decoy" => {
            if table_exists(conn, "utility_events")? {
                let target_types: &[&str] = match filter.event.as_str() {
                    "smoke" => &["smoke"],
                    "flashbang" => &["flash"],
                    "heGrenade" => &["he"],
                    "molotov" => &["molotov", "incendiary"],
                    "decoy" => &["decoy"],
                    _ => &[],
                };
                let cols = table_columns(conn, "utility_events")?;
                let x_expr: String = if cols.contains("detonate_x") && cols.contains("land_x") {
                    "COALESCE(detonate_x, land_x, throw_x)".to_owned()
                } else if cols.contains("detonate_x") {
                    "COALESCE(detonate_x, throw_x)".to_owned()
                } else {
                    opt_col(&cols, "utility_events", "throw_x")
                };
                let y_expr: String = if cols.contains("detonate_y") && cols.contains("land_y") {
                    "COALESCE(detonate_y, land_y, throw_y)".to_owned()
                } else if cols.contains("detonate_y") {
                    "COALESCE(detonate_y, throw_y)".to_owned()
                } else {
                    opt_col(&cols, "utility_events", "throw_y")
                };
                let z_expr = if cols.contains("detonate_z") && cols.contains("land_z") {
                    "COALESCE(detonate_z, land_z, throw_z, 0.0)"
                } else if cols.contains("detonate_z") {
                    "COALESCE(detonate_z, throw_z, 0.0)"
                } else {
                    "0.0"
                };
                let sql = format!(
                    "SELECT round_number, utility_type, COALESCE({}, ''), thrower_team, {x_expr}, {y_expr}, {z_expr}
                     FROM utility_events WHERE match_id = ?1",
                    opt_col(&cols, "utility_events", "thrower_steamid"),
                );
                let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
                let rows = stmt
                    .query_map([row.id], |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                            r.get::<_, String>(3)?,
                            r.get::<_, Option<f64>>(4)?,
                            r.get::<_, Option<f64>>(5)?,
                            r.get::<_, Option<f64>>(6)?,
                        ))
                    })
                    .map_err(|e| e.to_string())?;
                for item in rows {
                    let (rn, ut, sid, side_str, x_opt, y_opt, z_opt) =
                        item.map_err(|e| e.to_string())?;
                    if !target_types.contains(&ut.as_str()) {
                        continue;
                    }
                    let (Some(x), Some(y)) = (x_opt, y_opt) else {
                        continue;
                    };
                    if !x.is_finite() || !y.is_finite() {
                        continue;
                    }
                    let z = z_opt.unwrap_or(0.0);
                    let side = side_to_team_number(Some(&side_str));
                    let tname = full
                        .players
                        .iter()
                        .find(|p| p.steam_id == sid)
                        .map(|p| p.team_name.as_str())
                        .unwrap_or("");
                    if check_round(rn)
                        && check_side(side)
                        && check_steam(&sid)
                        && check_team(tname)
                        && z_passes_radar_level(
                            z,
                            filter.threshold_z,
                            filter.radar_level.as_deref(),
                        )
                    {
                        points.push(HeatmapPoint { x, y });
                    }
                }
            }
        }
        other => return Err(format!("Unsupported heatmap event '{other}'")),
    }
    Ok(points)
}

fn compute_player_utility_rollups(
    conn: &Connection,
    steam_id: &str,
    match_count: i64,
) -> Result<(f64, f64, f64, f64), String> {
    if match_count <= 0 {
        return Ok((0.0, 0.0, 0.0, 0.0));
    }
    let source = if view_or_table_exists(conn, "utility_events_supported")?
        && table_columns(conn, "utility_events_supported")?.contains("thrower_steamid")
    {
        "utility_events_supported"
    } else if table_exists(conn, "utility_events")?
        && table_columns(conn, "utility_events")?.contains("thrower_steamid")
    {
        "utility_events"
    } else {
        return Ok((0.0, 0.0, 0.0, 0.0));
    };
    let cols = table_columns(conn, source)?;
    let blind_col = opt_col(&cols, source, "blind_enemy_duration");
    let flashed_col = opt_col(&cols, source, "enemies_blinded");
    let dmg_col = opt_col(&cols, source, "damage_enemy");
    let sql = format!(
        "SELECT
            COALESCE(SUM(CASE WHEN utility_type = 'smoke' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN utility_type = 'flash' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN utility_type = 'flash' THEN COALESCE({blind_col}, 0.0) ELSE 0.0 END), 0.0),
            COALESCE(SUM(CASE WHEN utility_type = 'flash' THEN COALESCE({flashed_col}, 0) ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN utility_type = 'he' THEN 1 ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN utility_type = 'he' THEN COALESCE({dmg_col}, 0) ELSE 0 END), 0)
         FROM {source}
         WHERE thrower_steamid = ?1"
    );
    let (smokes, flashes, blind_sum, flashed_sum, hes, he_dmg): (i64, i64, f64, i64, i64, i64) =
        conn.query_row(&sql, [steam_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let avg_blind = if flashes > 0 {
        round1(blind_sum / flashes as f64)
    } else {
        0.0
    };
    let avg_flashed = if flashes > 0 {
        round1(flashed_sum as f64 / flashes as f64)
    } else {
        0.0
    };
    let avg_he_dmg = if hes > 0 {
        round1(he_dmg as f64 / hes as f64)
    } else {
        0.0
    };
    let avg_smokes = round1(smokes as f64 / match_count as f64);
    Ok((avg_blind, avg_flashed, avg_he_dmg, avg_smokes))
}

// ---------------------------------------------------------------------------
// Tauri Command Entrypoints
// ---------------------------------------------------------------------------

pub(crate) fn app_store(app: &tauri::AppHandle) -> Result<Store, String> {
    let root = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    Ok(Store::new(root))
}

#[tauri::command]
pub async fn csdm_choose_library(app: tauri::AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("SQLite library", &["sqlite", "sqlite3", "db"])
            .blocking_pick_file()
            .map(|file| {
                file.into_path()
                    .map_err(|error| error.to_string())?
                    .into_os_string()
                    .into_string()
                    .map_err(|_| "The selected library path is not valid UTF-8.".to_owned())
            })
            .transpose()
    })
    .await
    .map_err(|error| error.to_string())?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoFile {
    name: String,
    path: String,
    size_bytes: u64,
    modified_at: Option<u64>,
}

fn demo_files(folder: &str) -> Result<Vec<DemoFile>, String> {
    let entries =
        fs::read_dir(folder).map_err(|error| format!("Could not read demo folder: {error}"))?;
    let mut demos = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("Could not read demo folder: {error}"))?;
        let file_type = entry.file_type().map_err(|error| error.to_string())?;
        if !file_type.is_file() {
            continue;
        }
        let path = entry.path();
        if !path
            .extension()
            .is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("dem"))
        {
            continue;
        }
        let metadata = entry.metadata().map_err(|error| error.to_string())?;
        demos.push(DemoFile {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: path.to_string_lossy().into_owned(),
            size_bytes: metadata.len(),
            modified_at: metadata
                .modified()
                .ok()
                .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
                .map(|duration| duration.as_secs()),
        });
    }
    demos.sort_by(|left, right| left.name.to_lowercase().cmp(&right.name.to_lowercase()));
    Ok(demos)
}

#[tauri::command]
pub async fn csdm_list_demo_files(folder: String) -> Result<Vec<DemoFile>, String> {
    tauri::async_runtime::spawn_blocking(move || demo_files(&folder))
        .await
        .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn csdm_choose_demo_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .blocking_pick_folder()
            .map(|folder| {
                folder
                    .into_path()
                    .map_err(|error| error.to_string())?
                    .into_os_string()
                    .into_string()
                    .map_err(|_| "The selected demo folder path is not valid UTF-8.".to_owned())
            })
            .transpose()
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn csdm_load_settings(app: tauri::AppHandle, defaults: Value) -> Result<Value, String> {
    app_store(&app)?.settings(defaults)
}

#[tauri::command]
pub fn csdm_save_settings(app: tauri::AppHandle, settings: Value) -> Result<(), String> {
    app_store(&app)?.save_settings(&settings)
}

#[tauri::command(async)]
pub fn csdm_request(
    app: tauri::AppHandle,
    name: String,
    payload: Option<Value>,
    library_path: Option<String>,
) -> Result<Value, String> {
    let store = app_store(&app)?;
    let settings = if name == "init-application" {
        store.settings(Value::Null)?
    } else {
        Value::Null
    };
    store.request_with_library(&name, payload, settings, library_path.as_deref())
}

// 10 Typed Tauri Commands for Wave 4C CSDM parity
#[tauri::command(async)]
pub fn csdm_init_application(
    app: tauri::AppHandle,
    library_path: Option<String>,
) -> Result<InitializeApplicationResponse, String> {
    let store = app_store(&app)?;
    let settings = store.settings(Value::Null)?;
    store.init_application(settings, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_matches_table(
    app: tauri::AppHandle,
    payload: Option<FetchMatchesTablePayload>,
    library_path: Option<String>,
) -> Result<Vec<CsdmMatchTable>, String> {
    app_store(&app)?.fetch_matches_table(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_match_by_checksum(
    app: tauri::AppHandle,
    checksum: String,
    library_path: Option<String>,
) -> Result<CsdmMatch, String> {
    app_store(&app)?.fetch_match_by_checksum(&checksum, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_2d_viewer_data(
    app: tauri::AppHandle,
    payload: Fetch2dViewerDataPayload,
    library_path: Option<String>,
) -> Result<CsdmViewer2dData, String> {
    app_store(&app)?.fetch_2d_viewer_data(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_match_heatmap_points(
    app: tauri::AppHandle,
    payload: MatchHeatmapFilter,
    library_path: Option<String>,
) -> Result<Vec<HeatmapPoint>, String> {
    app_store(&app)?.fetch_match_heatmap_points(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_player_heatmap_points(
    app: tauri::AppHandle,
    payload: PlayerHeatmapFilter,
    library_path: Option<String>,
) -> Result<Vec<HeatmapPoint>, String> {
    app_store(&app)?.fetch_player_heatmap_points(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_team_heatmap_points(
    app: tauri::AppHandle,
    payload: TeamHeatmapFilter,
    library_path: Option<String>,
) -> Result<Vec<HeatmapPoint>, String> {
    app_store(&app)?.fetch_team_heatmap_points(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_match_grenades_throw(
    app: tauri::AppHandle,
    checksum: String,
    library_path: Option<String>,
) -> Result<Vec<CsdmGrenadeThrow>, String> {
    app_store(&app)?.fetch_match_grenades_throw(&checksum, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_players_table(
    app: tauri::AppHandle,
    payload: Option<PlayersTableFilter>,
    library_path: Option<String>,
) -> Result<Vec<CsdmPlayerTable>, String> {
    app_store(&app)?.fetch_players_table(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_player_stats(
    app: tauri::AppHandle,
    payload: FetchPlayerStatsPayload,
    library_path: Option<String>,
) -> Result<CsdmPlayerProfile, String> {
    app_store(&app)?.fetch_player_stats(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_teams_table(
    app: tauri::AppHandle,
    payload: Option<TeamsTableFilter>,
    library_path: Option<String>,
) -> Result<Vec<CsdmTeamTable>, String> {
    app_store(&app)?.fetch_teams_table(payload, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_fetch_team(
    app: tauri::AppHandle,
    payload: TeamFiltersPayload,
    library_path: Option<String>,
) -> Result<CsdmTeamProfile, String> {
    app_store(&app)?.fetch_team(payload, library_path.as_deref())
}

// Match loader + CsThrowBack utility analysis & Queue-for-Capture commands
#[tauri::command(async)]
pub fn csdm_resolve_source_match(
    app: tauri::AppHandle,
    checksum: String,
    library_path: Option<String>,
) -> Result<ResolvedSourceMatch, String> {
    app_store(&app)?.resolve_source_match(&checksum, library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_list_utility_events(
    app: tauri::AppHandle,
    filter: Option<EventFilter>,
    library_path: Option<String>,
) -> Result<Vec<UtilityEventSummary>, String> {
    app_store(&app)?.utility_events(&filter.unwrap_or_default(), library_path.as_deref())
}

#[tauri::command(async)]
pub fn csdm_list_match_utility_events(
    app: tauri::AppHandle,
    match_id: i64,
    favorites_only: Option<bool>,
    collection_id: Option<i64>,
    tag_ids: Option<Vec<i64>>,
    library_path: Option<String>,
) -> Result<Vec<UtilityEventSummary>, String> {
    app_store(&app)?.utility_events(
        &EventFilter {
            match_ids: Some(vec![match_id]),
            favorites_only,
            collection_id,
            tag_ids,
            ..Default::default()
        },
        library_path.as_deref(),
    )
}

#[tauri::command(async)]
pub fn csdm_get_utility_event_detail(
    app: tauri::AppHandle,
    event_id: i64,
    library_path: Option<String>,
) -> Result<UtilityInspectorPayload, String> {
    app_store(&app)?.utility_inspector_detail(event_id, library_path.as_deref())
}

#[tauri::command]
pub fn csdm_set_utility_favorite(
    app: tauri::AppHandle,
    event_id: i64,
    favorite: bool,
    library_path: Option<String>,
) -> Result<(), String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::set_favorite(&conn, event_id, favorite).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_list_utility_tags(
    app: tauri::AppHandle,
    library_path: Option<String>,
) -> Result<Vec<UtilityTag>, String> {
    let (conn, _, _) = app_store(&app)?.open_for_read(library_path.as_deref())?;
    if !table_exists(&conn, "tags")? {
        return Ok(Vec::new());
    }
    queries::list_tags(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_tag_utility_event(
    app: tauri::AppHandle,
    event_id: i64,
    tag_name: String,
    library_path: Option<String>,
) -> Result<UtilityTag, String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::tag_event(&conn, event_id, &tag_name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_untag_utility_event(
    app: tauri::AppHandle,
    event_id: i64,
    tag_id: i64,
    library_path: Option<String>,
) -> Result<(), String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::untag_event(&conn, event_id, tag_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_list_utility_collections(
    app: tauri::AppHandle,
    library_path: Option<String>,
) -> Result<Vec<Collection>, String> {
    let (conn, _, _) = app_store(&app)?.open_for_read(library_path.as_deref())?;
    if !table_exists(&conn, "collections")? {
        return Ok(Vec::new());
    }
    queries::list_collections(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_create_utility_collection(
    app: tauri::AppHandle,
    name: String,
    library_path: Option<String>,
) -> Result<Collection, String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::create_collection(&conn, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_delete_utility_collection(
    app: tauri::AppHandle,
    collection_id: i64,
    library_path: Option<String>,
) -> Result<(), String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::delete_collection(&conn, collection_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_add_to_utility_collection(
    app: tauri::AppHandle,
    collection_id: i64,
    event_ids: Vec<i64>,
    library_path: Option<String>,
) -> Result<(), String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::add_to_collection(&conn, collection_id, &event_ids).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn csdm_remove_from_utility_collection(
    app: tauri::AppHandle,
    collection_id: i64,
    event_id: i64,
    library_path: Option<String>,
) -> Result<(), String> {
    let (conn, _) = app_store(&app)?.open_for_write(library_path.as_deref())?;
    queries::remove_from_collection(&conn, collection_id, event_id).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn csdm_queue_utility_for_capture(
    app: tauri::AppHandle,
    event_ids: Vec<i64>,
    group_utility_sets: Option<bool>,
    utility_set_window: Option<f64>,
    output_dir: Option<String>,
    library_path: Option<String>,
) -> Result<QueuedCaptureJobReceipt, String> {
    let receipt = app_store(&app)?.queue_utility_for_capture(
        event_ids,
        group_utility_sets.unwrap_or(true),
        utility_set_window,
        output_dir,
        library_path.as_deref(),
    )?;
    app.state::<crate::capture_queue::CaptureQueueState>()
        .start_radar_worker();
    Ok(receipt)
}

#[tauri::command(async)]
pub fn csdm_list_utility_capture_jobs(
    app: tauri::AppHandle,
    library_path: Option<String>,
) -> Result<Vec<UtilityCaptureJob>, String> {
    app_store(&app)?.utility_capture_jobs(library_path.as_deref())
}

#[tauri::command]
pub async fn csdm_choose_file(
    app: tauri::AppHandle,
    title: Option<String>,
    filter_name: Option<String>,
    extensions: Option<Vec<String>>,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app.dialog().file();
        if let Some(t) = title.filter(|s| !s.trim().is_empty()) {
            dialog = dialog.set_title(&t);
        }
        if let Some(exts) = extensions.filter(|list| !list.is_empty()) {
            let ext_refs: Vec<&str> = exts.iter().map(String::as_str).collect();
            let label = filter_name.as_deref().unwrap_or("Supported files");
            dialog = dialog.add_filter(label, &ext_refs);
        }
        dialog
            .blocking_pick_file()
            .map(|file| {
                file.into_path()
                    .map_err(|error| error.to_string())?
                    .into_os_string()
                    .into_string()
                    .map_err(|_| "The selected file path is not valid UTF-8.".to_owned())
            })
            .transpose()
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn csdm_reveal_path(path: String) -> Result<bool, String> {
    let trimmed = path.trim().to_owned();
    if trimmed.is_empty() {
        return Err("No file or folder path was provided.".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let target = PathBuf::from(&trimmed);
        if !target.exists() {
            return Err(format!("Path does not exist: {}", target.display()));
        }
        #[cfg(target_os = "windows")]
        {
            let mut cmd = std::process::Command::new("explorer");
            if target.is_file() {
                cmd.arg(format!("/select,{}", target.display()));
            } else {
                cmd.arg(&target);
            }
            cmd.spawn()
                .map_err(|e| format!("Could not open File Explorer: {e}"))?;
        }
        #[cfg(target_os = "macos")]
        {
            let mut cmd = std::process::Command::new("open");
            if target.is_file() {
                cmd.arg("-R");
            }
            cmd.arg(&target);
            cmd.spawn()
                .map_err(|e| format!("Could not open Finder: {e}"))?;
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            let open_dir = if target.is_file() {
                target.parent().unwrap_or(&target)
            } else {
                &target
            };
            std::process::Command::new("xdg-open")
                .arg(open_dir)
                .spawn()
                .map_err(|e| format!("Could not open file manager: {e}"))?;
        }
        Ok(true)
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
pub fn csdm_path_exists(path: String) -> Result<bool, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Ok(false);
    }
    Ok(Path::new(trimmed).exists())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryInfo {
    pub path: String,
    pub exists: bool,
    pub writable: bool,
    pub size_bytes: u64,
    pub journal_mode: String,
    pub match_count: i64,
    pub utility_event_count: i64,
    pub capture_job_count: i64,
}

#[tauri::command(async)]
pub fn csdm_get_library_info(
    app: tauri::AppHandle,
    library_path: Option<String>,
) -> Result<LibraryInfo, String> {
    let store = app_store(&app)?;
    let (conn, db_path, writable) = store.open_for_read(library_path.as_deref())?;
    let size_bytes = fs::metadata(&db_path).map(|m| m.len()).unwrap_or(0);
    let journal_mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap_or_else(|_| "unknown".into());
    let match_count: i64 = if table_exists(&conn, "matches")? {
        conn.query_row("SELECT COUNT(*) FROM matches", [], |r| r.get(0))
            .unwrap_or(0)
    } else {
        0
    };
    let utility_event_count: i64 = if table_exists(&conn, "utility_events")? {
        conn.query_row("SELECT COUNT(*) FROM utility_events", [], |r| r.get(0))
            .unwrap_or(0)
    } else {
        0
    };
    let capture_job_count: i64 = if table_exists(&conn, "capture_jobs")? {
        conn.query_row("SELECT COUNT(*) FROM capture_jobs", [], |r| r.get(0))
            .unwrap_or(0)
    } else {
        0
    };
    Ok(LibraryInfo {
        path: db_path.to_string_lossy().into_owned(),
        exists: db_path.is_file(),
        writable,
        size_bytes,
        journal_mode,
        match_count,
        utility_event_count,
        capture_job_count,
    })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDcnCatalogFile {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: usize,
}

#[tauri::command]
pub async fn csdm_export_dcn_catalog_json(
    app: tauri::AppHandle,
    filename: String,
    contents: String,
    output_dir: Option<String>,
) -> Result<SavedDcnCatalogFile, String> {
    let default_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("dcn-exports");
    tauri::async_runtime::spawn_blocking(move || {
        let base_dir = match output_dir.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()) {
            Some(dir) => {
                let p = PathBuf::from(dir);
                if !p.is_absolute() {
                    return Err("Export directory must be an absolute path.".into());
                }
                p
            }
            None => default_dir,
        };
        fs::create_dir_all(&base_dir)
            .map_err(|e| format!("Could not create export directory: {e}"))?;
        let raw_name = Path::new(&filename)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("dcn-catalog.json");
        let safe_stem: String = raw_name
            .trim_end_matches(".json")
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' })
            .collect();
        let final_name = if safe_stem.is_empty() {
            "dcn-catalog.json".to_owned()
        } else {
            format!("{safe_stem}.json")
        };
        let mut target = base_dir.join(&final_name);
        if target.exists() {
            let stamp = std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let stem = final_name.trim_end_matches(".json");
            target = base_dir.join(format!("{stem}-{stamp}.json"));
        }
        let bytes = contents.as_bytes();
        fs::write(&target, bytes).map_err(|e| format!("Could not write catalog file: {e}"))?;
        let saved_name = target
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&final_name)
            .to_owned();
        Ok(SavedDcnCatalogFile {
            path: target.to_string_lossy().into_owned(),
            directory: base_dir.to_string_lossy().into_owned(),
            filename: saved_name,
            bytes_written: bytes.len(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedHeatmapPng {
    pub path: String,
    pub directory: String,
    pub filename: String,
    pub bytes_written: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchPlayerResult {
    steam_id: String,
    name: String,
}

fn decode_base64_bytes(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .collect();
    if cleaned.is_empty() {
        return Err("Base64 payload is empty.".into());
    }
    if cleaned.len() % 4 != 0 {
        return Err("Invalid base64 length.".into());
    }
    let val = |b: u8| -> Result<u8, String> {
        match b {
            b'A'..=b'Z' => Ok(b - b'A'),
            b'a'..=b'z' => Ok(b - b'a' + 26),
            b'0'..=b'9' => Ok(b - b'0' + 52),
            b'+' => Ok(62),
            b'/' => Ok(63),
            _ => Err(format!("Invalid base64 character: {}", b as char)),
        }
    };
    let mut out = Vec::with_capacity((cleaned.len() / 4) * 3);
    for chunk in cleaned.chunks_exact(4) {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        out.push((a << 2) | (b >> 4));
        if chunk[2] != b'=' {
            let c = val(chunk[2])?;
            out.push((b << 4) | (c >> 2));
            if chunk[3] != b'=' {
                let d = val(chunk[3])?;
                out.push((c << 6) | d);
            }
        }
    }
    Ok(out)
}

fn search_local_players(
    conn: &Connection,
    query: &str,
    ignored: &std::collections::HashSet<String>,
) -> Result<Vec<SearchPlayerResult>, String> {
    if !table_exists(conn, "players")? {
        return Ok(Vec::new());
    }
    let pattern = format!("%{}%", query.to_lowercase());
    let mut stmt = conn
        .prepare(
            "SELECT steamid, MAX(name) AS display_name
             FROM players
             WHERE (?1 = '%%' OR LOWER(name) LIKE ?1 OR LOWER(steamid) LIKE ?1)
             GROUP BY steamid
             ORDER BY display_name COLLATE NOCASE ASC
             LIMIT 50",
        )
        .map_err(|e| format!("Could not query players: {e}"))?;
    let rows = stmt
        .query_map([pattern], |row| {
            Ok(SearchPlayerResult {
                steam_id: row.get(0)?,
                name: row.get(1)?,
            })
        })
        .map_err(|e| format!("Could not read players: {e}"))?;
    let mut out = Vec::new();
    for item in rows {
        let row = item.map_err(|e| e.to_string())?;
        if ignored.contains(&row.steam_id) {
            continue;
        }
        out.push(row);
        if out.len() >= 25 {
            break;
        }
    }
    Ok(out)
}

#[tauri::command]
pub async fn csdm_choose_save_file(
    app: tauri::AppHandle,
    default_name: Option<String>,
    title: Option<String>,
    filter_name: Option<String>,
    extensions: Option<Vec<String>>,
) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut builder = app.dialog().file();
        if let Some(t) = title.as_deref().filter(|s| !s.trim().is_empty()) {
            builder = builder.set_title(t);
        }
        if let Some(name) = default_name.as_deref().filter(|s| !s.trim().is_empty()) {
            builder = builder.set_file_name(name);
        }
        if let Some(exts) = extensions.as_ref().filter(|v| !v.is_empty()) {
            let ext_refs: Vec<&str> = exts.iter().map(String::as_str).collect();
            let label = filter_name.as_deref().unwrap_or("File");
            builder = builder.add_filter(label, &ext_refs);
        }
        builder
            .blocking_save_file()
            .map(|file| {
                file.into_path()
                    .map_err(|error| error.to_string())?
                    .into_os_string()
                    .into_string()
                    .map_err(|_| "The selected save path is not valid UTF-8.".to_owned())
            })
            .transpose()
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn csdm_export_heatmap_png(
    app: tauri::AppHandle,
    base64_png: String,
    file_path: Option<String>,
    filename: Option<String>,
) -> Result<SavedHeatmapPng, String> {
    let default_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("heatmap-exports");
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = decode_base64_bytes(&base64_png)?;
        let target = if let Some(explicit) = file_path.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let p = PathBuf::from(explicit);
            if let Some(parent) = p.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Could not create export folder: {e}"))?;
            }
            p
        } else {
            fs::create_dir_all(&default_dir)
                .map_err(|e| format!("Could not create heatmap-exports folder: {e}"))?;
            let raw_name = filename.as_deref().unwrap_or("heatmap.png");
            let safe_stem: String = raw_name
                .trim_end_matches(".png")
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '-' })
                .collect();
            let stamp = std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let stem = if safe_stem.is_empty() { "heatmap" } else { &safe_stem };
            default_dir.join(format!("{stem}-{stamp}.png"))
        };
        fs::write(&target, &bytes).map_err(|e| format!("Could not write heatmap PNG: {e}"))?;
        let saved_name = target
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("heatmap.png")
            .to_owned();
        let dir_str = target
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(SavedHeatmapPng {
            path: target.to_string_lossy().into_owned(),
            directory: dir_str,
            filename: saved_name,
            bytes_written: bytes.len(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

fn read_player_comment(conn: &Connection, steam_id: &str) -> Result<String, String> {
    if !table_exists(conn, "player_comments")? {
        return Ok(String::new());
    }
    let found: Option<String> = conn
        .query_row(
            "SELECT comment FROM player_comments WHERE steam_id = ?1",
            [steam_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    Ok(found.unwrap_or_default())
}

fn save_player_comment(conn: &Connection, steam_id: &str, comment: &str) -> Result<(), String> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS player_comments (
            steam_id TEXT PRIMARY KEY,
            comment TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );",
    )
    .map_err(|e| format!("Could not initialize player_comments table: {e}"))?;
    let now = std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into());
    conn.execute(
        "INSERT INTO player_comments (steam_id, comment, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(steam_id) DO UPDATE SET comment = excluded.comment, updated_at = excluded.updated_at",
        params![steam_id, comment, now],
    )
    .map_err(|e| format!("Could not save player comment: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn csdm_window_action(window: tauri::Window, action: String) -> Result<bool, String> {
    match action.as_str() {
        "is-maximized" => window.is_maximized().map_err(|error| error.to_string()),
        "maximize" => window
            .maximize()
            .map(|_| true)
            .map_err(|error| error.to_string()),
        "unmaximize" => window
            .unmaximize()
            .map(|_| true)
            .map_err(|error| error.to_string()),
        "minimize" => window
            .minimize()
            .map(|_| true)
            .map_err(|error| error.to_string()),
        "close" => window
            .close()
            .map(|_| true)
            .map_err(|error| error.to_string()),
        "start-dragging" => window
            .start_dragging()
            .map(|_| true)
            .map_err(|error| error.to_string()),
        _ => Err(format!("Unsupported window action: {action}")),
    }
}

// ---------------------------------------------------------------------------
// Unit Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::params;
    use serde_json::json;

    #[test]
    fn fresh_library_reports_actual_empty_state_calibrated_maps_and_rejects_unported_requests() {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::new(directory.path().to_owned());
        let settings = json!({"ui":{"theme":"dark"}});
        assert_eq!(store.settings(settings.clone()).unwrap(), settings);
        assert_eq!(
            store
                .request("connect-database", None, settings.clone())
                .unwrap(),
            Value::Null
        );
        assert!(
            store
                .request(
                    "connect-database",
                    Some(json!({"host":"localhost"})),
                    settings.clone()
                )
                .unwrap_err()
                .contains("External CS Demo Manager database settings")
        );

        let initial = store
            .request("init-application", None, settings.clone())
            .unwrap();
        assert_eq!(initial["matchChecksums"], json!([]));
        assert_eq!(initial["faceitAccounts"], json!([]));
        assert_eq!(initial["fiveEPlayAccounts"], json!([]));
        assert_eq!(initial["renownAccounts"], json!([]));
        let maps = initial["maps"].as_array().expect("calibrated maps");
        assert!(maps.len() >= 11);
        let cbble = maps
            .iter()
            .find(|m| m["name"] == "de_cbble")
            .expect("de_cbble map entry");
        assert_eq!(cbble["posX"], json!(-3615.0));
        assert_eq!(cbble["posY"], json!(2712.0));
        assert_eq!(cbble["scale"], json!(4.724792));
        let nuke = maps
            .iter()
            .find(|m| m["name"] == "de_nuke")
            .expect("de_nuke map entry");
        assert_eq!(nuke["thresholdZ"], json!(-495.0));

        assert_eq!(
            store
                .request("fetch-matches-table", None, settings)
                .unwrap(),
            json!([])
        );
        let unported_err = store
            .request("delete-matches", None, Value::Null)
            .unwrap_err();
        assert!(unported_err.contains("Not available yet"));
        assert!(unported_err.contains("not been ported"));
    }

    #[test]
    fn typed_handlers_serve_matches_players_teams_heatmap_grenades_and_packed_2d_viewer() {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::new(directory.path().to_owned());
        let settings = json!({"ui":{"theme":"dark"}});
        let conn = store.database().unwrap();

        conn.execute(
            "INSERT INTO teams (id, display_name) VALUES ('team-alpha', 'Alpha Squad'), ('team-bravo', 'Bravo Unit')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO matches (
                id, file_path, file_name, map_name, tick_rate, duration_ticks, rounds_count,
                score_ct, score_t, imported_at, parser_capability, source_sha256,
                effect_attribution_version, csdm_checksum, match_date,
                team_a_name, team_b_name, team_a_id, team_b_id, team_a_score, team_b_score
             ) VALUES (
                1001, 'C:/demos/alpha-vs-bravo-m1-inferno.dem', 'alpha-vs-bravo-m1-inferno.dem',
                'de_inferno', 64.0, 12800, 2, 1, 1, '2026-12-25T10:00:00Z', 'native-full-v3',
                ?1, 2, 'real-checksum', '2026-12-25T09:00:00Z',
                'Alpha Squad', 'Bravo Unit', 'team-alpha', 'team-bravo', 13, 9
             )",
            params!["a".repeat(64)],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO players (match_id, steamid, name, stable_team, clan_name)
             VALUES (1001, '76561198000000001', 'Alice', 'A', 'Alpha Squad'),
                    (1001, '76561198000000002', 'Bob', 'B', 'Bravo Unit')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO rounds (
                match_id, round_number, start_tick, freeze_end_tick, end_tick,
                winner, end_reason, ct_equip_value, t_equip_value,
                team_a_side, team_b_side, team_a_economy_type, team_b_economy_type
             ) VALUES
                (1001, 1, 100, 200, 1200, 'CT', 't_killed', 4200, 4100, 'CT', 'T', 'pistol', 'pistol'),
                (1001, 2, 1300, 1400, 2400, 'T', 'bomb_exploded', 22500, 24100, 'CT', 'T', 'full', 'full')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO player_round_combat (
                match_id, round_number, steamid, side, enemy_kills, deaths,
                enemy_assists, enemy_health_damage, effective_enemy_health_damage, stable_team
             ) VALUES
                (1001, 1, '76561198000000001', 'CT', 2, 0, 0, 180, 160, 'A'),
                (1001, 1, '76561198000000002', 'T', 0, 1, 0, 40, 40, 'B'),
                (1001, 2, '76561198000000001', 'CT', 0, 1, 1, 55, 55, 'A'),
                (1001, 2, '76561198000000002', 'T', 1, 0, 0, 110, 100, 'B')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO player_match_stats (
                match_id, steamid, stable_team, kills, deaths, assists, adr, kast, hs_pct,
                opening_kills, opening_deaths, trade_kills, clutches_won, rating_version, rating_value
             ) VALUES
                (1001, '76561198000000001', 'A', 2, 1, 1, 107.5, 100.0, 50.0, 1, 1, 0, 1, 'hltv2', 1.35),
                (1001, '76561198000000002', 'B', 1, 1, 0, 70.0, 50.0, 100.0, 1, 1, 0, 0, 'hltv2', 0.92)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO raw_combat_deaths (
                match_id, source_index, event_order, tick, round_number, weapon,
                attacker_steamid, attacker_side, victim_steamid, victim_side, assister_steamid
             ) VALUES
                (1001, 0, 1, 500, 1, 'usp_silencer', '76561198000000001', 'CT', '76561198000000002', 'T', NULL),
                (1001, 1, 2, 1800, 2, 'ak47', '76561198000000002', 'T', '76561198000000001', 'CT', NULL)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO raw_combat_hurts (
                match_id, source_index, event_order, tick, round_number, weapon,
                attacker_steamid, attacker_side, victim_steamid, victim_side,
                raw_dmg_health, start_health, post_health, effective_health_damage
             ) VALUES
                (1001, 0, 1, 500, 1, 'usp_silencer', '76561198000000001', 'CT', '76561198000000002', 'T', 112, 100, 0, 100),
                (1001, 1, 2, 1800, 2, 'ak47', '76561198000000002', 'T', '76561198000000001', 'CT', 108, 100, 0, 100)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO shots (match_id, round_number, tick, shooter_steamid, weapon, fire_mode, x, y, z, pitch, yaw)
             VALUES (1001, 1, 498, '76561198000000001', 'usp_silencer', 0, 410.0, 1820.0, 128.0, -2.5, 90.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO grenade_buys (match_id, round_number, steamid, utility_type, count)
             VALUES (1001, 1, '76561198000000001', 'smoke', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO utility_events (
                id, match_id, round_number, utility_type, thrower_steamid, thrower_name, thrower_team,
                observer_slot, throw_tick, throw_time, throw_x, throw_y, throw_z,
                detonate_tick, detonate_x, detonate_y, detonate_z,
                trajectory, bounces, projectile_entity_id,
                blind_attribution_complete, damage_attribution_complete,
                kill_attribution_complete, assist_attribution_complete,
                throw_pitch, throw_yaw, throw_vel_x, throw_vel_y, throw_vel_z
             ) VALUES (
                1000001, 1001, 1, 'smoke', '76561198000000001', 'Alice', 'CT',
                2, 350, 5.4, 400.0, 1800.0, 128.0,
                478, 820.0, 2400.0, 160.0,
                '[[350.0,400.0,1800.0,128.0],[410.0,610.0,2100.0,220.0],[478.0,820.0,2400.0,160.0]]',
                '[[440.0,740.0,2310.0,145.0]]', 77,
                1, 1, 1, 1, -18.5, 74.0, 12.0, 5.0, 0.0
             )",
            [],
        )
        .unwrap();

        // Pack 2 player ticks (i32 ticks + f32 coords) for round 1
        let ticks_alice: Vec<u8> = [350_i32, 500_i32]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect();
        let x_alice: Vec<u8> = [400.0_f32, 412.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let y_alice: Vec<u8> = [1800.0_f32, 1825.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let z_alice: Vec<u8> = [128.0_f32, 128.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let yaw_alice: Vec<u8> = [74.0_f32, 88.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let flags_alice = vec![1_u8 | (2 << 3), 1_u8 | (2 << 3)];

        let ticks_bob: Vec<u8> = [350_i32, 500_i32]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect();
        let x_bob: Vec<u8> = [830.0_f32, 845.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let y_bob: Vec<u8> = [2410.0_f32, 2420.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let z_bob: Vec<u8> = [160.0_f32, 160.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let yaw_bob: Vec<u8> = [-90.0_f32, -92.0_f32]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        let flags_bob = vec![1_u8 | (1 << 3), 0_u8 | (1 << 3)];

        conn.execute(
            "INSERT INTO packed_player_positions (
                match_id, round_number, steamid, name, format_version, sample_count,
                ticks_blob, x_blob, y_blob, z_blob, yaw_blob, flags_blob, state_ticks_blob, state_blob
             ) VALUES
                (1001, 1, '76561198000000001', 'Alice', 1, 2, ?1, ?2, ?3, ?4, ?5, ?6, X'', X''),
                (1001, 1, '76561198000000002', 'Bob', 1, 2, ?7, ?8, ?9, ?10, ?11, ?12, X'', X'')",
            params![
                ticks_alice, x_alice, y_alice, z_alice, yaw_alice, flags_alice,
                ticks_bob, x_bob, y_bob, z_bob, yaw_bob, flags_bob
            ],
        )
        .unwrap();

        let g_ticks: Vec<u8> = [350_i32, 478_i32]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect();
        let g_xyz: Vec<u8> = [400.0_f32, 1800.0, 128.0, 820.0, 2400.0, 160.0]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect();
        conn.execute(
            "INSERT INTO packed_grenade_positions (
                match_id, round_number, trajectory_index, entity_id, grenade_type,
                thrower_steamid, format_version, sample_count, ticks_blob, xyz_blob
             ) VALUES (1001, 1, 0, 77, 'CSmokeGrenadeProjectile', '76561198000000001', 1, 2, ?1, ?2)",
            params![g_ticks, g_xyz],
        )
        .unwrap();
        drop(conn);

        // 1. init-application
        let init = store.init_application(settings.clone(), None).unwrap();
        assert_eq!(init.match_checksums, vec!["real-checksum"]);

        // 2. fetch-matches-table
        let matches = store.fetch_matches_table(None, None).unwrap();
        assert_eq!(matches.len(), 1);
        assert_eq!(matches[0].checksum, "real-checksum");
        assert_eq!(matches[0].team_a_name, "Alpha Squad");
        assert_eq!(matches[0].team_b_name, "Bravo Unit");
        assert_eq!(matches[0].team_a_score, 13);
        assert_eq!(matches[0].team_b_score, 9);
        assert_eq!(matches[0].kill_count, 3);
        assert_eq!(matches[0].players.len(), 2);
        let filter: FetchPlayerStatsPayload = serde_json::from_value(json!({
            "steamId":"76561198000000001","games":["CSGO"],"ranking":"all"
        }))
        .unwrap();
        assert!(
            store
                .fetch_matches_table(Some(filter.filters.clone()), None)
                .unwrap()
                .is_empty()
        );
        let excluded = store.fetch_player_stats(filter, None).unwrap();
        assert_eq!(excluded.match_count, 0);
        assert!(excluded.matches.is_empty());

        // 3. fetch-match-by-checksum (works for both csdm_checksum AND local-1001)
        let m1 = store
            .fetch_match_by_checksum("real-checksum", None)
            .unwrap();
        let m2 = store.fetch_match_by_checksum("local-1001", None).unwrap();
        assert_eq!(m1.checksum, m2.checksum);
        assert_eq!(m1.players.len(), 2);
        assert_eq!(m1.rounds.len(), 2);
        let wire = serde_json::to_value(&m1).unwrap();
        assert_eq!(wire["players"][0]["matchChecksum"], m1.checksum);
        assert_eq!(
            wire["rounds"][0]["freezeTimeEndTick"],
            m1.rounds[0].freezetime_end_tick
        );
        assert_eq!(wire["framerate"], m1.frame_rate);
        assert!(
            store
                .request("fetch-player-sprays", None, Value::Null)
                .is_err()
        );
        assert_eq!(m1.kills.len(), 2);
        assert_eq!(m1.damages.len(), 2);
        assert_eq!(m1.shots.len(), 1);
        assert!(m1.economy_recorded);
        assert!(m1.shots_recorded);
        assert!(m1.positions_recorded);
        assert_eq!(m1.grenade_buys.len(), 1);
        assert_eq!(m1.grenade_buys[0].bought_count, 1);
        assert_eq!(m1.grenade_buys[0].thrown_count, 1);

        // 4. fetch-2d-viewer-data (decodes packed BLOBs)
        let viewer = store
            .fetch_2d_viewer_data(
                Fetch2dViewerDataPayload {
                    checksum: "real-checksum".into(),
                    round_number: 1,
                    demo_file_path: String::new(),
                },
                None,
            )
            .unwrap();
        assert_eq!(viewer.player_positions.len(), 4);
        assert_eq!(viewer.grenade_positions.len(), 2);
        assert_eq!(viewer.smokes_start.len(), 1);
        assert_eq!(viewer.kills.len(), 1);

        // 5. fetch-match-heatmap-points (kills, deaths, shots, smoke)
        let kill_pts = store
            .fetch_match_heatmap_points(
                MatchHeatmapFilter {
                    checksum: "real-checksum".into(),
                    event: "kills".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(kill_pts.len(), 1);
        assert!((kill_pts[0].x - 412.0).abs() < 0.01);

        let shot_pts = store
            .fetch_match_heatmap_points(
                MatchHeatmapFilter {
                    checksum: "real-checksum".into(),
                    event: "shots".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(shot_pts.len(), 1);

        let smoke_pts = store
            .fetch_match_heatmap_points(
                MatchHeatmapFilter {
                    checksum: "real-checksum".into(),
                    event: "smoke".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(smoke_pts.len(), 1);
        assert!((smoke_pts[0].x - 820.0).abs() < 0.01);

        // 6. fetch-match-grenades-throw
        let throws = store
            .fetch_match_grenades_throw("real-checksum", None)
            .unwrap();
        assert_eq!(throws.len(), 1);
        assert_eq!(throws[0].grenade_name, "Smoke Grenade");
        assert_eq!(throws[0].positions.len(), 3);
        assert!((throws[0].thrower_pitch - (-18.5)).abs() < 0.01);

        // 7 & 8. fetch-players-table & fetch-player-stats
        let players_table = store.fetch_players_table(None, None).unwrap();
        assert_eq!(players_table.len(), 2);
        let alice = store
            .fetch_player_stats(
                FetchPlayerStatsPayload {
                    steam_id: "76561198000000001".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(alice.name, "Alice");
        assert_eq!(alice.won_match_count, 1);
        assert_eq!(alice.kill_count, 2);
        assert_eq!(alice.average_smokes_thrown_per_match, 1.0);
        assert_eq!(alice.matches.len(), 1);

        // 9 & 10. fetch-teams-table & fetch-team
        let teams_table = store.fetch_teams_table(None, None).unwrap();
        assert_eq!(teams_table.len(), 2);
        let alpha = store
            .fetch_team(
                TeamFiltersPayload {
                    name: "Alpha Squad".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(alpha.won_match_count, 1);
        assert_eq!(alpha.round_count, 2);
        assert_eq!(alpha.economy_stats.pistol_won_count, 1);

        // Verify csdm_request JSON dispatch parity for all 10 message names
        assert!(
            store
                .request("fetch-matches-table", None, settings.clone())
                .unwrap()
                .is_array()
        );
        assert!(
            store
                .request(
                    "fetch-match-by-checksum",
                    Some(json!("real-checksum")),
                    settings.clone()
                )
                .unwrap()
                .is_object()
        );
        assert!(
            store
                .request(
                    "fetch-match-grenades-throw",
                    Some(json!("real-checksum")),
                    settings
                )
                .unwrap()
                .is_array()
        );
    }

    #[test]
    fn csthrowback_queue_for_capture_persists_jobs_and_external_sqlite_remains_readonly() {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::new(directory.path().to_owned());
        let conn = store.database().unwrap();
        conn.execute(
            "INSERT INTO matches (id, file_path, file_name, map_name, tick_rate, imported_at)
             VALUES (1001, 'C:/demos/capture.dem', 'capture.dem', 'de_mirage', 64.0, '2026-12-25T00:00:00Z')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO utility_events (
                id, match_id, round_number, utility_type, thrower_steamid, thrower_name,
                thrower_team, observer_slot, throw_tick, throw_x, throw_y, throw_z
             ) VALUES
                (1000001, 1001, 1, 'smoke', 's1', 'Alice', 'CT', 2, 1000, 0.0, 0.0, 0.0),
                (1000002, 1001, 1, 'flash', 's1', 'Alice', 'CT', 2, 1256, 5.0, 5.0, 0.0)",
            [],
        )
        .unwrap();
        // A legacy row with no source identity must never result in a
        // successful three-camera receipt.
        assert!(
            store
                .queue_utility_for_capture(vec![1000001], true, None, None, None)
                .unwrap_err()
                .contains("natively imported")
        );
        let demo = directory.path().join("capture.dem");
        fs::write(
            &demo,
            demostrike::capture_preflight::build_synthetic_cs2_demo_bytes(14202, "de_mirage"),
        )
        .unwrap();
        let sha = demostrike::filmstrike_locator::sha256_file(&demo).unwrap();
        conn.execute("UPDATE matches SET file_path=?1,source_sha256=?2,parser_capability='native-full-v3' WHERE id=1001",
            params![demo.to_str(), sha]).unwrap();
        conn.execute_batch(
            "INSERT INTO players(match_id,steamid,name) VALUES(1001,'76561198000000001','Alice');
             UPDATE utility_events SET thrower_steamid='76561198000000001', projectile_entity_id=id,
                 detonate_tick=throw_tick+64,detonate_x=100,detonate_y=100,detonate_z=50,
                 trajectory=json_array(json_array(throw_tick,0,0,0),json_array(throw_tick+64,100,100,50));"
        ).unwrap();
        let mut filter: EventFilter = serde_json::from_value(json!({
            "maps":["de_mirage"], "utilityTypes":["smoke"], "sides":["ct"],
            "playerNames":["alice"], "playerSteamIds":["76561198000000001"]
        }))
        .unwrap();
        let found = store.utility_events(&filter, None).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, 1000001);
        filter.teams = Some(vec!["T".into()]);
        assert!(store.utility_events(&filter, None).unwrap().is_empty());
        let detail = store.utility_inspector_detail(1000001, None).unwrap();
        let json = serde_json::to_string(&detail).unwrap();
        assert_eq!(json.matches("enemiesFlashedFacing").count(), 1);
        drop(conn);
        let receipt = store
            .queue_utility_for_capture(vec![1000001], true, Some(12.0), None, None)
            .unwrap();
        assert_eq!(receipt.status, "queued");
        assert_eq!(receipt.event_ids, vec![1000001, 1000002]);
        assert_eq!(receipt.job_ids, vec![receipt.job_id]);
        let queue = CaptureQueueStore::open(store.canonical_db_path()).unwrap();
        let detail = queue.get_job_detail(receipt.job_id).unwrap();
        assert_eq!(detail.job.thrower_name, "Alice");
        assert_eq!(detail.items.len(), 6);
        assert_eq!(detail.radar.len(), 2);
        assert!(
            detail
                .items
                .iter()
                .all(|item| item.request_json_path.is_file())
        );
        assert_eq!(
            queue
                .radar_request(receipt.job_id, 1000001)
                .unwrap()
                .takes
                .len(),
            3
        );
        queue.pause_job(receipt.job_id).unwrap();
        let history = store.utility_capture_jobs(None).unwrap();
        assert_eq!(history[0].status, "paused");
        assert_eq!(history[0].event_ids, receipt.event_ids);
        fs::write(&demo, b"changed").unwrap();
        assert!(
            store
                .queue_utility_for_capture(vec![1000001], false, None, None, None)
                .unwrap_err()
                .contains("differ")
        );
        assert_eq!(queue.list_jobs().unwrap().len(), 1);

        // External read-only fixture bytes must never be altered by read handlers
        let ext_path = directory.path().join("readonly-fixture.sqlite");
        let ext = Connection::open(&ext_path).unwrap();
        ext.execute_batch(
            "PRAGMA user_version = 6;
             CREATE TABLE matches (
                id INTEGER PRIMARY KEY, file_name TEXT NOT NULL, map_name TEXT NOT NULL,
                score_ct INTEGER NOT NULL, score_t INTEGER NOT NULL, imported_at TEXT NOT NULL,
                parser_capability TEXT NOT NULL
             );
             CREATE TABLE players (match_id INTEGER, steamid TEXT, name TEXT);
             CREATE TABLE rounds (match_id INTEGER, round_number INTEGER, winner TEXT, start_tick INTEGER, end_tick INTEGER);
             CREATE TABLE utility_events (id INTEGER PRIMARY KEY, match_id INTEGER, round_number INTEGER, utility_type TEXT, thrower_name TEXT, thrower_team TEXT, throw_tick INTEGER);
             INSERT INTO matches VALUES (101, 'ext.dem', 'de_mirage', 13, 9, '2026-01-01', 'synthetic-ci-only');
             INSERT INTO players VALUES (101, 'p1', 'ExtPlayer');",
        )
        .unwrap();
        drop(ext);
        let before_bytes = fs::read(&ext_path).unwrap();

        let ext_str = ext_path.to_str().unwrap();
        let ext_matches = store.fetch_matches_table(None, Some(ext_str)).unwrap();
        assert_eq!(ext_matches.len(), 1);
        assert_eq!(ext_matches[0].checksum, "local-101");
        let ext_players = store.fetch_players_table(None, Some(ext_str)).unwrap();
        assert_eq!(ext_players.len(), 1);
        assert_eq!(ext_players[0].name, "ExtPlayer");
        assert!(
            store
                .queue_utility_for_capture(vec![1], false, None, None, Some(ext_str))
                .unwrap_err()
                .contains("read-only mode")
        );
        assert_eq!(fs::read(&ext_path).unwrap(), before_bytes);
    }

    #[test]
    #[ignore = "requires PUBLIC_CS2_DEMO from the public CS2 decoder workflow"]
    fn public_recording_survives_restart_and_queues_a_filtered_throw() {
        let demo = PathBuf::from(std::env::var_os("PUBLIC_CS2_DEMO").unwrap());
        let files = demo_files(demo.parent().unwrap().to_str().unwrap()).unwrap();
        assert!(files.iter().any(|file| Path::new(&file.path) == demo));
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("demostrike.sqlite");
        let receipt = crate::import::import_native(&demo, &db).unwrap();
        let store = Store::new(dir.path().to_owned());
        let rows = store.fetch_matches_table(None, None).unwrap();
        assert_eq!(rows.len(), 1);
        let checksum = &rows[0].checksum;
        let source = store.resolve_source_match(checksum, None).unwrap();
        assert_eq!(source.match_id, receipt.match_id);
        assert!(source.writable);
        assert_eq!(source.csdm_match.rounds.len(), receipt.round_count);
        assert!(!store.fetch_players_table(None, None).unwrap().is_empty());
        assert!(!store.fetch_teams_table(None, None).unwrap().is_empty());
        assert!(
            !store
                .fetch_match_grenades_throw(checksum, None)
                .unwrap()
                .is_empty()
        );
        let throws = store.utility_events(&EventFilter::default(), None).unwrap();
        assert_eq!(throws.len(), 150);
        let selected = throws
            .iter()
            .find(|t| t.has_trajectory && t.throw_tick > 400 && t.detonate_pos.is_some())
            .unwrap();
        let filter: EventFilter = serde_json::from_value(json!({
            "maps":[selected.map_name], "utilityTypes":[selected.utility_type],
            "sides":[selected.thrower_team], "playerSteamIds":[selected.thrower_steamid]
        }))
        .unwrap();
        let filtered = store.utility_events(&filter, None).unwrap();
        assert!(filtered.iter().any(|t| t.id == selected.id));
        assert!(
            filtered
                .iter()
                .all(|t| t.thrower_steamid == selected.thrower_steamid
                    && t.utility_type == selected.utility_type
                    && t.thrower_team == selected.thrower_team)
        );
        let queued = store
            .queue_utility_for_capture(vec![selected.id], false, None, None, None)
            .unwrap();
        let detail = CaptureQueueStore::open(db)
            .unwrap()
            .get_job_detail(queued.job_id)
            .unwrap();
        assert_eq!(detail.items.len(), 3);
        assert_eq!(detail.radar.len(), 1);
        assert_eq!(detail.job.launch_count, 0);
    }

    #[test]
    fn demo_folder_lists_only_direct_demo_files_without_changing_them() {
        let directory = tempfile::tempdir().unwrap();
        let first = directory.path().join("alpha.dem");
        let second = directory.path().join("Beta.DEM");
        fs::write(&first, b"synthetic demo one").unwrap();
        fs::write(&second, b"synthetic demo two").unwrap();
        fs::write(directory.path().join("notes.txt"), b"not a demo").unwrap();
        let nested = directory.path().join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("hidden.dem"), b"not direct").unwrap();

        let demos = demo_files(directory.path().to_str().unwrap()).unwrap();
        assert_eq!(demos.len(), 2);
        assert_eq!(demos[0].name, "alpha.dem");
        assert_eq!(demos[0].size_bytes, 18);
        assert_eq!(demos[1].name, "Beta.DEM");
        assert_eq!(fs::read(&first).unwrap(), b"synthetic demo one");
        assert_eq!(fs::read(&second).unwrap(), b"synthetic demo two");
    }

    fn encode_test_varint_delta(values: &[i64]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut prev = 0_i64;
        for &value in values {
            let delta = value.wrapping_sub(prev);
            prev = value;
            let mut v = ((delta << 1) ^ (delta >> 63)) as u64;
            loop {
                let mut byte = (v & 0x7f) as u8;
                v >>= 7;
                if v != 0 {
                    byte |= 0x80;
                    out.push(byte);
                } else {
                    out.push(byte);
                    break;
                }
            }
        }
        out
    }

    #[test]
    fn decodes_w4a_zigzag_varint_packed_player_and_grenade_positions_in_2d_viewer() {
        let directory = tempfile::tempdir().unwrap();
        let store = Store::new(directory.path().to_owned());
        let conn = store.database().unwrap();

        conn.execute(
            "INSERT INTO matches (
                id, file_path, file_name, map_name, tick_rate, imported_at,
                parser_capability, csdm_checksum, viewer_position_version
             ) VALUES (
                2001, 'C:/demos/w4a.dem', 'w4a.dem', 'de_mirage', 64.0,
                '2026-12-25T12:00:00Z', 'native-full-v3', 'w4a-checksum', 2
             )",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO rounds (match_id, round_number, start_tick, end_tick, winner)
             VALUES (2001, 1, 1000, 1100, 'CT')",
            [],
        )
        .unwrap();

        let ticks = encode_test_varint_delta(&[1000, 1001, 1002]);
        let xs = encode_test_varint_delta(&[
            (-1234.567_f64 * 256.0).round() as i64,
            (-1231.123_f64 * 256.0).round() as i64,
            (-1228.004_f64 * 256.0).round() as i64,
        ]);
        let ys = encode_test_varint_delta(&[
            (2345.678_f64 * 256.0).round() as i64,
            (2348.999_f64 * 256.0).round() as i64,
            (2351.250_f64 * 256.0).round() as i64,
        ]);
        let zs = encode_test_varint_delta(&[
            (128.125_f64 * 256.0).round() as i64,
            (128.125_f64 * 256.0).round() as i64,
            (128.000_f64 * 256.0).round() as i64,
        ]);
        let yaws = encode_test_varint_delta(&[
            (-179.95_f64 * 100.0).round() as i64,
            (45.25_f64 * 100.0).round() as i64,
            0,
        ]);
        // Sample 0 & 1: alive CT with yaw+health; Sample 2: dead CT with health=0, no yaw
        let flags_alive_ct = PACKED_FLAG_ALIVE_KNOWN
            | PACKED_FLAG_ALIVE_VALUE
            | PACKED_FLAG_YAW_KNOWN
            | PACKED_FLAG_HEALTH_KNOWN
            | (1 << PACKED_FLAG_SIDE_SHIFT);
        let flags_dead_ct =
            PACKED_FLAG_ALIVE_KNOWN | PACKED_FLAG_HEALTH_KNOWN | (1 << PACKED_FLAG_SIDE_SHIFT);
        let flags_blob = vec![flags_alive_ct, flags_alive_ct, flags_dead_ct];
        let state_ticks = encode_test_varint_delta(&[1000, 1001, 1002]);
        let mut state_blob = Vec::new();
        // tick 1000: alive, CT(1), health 100
        state_blob.extend_from_slice(&[
            PACKED_FLAG_ALIVE_KNOWN | PACKED_FLAG_ALIVE_VALUE | PACKED_FLAG_HEALTH_KNOWN,
            1,
        ]);
        state_blob.extend_from_slice(&100_i16.to_le_bytes());
        // tick 1001: alive, CT(1), health 73
        state_blob.extend_from_slice(&[
            PACKED_FLAG_ALIVE_KNOWN | PACKED_FLAG_ALIVE_VALUE | PACKED_FLAG_HEALTH_KNOWN,
            1,
        ]);
        state_blob.extend_from_slice(&73_i16.to_le_bytes());
        // tick 1002: dead, CT(1), health 0
        state_blob.extend_from_slice(&[PACKED_FLAG_ALIVE_KNOWN | PACKED_FLAG_HEALTH_KNOWN, 1]);
        state_blob.extend_from_slice(&0_i16.to_le_bytes());

        conn.execute(
            "INSERT INTO packed_player_positions (
                match_id, round_number, steamid, name, format_version, sample_count,
                ticks_blob, x_blob, y_blob, z_blob, yaw_blob, flags_blob,
                state_ticks_blob, state_blob
             ) VALUES (2001, 1, '76561198000000001', 'Alice', 1, 3, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![ticks, xs, ys, zs, yaws, flags_blob, state_ticks, state_blob],
        )
        .unwrap();

        let g_ticks = encode_test_varint_delta(&[1005, 1015]);
        let mut g_xyz = Vec::new();
        for (gx, gy, gz) in [
            (-512.345_f32, 1024.789_f32, 64.125_f32),
            (120.75_f32, 1500.0_f32, 16.0_f32),
        ] {
            g_xyz.extend_from_slice(&gx.to_le_bytes());
            g_xyz.extend_from_slice(&gy.to_le_bytes());
            g_xyz.extend_from_slice(&gz.to_le_bytes());
        }
        conn.execute(
            "INSERT INTO packed_grenade_positions (
                match_id, round_number, trajectory_index, entity_id, grenade_type,
                thrower_steamid, format_version, sample_count, ticks_blob, xyz_blob
             ) VALUES (2001, 1, 3, 99, 'CSmokeGrenadeProjectile', '76561198000000001', 1, 2, ?1, ?2)",
            params![g_ticks, g_xyz],
        )
        .unwrap();
        drop(conn);

        let viewer = store
            .fetch_2d_viewer_data(
                Fetch2dViewerDataPayload {
                    checksum: "w4a-checksum".into(),
                    round_number: 1,
                    demo_file_path: String::new(),
                },
                None,
            )
            .unwrap();
        assert_eq!(viewer.player_positions.len(), 3);
        assert!((viewer.player_positions[0].x - (-1234.567)).abs() <= 0.01);
        assert!((viewer.player_positions[0].yaw - (-179.95)).abs() <= 0.01);
        assert_eq!(viewer.player_positions[0].health, 100);
        assert_eq!(viewer.player_positions[0].side, TEAM_CT);
        assert!(viewer.player_positions[0].is_alive);
        assert_eq!(viewer.player_positions[1].health, 73);
        assert!(!viewer.player_positions[2].is_alive);
        assert_eq!(viewer.player_positions[2].health, 0);
        assert_eq!(viewer.grenade_positions.len(), 2);
        assert_eq!(viewer.grenade_positions[0].tick, 1005);
        assert!((viewer.grenade_positions[0].x - (-512.345)).abs() <= 0.01);
        assert_eq!(viewer.grenade_positions[1].tick, 1015);
    }

    #[test]
    fn player_comment_persists_in_managed_sqlite_library() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_owned());
        let conn = store.database().unwrap();
        conn.execute(
            "INSERT INTO matches(id, file_path, file_name, map_name, score_ct, score_t, imported_at, parser_capability, tick_rate)
             VALUES (1, 'C:/demos/comment-test.dem', 'comment-test.dem', 'de_mirage', 13, 9, '2026-12-29T00:00:00Z', 'native-full-v3', 64.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO players(match_id, steamid, name) VALUES (1, '76561198000000042', 'Alex')",
            [],
        )
        .unwrap();
        drop(conn);

        store
            .request(
                "update-player-comment",
                Some(json!({ "steamId": "76561198000000042", "comment": "Strong A-ramp entry" })),
                Value::Null,
            )
            .unwrap();
        let profile = store
            .fetch_player_stats(
                FetchPlayerStatsPayload {
                    steam_id: "76561198000000042".into(),
                    ..Default::default()
                },
                None,
            )
            .unwrap();
        assert_eq!(profile.comment, "Strong A-ramp entry");
    }

    #[test]
    fn write_base64_file_and_search_players_work_against_local_sqlite() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().to_owned());
        let conn = store.database().unwrap();
        conn.execute(
            "INSERT INTO matches(id, file_path, file_name, map_name, score_ct, score_t, imported_at, parser_capability, tick_rate)
             VALUES (1, 'C:/demos/search-test.dem', 'search-test.dem', 'de_mirage', 13, 9, '2026-12-29T00:00:00Z', 'native-full-v3', 64.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO players(match_id, steamid, name) VALUES (1, '76561198000000101', 'ZywOo'), (1, '76561198000000201', 'donk')",
            [],
        )
        .unwrap();
        drop(conn);

        let found = store
            .request(
                "search-players",
                Some(json!({ "steamIdOrName": "zyw", "ignoredSteamIds": [] })),
                Value::Null,
            )
            .unwrap();
        assert_eq!(found, json!([{ "steamId": "76561198000000101", "name": "ZywOo" }]));

        let ignored = store
            .request(
                "search-players",
                Some(json!({ "steamIdOrName": "", "ignoredSteamIds": ["76561198000000101"] })),
                Value::Null,
            )
            .unwrap();
        assert_eq!(ignored, json!([{ "steamId": "76561198000000201", "name": "donk" }]));

        let out_png = dir.path().join("nested").join("test-heatmap.png");
        store
            .request(
                "write-base64-file",
                Some(json!({
                    "filePath": out_png.to_string_lossy(),
                    "data": "iVBORw0KGgo="
                })),
                Value::Null,
            )
            .unwrap();
        assert_eq!(
            std::fs::read(&out_png).unwrap(),
            vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]
        );
    }
}
