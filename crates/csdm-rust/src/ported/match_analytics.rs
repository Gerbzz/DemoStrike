// Ported from: rust-candidate/ported/match-economy.tsx
// Ported from: rust-candidate/ported/match-weapons.tsx
// Ported from: rust-candidate/ported/match-opening-duels.tsx
// Ported from: rust-candidate/ported/observed-duels.tsx
// Ported from: rust-candidate/ported/match-utility.tsx

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use super::types::{
    CsdmKill, CsdmMatch, CsdmTeamEconomyStats, MatchDetail, MatchDetailUtilityEvent,
    ObservedDuelEvent,
};

// ---------------------------------------------------------------------------
// Match Economy Chart Model (`match-economy.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EconomyTierKind {
    Pistol,
    Eco,
    SemiBuy,
    ForceBuy,
    FullBuy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EconomyTierRow {
    pub kind: EconomyTierKind,
    pub label: &'static str,
    pub total: i32,
    pub won: i32,
    pub lost: i32,
    pub win_pct: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EconomyTeamBreakdown {
    pub team_name: String,
    pub tiers: Vec<EconomyTierRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EconomyRoundPoint {
    pub round_number: i32,
    pub winner_team_name: String,
    pub team_a_side: &'static str,
    pub team_b_side: &'static str,
    pub team_a_economy_type: String,
    pub team_b_economy_type: String,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
    pub team_a_bar_pct: u8,
    pub team_b_bar_pct: u8,
    pub delta: i32,
    pub delta_bar_pct: u8,
    pub advantage_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UtilityBuyVsThrowRow {
    pub round_number: i32,
    pub player_name: String,
    pub utility_type: String,
    pub bought_count: i32,
    pub thrown_count: i32,
    pub unused_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MatchEconomyModel {
    pub economy_recorded: bool,
    pub team_a_name: String,
    pub team_b_name: String,
    pub max_equip: i32,
    pub max_delta: i32,
    pub round_series: Vec<EconomyRoundPoint>,
    pub team_tiers: Vec<EconomyTeamBreakdown>,
    pub utility_buys: Vec<UtilityBuyVsThrowRow>,
}

fn econ_side_label(side: i32) -> &'static str {
    match side {
        3 => "CT",
        2 => "T",
        _ => "—",
    }
}

fn tier_row(kind: EconomyTierKind, label: &'static str, total: i32, won: i32, lost: i32) -> EconomyTierRow {
    let win_pct = if total > 0 {
        Some((((won as f64) / (total as f64)) * 100.0).round().clamp(0.0, 100.0) as u8)
    } else {
        None
    };
    EconomyTierRow { kind, label, total, won, lost, win_pct }
}

pub fn build_match_economy_model(csdm_match: &CsdmMatch) -> MatchEconomyModel {
    let mut max_equip = 25_000i32;
    let mut max_delta = 5_000i32;
    for r in &csdm_match.rounds {
        max_equip = max_equip
            .max(r.team_a_equipment_value)
            .max(r.team_b_equipment_value);
        max_delta = max_delta.max((r.team_a_equipment_value - r.team_b_equipment_value).abs());
    }

    let team_a_name = csdm_match.team_a.name.clone();
    let team_b_name = csdm_match.team_b.name.clone();

    let round_series: Vec<EconomyRoundPoint> = csdm_match
        .rounds
        .iter()
        .map(|r| {
            let a_pct = (((r.team_a_equipment_value as f64) / (max_equip as f64)) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8;
            let b_pct = (((r.team_b_equipment_value as f64) / (max_equip as f64)) * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8;
            let delta = r.team_a_equipment_value - r.team_b_equipment_value;
            let delta_pct = ((((delta.abs() as f64) / (max_delta as f64)) * 50.0).round() as u8).min(50);
            let advantage_label = if delta == 0 {
                "Even".to_string()
            } else if delta > 0 {
                format!("+${} {}", delta.abs(), team_a_name)
            } else {
                format!("+${} {}", delta.abs(), team_b_name)
            };
            EconomyRoundPoint {
                round_number: r.number,
                winner_team_name: r.winner_team_name.clone(),
                team_a_side: econ_side_label(r.team_a_side),
                team_b_side: econ_side_label(r.team_b_side),
                team_a_economy_type: r.team_a_economy_type.clone(),
                team_b_economy_type: r.team_b_economy_type.clone(),
                team_a_equipment_value: r.team_a_equipment_value,
                team_b_equipment_value: r.team_b_equipment_value,
                team_a_bar_pct: a_pct,
                team_b_bar_pct: b_pct,
                delta,
                delta_bar_pct: delta_pct,
                advantage_label,
            }
        })
        .collect();

    let stats_by_team: HashMap<&str, &CsdmTeamEconomyStats> = csdm_match
        .teams_economy_stats
        .iter()
        .map(|s| (s.team_name.as_str(), s))
        .collect();

    let mut team_tiers = Vec::new();
    for team_name in [&team_a_name, &team_b_name] {
        if let Some(s) = stats_by_team.get(team_name.as_str()) {
            team_tiers.push(EconomyTeamBreakdown {
                team_name: team_name.clone(),
                tiers: vec![
                    tier_row(EconomyTierKind::Pistol, "Pistol", s.pistol_count, s.pistol_won_count, s.pistol_lost_count),
                    tier_row(EconomyTierKind::Eco, "Eco (<$5k)", s.eco_count, s.eco_won_count, s.eco_lost_count),
                    tier_row(EconomyTierKind::SemiBuy, "Semi-buy", s.semi_count, s.semi_won_count, s.semi_lost_count),
                    tier_row(EconomyTierKind::ForceBuy, "Force-buy", s.force_buy_count, s.force_buy_won_count, s.force_buy_lost_count),
                    tier_row(EconomyTierKind::FullBuy, "Full buy (>=$20k)", s.full_count, s.full_won_count, s.full_lost_count),
                ],
            });
        }
    }

    let utility_buys = csdm_match
        .grenade_buys
        .iter()
        .map(|row| UtilityBuyVsThrowRow {
            round_number: row.round_number,
            player_name: if row.player_name.is_empty() {
                row.steam_id.clone()
            } else {
                row.player_name.clone()
            },
            utility_type: row.utility_type.clone(),
            bought_count: row.bought_count,
            thrown_count: row.thrown_count,
            unused_count: (row.bought_count - row.thrown_count).max(0),
        })
        .collect();

    MatchEconomyModel {
        economy_recorded: csdm_match.economy_recorded,
        team_a_name,
        team_b_name,
        max_equip,
        max_delta,
        round_series,
        team_tiers,
        utility_buys,
    }
}

// ---------------------------------------------------------------------------
// Weapons Analysis (`match-weapons.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum WeaponCategory {
    #[default]
    All,
    Rifle,
    Sniper,
    Smg,
    Pistol,
    Heavy,
    Utility,
    Melee,
    Other,
}

impl WeaponCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All weapon types",
            Self::Rifle => "Rifles",
            Self::Sniper => "Snipers",
            Self::Smg => "SMGs",
            Self::Pistol => "Pistols",
            Self::Heavy => "Shotguns & LMG",
            Self::Utility => "Utility",
            Self::Melee => "Melee & Zeus",
            Self::Other => "Other",
        }
    }

    pub fn is_firearm(self) -> bool {
        !matches!(self, Self::Utility | Self::Melee)
    }
}

pub fn classify_weapon(raw_name: &str) -> WeaponCategory {
    let lower = raw_name.to_ascii_lowercase();
    let w = lower.strip_prefix("weapon_").unwrap_or(&lower);
    if ["ak47", "m4a1", "m4a1_silencer", "m4a4", "famas", "galilar", "aug", "sg556"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Rifle;
    }
    if ["awp", "ssg08", "scar20", "g3sg1"].iter().any(|k| w.contains(k)) {
        return WeaponCategory::Sniper;
    }
    if ["mp9", "mac10", "mp7", "mp5sd", "ump45", "p90", "bizon"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Smg;
    }
    if ["glock", "usp", "hkp2000", "p250", "fiveseven", "tec9", "cz75a", "deagle", "revolver", "elite"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Pistol;
    }
    if ["nova", "xm1014", "mag7", "sawedoff", "m249", "negev"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Heavy;
    }
    if ["hegrenade", "inferno", "molotov", "incgrenade", "flashbang", "smokegrenade", "decoy"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Utility;
    }
    if ["knife", "bayonet", "taser", "zeus"]
        .iter()
        .any(|k| w.contains(k))
    {
        return WeaponCategory::Melee;
    }
    WeaponCategory::Other
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponsFilter {
    pub round: Option<i32>,
    pub side: Option<String>,
    pub team: Option<String>,
    pub player_steam_id: Option<String>,
    pub category: WeaponCategory,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponAggregate {
    pub weapon_name: String,
    pub category: WeaponCategory,
    pub kills: usize,
    pub headshot_kills: usize,
    pub hits: usize,
    pub effective_damage: i32,
    pub raw_damage: i32,
    pub shots: Option<usize>,
    pub accuracy_pct: Option<f64>,
    pub headshot_pct: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponsAnalysisModel {
    pub headshot_recorded: bool,
    pub shots_recorded: bool,
    pub total_kills: usize,
    pub total_headshot_kills: usize,
    pub total_hits: usize,
    pub total_damage: i32,
    pub total_shots: usize,
    pub overall_accuracy_pct: Option<f64>,
    pub rows: Vec<WeaponAggregate>,
}

pub fn compute_weapons_analysis(csdm_match: &CsdmMatch, filter: &WeaponsFilter) -> WeaponsAnalysisModel {
    let headshot_recorded = csdm_match.kills.iter().any(|k| k.is_headshot)
        || csdm_match.players.iter().any(|p| p.headshot_count > 0);
    let side_num = match filter.side.as_deref() {
        Some("CT") => Some(3),
        Some("T") => Some(2),
        _ => None,
    };

    let mut map: HashMap<String, WeaponAggregate> = HashMap::new();
    let shots_recorded = csdm_match.shots_recorded;

    let ensure = |m: &mut HashMap<String, WeaponAggregate>, raw: &str| -> String {
        let trimmed = raw.trim();
        let name = if trimmed.is_empty() { "unknown" } else { trimmed }.to_string();
        m.entry(name.clone()).or_insert_with(|| WeaponAggregate {
            weapon_name: name.clone(),
            category: classify_weapon(&name),
            kills: 0,
            headshot_kills: 0,
            hits: 0,
            effective_damage: 0,
            raw_damage: 0,
            shots: if shots_recorded { Some(0) } else { None },
            accuracy_pct: None,
            headshot_pct: None,
        });
        name
    };

    for k in &csdm_match.kills {
        if k.killer_steam_id.is_empty() || (k.killer_side != 0 && k.killer_side == k.victim_side) {
            continue;
        }
        if filter.round.is_some_and(|rn| k.round_number != rn) {
            continue;
        }
        if side_num.is_some_and(|sn| k.killer_side != sn) {
            continue;
        }
        if filter.team.as_deref().is_some_and(|t| k.killer_team_name != t) {
            continue;
        }
        if filter.player_steam_id.as_deref().is_some_and(|p| k.killer_steam_id != p) {
            continue;
        }
        let key = ensure(&mut map, &k.weapon_name);
        let item = map.get_mut(&key).unwrap();
        item.kills += 1;
        if k.is_headshot {
            item.headshot_kills += 1;
        }
    }

    for d in &csdm_match.damages {
        if d.attacker_steam_id.is_empty() || (d.attacker_side != 0 && d.attacker_side == d.victim_side) {
            continue;
        }
        if filter.round.is_some_and(|rn| d.round_number != rn) {
            continue;
        }
        if side_num.is_some_and(|sn| d.attacker_side != sn) {
            continue;
        }
        if filter.team.as_deref().is_some_and(|t| d.attacker_team_name != t) {
            continue;
        }
        if filter.player_steam_id.as_deref().is_some_and(|p| d.attacker_steam_id != p) {
            continue;
        }
        let key = ensure(&mut map, &d.weapon_name);
        let item = map.get_mut(&key).unwrap();
        item.hits += 1;
        item.effective_damage += d.health_damage;
        item.raw_damage += d.health_damage + d.armor_damage;
    }

    if shots_recorded {
        for s in &csdm_match.shots {
            if filter.round.is_some_and(|rn| s.round_number != rn) {
                continue;
            }
            if side_num.is_some_and(|sn| s.player_side != sn) {
                continue;
            }
            if filter.team.as_deref().is_some_and(|t| s.player_team_name != t) {
                continue;
            }
            if filter.player_steam_id.as_deref().is_some_and(|p| s.player_steam_id != p) {
                continue;
            }
            let key = ensure(&mut map, &s.weapon_name);
            let item = map.get_mut(&key).unwrap();
            item.shots = Some(item.shots.unwrap_or(0) + 1);
        }
    }

    let mut rows: Vec<WeaponAggregate> = map
        .into_values()
        .filter(|item| filter.category == WeaponCategory::All || item.category == filter.category)
        .map(|mut item| {
            item.accuracy_pct = match item.shots {
                Some(shots) if shots > 0 && item.category.is_firearm() => {
                    Some((((item.hits as f64) / (shots as f64)) * 100.0).min(100.0))
                }
                _ => None,
            };
            item.headshot_pct = if headshot_recorded {
                if item.kills > 0 {
                    Some(((item.headshot_kills as f64) / (item.kills as f64)) * 100.0)
                } else {
                    Some(0.0)
                }
            } else {
                None
            };
            item
        })
        .collect();

    rows.sort_by(|a, b| {
        b.kills
            .cmp(&a.kills)
            .then_with(|| b.effective_damage.cmp(&a.effective_damage))
            .then_with(|| a.weapon_name.cmp(&b.weapon_name))
    });

    let total_kills: usize = rows.iter().map(|r| r.kills).sum();
    let total_headshot_kills: usize = rows.iter().map(|r| r.headshot_kills).sum();
    let total_hits: usize = rows.iter().map(|r| r.hits).sum();
    let total_damage: i32 = rows.iter().map(|r| r.effective_damage).sum();
    let total_shots: usize = rows.iter().map(|r| r.shots.unwrap_or(0)).sum();
    let overall_accuracy_pct = if shots_recorded && total_shots > 0 {
        Some((((total_hits as f64) / (total_shots as f64)) * 100.0).min(100.0))
    } else {
        None
    };

    WeaponsAnalysisModel {
        headshot_recorded,
        shots_recorded,
        total_kills,
        total_headshot_kills,
        total_hits,
        total_damage,
        total_shots,
        overall_accuracy_pct,
        rows,
    }
}

// ---------------------------------------------------------------------------
// Opening Duels Stats & Map (`match-opening-duels.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpeningDuel {
    pub round_number: i32,
    pub kill: CsdmKill,
    pub killer_side_label: &'static str,
    pub victim_side_label: &'static str,
    pub round_won_by_killer_side: Option<bool>,
    pub has_coordinates: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpeningDuelSideBreakdown {
    pub ct_count: usize,
    pub t_count: usize,
    pub ct_converted: usize,
    pub t_converted: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpeningDuelPlayerRow {
    pub steamid: String,
    pub name: String,
    pub team_name: String,
    pub opening_kills: usize,
    pub opening_deaths: usize,
    pub diff: i32,
    pub attempts: usize,
    pub attempt_pct: f64,
    pub success_pct: Option<f64>,
    pub conversion_pct: Option<f64>,
    pub best_weapon: String,
}

pub fn extract_opening_duels(detail: &MatchDetail, csdm_match: &CsdmMatch) -> (Vec<OpeningDuel>, bool) {
    let has_ordered_deaths =
        detail.rounds.iter().any(|r| r.deaths.is_some()) || !csdm_match.kills.is_empty();
    if !has_ordered_deaths {
        return (Vec::new(), false);
    }

    let round_by_num: HashMap<i32, i32> = csdm_match
        .rounds
        .iter()
        .map(|r| (r.number, r.winner_side))
        .collect();

    let mut kills_by_round: BTreeMap<i32, Vec<&CsdmKill>> = BTreeMap::new();
    for k in &csdm_match.kills {
        if k.killer_steam_id.is_empty() {
            continue;
        }
        if (k.killer_side != 2 && k.killer_side != 3) || (k.victim_side != 2 && k.victim_side != 3) {
            continue;
        }
        if k.killer_side == k.victim_side {
            continue;
        }
        kills_by_round.entry(k.round_number).or_default().push(k);
    }

    let mut duels = Vec::with_capacity(kills_by_round.len());
    for (round_number, mut candidates) in kills_by_round {
        candidates.sort_by(|a, b| a.tick.cmp(&b.tick).then_with(|| a.id.cmp(&b.id)));
        let first = candidates[0];
        let winner_side = round_by_num.get(&round_number).copied().unwrap_or(0);
        let round_won_by_killer_side = if winner_side == 2 || winner_side == 3 {
            Some(winner_side == first.killer_side)
        } else {
            None
        };
        let has_coordinates = first.killer_x.is_finite()
            && first.killer_y.is_finite()
            && first.victim_x.is_finite()
            && first.victim_y.is_finite()
            && !(first.killer_x == 0.0
                && first.killer_y == 0.0
                && first.victim_x == 0.0
                && first.victim_y == 0.0);
        duels.push(OpeningDuel {
            round_number,
            kill: first.clone(),
            killer_side_label: if first.killer_side == 3 { "CT" } else { "T" },
            victim_side_label: if first.victim_side == 3 { "CT" } else { "T" },
            round_won_by_killer_side,
            has_coordinates,
        });
    }

    (duels, true)
}

pub fn compute_opening_duel_breakdown(duels: &[OpeningDuel]) -> OpeningDuelSideBreakdown {
    let ct_count = duels.iter().filter(|d| d.killer_side_label == "CT").count();
    let t_count = duels.iter().filter(|d| d.killer_side_label == "T").count();
    let ct_converted = duels
        .iter()
        .filter(|d| d.killer_side_label == "CT" && d.round_won_by_killer_side == Some(true))
        .count();
    let t_converted = duels
        .iter()
        .filter(|d| d.killer_side_label == "T" && d.round_won_by_killer_side == Some(true))
        .count();
    OpeningDuelSideBreakdown {
        ct_count,
        t_count,
        ct_converted,
        t_converted,
    }
}

pub fn compute_opening_duel_leaderboard(
    detail: &MatchDetail,
    csdm_match: &CsdmMatch,
    duels: &[OpeningDuel],
    side_filter: Option<&str>,
) -> Vec<OpeningDuelPlayerRow> {
    let total_rounds = detail.rounds.len().max(1) as f64;
    let mut rows: Vec<OpeningDuelPlayerRow> = detail
        .players
        .iter()
        .map(|p| {
            let mut opening_kills = 0usize;
            let mut opening_deaths = 0usize;
            let mut rounds_converted = 0usize;
            let mut weapons: HashMap<&str, usize> = HashMap::new();

            for d in duels {
                let k_side_match = side_filter.is_none_or(|s| d.killer_side_label == s);
                let v_side_match = side_filter.is_none_or(|s| d.victim_side_label == s);
                if d.kill.killer_steam_id == p.steamid && k_side_match {
                    opening_kills += 1;
                    if d.round_won_by_killer_side == Some(true) {
                        rounds_converted += 1;
                    }
                    *weapons.entry(d.kill.weapon_name.as_str()).or_insert(0) += 1;
                }
                if d.kill.victim_steam_id == p.steamid && v_side_match {
                    opening_deaths += 1;
                }
            }

            let best_weapon = weapons
                .into_iter()
                .max_by(|(wa, ca), (wb, cb)| ca.cmp(cb).then_with(|| wb.cmp(wa)))
                .map(|(w, _)| w.to_string())
                .unwrap_or_else(|| "—".to_string());

            let attempts = opening_kills + opening_deaths;
            let team_name = csdm_match
                .players
                .iter()
                .find(|cp| cp.steam_id == p.steamid)
                .map(|cp| cp.team_name.clone())
                .or_else(|| p.combat.as_ref().and_then(|c| c.stable_team.clone()))
                .unwrap_or_else(|| "—".to_string());

            OpeningDuelPlayerRow {
                steamid: p.steamid.clone(),
                name: p.name.clone(),
                team_name,
                opening_kills,
                opening_deaths,
                diff: (opening_kills as i32) - (opening_deaths as i32),
                attempts,
                attempt_pct: ((attempts as f64) / total_rounds) * 100.0,
                success_pct: if attempts > 0 {
                    Some(((opening_kills as f64) / (attempts as f64)) * 100.0)
                } else {
                    None
                },
                conversion_pct: if opening_kills > 0 {
                    Some(((rounds_converted as f64) / (opening_kills as f64)) * 100.0)
                } else {
                    None
                },
                best_weapon,
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        b.opening_kills
            .cmp(&a.opening_kills)
            .then_with(|| b.diff.cmp(&a.diff))
            .then_with(|| a.name.cmp(&b.name))
    });
    rows
}

pub fn filter_plotted_opening_duels<'a>(
    duels: &'a [OpeningDuel],
    side_filter: Option<&str>,
    player_steam_id: Option<&str>,
) -> Vec<&'a OpeningDuel> {
    duels
        .iter()
        .filter(|d| {
            d.has_coordinates
                && side_filter.is_none_or(|s| d.killer_side_label == s)
                && player_steam_id.is_none_or(|sid| {
                    d.kill.killer_steam_id == sid || d.kill.victim_steam_id == sid
                })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Observed Duels Matrix (`observed-duels.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelMatrixCell {
    pub attacker_steamid: String,
    pub victim_steamid: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservedDuelsMatrixModel {
    pub available: bool,
    pub round_filter: Option<i32>,
    pub cells: Vec<DuelMatrixCell>,
}

pub fn build_observed_duels_matrix(
    detail: &MatchDetail,
    round_filter: Option<i32>,
) -> ObservedDuelsMatrixModel {
    let Some(ref pairs) = detail.observed_duels else {
        return ObservedDuelsMatrixModel {
            available: false,
            round_filter,
            cells: Vec::new(),
        };
    };

    let pair_map: HashMap<(&str, &str), &[ObservedDuelEvent]> = pairs
        .iter()
        .map(|p| {
            (
                (p.attacker_steamid.as_str(), p.victim_steamid.as_str()),
                p.events.as_slice(),
            )
        })
        .collect();

    let mut cells = Vec::with_capacity(detail.players.len() * detail.players.len());
    for attacker in &detail.players {
        for victim in &detail.players {
            let count = pair_map
                .get(&(attacker.steamid.as_str(), victim.steamid.as_str()))
                .map(|events| {
                    events
                        .iter()
                        .filter(|e| round_filter.is_none_or(|rn| e.round_number == rn))
                        .count()
                })
                .unwrap_or(0);
            cells.push(DuelMatrixCell {
                attacker_steamid: attacker.steamid.clone(),
                victim_steamid: victim.steamid.clone(),
                count,
            });
        }
    }

    ObservedDuelsMatrixModel {
        available: true,
        round_filter,
        cells,
    }
}

// ---------------------------------------------------------------------------
// Match Utility Filter & Counts (`match-utility.tsx`)
// ---------------------------------------------------------------------------

pub fn match_utility_label(kind: &str) -> &str {
    match kind {
        "smoke" => "Smoke",
        "flash" => "Flash",
        "he" => "HE",
        "molotov" => "Molotov",
        "incendiary" => "Incendiary",
        "decoy" => "Decoy",
        other => other,
    }
}

pub fn match_utility_color(kind: &str) -> &'static str {
    match kind {
        "smoke" => "#b3b3b3",
        "flash" => "#fde047",
        "he" => "#fb923c",
        "molotov" => "#f97316",
        "incendiary" => "#f59e0b",
        "decoy" => "#60a5fa",
        _ => "#b3b3b3",
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchUtilityFilter {
    pub search: String,
    pub utility_type: Option<String>,
    pub side: Option<String>,
    pub player_name: Option<String>,
    pub round_number: Option<i32>,
    pub group_sets: bool,
}

impl MatchUtilityFilter {
    pub fn has_active_filters(&self) -> bool {
        self.utility_type.is_some()
            || self.side.is_some()
            || self.player_name.is_some()
            || self.round_number.is_some()
            || !self.search.trim().is_empty()
    }
}

pub fn filter_match_utility<'a>(
    events: &'a [MatchDetailUtilityEvent],
    filter: &MatchUtilityFilter,
) -> Vec<&'a MatchDetailUtilityEvent> {
    let needle = filter.search.trim().to_lowercase();
    events
        .iter()
        .filter(|ev| {
            if filter
                .utility_type
                .as_deref()
                .is_some_and(|t| ev.utility_type != t)
            {
                return false;
            }
            if filter.side.as_deref().is_some_and(|s| ev.thrower_team != s) {
                return false;
            }
            if filter
                .player_name
                .as_deref()
                .is_some_and(|p| ev.thrower_name != p)
            {
                return false;
            }
            if filter
                .round_number
                .is_some_and(|rn| ev.round_number != rn)
            {
                return false;
            }
            if needle.is_empty() {
                return true;
            }
            format!(
                "{} {} {} {}",
                ev.utility_type, ev.thrower_name, ev.thrower_team, ev.round_number
            )
            .to_lowercase()
            .contains(&needle)
        })
        .collect()
}

pub fn count_utility_by_type(events: &[&MatchDetailUtilityEvent]) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for ev in events {
        *counts.entry(ev.utility_type.clone()).or_insert(0) += 1;
    }
    counts
}
