// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/watch/get-match-playback.ts

use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder};
use super::types::{TeamNumber, WatchType};

/// Two actions of a player further apart than this are played as separate sequences.
pub const MAX_SECONDS_BETWEEN_PLAYBACK_ACTIONS: u32 = 15;

/// Playback action entry (`Action` in `get-match-playback.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub tick: i32,
    pub round_number: i32,
    pub player_slot: Option<i32>,
    pub player_steam_id: Option<String>,
    pub opponent_slot: Option<i32>,
    pub opponent_steam_id: Option<String>,
}

/// Playback action enriched with focused player side (`PlaybackAction`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackAction {
    pub tick: i32,
    pub round_number: i32,
    pub player_slot: Option<i32>,
    pub player_steam_id: Option<String>,
    pub opponent_slot: Option<i32>,
    pub opponent_steam_id: Option<String>,
    pub player_side: TeamNumber,
}

impl From<PlaybackAction> for Action {
    fn from(pa: PlaybackAction) -> Self {
        Self {
            tick: pa.tick,
            round_number: pa.round_number,
            player_slot: pa.player_slot,
            player_steam_id: pa.player_steam_id,
            opponent_slot: pa.opponent_slot,
            opponent_steam_id: pa.opponent_steam_id,
        }
    }
}

/// Playback match summary (`PlaybackMatch` in `get-match-playback.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackMatch {
    pub checksum: String,
    pub demo_path: String,
    pub tick_count: i32,
    pub tickrate: f64,
    pub actions: Vec<Action>,
}

/// Lightweight demo row queried by `getPlaybackMatch`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackDemoRow {
    pub checksum: String,
    pub tickrate: f64,
    pub tick_count: i32,
}

/// Options for `fetchPlaybackActions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackActionsOptions {
    pub checksum: String,
    pub watch_type: WatchType,
    pub include_damages: bool,
    pub steam_id: Option<String>,
}

/// Builds SQL SELECT fetching playback kills (`fetchKills` in `get-match-playback.ts`).
pub fn build_fetch_playback_kills_query(
    checksum: &str,
    watch_type: WatchType,
    steam_id: Option<&str>,
) -> BuiltQuery {
    let is_highlights = watch_type == WatchType::Highlights;
    let player_side = if is_highlights {
        "killer_side AS playerSide"
    } else {
        "victim_side AS playerSide"
    };
    let p1_col = if is_highlights {
        "kills.killer_steam_id"
    } else {
        "kills.victim_steam_id"
    };
    let p2_col = if is_highlights {
        "kills.victim_steam_id"
    } else {
        "kills.killer_steam_id"
    };

    let mut query = SelectQueryBuilder::new("kills")
        .select_many(&[
            "tick",
            "round_number AS roundNumber",
            "killer_steam_id AS playerSteamId",
            "victim_steam_id AS opponentSteamId",
            player_side,
            "p1.index AS playerSlot",
            "p2.index AS opponentSlot",
        ])
        .left_join(
            "players AS p1",
            format!("p1.match_checksum = kills.match_checksum AND p1.steam_id = {p1_col}"),
        )
        .left_join(
            "players AS p2",
            format!("p2.match_checksum = kills.match_checksum AND p2.steam_id = {p2_col}"),
        )
        .where_eq("kills.match_checksum", checksum)
        .order_by("tick ASC");

    match steam_id {
        None => {
            query = query
                .where_raw("killer_steam_id <> victim_steam_id")
                .where_raw("killer_side <> victim_side");
        }
        Some(sid) if is_highlights => {
            query = query
                .where_eq("killer_steam_id", sid)
                .where_ne("victim_steam_id", sid);
        }
        Some(sid) => {
            query = query
                .where_eq("victim_steam_id", sid)
                .where_ne("killer_steam_id", sid);
        }
    }

    query.build()
}

/// Builds SQL SELECT fetching heavy non-lethal damages (`fetchDamages` in `get-match-playback.ts`).
pub fn build_fetch_playback_damages_query(
    checksum: &str,
    watch_type: WatchType,
    steam_id: Option<&str>,
) -> BuiltQuery {
    let is_highlights = watch_type == WatchType::Highlights;
    let player_side = if is_highlights {
        "attacker_side AS playerSide"
    } else {
        "victim_side AS playerSide"
    };
    let p1_col = if is_highlights {
        "damages.attacker_steam_id"
    } else {
        "damages.victim_steam_id"
    };
    let p2_col = if is_highlights {
        "damages.victim_steam_id"
    } else {
        "damages.attacker_steam_id"
    };

    let mut query = SelectQueryBuilder::new("damages")
        .select_many(&[
            "tick",
            "round_number AS roundNumber",
            "attacker_steam_id AS playerSteamId",
            "victim_steam_id AS opponentSteamId",
            player_side,
            "p1.index AS playerSlot",
            "p2.index AS opponentSlot",
        ])
        .left_join(
            "players AS p1",
            format!("p1.match_checksum = damages.match_checksum AND p1.steam_id = {p1_col}"),
        )
        .left_join(
            "players AS p2",
            format!("p2.match_checksum = damages.match_checksum AND p2.steam_id = {p2_col}"),
        )
        .where_eq("damages.match_checksum", checksum)
        .where_gte("health_damage", 40)
        .where_gt("victim_new_health", 0)
        .order_by("tick ASC");

    match steam_id {
        None => {
            query = query
                .where_raw("attacker_steam_id <> victim_steam_id")
                .where_raw("attacker_side <> victim_side");
        }
        Some(sid) if is_highlights => {
            query = query
                .where_eq("attacker_steam_id", sid)
                .where_ne("victim_steam_id", sid);
        }
        Some(sid) => {
            query = query
                .where_eq("victim_steam_id", sid)
                .where_ne("attacker_steam_id", sid);
        }
    }

    query.build()
}

/// Builds SQL SELECT fetching demo header fields for `getPlaybackMatch`.
pub fn build_fetch_playback_demo_query(checksum: &str) -> BuiltQuery {
    SelectQueryBuilder::new("demos")
        .select_many(&["checksum", "tickrate", "tick_count AS tickCount"])
        .where_eq("checksum", checksum)
        .build()
}

/// Merges kill and optional damage playback actions sorted ascending by tick.
pub fn merge_playback_actions(
    mut kills: Vec<PlaybackAction>,
    damages: Option<Vec<PlaybackAction>>,
) -> Vec<PlaybackAction> {
    if let Some(mut dmgs) = damages {
        kills.append(&mut dmgs);
        kills.sort_by_key(|a| a.tick);
    }
    kills
}

/// Assembles `PlaybackMatch` from demo metadata and playback actions.
pub fn assemble_playback_match(
    demo: Option<PlaybackDemoRow>,
    demo_path: &str,
    actions: Vec<PlaybackAction>,
) -> Option<PlaybackMatch> {
    let demo = demo?;
    Some(PlaybackMatch {
        checksum: demo.checksum,
        demo_path: demo_path.to_owned(),
        tick_count: demo.tick_count,
        tickrate: demo.tickrate,
        actions: actions.into_iter().map(Action::from).collect(),
    })
}
