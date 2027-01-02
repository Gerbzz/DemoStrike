//! 2D viewer player identifiers, timeline tick lookup, interpolation, and bomb carrier tracking.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/build-player-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/find-timeline-index-at-tick.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/find-timeline-index-at-tick.test.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/players-timelines.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/players-timelines.test.ts

use super::types::{
    find_last_index_at_or_before_tick, get_angle_delta, PlayerMovement, PlayerPosition,
    PlayerTimeline,
};

/// SteamID alone is not unique for BOTs (always `"0"`), so pair it with the player name.
pub fn build_player_id(player_steam_id: &str, player_name: &str) -> String {
    format!("{player_steam_id}-{player_name}")
}

/// Returns the index of the timeline item at `tick`, or `None` if the entity does not exist at
/// that tick (before first entry or after last entry).
pub fn find_timeline_index_at_tick<T, F>(items: &[T], tick: i32, get_tick: F) -> Option<usize>
where
    F: Fn(&T) -> i32,
{
    let last_item = items.last()?;
    if tick > get_tick(last_item) {
        return None;
    }
    find_last_index_at_or_before_tick(items, tick, get_tick)
}

pub fn find_last_position_at_or_before_tick(
    positions: &[PlayerPosition],
    tick: i32,
) -> Option<&PlayerPosition> {
    let index = find_last_index_at_or_before_tick(positions, tick, |p| p.tick)?;
    positions.get(index)
}

fn interpolate(from: f64, to: f64, ratio: f64) -> f64 {
    from + (to - from) * ratio
}

fn interpolate_angle(from: f64, to: f64, ratio: f64) -> f64 {
    from + get_angle_delta(from, to) * ratio
}

fn get_movement_at_tick(
    movements: &[PlayerMovement],
    tick: i32,
    max_interpolation_tick_count: i32,
) -> Option<PlayerMovement> {
    let index = find_last_index_at_or_before_tick(movements, tick, |m| m.tick)?;
    let previous = &movements[index];
    if previous.tick == tick {
        return Some(previous.clone());
    }

    let next = movements.get(index + 1)?;
    let tick_count = next.tick - previous.tick;
    if tick_count > max_interpolation_tick_count {
        let mut held = previous.clone();
        held.tick = tick;
        return Some(held);
    }

    let ratio = (tick - previous.tick) as f64 / tick_count as f64;
    let mut interpolated = previous.clone();
    interpolated.tick = tick;
    interpolated.x = interpolate(previous.x, next.x, ratio);
    interpolated.y = interpolate(previous.y, next.y, ratio);
    interpolated.z = interpolate(previous.z, next.z, ratio);
    interpolated.yaw = interpolate_angle(previous.yaw, next.yaw, ratio);
    interpolated.flash_duration_remaining = interpolate(
        previous.flash_duration_remaining,
        next.flash_duration_remaining,
        ratio,
    );
    Some(interpolated)
}

fn get_player_position_at_tick(
    timeline: &PlayerTimeline,
    tick: i32,
    max_interpolation_tick_count: i32,
) -> Option<PlayerPosition> {
    let movement = get_movement_at_tick(&timeline.movements, tick, max_interpolation_tick_count)?;
    let state_index = find_last_index_at_or_before_tick(&timeline.states, tick, |s| s.tick)?;
    let state = &timeline.states[state_index];
    Some(PlayerPosition::merge(state, &movement))
}

pub fn get_players_positions_at_tick(
    timelines: &[PlayerTimeline],
    tick: i32,
    max_interpolation_tick_count: i32,
) -> Vec<PlayerPosition> {
    let mut positions = Vec::new();
    for timeline in timelines {
        if let Some(position) =
            get_player_position_at_tick(timeline, tick, max_interpolation_tick_count)
        {
            positions.push(position);
        }
    }
    positions
}

/// Returns the positions of players carrying the bomb, sorted by tick.
pub fn find_bomb_carrier_positions(timelines: &[PlayerTimeline]) -> Vec<PlayerPosition> {
    let mut positions = Vec::new();
    for timeline in timelines {
        let mut state_index: Option<usize> = None;
        for movement in &timeline.movements {
            loop {
                let next_idx = state_index.map_or(0, |i| i + 1);
                if next_idx < timeline.states.len() && timeline.states[next_idx].tick <= movement.tick
                {
                    state_index = Some(next_idx);
                } else {
                    break;
                }
            }
            if let Some(idx) = state_index {
                let state = &timeline.states[idx];
                if state.has_bomb {
                    positions.push(PlayerPosition::merge(state, movement));
                }
            }
        }
    }

    positions.sort_by_key(|p| p.tick);
    positions
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{PlayerState, TeamNumber, TimelinePosition};
    use std::collections::BTreeSet;

    fn build_positions(ticks: &[i32]) -> Vec<TimelinePosition> {
        ticks
            .iter()
            .map(|&tick| TimelinePosition {
                tick,
                x: tick as f64,
                y: 0.0,
                z: 0.0,
            })
            .collect()
    }

    fn base_movement(tick: i32) -> PlayerMovement {
        PlayerMovement {
            tick,
            player_steam_id: "1".to_string(),
            player_name: "Player 1".to_string(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            flash_duration_remaining: 0.0,
            is_ducking: false,
            is_airborne: false,
        }
    }

    fn base_state(tick: i32) -> PlayerState {
        PlayerState {
            tick,
            player_steam_id: "1".to_string(),
            player_name: "Player 1".to_string(),
            is_alive: true,
            side: TeamNumber::T,
            money: 800,
            health: 100,
            armor: 0,
            has_helmet: false,
            has_bomb: false,
            has_defuse_kit: false,
            is_scoping: false,
            is_defusing: false,
            is_planting: false,
            is_grabbing_hostage: false,
            active_weapon_name: "Glock-18".to_string(),
            equipments: String::new(),
            grenades: String::new(),
            pistols: String::new(),
            smgs: String::new(),
            rifles: String::new(),
            heavy: String::new(),
        }
    }

    fn build_timelines(movements: Vec<PlayerMovement>, states: Vec<PlayerState>) -> Vec<PlayerTimeline> {
        let mut seen = BTreeSet::new();
        let mut ids = Vec::new();
        for m in &movements {
            if seen.insert(m.player_steam_id.clone()) {
                ids.push(m.player_steam_id.clone());
            }
        }
        ids.into_iter()
            .map(|id| PlayerTimeline {
                movements: movements
                    .iter()
                    .filter(|m| m.player_steam_id == id)
                    .cloned()
                    .collect(),
                states: states
                    .iter()
                    .filter(|s| s.player_steam_id == id)
                    .cloned()
                    .collect(),
            })
            .collect()
    }

    // Mirrors find-timeline-index-at-tick.test.ts
    #[test]
    fn find_timeline_index_at_tick_matches_upstream() {
        let positions = build_positions(&[100, 101, 160]);
        assert_eq!(find_timeline_index_at_tick(&positions, 100, |p| p.tick), Some(0));
        assert_eq!(find_timeline_index_at_tick(&positions, 101, |p| p.tick), Some(1));
        assert_eq!(find_timeline_index_at_tick(&positions, 160, |p| p.tick), Some(2));
        assert_eq!(find_timeline_index_at_tick(&positions, 130, |p| p.tick), Some(1));
        assert_eq!(find_timeline_index_at_tick(&positions, 99, |p| p.tick), None);
        assert_eq!(find_timeline_index_at_tick(&positions, 161, |p| p.tick), None);
        let empty: Vec<TimelinePosition> = Vec::new();
        assert_eq!(find_timeline_index_at_tick(&empty, 100, |p| p.tick), None);
    }

    // Mirrors players-timelines.test.ts
    #[test]
    fn players_timelines_merge_interpolate_and_yaw() {
        let max_interp = 64;
        let mut m4 = base_movement(4);
        m4.x = 100.0;
        let tl = build_timelines(vec![base_movement(0), m4, base_movement(8)], vec![base_state(0)]);
        let pos = &get_players_positions_at_tick(&tl, 4, max_interp)[0];
        assert_eq!(pos.tick, 4);
        assert_eq!(pos.x, 100.0);
        assert_eq!(pos.player_name, "Player 1");

        let mut a = base_movement(0);
        a.y = 100.0;
        a.z = 10.0;
        a.flash_duration_remaining = 2.0;
        let mut b = base_movement(4);
        b.x = 40.0;
        b.y = 60.0;
        b.z = 30.0;
        b.flash_duration_remaining = 1.0;
        let tl_interp = build_timelines(vec![a, b], vec![base_state(0)]);
        let p = &get_players_positions_at_tick(&tl_interp, 1, max_interp)[0];
        assert_eq!(p.tick, 1);
        assert_eq!(p.x, 10.0);
        assert_eq!(p.y, 90.0);
        assert_eq!(p.z, 15.0);
        assert_eq!(p.flash_duration_remaining, 1.75);

        let mut s3 = base_state(3);
        s3.health = 50;
        let tl_state = build_timelines(vec![base_movement(0), base_movement(8)], vec![base_state(0), s3]);
        assert_eq!(get_players_positions_at_tick(&tl_state, 2, max_interp)[0].health, 100);
        assert_eq!(get_players_positions_at_tick(&tl_state, 3, max_interp)[0].health, 50);
        assert_eq!(get_players_positions_at_tick(&tl_state, 5, max_interp)[0].health, 50);

        let mut y0 = base_movement(0);
        y0.yaw = 170.0;
        let mut y4 = base_movement(4);
        y4.yaw = -170.0;
        let tl_yaw = build_timelines(vec![y0, y4], vec![base_state(0)]);
        assert_eq!(get_players_positions_at_tick(&tl_yaw, 2, max_interp)[0].yaw, 180.0);

        let mut far = base_movement(100);
        far.x = 100.0;
        let tl_far = build_timelines(vec![base_movement(0), far], vec![base_state(0)]);
        let p_far = &get_players_positions_at_tick(&tl_far, 50, max_interp)[0];
        assert_eq!(p_far.x, 0.0);
        assert_eq!(p_far.tick, 50);

        let mut p1_m1 = base_movement(10);
        p1_m1.player_steam_id = "1".to_string();
        let mut p1_m2 = base_movement(20);
        p1_m2.player_steam_id = "1".to_string();
        let mut p2_m1 = base_movement(0);
        p2_m1.player_steam_id = "2".to_string();
        let mut p2_m2 = base_movement(30);
        p2_m2.player_steam_id = "2".to_string();
        let mut p1_s = base_state(10);
        p1_s.player_steam_id = "1".to_string();
        let mut p2_s = base_state(5);
        p2_s.player_steam_id = "2".to_string();
        let tl_range = build_timelines(vec![p1_m1, p1_m2, p2_m1, p2_m2], vec![p1_s, p2_s]);
        let ids = |tick: i32| -> Vec<String> {
            get_players_positions_at_tick(&tl_range, tick, max_interp)
                .into_iter()
                .map(|p| p.player_steam_id)
                .collect()
        };
        assert_eq!(ids(2), Vec::<String>::new());
        assert_eq!(ids(5), vec!["2"]);
        assert_eq!(ids(15), vec!["1", "2"]);
        assert_eq!(ids(25), vec!["2"]);
    }

    #[test]
    fn bomb_carrier_and_last_position() {
        let m = |tick: i32, x: f64, id: &str| {
            let mut mv = base_movement(tick);
            mv.x = x;
            mv.player_steam_id = id.to_string();
            mv
        };
        let s = |tick: i32, id: &str, has_bomb: bool, is_alive: bool| {
            let mut st = base_state(tick);
            st.player_steam_id = id.to_string();
            st.has_bomb = has_bomb;
            st.is_alive = is_alive;
            st
        };
        let mut movements = vec![
            m(0, 0.0, "1"),
            m(10, 100.0, "1"),
            m(11, 110.0, "1"),
            m(0, 0.0, "2"),
            m(14, 140.0, "2"),
            m(15, 150.0, "2"),
            m(19, 190.0, "2"),
            m(20, 200.0, "2"),
        ];
        movements.sort_by_key(|mv| mv.tick);
        let states = vec![
            s(0, "1", true, true),
            s(0, "2", false, true),
            s(11, "1", false, true),
            s(15, "2", true, true),
            s(20, "2", false, false),
        ];
        let positions = find_bomb_carrier_positions(&build_timelines(movements, states));
        let summary: Vec<(&str, i32, f64)> = positions
            .iter()
            .map(|p| (p.player_steam_id.as_str(), p.tick, p.x))
            .collect();
        assert_eq!(
            summary,
            vec![("1", 0, 0.0), ("1", 10, 100.0), ("2", 15, 150.0), ("2", 19, 190.0)]
        );

        let single_tl = build_timelines(vec![m(0, 0.0, "1"), m(10, 100.0, "1")], vec![s(0, "1", true, true)]);
        let end_carrier = find_bomb_carrier_positions(&single_tl);
        assert_eq!(find_last_position_at_or_before_tick(&end_carrier, 50).map(|p| p.x), Some(100.0));

        let lookup_tl = build_timelines(vec![m(0, 0.0, "1"), m(30, 0.0, "1")], vec![s(0, "1", false, true)]);
        let sampled: Vec<PlayerPosition> = [10, 20, 30]
            .into_iter()
            .map(|tick| get_players_positions_at_tick(&lookup_tl, tick, 64)[0].clone())
            .collect();
        assert_eq!(find_last_position_at_or_before_tick(&sampled, 20).map(|p| p.tick), Some(20));
        assert_eq!(find_last_position_at_or_before_tick(&sampled, 25).map(|p| p.tick), Some(20));
        assert_eq!(find_last_position_at_or_before_tick(&sampled, 100).map(|p| p.tick), Some(30));
        assert_eq!(find_last_position_at_or_before_tick(&sampled, 9), None);
        assert_eq!(build_player_id("0", "BOT Albert"), "0-BOT Albert");
    }
}
