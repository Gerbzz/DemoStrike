//! Tier-2 `@akiver/cs-demo-analyzer` external-process adapter (ADR-4 / Wave 4A).
//!
//! Invokes the MIT-licensed Go CLI binary as an isolated child process with
//! cancellation and timeout enforcement, then maps its exported JSON schema onto
//! DemoStrike's `RawDemo` contract. Zero GPL linking or in-process FFI.

use crate::demo_import::{DemoFactsParser, ImportControl};
use crate::domain::ParserCapabilities;
use crate::parser::raw::*;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Pinned `@akiver/cs-demo-analyzer` release target (PROJECT.md Wave 4A).
pub const PINNED_CSDA_VERSION: &str = "1.16.2";
/// Full commit SHA of `akiver/cs-demo-analyzer` tag `v1.16.2`.
pub const PINNED_CSDA_COMMIT: &str = "0b765f086707df93ad05d051f443729060327387";

/// Default maximum runtime for a single subprocess analysis invocation.
pub const DEFAULT_CSDA_TIMEOUT: Duration = Duration::from_secs(600);

/// Managed subprocess adapter for `cs-demo-analyzer` CLI (`1.16.2`).
#[derive(Debug, Clone)]
pub struct CsDemoAnalyzerAdapter {
    pub binary_path: PathBuf,
    pub include_positions: bool,
    pub timeout: Duration,
}

impl CsDemoAnalyzerAdapter {
    pub fn new(binary_path: impl Into<PathBuf>) -> Self {
        Self {
            binary_path: binary_path.into(),
            include_positions: true,
            timeout: DEFAULT_CSDA_TIMEOUT,
        }
    }

    /// Fail closed before spawning if the configured binary does not exist.
    pub fn check_available(&self) -> Result<(), String> {
        if !self.binary_path.is_file() {
            return Err(format!(
                "cs-demo-analyzer binary is missing: {}",
                self.binary_path.display()
            ));
        }
        Ok(())
    }

    /// Run the external CLI into `output_dir` and return the generated JSON file path.
    pub fn run_cli(
        &self,
        demo_path: &Path,
        output_dir: &Path,
        control: &ImportControl,
    ) -> Result<PathBuf, String> {
        self.check_available()?;
        if control.is_cancelled() {
            return Err("demo import cancelled".into());
        }
        if !demo_path.is_file() {
            return Err(format!("demo file does not exist: {}", demo_path.display()));
        }
        std::fs::create_dir_all(output_dir).map_err(|e| {
            format!(
                "could not create cs-demo-analyzer output directory {}: {e}",
                output_dir.display()
            )
        })?;
        let stderr_path = output_dir.join("csda-stderr.log");
        let stderr_file = File::create(&stderr_path)
            .map_err(|e| format!("could not create cs-demo-analyzer stderr log: {e}"))?;

        let mut cmd = Command::new(&self.binary_path);
        cmd.arg(format!("-demo-path={}", demo_path.display()))
            .arg(format!("-output={}", output_dir.display()))
            .arg("-format=json")
            .arg("-minify");
        if self.include_positions {
            cmd.arg("-positions");
        }
        cmd.stdout(Stdio::null()).stderr(Stdio::from(stderr_file));

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("could not start cs-demo-analyzer: {e}"))?;
        let started = Instant::now();
        let status = loop {
            if control.is_cancelled() {
                let _ = child.kill();
                let _ = child.wait();
                return Err(
                    "demo import cancelled; cs-demo-analyzer subprocess terminated cleanly".into(),
                );
            }
            if started.elapsed() > self.timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "cs-demo-analyzer timed out after {}s",
                    self.timeout.as_secs()
                ));
            }
            match child.try_wait().map_err(|e| e.to_string())? {
                Some(status) => break status,
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        };

        if !status.success() {
            let detail = std::fs::read_to_string(&stderr_path).unwrap_or_default();
            return Err(format!(
                "cs-demo-analyzer exited with {status}: {}",
                detail.trim().chars().take(2000).collect::<String>()
            ));
        }
        if control.is_cancelled() {
            return Err("demo import cancelled".into());
        }

        let mut json_files: Vec<PathBuf> = std::fs::read_dir(output_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|ext| ext.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
            .collect();
        json_files.sort();
        match json_files.len() {
            1 => Ok(json_files.remove(0)),
            0 => Err("cs-demo-analyzer succeeded but wrote no JSON output file".into()),
            n => Err(format!(
                "expected 1 JSON output file from cs-demo-analyzer, found {n}"
            )),
        }
    }
}

impl DemoFactsParser for CsDemoAnalyzerAdapter {
    fn capabilities(&self) -> ParserCapabilities {
        ParserCapabilities::CsDemoAnalyzerV1
    }

    fn parse(&self, path: &Path, control: &ImportControl) -> Result<RawDemo, String> {
        let temp = tempfile::tempdir().map_err(|e| e.to_string())?;
        let json_path = self.run_cli(path, temp.path(), control)?;
        let bytes = std::fs::read(&json_path)
            .map_err(|e| format!("could not read cs-demo-analyzer output: {e}"))?;
        map_csda_json_to_raw_demo(&bytes)
    }
}

/// Chat message exported by Tier-2 `cs-demo-analyzer` (for Wave 4D Chat view).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CsdaChatMessage {
    pub tick: i64,
    pub round_number: i64,
    pub sender_steamid: Option<String>,
    pub sender_name: String,
    pub message: String,
    pub is_all_chat: bool,
}

// ---------------------------------------------------------------- serde helpers

#[derive(Deserialize)]
#[serde(untagged)]
enum StringOrU64 {
    U64(u64),
    I64(i64),
    Str(String),
}

/// Deserialize SteamID64 values serialized as either JSON number or string,
/// mapping CS Demo Analyzer's `0` / `""` absent-actor sentinel to `None`.
fn de_opt_steamid<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    let opt = Option::<StringOrU64>::deserialize(deserializer)?;
    Ok(match opt {
        None => None,
        Some(StringOrU64::U64(0)) => None,
        Some(StringOrU64::U64(v)) => Some(v.to_string()),
        Some(StringOrU64::I64(v)) if v <= 0 => None,
        Some(StringOrU64::I64(v)) => Some(v.to_string()),
        Some(StringOrU64::Str(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() || trimmed == "0" {
                None
            } else {
                Some(trimmed.to_owned())
            }
        }
    })
}

fn de_opt_i64<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<i64>, D::Error> {
    let opt = Option::<StringOrU64>::deserialize(deserializer)?;
    Ok(match opt {
        None => None,
        Some(StringOrU64::U64(v)) => i64::try_from(v).ok(),
        Some(StringOrU64::I64(v)) => Some(v),
        Some(StringOrU64::Str(s)) => s.trim().parse::<i64>().ok(),
    })
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PlayersField {
    Map(HashMap<String, CsdaPlayer>),
    List(Vec<CsdaPlayer>),
}

impl Default for PlayersField {
    fn default() -> Self {
        Self::List(Vec::new())
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaTeam {
    letter: Option<String>,
    #[allow(dead_code)]
    name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaPlayer {
    #[serde(default, deserialize_with = "de_opt_steamid")]
    steam_id: Option<String>,
    name: Option<String>,
    team: Option<CsdaTeam>,
    kill_count: Option<i64>,
    assist_count: Option<i64>,
    death_count: Option<i64>,
    average_damage_per_round: Option<f64>,
    kast: Option<f64>,
    headshot_percentage: Option<f64>,
    average_time_to_damage_ms: Option<f64>,
    average_time_to_kill_ms: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaRound {
    number: i64,
    start_tick: Option<i64>,
    freeze_time_end_tick: Option<i64>,
    end_tick: Option<i64>,
    winner_side: Option<i32>,
    end_reason: Option<i32>,
    team_a_side: Option<i32>,
    team_b_side: Option<i32>,
    team_a_equipment_value: Option<i64>,
    team_b_equipment_value: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaKill {
    round_number: i64,
    tick: i64,
    weapon_name: Option<String>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    killer_steam_id: Option<String>,
    killer_side: Option<i32>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    victim_steam_id: Option<String>,
    victim_side: Option<i32>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    assister_steam_id: Option<String>,
    assister_side: Option<i32>,
    is_assisted_flash: bool,
    is_headshot: Option<bool>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaDamage {
    round_number: i64,
    tick: i64,
    weapon_name: Option<String>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    attacker_steam_id: Option<String>,
    attacker_side: Option<i32>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    victim_steam_id: Option<String>,
    victim_side: Option<i32>,
    health_damage: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaPlayerBlind {
    round_number: i64,
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    flasher_steam_id: Option<String>,
    flasher_side: Option<i32>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    flashed_steam_id: Option<String>,
    flashed_name: Option<String>,
    flashed_side: Option<i32>,
    duration: f64,
    #[serde(default, deserialize_with = "de_opt_i64")]
    projectile_id: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaShot {
    round_number: i64,
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    player_steam_id: Option<String>,
    weapon_name: Option<String>,
    firing_mode: Option<i32>,
    x: Option<f64>,
    y: Option<f64>,
    z: Option<f64>,
    pitch: Option<f64>,
    yaw: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaBombEvent {
    round_number: i64,
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    planter_steam_id: Option<String>,
    planter_name: Option<String>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    defuser_steam_id: Option<String>,
    defuser_name: Option<String>,
    x: Option<f64>,
    y: Option<f64>,
    z: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaDetonation {
    round_number: i64,
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_i64")]
    projectile_id: Option<i64>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    thrower_steam_id: Option<String>,
    x: Option<f64>,
    y: Option<f64>,
    z: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaGrenadePosition {
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_i64")]
    projectile_id: Option<i64>,
    grenade_name: Option<String>,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    thrower_steam_id: Option<String>,
    thrower_name: Option<String>,
    x: f64,
    y: f64,
    z: f64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaPlayerPosition {
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    player_steam_id: Option<String>,
    player_name: Option<String>,
    side: Option<i32>,
    x: f64,
    y: f64,
    z: f64,
    is_alive: Option<bool>,
    health: Option<i64>,
    yaw: Option<f64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaPlayerBuy {
    round_number: i64,
    tick: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    player_steam_id: Option<String>,
    weapon_name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaPlayerEconomy {
    round_number: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    player_steam_id: Option<String>,
    player_name: Option<String>,
    player_side: Option<i32>,
    equipment_value: i64,
    start_money: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaRawChatMessage {
    tick: i64,
    round_number: i64,
    #[serde(default, deserialize_with = "de_opt_steamid")]
    sender_steam_id: Option<String>,
    sender_name: String,
    message: String,
    is_all_chat: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CsdaMatch {
    map_name: String,
    server_name: Option<String>,
    tick_count: Option<i64>,
    duration: Option<f64>,
    players: PlayersField,
    rounds: Vec<CsdaRound>,
    kills: Vec<CsdaKill>,
    damages: Vec<CsdaDamage>,
    players_flashed: Vec<CsdaPlayerBlind>,
    shots: Vec<CsdaShot>,
    bombs_planted: Vec<CsdaBombEvent>,
    bombs_defused: Vec<CsdaBombEvent>,
    bombs_exploded: Vec<CsdaBombEvent>,
    smokes_start: Vec<CsdaDetonation>,
    flashbangs_explode: Vec<CsdaDetonation>,
    he_grenades_explode: Vec<CsdaDetonation>,
    decoys_start: Vec<CsdaDetonation>,
    grenade_positions: Vec<CsdaGrenadePosition>,
    player_positions: Vec<CsdaPlayerPosition>,
    players_buy: Vec<CsdaPlayerBuy>,
    players_economies: Vec<CsdaPlayerEconomy>,
    chat_messages: Vec<CsdaRawChatMessage>,
}

fn csda_side(side: Option<i32>) -> Option<String> {
    match side {
        Some(2) => Some("T".into()),
        Some(3) => Some("CT".into()),
        _ => None,
    }
}

fn csda_end_reason(reason: Option<i32>) -> Option<String> {
    match reason {
        Some(1) => Some("bomb_exploded".into()),
        Some(7) => Some("bomb_defused".into()),
        Some(8) => Some("t_killed".into()),
        Some(9) => Some("ct_killed".into()),
        Some(12) => Some("time_ran_out".into()),
        Some(17) => Some("t_surrender".into()),
        Some(18) => Some("ct_surrender".into()),
        _ => None,
    }
}

fn normalize_csda_weapon(weapon: Option<&str>) -> Option<String> {
    let raw = weapon?.trim().to_ascii_lowercase();
    if raw.is_empty() {
        return None;
    }
    let stripped = raw.strip_prefix("weapon_").unwrap_or(&raw);
    let mapped = match stripped {
        "he grenade" | "high explosive grenade" | "hegrenade" => "hegrenade",
        "smoke grenade" | "smokegrenade" => "smokegrenade",
        "flashbang" => "flashbang",
        "molotov" => "molotov",
        "incendiary" | "incendiary grenade" | "incgrenade" => "incgrenade",
        "decoy" | "decoy grenade" => "decoy",
        "inferno" => "inferno",
        other => other,
    };
    Some(mapped.to_owned())
}

fn utility_from_csda_weapon(weapon: &str) -> Option<&'static str> {
    match weapon.trim().to_ascii_lowercase().as_str() {
        "smokegrenade" | "weapon_smokegrenade" | "smoke grenade" | "smoke" => Some("smoke"),
        "flashbang" | "weapon_flashbang" | "flash" => Some("flash"),
        "hegrenade" | "weapon_hegrenade" | "he grenade" | "high explosive grenade" | "he" => {
            Some("he")
        }
        "molotov" | "weapon_molotov" => Some("molotov"),
        "incgrenade" | "weapon_incgrenade" | "incendiary" | "incendiary grenade" => {
            Some("incendiary")
        }
        "decoy" | "weapon_decoy" | "decoy grenade" => Some("decoy"),
        _ => None,
    }
}

/// Extract chat messages from a `cs-demo-analyzer` JSON export.
pub fn parse_chat_messages(bytes: &[u8]) -> Result<Vec<CsdaChatMessage>, String> {
    let csda: CsdaMatch =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid cs-demo-analyzer JSON: {e}"))?;
    Ok(csda
        .chat_messages
        .into_iter()
        .map(|m| CsdaChatMessage {
            tick: m.tick,
            round_number: m.round_number,
            sender_steamid: m.sender_steam_id,
            sender_name: m.sender_name,
            message: m.message,
            is_all_chat: m.is_all_chat,
        })
        .collect())
}

/// Map a `cs-demo-analyzer` JSON export onto DemoStrike's `RawDemo` schema.
pub fn map_csda_json_to_raw_demo(bytes: &[u8]) -> Result<RawDemo, String> {
    let csda: CsdaMatch =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid cs-demo-analyzer JSON: {e}"))?;
    if csda.map_name.trim().is_empty() {
        return Err("cs-demo-analyzer JSON missing mapName".into());
    }

    let mut players = Vec::new();
    let mut stats_overrides = Vec::new();
    let mut collect_player = |fallback_id: Option<String>, p: CsdaPlayer| {
        let Some(steamid) = p
            .steam_id
            .or(fallback_id)
            .filter(|s| !s.is_empty() && s != "0")
        else {
            return;
        };
        let name = p.name.unwrap_or_else(|| steamid.clone());
        players.push(RawPlayer {
            steamid: steamid.clone(),
            name,
        });
        stats_overrides.push(RawPlayerMatchStatsOverride {
            steamid,
            stable_team: p.team.and_then(|t| t.letter),
            kills: p.kill_count,
            deaths: p.death_count,
            assists: p.assist_count,
            adr: p.average_damage_per_round,
            kast: p.kast,
            hs_pct: p.headshot_percentage,
            avg_time_to_damage_ms: p.average_time_to_damage_ms,
            avg_time_to_kill_ms: p.average_time_to_kill_ms,
            rating_version: None,
            rating_value: None,
        });
    };
    match csda.players {
        PlayersField::Map(map) => {
            let ordered: BTreeMap<_, _> = map.into_iter().collect();
            for (k, p) in ordered {
                collect_player(Some(k), p);
            }
        }
        PlayersField::List(list) => {
            for p in list {
                collect_player(None, p);
            }
        }
    }

    let mut round_events = Vec::new();
    let mut freeze_ticks_by_round: HashMap<i64, i64> = HashMap::new();
    let mut economy = Vec::new();
    let mut team_side_switch_ticks = Vec::new();
    let mut prev_team_a_side: Option<i32> = None;

    for r in &csda.rounds {
        if let Some(t) = r.start_tick {
            round_events.push(RawRoundEvent {
                kind: "round_start".into(),
                tick: Some(t),
                round: Some(r.number),
                winner: None,
                reason: None,
            });
            if let (Some(prev), Some(curr)) = (prev_team_a_side, r.team_a_side) {
                if prev != curr {
                    team_side_switch_ticks.push(t);
                }
            }
            if r.team_a_side.is_some() {
                prev_team_a_side = r.team_a_side;
            }
        }
        if let Some(ft) = r.freeze_time_end_tick {
            freeze_ticks_by_round.insert(r.number, ft);
            round_events.push(RawRoundEvent {
                kind: "round_freeze_end".into(),
                tick: Some(ft),
                round: Some(r.number),
                winner: None,
                reason: None,
            });
            // If per-player economy rows are absent, fall back to team totals on freeze_end_tick.
            if csda.players_economies.is_empty() {
                if let (Some(side_a), Some(val_a)) =
                    (csda_side(r.team_a_side), r.team_a_equipment_value)
                {
                    economy.push(RawEconomy {
                        tick: Some(ft),
                        steamid: None,
                        name: None,
                        team: Some(side_a),
                        equip_value: val_a,
                        balance: 0,
                    });
                }
                if let (Some(side_b), Some(val_b)) =
                    (csda_side(r.team_b_side), r.team_b_equipment_value)
                {
                    economy.push(RawEconomy {
                        tick: Some(ft),
                        steamid: None,
                        name: None,
                        team: Some(side_b),
                        equip_value: val_b,
                        balance: 0,
                    });
                }
            }
        }
        if let Some(et) = r.end_tick {
            round_events.push(RawRoundEvent {
                kind: "round_end".into(),
                tick: Some(et),
                round: Some(r.number),
                winner: csda_side(r.winner_side),
                reason: csda_end_reason(r.end_reason),
            });
        }
    }

    for econ in &csda.players_economies {
        let Some(&ft) = freeze_ticks_by_round.get(&econ.round_number) else {
            continue;
        };
        economy.push(RawEconomy {
            tick: Some(ft),
            steamid: econ.player_steam_id.clone(),
            name: econ.player_name.clone(),
            team: csda_side(econ.player_side),
            equip_value: econ.equipment_value,
            balance: econ.start_money,
        });
    }

    let mut round_sides = Vec::new();
    let mut combat_hurts = Vec::new();
    let mut hurts = Vec::new();
    let mut event_order = 0_i64;
    for d in &csda.damages {
        let Some(ref victim) = d.victim_steam_id else {
            continue;
        };
        event_order += 1;
        let weapon = normalize_csda_weapon(d.weapon_name.as_deref());
        let attacker_team = csda_side(d.attacker_side);
        let victim_team = csda_side(d.victim_side);
        if let Some(ref side) = victim_team {
            round_sides.push(RawRoundSide {
                round: d.round_number,
                steamid: victim.clone(),
                side: side.clone(),
            });
        }
        if let (Some(ref atk), Some(ref side)) = (&d.attacker_steam_id, &attacker_team) {
            round_sides.push(RawRoundSide {
                round: d.round_number,
                steamid: atk.clone(),
                side: side.clone(),
            });
        }
        combat_hurts.push(RawCombatHurt {
            event_order: Some(event_order),
            tick: d.tick,
            round: d.round_number,
            weapon: weapon.clone(),
            attacker_steamid: d.attacker_steam_id.clone(),
            attacker_team: attacker_team.clone(),
            victim_steamid: victim.clone(),
            victim_team: victim_team.clone(),
            damage: d.health_damage,
            post_health: None,
            start_health: None,
            effective_damage: Some(d.health_damage.max(0)),
        });
        if matches!(
            weapon.as_deref(),
            Some("hegrenade" | "inferno" | "molotov" | "incgrenade")
        ) {
            hurts.push(RawHurt {
                tick: Some(d.tick),
                round: Some(d.round_number),
                weapon,
                attacker_steamid: d.attacker_steam_id.clone(),
                attacker_team,
                victim_steamid: Some(victim.clone()),
                victim_team,
                damage: d.health_damage,
            });
        }
    }

    let mut combat_deaths = Vec::new();
    let mut deaths = Vec::new();
    for k in &csda.kills {
        let Some(ref victim) = k.victim_steam_id else {
            continue;
        };
        event_order += 1;
        let weapon = normalize_csda_weapon(k.weapon_name.as_deref());
        let killer_team = csda_side(k.killer_side);
        let victim_team = csda_side(k.victim_side);
        let assister_team = csda_side(k.assister_side);
        if let Some(ref side) = victim_team {
            round_sides.push(RawRoundSide {
                round: k.round_number,
                steamid: victim.clone(),
                side: side.clone(),
            });
        }
        if let (Some(ref atk), Some(ref side)) = (&k.killer_steam_id, &killer_team) {
            round_sides.push(RawRoundSide {
                round: k.round_number,
                steamid: atk.clone(),
                side: side.clone(),
            });
        }
        combat_deaths.push(RawCombatDeath {
            event_order: Some(event_order),
            tick: k.tick,
            round: k.round_number,
            weapon: weapon.clone(),
            attacker_steamid: k.killer_steam_id.clone(),
            attacker_team: killer_team,
            victim_steamid: victim.clone(),
            victim_team,
            assister_steamid: k.assister_steam_id.clone(),
            assister_team,
            headshot: k.is_headshot,
        });
        let utility_kill = matches!(
            weapon.as_deref(),
            Some(
                "hegrenade"
                    | "inferno"
                    | "molotov"
                    | "incgrenade"
                    | "decoy"
                    | "flashbang"
                    | "smokegrenade"
            )
        );
        if utility_kill || k.is_assisted_flash {
            deaths.push(RawDeath {
                tick: Some(k.tick),
                round: Some(k.round_number),
                weapon,
                attacker_steamid: k.killer_steam_id.clone(),
                victim_steamid: Some(victim.clone()),
                assister_steamid: k.assister_steam_id.clone(),
                assisted_flash: k.is_assisted_flash,
                utility_kill,
            });
        }
    }

    let blinds = csda
        .players_flashed
        .iter()
        .map(|b| RawBlind {
            tick: Some(b.tick),
            round: Some(b.round_number),
            attacker_steamid: b.flasher_steam_id.clone(),
            attacker_team: csda_side(b.flasher_side),
            victim_steamid: b.flashed_steam_id.clone(),
            victim_name: b.flashed_name.clone(),
            victim_team: csda_side(b.flashed_side),
            duration: b.duration,
            entity_id: b.projectile_id,
            victim_x: None,
            victim_y: None,
            victim_z: None,
            victim_pitch: None,
            victim_yaw: None,
        })
        .collect();

    let shots = csda
        .shots
        .iter()
        .filter_map(|s| {
            let shooter = s.player_steam_id.clone()?;
            let weapon = normalize_csda_weapon(s.weapon_name.as_deref())?;
            Some(RawShot {
                tick: s.tick,
                round: s.round_number,
                shooter_steamid: shooter,
                weapon,
                fire_mode: s.firing_mode.unwrap_or(-1),
                x: s.x,
                y: s.y,
                z: s.z,
                pitch: s.pitch,
                yaw: s.yaw,
            })
        })
        .collect();

    let grenade_buys = csda
        .players_buy
        .iter()
        .filter_map(|b| {
            let steamid = b.player_steam_id.clone()?;
            let utility_type = utility_from_csda_weapon(b.weapon_name.as_deref()?)?;
            Some(RawGrenadeBuy {
                tick: b.tick,
                round: b.round_number,
                steamid,
                utility_type: utility_type.to_owned(),
            })
        })
        .collect();

    let mut bomb_events = Vec::new();
    for b in &csda.bombs_planted {
        bomb_events.push(RawBombEvent {
            kind: "bomb_planted".into(),
            tick: b.tick,
            round: Some(b.round_number),
            actor_steamid: b.planter_steam_id.clone(),
            actor_name: b.planter_name.clone(),
            site_id: None,
            x: b.x,
            y: b.y,
            z: b.z,
        });
    }
    for b in &csda.bombs_defused {
        bomb_events.push(RawBombEvent {
            kind: "bomb_defused".into(),
            tick: b.tick,
            round: Some(b.round_number),
            actor_steamid: b.defuser_steam_id.clone(),
            actor_name: b.defuser_name.clone(),
            site_id: None,
            x: b.x,
            y: b.y,
            z: b.z,
        });
    }
    for b in &csda.bombs_exploded {
        bomb_events.push(RawBombEvent {
            kind: "bomb_exploded".into(),
            tick: b.tick,
            round: Some(b.round_number),
            actor_steamid: b.planter_steam_id.clone(),
            actor_name: b.planter_name.clone(),
            site_id: None,
            x: b.x,
            y: b.y,
            z: b.z,
        });
    }
    bomb_events.sort_by_key(|b| b.tick);

    let mut detonations = Vec::new();
    let push_dets = |target: &mut Vec<RawDetonation>, kind: &str, items: &[CsdaDetonation]| {
        for d in items {
            target.push(RawDetonation {
                kind: kind.into(),
                tick: Some(d.tick),
                round: Some(d.round_number),
                entity_id: d.projectile_id,
                steamid: d.thrower_steam_id.clone(),
                x: d.x,
                y: d.y,
                z: d.z,
            });
        }
    };
    push_dets(&mut detonations, "smoke", &csda.smokes_start);
    push_dets(&mut detonations, "flash", &csda.flashbangs_explode);
    push_dets(&mut detonations, "he", &csda.he_grenades_explode);
    push_dets(&mut detonations, "decoy", &csda.decoys_start);

    let mut traj_map: BTreeMap<i64, RawTrajectory> = BTreeMap::new();
    for gp in &csda.grenade_positions {
        let Some(pid) = gp.projectile_id else {
            continue;
        };
        let entry = traj_map.entry(pid).or_insert_with(|| RawTrajectory {
            entity_id: pid,
            grenade_type: gp.grenade_name.clone(),
            steamid: gp.thrower_steam_id.clone(),
            name: gp.thrower_name.clone(),
            points: Vec::new(),
        });
        entry.points.push([gp.tick as f64, gp.x, gp.y, gp.z]);
    }
    let mut trajectories: Vec<RawTrajectory> = traj_map.into_values().collect();
    for t in &mut trajectories {
        t.points.sort_by_key(|p| p[0] as i64);
    }
    let traj_points: usize = trajectories.iter().map(|t| t.points.len()).sum();

    let positions: Vec<RawPosition> = csda
        .player_positions
        .iter()
        .map(|p| RawPosition {
            tick: Some(p.tick),
            steamid: p.player_steam_id.clone(),
            name: p.player_name.clone(),
            team: csda_side(p.side),
            x: Some(p.x),
            y: Some(p.y),
            z: Some(p.z),
            is_alive: p.is_alive,
            health: p.health,
            yaw: p.yaw,
        })
        .collect();
    let position_stream_available = !positions.is_empty();
    let team_phase_known = csda
        .rounds
        .first()
        .is_some_and(|r| r.team_a_side == Some(3));

    Ok(RawDemo {
        version: 1,
        header: RawHeader {
            map_name: csda.map_name,
            server_name: csda.server_name,
            demo_ticks: csda.tick_count,
            playback_time: csda.duration,
        },
        players,
        round_events,
        bomb_events,
        bomb_event_stream_available: true,
        observed_match_start: !csda.rounds.is_empty(),
        team_phase_known_at_match_start: team_phase_known,
        team_phase_unknown_from_tick: None,
        team_side_switch_ticks,
        throws: Vec::new(),
        detonations,
        blinds,
        hurts,
        deaths,
        combat_hurts,
        effective_health_damage_available: true,
        combat_deaths,
        round_sides,
        trajectories,
        trajectory_stats: RawTrajectoryStats {
            total_rows: traj_points,
            valid_rows: traj_points,
            skipped_rows: 0,
        },
        economy,
        positions,
        position_stream_available,
        shots,
        grenade_buys,
        player_match_stats_overrides: stats_overrides,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::build_match;
    use crate::db::{self, queries};

    #[test]
    fn missing_binary_fails_without_spawning() {
        let adapter = CsDemoAnalyzerAdapter::new("C:/nonexistent/csda-missing.exe");
        assert_eq!(adapter.capabilities(), ParserCapabilities::CsDemoAnalyzerV1);
        let err = adapter.check_available().unwrap_err();
        assert!(err.contains("cs-demo-analyzer binary is missing"));
    }

    #[test]
    fn cancelled_control_aborts_before_spawning() {
        let dir = tempfile::tempdir().unwrap();
        let fake_bin = dir.path().join("csda.exe");
        let demo = dir.path().join("m.dem");
        std::fs::write(&fake_bin, b"not executed").unwrap();
        std::fs::write(&demo, b"PBDEMS2\0stub").unwrap();
        let adapter = CsDemoAnalyzerAdapter::new(&fake_bin);
        let control = ImportControl::new();
        control.request_cancel();
        let err = adapter
            .run_cli(&demo, &dir.path().join("out"), &control)
            .unwrap_err();
        assert!(err.contains("cancelled"));
    }

    #[test]
    fn maps_csda_v1_16_json_including_zero_sentinels_economy_shots_buys_and_chat() {
        let payload = serde_json::json!({
            "mapName": "de_mirage",
            "serverName": "FACEIT",
            "tickCount": 64000,
            "duration": 1000.0,
            "players": {
                "76561198000000001": {
                    "steamId": 76561198000000001_u64,
                    "name": "s1mple",
                    "team": {"letter": "A", "name": "NAVI"},
                    "killCount": 1,
                    "assistCount": 0,
                    "deathCount": 0,
                    "averageDamagePerRound": 100.0,
                    "kast": 100.0,
                    "headshotPercentage": 100.0,
                    "averageTimeToDamageMs": 215.5,
                    "averageTimeToKillMs": 310.2
                },
                "76561198000000002": {
                    "steamId": "76561198000000002",
                    "name": "ZywOo",
                    "team": {"letter": "B", "name": "Vitality"},
                    "killCount": 0,
                    "assistCount": 0,
                    "deathCount": 1
                }
            },
            "rounds": [{
                "number": 1,
                "startTick": 100,
                "freezeTimeEndTick": 1000,
                "endTick": 5000,
                "winnerSide": 3,
                "endReason": 8,
                "teamASide": 3,
                "teamBSide": 2,
                "teamAEquipmentValue": 4200,
                "teamBEquipmentValue": 3900
            }],
            "damages": [
                {
                    "roundNumber": 1, "tick": 2000, "weaponName": "world",
                    "attackerSteamId": 0, "attackerSide": 0,
                    "victimSteamId": 76561198000000002_u64, "victimSide": 2,
                    "healthDamage": 10
                },
                {
                    "roundNumber": 1, "tick": 2100, "weaponName": "AK-47",
                    "attackerSteamId": "76561198000000001", "attackerSide": 3,
                    "victimSteamId": "76561198000000002", "victimSide": 2,
                    "healthDamage": 90
                }
            ],
            "kills": [{
                "roundNumber": 1, "tick": 2100, "weaponName": "AK-47",
                "killerSteamId": 76561198000000001_u64, "killerSide": 3,
                "victimSteamId": 76561198000000002_u64, "victimSide": 2,
                "assisterSteamId": 0, "assisterSide": 0,
                "isAssistedFlash": false, "isHeadshot": true
            }],
            "shots": [{
                "roundNumber": 1, "tick": 2098,
                "playerSteamId": "76561198000000001",
                "weaponName": "weapon_ak47",
                "firingMode": 0,
                "x": 100.0, "y": 200.0, "z": 64.0,
                "pitch": -2.5, "yaw": 90.0
            }],
            "playersBuy": [
                {"roundNumber": 1, "tick": 200, "playerSteamId": "76561198000000001", "weaponName": "Smoke Grenade"},
                {"roundNumber": 1, "tick": 210, "playerSteamId": "76561198000000001", "weaponName": "Flashbang"},
                {"roundNumber": 1, "tick": 220, "playerSteamId": "76561198000000001", "weaponName": "AK-47"}
            ],
            "playerPositions": [
                {"tick": 1500, "playerSteamId": "76561198000000001", "playerName": "s1mple", "side": 3, "x": 10.0, "y": 20.0, "z": 30.0, "isAlive": true, "health": 100, "yaw": 45.0}
            ],
            "chatMessages": [
                {"tick": 500, "roundNumber": 1, "senderSteamId": "76561198000000001", "senderName": "s1mple", "message": "glhf", "isAllChat": true}
            ]
        });
        let bytes = serde_json::to_vec(&payload).unwrap();
        let raw = map_csda_json_to_raw_demo(&bytes).unwrap();
        assert_eq!(raw.header.map_name, "de_mirage");
        assert_eq!(raw.players.len(), 2);
        // Zero sentinel mapped to None
        assert_eq!(raw.combat_hurts[0].attacker_steamid, None);
        assert_eq!(raw.combat_deaths[0].assister_steamid, None);
        assert_eq!(raw.combat_deaths[0].headshot, Some(true));
        assert_eq!(raw.shots.len(), 1);
        assert_eq!(raw.shots[0].fire_mode, 0);
        // Non-grenade buy (AK-47) filtered out; 2 grenade buys retained
        assert_eq!(raw.grenade_buys.len(), 2);
        assert!(raw.position_stream_available);

        let chat = parse_chat_messages(&bytes).unwrap();
        assert_eq!(chat.len(), 1);
        assert_eq!(chat[0].message, "glhf");
        assert!(chat[0].is_all_chat);

        // Full end-to-end analyze -> SQLite insert -> query verification
        let analyzed = build_match(&raw);
        let mut conn = db::open_in_memory().unwrap();
        let match_id = queries::insert_match_with_source_hash(
            &mut conn,
            "C:/demos/csda.dem",
            &analyzed,
            ParserCapabilities::CsDemoAnalyzerV1.key(),
            Some(&"d".repeat(64)),
            || false,
            || Ok(()),
        )
        .unwrap();
        let stats = queries::query_player_match_stats(&conn, match_id).unwrap();
        let s1mple = stats
            .iter()
            .find(|s| s.steamid == "76561198000000001")
            .unwrap();
        assert_eq!(s1mple.avg_time_to_damage_ms, Some(215.5));
        assert_eq!(s1mple.avg_time_to_kill_ms, Some(310.2));
        assert_eq!(
            queries::query_shots(&conn, match_id, Some(1))
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            queries::query_grenade_buys(&conn, match_id).unwrap().len(),
            2
        );
        assert_eq!(
            queries::query_packed_player_positions(&conn, match_id, 1)
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn rejects_invalid_json_or_missing_map_name() {
        assert!(
            map_csda_json_to_raw_demo(b"{not json")
                .unwrap_err()
                .contains("invalid cs-demo-analyzer JSON")
        );
        assert!(
            map_csda_json_to_raw_demo(br#"{"mapName":"  "}"#)
                .unwrap_err()
                .contains("missing mapName")
        );
    }
}
