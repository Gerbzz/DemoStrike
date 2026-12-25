//! Per-match player rollup statistics (`player_match_stats` table).
//!
//! Computes kills, deaths, assists, ADR, KAST, HS%, opening duels, trade kills,
//! clutches won, and a transparent composite rating from completed rounds.
//! Honest unknowns (ADR-4): metrics whose underlying inputs were not observed
//! remain `None` (`SQL NULL`) rather than a fabricated zero.

use crate::analysis::{
    AnalyzedPlayerRoundCombat, AnalyzedRound, completed_combat_round, normalize_team,
    observed_enemy,
};
use crate::parser::raw::{RawCombatDeath, RawDemo};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Standard CS2 / CSDM trade kill window in seconds.
pub const TRADE_WINDOW_SECS: f64 = 5.0;

/// Explicit label for DemoStrike's transparent composite impact rating so it
/// never masquerades as proprietary HLTV 2.1.
pub const RATING_VERSION_V1: &str = "demostrike-impact-v1";

#[derive(Debug, Clone, PartialEq)]
pub struct AnalyzedPlayerMatchStats {
    pub steamid: String,
    pub stable_team: Option<String>,
    pub kills: Option<i64>,
    pub deaths: i64,
    pub assists: Option<i64>,
    pub adr: Option<f64>,
    pub kast: Option<f64>,
    pub hs_pct: Option<f64>,
    pub opening_kills: i64,
    pub opening_deaths: i64,
    pub trade_kills: i64,
    pub clutches_won: i64,
    pub avg_time_to_damage_ms: Option<f64>,
    pub avg_time_to_kill_ms: Option<f64>,
    pub rating_version: Option<String>,
    pub rating_value: Option<f64>,
}

fn round_2dp(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn is_disconnected_world_suicide(death: &RawCombatDeath) -> bool {
    death.weapon.as_deref() == Some("world")
        && death.attacker_steamid.as_deref() == Some(death.victim_steamid.as_str())
}

pub fn build_player_match_stats(
    raw: &RawDemo,
    rounds: &[AnalyzedRound],
    round_combat: &[AnalyzedPlayerRoundCombat],
    tick_rate: f64,
) -> Vec<AnalyzedPlayerMatchStats> {
    if round_combat.is_empty() && raw.players.is_empty() {
        return Vec::new();
    }

    let mut steamids: BTreeSet<String> = BTreeSet::new();
    for p in &raw.players {
        if !p.steamid.is_empty() {
            steamids.insert(p.steamid.clone());
        }
    }
    for row in round_combat {
        if !row.steamid.is_empty() {
            steamids.insert(row.steamid.clone());
        }
    }

    let trade_window_ticks = (TRADE_WINDOW_SECS * tick_rate.max(1.0)).round() as i64;

    // Group in-match non-disconnected combat deaths by completed round, in chronological order.
    let mut deaths_by_round: BTreeMap<i64, Vec<&RawCombatDeath>> = BTreeMap::new();
    for death in &raw.combat_deaths {
        if death.round < 1 || is_disconnected_world_suicide(death) {
            continue;
        }
        let Some(round) = completed_combat_round(death.round, death.tick, rounds) else {
            continue;
        };
        deaths_by_round.entry(round).or_default().push(death);
    }
    for list in deaths_by_round.values_mut() {
        list.sort_by_key(|d| (d.tick, d.event_order.unwrap_or(i64::MAX)));
    }

    // Track per-player opening duels, trade kills, traded rounds, and headshots.
    let mut opening_kills: HashMap<String, i64> = HashMap::new();
    let mut opening_deaths: HashMap<String, i64> = HashMap::new();
    let mut trade_kills: HashMap<String, i64> = HashMap::new();
    let mut traded_in_round: HashMap<(i64, String), bool> = HashMap::new();
    let mut hs_kills: HashMap<String, i64> = HashMap::new();
    let mut hs_total_enemy_kills: HashMap<String, i64> = HashMap::new();
    let mut hs_unknown: HashMap<String, bool> = HashMap::new();

    for (&round, list) in &deaths_by_round {
        // Opening duel: first enemy kill in the round.
        if let Some(opening) = list.iter().find(|d| {
            d.attacker_steamid
                .as_deref()
                .is_some_and(|atk| atk != d.victim_steamid)
                && observed_enemy(d.attacker_team.as_deref(), d.victim_team.as_deref())
                    == Some(true)
        }) {
            if let Some(ref atk) = opening.attacker_steamid {
                *opening_kills.entry(atk.clone()).or_insert(0) += 1;
            }
            *opening_deaths
                .entry(opening.victim_steamid.clone())
                .or_insert(0) += 1;
        }

        // Trade kills + headshots across all deaths in the round.
        for (idx, death) in list.iter().enumerate() {
            let Some(ref attacker) = death.attacker_steamid else {
                continue;
            };
            if attacker == &death.victim_steamid {
                continue;
            }
            if observed_enemy(death.attacker_team.as_deref(), death.victim_team.as_deref())
                != Some(true)
            {
                continue;
            }
            *hs_total_enemy_kills.entry(attacker.clone()).or_insert(0) += 1;
            match death.headshot {
                Some(true) => *hs_kills.entry(attacker.clone()).or_insert(0) += 1,
                Some(false) => {}
                None => {
                    hs_unknown.insert(attacker.clone(), true);
                }
            }

            // Check if `death.victim_steamid` killed a teammate of `attacker` within the trade window.
            let attacker_side = normalize_team(death.attacker_team.as_deref());
            let mut is_trade = false;
            for prior in list[..idx].iter().rev() {
                if death.tick - prior.tick > trade_window_ticks {
                    break;
                }
                if prior.attacker_steamid.as_deref() == Some(death.victim_steamid.as_str())
                    && prior.victim_steamid != *attacker
                    && normalize_team(prior.victim_team.as_deref()) == attacker_side
                    && attacker_side.is_some()
                {
                    is_trade = true;
                    traded_in_round.insert((round, prior.victim_steamid.clone()), true);
                }
            }
            if is_trade {
                *trade_kills.entry(attacker.clone()).or_insert(0) += 1;
            }
        }
    }

    // Track clutches won per player using round participant sides + chronological deaths.
    let mut clutches_won: HashMap<String, i64> = HashMap::new();
    let round_winners: HashMap<i64, Option<&str>> = rounds
        .iter()
        .map(|r| (r.round_number, r.winner.as_deref()))
        .collect();
    let mut participants_by_round: BTreeMap<i64, (BTreeSet<String>, BTreeSet<String>)> =
        BTreeMap::new();
    for row in round_combat {
        match row.side.as_deref() {
            Some("CT") => {
                participants_by_round
                    .entry(row.round_number)
                    .or_default()
                    .0
                    .insert(row.steamid.clone());
            }
            Some("T") => {
                participants_by_round
                    .entry(row.round_number)
                    .or_default()
                    .1
                    .insert(row.steamid.clone());
            }
            _ => {}
        }
    }

    for (round_num, (mut alive_ct, mut alive_t)) in participants_by_round {
        let Some(Some(winner)) = round_winners.get(&round_num) else {
            continue;
        };
        if alive_ct.len() < 2 && alive_t.len() < 2 {
            // Require at least a 2-player team at round start so 1v1 duels don't count as clutches.
            continue;
        }
        let mut clutch_candidates: BTreeSet<(String, &'static str)> = BTreeSet::new();
        if let Some(list) = deaths_by_round.get(&round_num) {
            for death in list {
                alive_ct.remove(&death.victim_steamid);
                alive_t.remove(&death.victim_steamid);
                if alive_ct.len() == 1 && !alive_t.is_empty() {
                    if let Some(sole) = alive_ct.iter().next() {
                        clutch_candidates.insert((sole.clone(), "CT"));
                    }
                }
                if alive_t.len() == 1 && !alive_ct.is_empty() {
                    if let Some(sole) = alive_t.iter().next() {
                        clutch_candidates.insert((sole.clone(), "T"));
                    }
                }
            }
        }
        for (steamid, side) in clutch_candidates {
            if *winner == side {
                *clutches_won.entry(steamid).or_insert(0) += 1;
            }
        }
    }

    // Index Tier-2 optional overrides (e.g., avg_time_to_damage_ms, avg_time_to_kill_ms).
    let overrides: HashMap<&str, _> = raw
        .player_match_stats_overrides
        .iter()
        .map(|o| (o.steamid.as_str(), o))
        .collect();

    // Group round combat rows by player.
    let mut combat_by_player: HashMap<&str, Vec<&AnalyzedPlayerRoundCombat>> = HashMap::new();
    for row in round_combat {
        combat_by_player
            .entry(row.steamid.as_str())
            .or_default()
            .push(row);
    }

    let mut out = Vec::with_capacity(steamids.len());
    for steamid in steamids {
        let rows = combat_by_player
            .get(steamid.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let ov = overrides.get(steamid.as_str()).copied();

        let rounds_played = rows.len() as i64;
        let stable_teams: BTreeSet<&str> = rows
            .iter()
            .filter_map(|r| r.stable_team.as_deref())
            .collect();
        let stable_team = if stable_teams.len() == 1 {
            stable_teams.into_iter().next().map(str::to_owned)
        } else {
            ov.and_then(|o| o.stable_team.clone())
        };

        let kills: Option<i64> = if rows.is_empty() {
            ov.and_then(|o| o.kills)
        } else if rows.iter().all(|r| r.enemy_kills.is_some()) {
            Some(rows.iter().filter_map(|r| r.enemy_kills).sum())
        } else {
            None
        };

        let deaths: i64 = if rows.is_empty() {
            ov.and_then(|o| o.deaths).unwrap_or(0)
        } else {
            rows.iter().map(|r| r.deaths).sum()
        };

        let assists: Option<i64> = if rows.is_empty() {
            ov.and_then(|o| o.assists)
        } else if rows.iter().all(|r| r.enemy_assists.is_some()) {
            Some(rows.iter().filter_map(|r| r.enemy_assists).sum())
        } else {
            None
        };

        let adr: Option<f64> = if rounds_played > 0
            && rows
                .iter()
                .all(|r| r.effective_enemy_health_damage.is_some())
        {
            let total_dmg: i64 = rows
                .iter()
                .filter_map(|r| r.effective_enemy_health_damage)
                .sum();
            Some(round_2dp(total_dmg as f64 / rounds_played as f64))
        } else {
            ov.and_then(|o| o.adr)
        };

        let kast: Option<f64> = if rounds_played > 0
            && rows
                .iter()
                .all(|r| r.enemy_kills.is_some() && r.enemy_assists.is_some())
        {
            let kast_rounds = rows
                .iter()
                .filter(|r| {
                    r.enemy_kills.unwrap_or(0) > 0
                        || r.enemy_assists.unwrap_or(0) > 0
                        || r.deaths == 0
                        || traded_in_round
                            .get(&(r.round_number, steamid.clone()))
                            .copied()
                            .unwrap_or(false)
                })
                .count() as i64;
            Some(round_2dp(
                (kast_rounds as f64 / rounds_played as f64) * 100.0,
            ))
        } else {
            ov.and_then(|o| o.kast)
        };

        let total_enemy_k = hs_total_enemy_kills.get(&steamid).copied().unwrap_or(0);
        let hs_pct: Option<f64> = if hs_unknown.get(&steamid).copied().unwrap_or(false) {
            ov.and_then(|o| o.hs_pct)
        } else if total_enemy_k > 0 {
            let hs = hs_kills.get(&steamid).copied().unwrap_or(0);
            Some(round_2dp((hs as f64 / total_enemy_k as f64) * 100.0))
        } else if kills == Some(0) && rounds_played > 0 {
            Some(0.0)
        } else {
            ov.and_then(|o| o.hs_pct)
        };

        let (rating_version, rating_value) = match (kills, assists, adr, kast) {
            (Some(k), Some(a), Some(adr_val), Some(kast_val)) if rounds_played > 0 => {
                let r = rounds_played as f64;
                let kpr = k as f64 / r;
                let dpr = deaths as f64 / r;
                let apr = a as f64 / r;
                let impact = 2.13 * kpr + 0.42 * apr - 0.41;
                let rating = (0.0073 * kast_val + 0.3591 * kpr - 0.5329 * dpr
                    + 0.2372 * impact
                    + 0.0032 * adr_val
                    + 0.1587)
                    .max(0.0);
                (Some(RATING_VERSION_V1.to_owned()), Some(round_2dp(rating)))
            }
            _ => (
                ov.and_then(|o| o.rating_version.clone()),
                ov.and_then(|o| o.rating_value),
            ),
        };

        out.push(AnalyzedPlayerMatchStats {
            steamid: steamid.clone(),
            stable_team,
            kills,
            deaths,
            assists,
            adr,
            kast,
            hs_pct,
            opening_kills: opening_kills.get(&steamid).copied().unwrap_or(0),
            opening_deaths: opening_deaths.get(&steamid).copied().unwrap_or(0),
            trade_kills: trade_kills.get(&steamid).copied().unwrap_or(0),
            clutches_won: clutches_won.get(&steamid).copied().unwrap_or(0),
            avg_time_to_damage_ms: ov.and_then(|o| o.avg_time_to_damage_ms),
            avg_time_to_kill_ms: ov.and_then(|o| o.avg_time_to_kill_ms),
            rating_version,
            rating_value,
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::build_match;

    fn base_two_round_raw() -> RawDemo {
        serde_json::from_value(serde_json::json!({
            "version": 1,
            "header": {"mapName": "de_mirage", "serverName": null, "demoTicks": 64000, "playbackTime": 1000.0},
            "observedMatchStart": true,
            "teamPhaseKnownAtMatchStart": true,
            "effectiveHealthDamageAvailable": true,
            "players": [
                {"steamid": "ct1", "name": "Alice"},
                {"steamid": "ct2", "name": "Bob"},
                {"steamid": "t1", "name": "Charlie"},
                {"steamid": "t2", "name": "Dave"}
            ],
            "roundEvents": [
                {"kind": "round_start", "tick": 1000, "round": 1},
                {"kind": "round_freeze_end", "tick": 1500, "round": 1},
                {"kind": "round_end", "tick": 5000, "round": 1, "winner": "CT", "reason": "t_killed"},
                {"kind": "round_start", "tick": 6000, "round": 2},
                {"kind": "round_freeze_end", "tick": 6500, "round": 2},
                {"kind": "round_end", "tick": 10000, "round": 2, "winner": "T", "reason": "ct_killed"}
            ],
            "roundSides": [
                {"round": 1, "steamid": "ct1", "side": "CT"},
                {"round": 1, "steamid": "ct2", "side": "CT"},
                {"round": 1, "steamid": "t1", "side": "T"},
                {"round": 1, "steamid": "t2", "side": "T"},
                {"round": 2, "steamid": "ct1", "side": "CT"},
                {"round": 2, "steamid": "ct2", "side": "CT"},
                {"round": 2, "steamid": "t1", "side": "T"},
                {"round": 2, "steamid": "t2", "side": "T"}
            ]
        }))
        .unwrap()
    }

    #[test]
    fn computes_opening_duels_trades_clutches_kast_hs_adr_and_rating() {
        let mut raw = base_two_round_raw();
        // Round 1 (CT wins via ct1 1v2 clutch!):
        //   t1 kills ct2 at tick 2000 (opening kill for t1, opening death for ct2).
        //   ct1 is now 1v2 (alone vs t1 & t2).
        //   ct1 kills t1 at tick 2100 (headshot, trade kill within 5s = 320 ticks -> ct2 is traded!).
        //   ct1 kills t2 at tick 2600 (bodyshot) -> CT wins round 1 -> ct1 wins 1v2 clutch!
        // Round 2 (T wins):
        //   t2 kills ct1 at tick 7000 (opening kill for t2, opening death for ct1, headshot).
        //   t2 kills ct2 at tick 7800 (headshot).
        raw.combat_hurts = serde_json::from_value(serde_json::json!([
            {"eventOrder": 1, "tick": 2000, "round": 1, "weapon": "ak47", "attackerSteamid": "t1", "attackerTeam": "T", "victimSteamid": "ct2", "victimTeam": "CT", "damage": 108, "postHealth": 0, "startHealth": 100, "effectiveDamage": 100},
            {"eventOrder": 2, "tick": 2100, "round": 1, "weapon": "m4a1", "attackerSteamid": "ct1", "attackerTeam": "CT", "victimSteamid": "t1", "victimTeam": "T", "damage": 100, "postHealth": 0, "startHealth": 100, "effectiveDamage": 100},
            {"eventOrder": 3, "tick": 2600, "round": 1, "weapon": "m4a1", "attackerSteamid": "ct1", "attackerTeam": "CT", "victimSteamid": "t2", "victimTeam": "T", "damage": 100, "postHealth": 0, "startHealth": 100, "effectiveDamage": 100},
            {"eventOrder": 4, "tick": 7000, "round": 2, "weapon": "ak47", "attackerSteamid": "t2", "attackerTeam": "T", "victimSteamid": "ct1", "victimTeam": "CT", "damage": 110, "postHealth": 0, "startHealth": 100, "effectiveDamage": 100},
            {"eventOrder": 5, "tick": 7800, "round": 2, "weapon": "ak47", "attackerSteamid": "t2", "attackerTeam": "T", "victimSteamid": "ct2", "victimTeam": "CT", "damage": 105, "postHealth": 0, "startHealth": 100, "effectiveDamage": 100}
        ])).unwrap();
        raw.combat_deaths = serde_json::from_value(serde_json::json!([
            {"eventOrder": 1, "tick": 2000, "round": 1, "weapon": "ak47", "attackerSteamid": "t1", "attackerTeam": "T", "victimSteamid": "ct2", "victimTeam": "CT", "assisterSteamid": null, "assisterTeam": null, "headshot": true},
            {"eventOrder": 2, "tick": 2100, "round": 1, "weapon": "m4a1", "attackerSteamid": "ct1", "attackerTeam": "CT", "victimSteamid": "t1", "victimTeam": "T", "assisterSteamid": null, "assisterTeam": null, "headshot": true},
            {"eventOrder": 3, "tick": 2600, "round": 1, "weapon": "m4a1", "attackerSteamid": "ct1", "attackerTeam": "CT", "victimSteamid": "t2", "victimTeam": "T", "assisterSteamid": null, "assisterTeam": null, "headshot": false},
            {"eventOrder": 4, "tick": 7000, "round": 2, "weapon": "ak47", "attackerSteamid": "t2", "attackerTeam": "T", "victimSteamid": "ct1", "victimTeam": "CT", "assisterSteamid": null, "assisterTeam": null, "headshot": true},
            {"eventOrder": 5, "tick": 7800, "round": 2, "weapon": "ak47", "attackerSteamid": "t2", "attackerTeam": "T", "victimSteamid": "ct2", "victimTeam": "CT", "assisterSteamid": null, "assisterTeam": null, "headshot": true}
        ])).unwrap();

        let analyzed = build_match(&raw);
        let find = |id: &str| {
            analyzed
                .player_match_stats
                .iter()
                .find(|s| s.steamid == id)
                .unwrap()
        };

        let ct1 = find("ct1");
        assert_eq!(ct1.stable_team.as_deref(), Some("A"));
        assert_eq!(ct1.kills, Some(2));
        assert_eq!(ct1.deaths, 1);
        assert_eq!(ct1.adr, Some(100.0));
        assert_eq!(ct1.hs_pct, Some(50.0));
        assert_eq!(ct1.trade_kills, 1);
        assert_eq!(ct1.clutches_won, 1);
        assert_eq!(ct1.opening_kills, 0);
        assert_eq!(ct1.opening_deaths, 1);
        assert_eq!(ct1.kast, Some(50.0)); // Round 1 K+S, Round 2 died untraded
        assert_eq!(ct1.rating_version.as_deref(), Some(RATING_VERSION_V1));
        assert!(ct1.rating_value.unwrap() > 1.0);
        assert_eq!(ct1.avg_time_to_damage_ms, None);
        assert_eq!(ct1.avg_time_to_kill_ms, None);

        let ct2 = find("ct2");
        assert_eq!(ct2.kills, Some(0));
        assert_eq!(ct2.deaths, 2);
        assert_eq!(ct2.opening_deaths, 1);
        // Round 1 traded within 5s => KAST 1/2 = 50%
        assert_eq!(ct2.kast, Some(50.0));
        assert_eq!(ct2.hs_pct, Some(0.0));

        let t1 = find("t1");
        assert_eq!(t1.opening_kills, 1);
        assert_eq!(t1.kast, Some(100.0)); // R1 kill, R2 survived!
        assert_eq!(t1.hs_pct, Some(100.0));

        let t2 = find("t2");
        assert_eq!(t2.opening_kills, 1);
        assert_eq!(t2.hs_pct, Some(100.0));
        assert_eq!(t2.clutches_won, 0);
    }

    #[test]
    fn missing_headshot_and_effective_damage_stay_null_honestly() {
        let mut raw = base_two_round_raw();
        raw.effective_health_damage_available = false;
        raw.combat_deaths = serde_json::from_value(serde_json::json!([
            {"eventOrder": 1, "tick": 2000, "round": 1, "weapon": "ak47", "attackerSteamid": "t1", "attackerTeam": "T", "victimSteamid": "ct2", "victimTeam": "CT", "assisterSteamid": null, "assisterTeam": null}
        ])).unwrap();
        let analyzed = build_match(&raw);
        let t1 = analyzed
            .player_match_stats
            .iter()
            .find(|s| s.steamid == "t1")
            .unwrap();
        assert_eq!(t1.hs_pct, None);
        assert_eq!(t1.adr, None);
        assert_eq!(t1.rating_value, None);
        assert_eq!(t1.rating_version, None);
    }
}
