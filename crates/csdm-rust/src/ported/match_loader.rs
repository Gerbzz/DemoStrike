// Ported from: rust-candidate/ported/match-loader.tsx
// Ported from: rust-candidate/ported/match-overview.tsx
// Ported from: rust-candidate/ported/csdm-partial-overview.tsx
// Ported from: rust-candidate/ported/match-rounds.tsx
// Ported from: rust-candidate/ported/csdm-partial-rounds.tsx
// Ported from: rust-candidate/ported/match-chat.tsx
// Ported from: rust-candidate/ported/match-players.tsx
// Ported from: rust-candidate/ported/unsupported-map.tsx
// Ported from: rust-candidate/ported/unsupported-match-view.tsx

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::matches_table::{SortDirection, TableColumnDef, TextAlign};
use super::types::{
    CsdmChatMessage, CsdmDamage, CsdmKill, CsdmMatch, CsdmMatchPlayer, CsdmRound, CsdmTeam,
    MatchDetail, MatchDetailPlayer, RecordedRound, ResolvedSourceMatch, match_route_key,
};

// ---------------------------------------------------------------------------
// Match Loader & Fallback CSDM Match Converter (`match-loader.tsx`)
// ---------------------------------------------------------------------------

pub const MATCH_TABS: &[(&str, &str)] = &[
    ("", "Overview"),
    ("rounds", "Rounds"),
    ("players", "Players"),
    ("heatmap", "Heatmap"),
    ("weapons", "Weapons"),
    ("duels", "Duels"),
    ("grenades", "Utility"),
    ("economy", "Economy"),
    ("viewer-2d", "2D Viewer"),
    ("chat", "Chat"),
];

fn side_num_from_str(side: Option<&str>) -> i32 {
    match side {
        Some("CT") => 3,
        Some("T" | "TERRORIST") => 2,
        _ => 0,
    }
}

/// Exact Rust port of `fallbackCsdmMatchFromDetail()` in `match-loader.tsx`.
pub fn fallback_csdm_match_from_detail(detail: &MatchDetail, route_checksum: &str) -> CsdmMatch {
    let checksum = detail
        .summary
        .source_sha256
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            if route_checksum.is_empty() {
                None
            } else {
                Some(route_checksum.to_string())
            }
        })
        .unwrap_or_else(|| match_route_key(detail.summary.id));

    let tickrate = match detail.summary.tick_rate {
        Some(rate) if rate > 0.0 => rate,
        _ => 64.0,
    };

    let name_by_steam: HashMap<&str, &str> = detail
        .players
        .iter()
        .map(|p| (p.steamid.as_str(), p.name.as_str()))
        .collect();
    let team_by_steam: HashMap<&str, &str> = detail
        .players
        .iter()
        .map(|p| {
            let team = if p.combat.as_ref().and_then(|c| c.stable_team.as_deref()) == Some("B") {
                "Team B"
            } else {
                "Team A"
            };
            (p.steamid.as_str(), team)
        })
        .collect();

    let mut kills = Vec::new();
    let mut damages = Vec::new();

    for round in &detail.rounds {
        if let Some(ref deaths) = round.deaths {
            for d in deaths {
                let killer_name = match d.attacker_steamid.as_deref() {
                    Some(sid) => name_by_steam.get(sid).copied().unwrap_or(sid).to_string(),
                    None => "World".to_string(),
                };
                let killer_team_name = d
                    .attacker_steamid
                    .as_deref()
                    .and_then(|sid| team_by_steam.get(sid).copied())
                    .unwrap_or("")
                    .to_string();
                let victim_name = name_by_steam
                    .get(d.victim_steamid.as_str())
                    .copied()
                    .unwrap_or(&d.victim_steamid)
                    .to_string();
                let victim_team_name = team_by_steam
                    .get(d.victim_steamid.as_str())
                    .copied()
                    .unwrap_or("")
                    .to_string();
                let assister_name = match d.assister_steamid.as_deref() {
                    Some(sid) => name_by_steam.get(sid).copied().unwrap_or(sid).to_string(),
                    None => String::new(),
                };
                kills.push(CsdmKill {
                    id: format!("{}-{}", round.round_number, d.source_index),
                    match_checksum: checksum.clone(),
                    tick: d.tick,
                    frame: d.tick,
                    round_number: round.round_number,
                    weapon_type: "unknown".to_string(),
                    weapon_name: d.weapon.clone().unwrap_or_else(|| "world".to_string()),
                    killer_name,
                    killer_side: side_num_from_str(d.attacker_side.as_deref()),
                    killer_team_name,
                    victim_name,
                    victim_side: side_num_from_str(d.victim_side.as_deref()),
                    victim_team_name,
                    assister_name,
                    assister_side: 0,
                    assister_team_name: String::new(),
                    killer_steam_id: d.attacker_steamid.clone().unwrap_or_default(),
                    victim_steam_id: d.victim_steamid.clone(),
                    assister_steam_id: d.assister_steamid.clone().unwrap_or_default(),
                    killer_x: f64::NAN,
                    killer_y: f64::NAN,
                    killer_z: f64::NAN,
                    victim_x: f64::NAN,
                    victim_y: f64::NAN,
                    victim_z: f64::NAN,
                    assister_x: f64::NAN,
                    assister_y: f64::NAN,
                    assister_z: f64::NAN,
                    ..CsdmKill::default()
                });
            }
        }

        if let Some(ref hurts) = round.hurts {
            for h in hurts {
                let eff = h.effective_damage.unwrap_or(h.raw_damage);
                let armor_dmg = (h.raw_damage - eff).max(0);
                let attacker_team_name = h
                    .attacker_steamid
                    .as_deref()
                    .and_then(|sid| team_by_steam.get(sid).copied())
                    .unwrap_or("")
                    .to_string();
                let victim_team_name = team_by_steam
                    .get(h.victim_steamid.as_str())
                    .copied()
                    .unwrap_or("")
                    .to_string();
                damages.push(CsdmDamage {
                    id: format!("{}-{}", round.round_number, h.source_index),
                    match_checksum: checksum.clone(),
                    round_number: round.round_number,
                    tick: h.tick,
                    frame: h.tick,
                    health_damage: eff,
                    armor_damage: armor_dmg,
                    victim_health: 100,
                    attacker_side: side_num_from_str(h.attacker_side.as_deref()),
                    attacker_steam_id: h.attacker_steamid.clone().unwrap_or_default(),
                    attacker_team_name,
                    victim_side: side_num_from_str(h.victim_side.as_deref()),
                    victim_steam_id: h.victim_steamid.clone(),
                    victim_team_name,
                    weapon_name: h.weapon.clone().unwrap_or_else(|| "unknown".to_string()),
                    weapon_type: "unknown".to_string(),
                    ..CsdmDamage::default()
                });
            }
        }
    }

    let economy_recorded = detail
        .rounds
        .iter()
        .any(|r| r.ct_equip_value.is_some() || r.t_equip_value.is_some());

    let mut score_a = 0i32;
    let mut score_b = 0i32;
    let rounds: Vec<CsdmRound> = detail
        .rounds
        .iter()
        .map(|r| {
            let a_side = {
                let s = side_num_from_str(r.team_a_side.as_deref());
                if s != 0 { s } else { 3 }
            };
            let b_side = {
                let s = side_num_from_str(r.team_b_side.as_deref());
                if s != 0 {
                    s
                } else if a_side == 3 {
                    2
                } else {
                    3
                }
            };
            let win_side = side_num_from_str(r.winner.as_deref());
            if win_side != 0 {
                if win_side == a_side {
                    score_a += 1;
                } else if win_side == b_side {
                    score_b += 1;
                }
            }
            let a_equip = if a_side == 3 {
                r.ct_equip_value.unwrap_or(0)
            } else {
                r.t_equip_value.unwrap_or(0)
            };
            let b_equip = if b_side == 3 {
                r.ct_equip_value.unwrap_or(0)
            } else {
                r.t_equip_value.unwrap_or(0)
            };
            let start_tick = r.start_tick.unwrap_or(0);
            let freeze_tick = r.freeze_end_tick.unwrap_or(start_tick);
            let end_tick = r.end_tick.unwrap_or(start_tick);
            let duration = match (r.start_tick, r.end_tick) {
                (Some(s), Some(e)) => (((e - s) as f64) / tickrate).max(0.0),
                _ => 0.0,
            };
            let econ_type = if r.round_number == 1 || r.round_number == 13 {
                "pistol"
            } else {
                "full"
            };
            let winner_team_name = if win_side == a_side {
                "Team A"
            } else if win_side == b_side {
                "Team B"
            } else {
                ""
            };
            CsdmRound {
                id: format!("{checksum}-{}", r.round_number),
                match_checksum: checksum.clone(),
                number: r.round_number,
                start_tick,
                start_frame: start_tick,
                freeze_time_end_tick: freeze_tick,
                freeze_time_end_frame: freeze_tick,
                end_tick,
                end_frame: end_tick,
                end_officially_tick: end_tick,
                end_officially_frame: end_tick,
                team_a_score: score_a,
                team_b_score: score_b,
                team_a_side: a_side,
                team_b_side: b_side,
                team_a_equipment_value: a_equip,
                team_b_equipment_value: b_equip,
                team_a_economy_type: econ_type.to_string(),
                team_b_economy_type: econ_type.to_string(),
                duration,
                winner_team_name: winner_team_name.to_string(),
                winner_side: win_side,
                ..CsdmRound::default()
            }
        })
        .collect();

    let round_count = detail.rounds.len();
    let players: Vec<CsdmMatchPlayer> = detail
        .players
        .iter()
        .enumerate()
        .map(|(idx, p)| {
            let kills_c = p.combat.as_ref().and_then(|c| c.enemy_kills).unwrap_or(0);
            let deaths_c = p.combat.as_ref().map(|c| c.deaths).unwrap_or(0);
            let assists_c = p.combat.as_ref().and_then(|c| c.enemy_assists).unwrap_or(0);
            let dmg = p
                .combat
                .as_ref()
                .and_then(|c| c.effective_enemy_health_damage.or(c.enemy_health_damage))
                .unwrap_or(0);
            let kd = if deaths_c > 0 {
                (kills_c as f64) / (deaths_c as f64)
            } else {
                kills_c as f64
            };
            let adr = if round_count > 0 {
                (dmg as f64) / (round_count as f64)
            } else {
                0.0
            };
            let kpr = if round_count > 0 {
                (kills_c as f64) / (round_count as f64)
            } else {
                0.0
            };
            let dpr = if round_count > 0 {
                (deaths_c as f64) / (round_count as f64)
            } else {
                0.0
            };
            CsdmMatchPlayer {
                id: format!("{checksum}-{}", p.steamid),
                match_checksum: checksum.clone(),
                steam_id: p.steamid.clone(),
                index: idx,
                team_name: if p.combat.as_ref().and_then(|c| c.stable_team.as_deref()) == Some("B")
                {
                    "Team B".to_string()
                } else {
                    "Team A".to_string()
                },
                name: p.name.clone(),
                kill_count: kills_c,
                death_count: deaths_c,
                assist_count: assists_c,
                kill_death_ratio: kd,
                damage_health: dmg,
                average_damage_per_round: adr,
                average_kills_per_round: kpr,
                average_deaths_per_round: dpr,
                color: (idx % 5) as i32,
                ..CsdmMatchPlayer::default()
            }
        })
        .collect();

    let kill_count = kills.len();
    let assist_count = kills
        .iter()
        .filter(|k| !k.assister_steam_id.is_empty())
        .count();

    CsdmMatch {
        checksum: checksum.clone(),
        game: "CS2".to_string(),
        demo_file_path: detail.summary.demo_file_path.clone().unwrap_or_default(),
        name: detail.summary.file_name.clone(),
        source: "unknown".to_string(),
        match_type: "GOTV".to_string(),
        map_name: detail.summary.map_name.clone(),
        tick_count: detail.summary.duration_ticks.unwrap_or(0),
        date: detail.summary.imported_at.clone(),
        duration: detail
            .summary
            .duration_ticks
            .map(|t| (t as f64) / tickrate)
            .unwrap_or(0.0),
        tickrate,
        framerate: tickrate,
        analyze_date: detail.summary.imported_at.clone(),
        game_mode_str: "5v5".to_string(),
        kill_count,
        death_count: kill_count,
        assist_count,
        team_a: CsdmTeam {
            id: format!("{checksum}-A"),
            match_checksum: checksum.clone(),
            name: "Team A".to_string(),
            letter: "A".to_string(),
            score: if score_a != 0 {
                score_a
            } else {
                detail.summary.score_ct
            },
            current_side: 3,
            ..CsdmTeam::default()
        },
        team_b: CsdmTeam {
            id: format!("{checksum}-B"),
            match_checksum: checksum,
            name: "Team B".to_string(),
            letter: "B".to_string(),
            score: if score_b != 0 {
                score_b
            } else {
                detail.summary.score_t
            },
            current_side: 2,
            ..CsdmTeam::default()
        },
        players,
        rounds,
        kills,
        damages,
        economy_recorded,
        ..CsdmMatch::default()
    }
}

pub fn header_score_label(resolved: &ResolvedSourceMatch) -> Option<String> {
    let a = &resolved.csdm_match.team_a;
    let b = &resolved.csdm_match.team_b;
    if !a.name.is_empty()
        && !b.name.is_empty()
        && (a.name != "Team A" || b.name != "Team B")
    {
        Some(format!("{} {} : {} {}", a.name, a.score, b.score, b.name))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Match Overview (`match-overview.tsx` & `csdm-partial-overview.tsx`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchOverviewCombatTotals {
    pub enemy_kills: Option<i32>,
    pub enemy_assists: Option<i32>,
    pub deaths: Option<i32>,
    pub enemy_health_damage: Option<i32>,
}

pub fn compute_match_overview_totals(detail: &MatchDetail) -> MatchOverviewCombatTotals {
    let sum_field = |f: fn(&MatchDetailPlayer) -> Option<i32>| -> Option<i32> {
        if !detail.full_combat_coverage || detail.players.is_empty() {
            return None;
        }
        detail
            .players
            .iter()
            .try_fold(0i32, |acc, p| f(p).map(|v| acc + v))
    };

    MatchOverviewCombatTotals {
        enemy_kills: sum_field(|p| p.combat.as_ref().and_then(|c| c.enemy_kills)),
        enemy_assists: sum_field(|p| p.combat.as_ref().and_then(|c| c.enemy_assists)),
        deaths: sum_field(|p| p.combat.as_ref().map(|c| c.deaths)),
        enemy_health_damage: sum_field(|p| p.combat.as_ref().and_then(|c| c.enemy_health_damage)),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreboardRow {
    pub steamid: String,
    pub name: String,
    pub kills: Option<i32>,
    pub assists: Option<i32>,
    pub deaths: Option<i32>,
    pub raw_damage: Option<i32>,
    pub observed_rounds: Option<usize>,
}

pub const SCOREBOARD_COLUMNS: &[TableColumnDef] = &[
    TableColumnDef { id: "name", header_text: "Player", header_tooltip: "Open the recorded player", width: 380, text_align: TextAlign::Left, allow_hiding: false },
    TableColumnDef { id: "kills", header_text: "K", header_tooltip: "Enemy eliminations", width: 120, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "assists", header_text: "A", header_tooltip: "Enemy assists", width: 120, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "deaths", header_text: "D", header_tooltip: "Deaths", width: 120, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "rawDamage", header_text: "Raw DMG", header_tooltip: "Raw enemy health damage (includes overkill)", width: 180, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "observedRounds", header_text: "Rounds", header_tooltip: "Rounds with observed player-side facts", width: 160, text_align: TextAlign::Right, allow_hiding: true },
];

pub fn build_scoreboard_rows(detail: &MatchDetail) -> Vec<ScoreboardRow> {
    detail
        .players
        .iter()
        .map(|p| ScoreboardRow {
            steamid: p.steamid.clone(),
            name: p.name.clone(),
            kills: if detail.full_combat_coverage {
                p.combat.as_ref().and_then(|c| c.enemy_kills)
            } else {
                None
            },
            assists: if detail.full_combat_coverage {
                p.combat.as_ref().and_then(|c| c.enemy_assists)
            } else {
                None
            },
            deaths: if detail.full_combat_coverage {
                p.combat.as_ref().map(|c| c.deaths)
            } else {
                None
            },
            raw_damage: if detail.full_combat_coverage {
                p.combat.as_ref().and_then(|c| c.enemy_health_damage)
            } else {
                None
            },
            observed_rounds: if detail.full_combat_coverage {
                p.combat.as_ref().map(|c| c.rounds.len())
            } else {
                None
            },
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundTimelineTile {
    pub round_number: i32,
    pub winner: Option<String>,
    pub dot_color_token: &'static str,
    pub aria_label: String,
}

pub fn build_rounds_timeline(rounds: &[RecordedRound]) -> Vec<RoundTimelineTile> {
    rounds
        .iter()
        .map(|r| {
            let winner = known_side(r.winner.as_deref()).map(ToString::to_string);
            let dot_color_token = match winner.as_deref() {
                Some("CT") => "var(--color-ct)",
                Some("T") => "var(--color-terro)",
                _ => "var(--gray-500)",
            };
            let aria_label = match winner.as_deref() {
                Some(w) => format!("Round {}, {w} win", r.round_number),
                None => format!("Round {}, winner not recorded", r.round_number),
            };
            RoundTimelineTile {
                round_number: r.round_number,
                winner,
                dot_color_token,
                aria_label,
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Match Rounds & Partial Rounds (`match-rounds.tsx`, `csdm-partial-rounds.tsx`)
// ---------------------------------------------------------------------------

pub fn known_side(side: Option<&str>) -> Option<&'static str> {
    match side {
        Some("CT") => Some("CT"),
        Some("T") => Some("T"),
        _ => None,
    }
}

pub fn round_end_reason_label(reason: Option<&str>) -> String {
    match reason {
        None => "—".to_string(),
        Some("t_killed") => "All T eliminated".to_string(),
        Some("ct_killed") => "All CT eliminated".to_string(),
        Some("bomb_defused") => "Bomb defused".to_string(),
        Some("bomb_exploded") => "Bomb exploded".to_string(),
        Some("time_ran_out") => "Time expired".to_string(),
        Some("ct_surrender") => "CT surrendered".to_string(),
        Some("t_surrender") => "T surrendered".to_string(),
        Some(other) => other.to_string(),
    }
}

pub fn round_player_label(detail: &MatchDetail, steamid: Option<&str>) -> String {
    let Some(sid) = steamid else {
        return "Unknown player".to_string();
    };
    detail
        .players
        .iter()
        .find(|p| p.steamid == sid)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| sid.to_string())
}

pub fn format_observed_round_sides(round: &RecordedRound) -> String {
    match &round.combat {
        None => "Unavailable".to_string(),
        Some(c) if c.unassigned_players > 0 => format!(
            "{} / {} ({} unassigned)",
            c.ct_players, c.t_players, c.unassigned_players
        ),
        Some(c) => format!("{} / {}", c.ct_players, c.t_players),
    }
}

pub fn prev_next_round_numbers(rounds: &[RecordedRound], round_number: i32) -> (Option<i32>, Option<i32>) {
    let Some(idx) = rounds.iter().position(|r| r.round_number == round_number) else {
        return (None, None);
    };
    let prev = if idx > 0 {
        Some(rounds[idx - 1].round_number)
    } else {
        None
    };
    let next = if idx + 1 < rounds.len() {
        Some(rounds[idx + 1].round_number)
    } else {
        None
    };
    (prev, next)
}

// ---------------------------------------------------------------------------
// Match Chat (`match-chat.tsx`)
// ---------------------------------------------------------------------------

pub fn chat_side_label(side: i32) -> &'static str {
    match side {
        3 => "CT",
        2 => "T",
        _ => "Spec",
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessageRow {
    pub id: String,
    pub round_label: String,
    pub tick: i64,
    pub sender: String,
    pub side_label: &'static str,
    pub alive_label: &'static str,
    pub message: String,
}

pub fn build_chat_rows(messages: &[CsdmChatMessage]) -> Vec<ChatMessageRow> {
    messages
        .iter()
        .map(|m| ChatMessageRow {
            id: m.id.clone(),
            round_label: format!("R{}", m.round_number),
            tick: m.tick,
            sender: if m.sender_name.is_empty() {
                m.sender_steam_id.clone()
            } else {
                m.sender_name.clone()
            },
            side_label: chat_side_label(m.sender_side),
            alive_label: if m.sender_is_alive { "Alive" } else { "Dead" },
            message: m.message.clone(),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Match Players (`match-players.tsx`)
// ---------------------------------------------------------------------------

pub const MATCH_PLAYERS_COLUMNS: &[TableColumnDef] = &[
    TableColumnDef { id: "name", header_text: "Player", header_tooltip: "Recorded player", width: 280, text_align: TextAlign::Left, allow_hiding: false },
    TableColumnDef { id: "team", header_text: "Team", header_tooltip: "Observed team assignment", width: 150, text_align: TextAlign::Left, allow_hiding: true },
    TableColumnDef { id: "steamid", header_text: "Steam ID", header_tooltip: "Recorded Steam ID", width: 230, text_align: TextAlign::Left, allow_hiding: true },
    TableColumnDef { id: "kills", header_text: "K", header_tooltip: "Observed enemy kills", width: 110, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "assists", header_text: "A", header_tooltip: "Observed enemy assists", width: 110, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "deaths", header_text: "D", header_tooltip: "In-match deaths", width: 110, text_align: TextAlign::Right, allow_hiding: true },
    TableColumnDef { id: "damage", header_text: "DMG", header_tooltip: "Effective enemy health damage", width: 140, text_align: TextAlign::Right, allow_hiding: true },
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerRow {
    pub steamid: String,
    pub name: String,
    pub team: String,
    pub kills: Option<i32>,
    pub assists: Option<i32>,
    pub deaths: Option<i32>,
    pub damage: Option<i32>,
}

pub fn build_match_player_rows(
    players: &[MatchDetailPlayer],
    team_a_name: &str,
    team_b_name: &str,
    sort_dir: SortDirection,
) -> Vec<MatchPlayerRow> {
    let mut rows: Vec<MatchPlayerRow> = players
        .iter()
        .map(|p| {
            let team = match p.combat.as_ref().and_then(|c| c.stable_team.as_deref()) {
                Some("A") => team_a_name.to_string(),
                Some("B") => team_b_name.to_string(),
                _ => "—".to_string(),
            };
            MatchPlayerRow {
                steamid: p.steamid.clone(),
                name: p.name.clone(),
                team,
                kills: p.combat.as_ref().and_then(|c| c.enemy_kills),
                assists: p.combat.as_ref().and_then(|c| c.enemy_assists),
                deaths: p.combat.as_ref().map(|c| c.deaths),
                damage: p
                    .combat
                    .as_ref()
                    .and_then(|c| c.effective_enemy_health_damage),
            }
        })
        .collect();

    rows.sort_by(|a, b| {
        let ord = a.kills.unwrap_or(-1).cmp(&b.kills.unwrap_or(-1));
        let directed = match sort_dir {
            SortDirection::Asc => ord,
            SortDirection::Desc => ord.reverse(),
        };
        directed.then_with(|| a.name.cmp(&b.name))
    });
    rows
}

// ---------------------------------------------------------------------------
// Unsupported Map & Redirect Views (`unsupported-map.tsx`, `unsupported-match-view.tsx`)
// ---------------------------------------------------------------------------

pub const SUPPORTED_RADAR_MAP_NAMES: &[&str] = &[
    "de_ancient",
    "de_anubis",
    "de_cache",
    "de_cbble",
    "de_dust2",
    "de_inferno",
    "de_mirage",
    "de_nuke",
    "de_overpass",
    "de_train",
    "de_vertigo",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnsupportedMapNotice {
    pub heading: &'static str,
    pub supported_maps: &'static [&'static str],
}

impl Default for UnsupportedMapNotice {
    fn default() -> Self {
        Self {
            heading: "Map radar calibration unavailable",
            supported_maps: SUPPORTED_RADAR_MAP_NAMES,
        }
    }
}

pub const UNSUPPORTED_MATCH_REDIRECT_VIEWS: &[&str] = &[
    "MatchHeatmap",
    "MatchDuels",
    "OpeningDuelsStats",
    "OpeningDuelsMapLoader",
    "PlayersDuelsMatrix",
    "Weapons",
    "Viewer2DLoader",
    "VideoLoader",
    "ChatMessages",
    "Economy",
    "GrenadesFinderLoader",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchCaptureRedirectModel {
    pub heading: &'static str,
    pub grenade_finder_path: String,
    pub capture_queue_path: &'static str,
    pub match_overview_path: String,
}

impl MatchCaptureRedirectModel {
    pub fn for_checksum(checksum: &str) -> Self {
        Self {
            heading: "Use Capture Queue & Grenade Finder",
            grenade_finder_path: format!("/matches/{checksum}/grenades/finder"),
            capture_queue_path: "/videos",
            match_overview_path: format!("/matches/{checksum}"),
        }
    }
}
