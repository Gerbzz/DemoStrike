// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/analyze-sprays.test.ts

use super::recoil_model::{FireMode, RecoilPoint, TrackerShot};
use super::spray_weapons::{create_spray_recoil_tracker, get_spray_weapon};
use super::super::counter_strike::{Game, WeaponName};
use super::super::math::get_angle_delta;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Degrees from where the first bullet of the spray was aimed, as seen on screen.
/// `x` positive is right, `y` positive is up.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SprayPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SprayBullet {
    pub tick: i64,
    /// Where the bullet would have gone if the player didn't move the mouse since the first bullet.
    pub recoil: SprayPoint,
    /// The mouse movement since the first bullet.
    pub compensation: SprayPoint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayAnalysisShot {
    pub tick: i64,
    pub round_number: u32,
    pub weapon_name: WeaponName,
    pub weapon_id: String,
    pub player_name: String,
    pub player_steam_id: String,
    pub player_yaw: f64,
    pub player_pitch: f64,
    /// As the demo recorded it, after the shot in CS2 (1 for the first bullet of a spray), before it in CS:GO (0).
    pub recoil_index: f64,
    /// 1 when the silencer is on, the weapon fires in bursts or the player is scoped, 0 otherwise, -1 when unknown.
    pub fire_mode: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayAnalysisKill {
    pub killer_steam_id: String,
    pub tick: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprayAnalysisMatch {
    pub game: Game,
    pub tickrate: f64,
    pub shots: Vec<SprayAnalysisShot>,
    pub kills: Vec<SprayAnalysisKill>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spray {
    pub game: Game,
    pub tickrate: f64,
    pub player_steam_id: String,
    pub player_name: String,
    pub weapon_name: WeaponName,
    pub round_number: u32,
    /// The weapon had no recoil left when the spray started, so its bullets follow the recoil pattern from the first entry.
    pub starts_from_rest: bool,
    pub bullets: Vec<SprayBullet>,
}

/// A spray is at least this many bullets fired without releasing the trigger.
const MIN_BULLET_COUNT: usize = 3;
const RECOIL_INDEX_TOLERANCE: f64 = 0.01;
/// The recoil of a weapon is long gone after this many seconds without firing.
const RECOIL_REST_SECONDS: f64 = 2.0;
/// A CS:GO demo has at least this many frames per second.
const CSGO_MIN_FRAMERATE: f64 = 16.0;

struct FiredShot<'a> {
    shot: &'a SprayAnalysisShot,
    recoil_index: f64,
    point: RecoilPoint,
}

fn get_recoil_index_before_shot(game: Game, shot: &SprayAnalysisShot) -> f64 {
    if game == Game::CSGO {
        shot.recoil_index
    } else {
        shot.recoil_index - 1.0
    }
}

fn get_fire_mode(shot: &SprayAnalysisShot) -> Option<FireMode> {
    FireMode::from_i32(shot.fire_mode)
}

fn get_max_tick_delay(game: Game, tickrate: f64) -> i64 {
    if game == Game::CSGO {
        (tickrate / CSGO_MIN_FRAMERATE).ceil() as i64
    } else {
        1
    }
}

fn build_spray(game: Game, tickrate: f64, shots: &[FiredShot<'_>]) -> Spray {
    let first = &shots[0];
    let bullets = shots
        .iter()
        .map(|fired| SprayBullet {
            tick: fired.shot.tick,
            recoil: SprayPoint {
                x: -(fired.point.x - first.point.x),
                y: fired.point.y - first.point.y,
            },
            compensation: SprayPoint {
                x: -get_angle_delta(first.shot.player_yaw, fired.shot.player_yaw),
                y: -get_angle_delta(first.shot.player_pitch, fired.shot.player_pitch),
            },
        })
        .collect();

    Spray {
        game,
        tickrate,
        player_steam_id: first.shot.player_steam_id.clone(),
        player_name: first.shot.player_name.clone(),
        weapon_name: first.shot.weapon_name,
        round_number: first.shot.round_number,
        starts_from_rest: first.recoil_index < 1.0,
        bullets,
    }
}

fn group_shots_by_player_weapon<'a>(
    game: Game,
    shots: &'a [SprayAnalysisShot],
) -> Vec<Vec<&'a SprayAnalysisShot>> {
    let mut group_indices: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<Vec<&'a SprayAnalysisShot>> = Vec::new();

    for shot in shots {
        if get_recoil_index_before_shot(game, shot) < 0.0 {
            continue;
        }
        if get_fire_mode(shot).is_none() {
            continue;
        }
        if get_spray_weapon(game, shot.weapon_name).is_none() {
            continue;
        }

        let key = format!("{}-{}", shot.player_steam_id, shot.weapon_id);
        if let Some(&idx) = group_indices.get(&key) {
            groups[idx].push(shot);
        } else {
            let idx = groups.len();
            group_indices.insert(key, idx);
            groups.push(vec![shot]);
        }
    }

    for group in &mut groups {
        group.sort_by_key(|shot| shot.tick);
    }

    groups
}

fn get_kill_ticks_by_steam_id(kills: &[SprayAnalysisKill]) -> HashMap<&str, Vec<i64>> {
    let mut map: HashMap<&str, Vec<i64>> = HashMap::new();
    for kill in kills {
        map.entry(kill.killer_steam_id.as_str())
            .or_default()
            .push(kill.tick);
    }
    map
}

/// Finds the sprays of full-auto weapons with a fixed pattern in a match and rebuilds their recoil.
/// A spray stops at a kill since the player is likely moving to another target after it.
pub fn analyze_sprays(match_data: &SprayAnalysisMatch) -> Vec<Spray> {
    let game = match_data.game;
    let tickrate = match_data.tickrate;
    let kill_ticks_by_steam_id = get_kill_ticks_by_steam_id(&match_data.kills);
    let mut sprays: Vec<Spray> = Vec::new();

    for group in group_shots_by_player_weapon(game, &match_data.shots) {
        let first = group[0];
        let Some(weapon) = get_spray_weapon(game, first.weapon_name) else {
            continue;
        };

        let kill_ticks = kill_ticks_by_steam_id
            .get(first.player_steam_id.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let max_tick_gap =
            (weapon.cycle_time * tickrate).ceil() as i64 + get_max_tick_delay(game, tickrate);

        let Some(mut recoil_tracker) = create_spray_recoil_tracker(&weapon, tickrate) else {
            continue;
        };
        let mut previous_shot: Option<&SprayAnalysisShot> = None;
        let mut previous_time = f64::NEG_INFINITY;
        let mut spray_shots: Vec<FiredShot<'_>> = Vec::new();
        let mut is_spray_stopped = false;
        let mut is_recoil_unknown = false;

        let end_spray = |spray_shots: &mut Vec<FiredShot<'_>>, sprays: &mut Vec<Spray>| {
            if spray_shots.len() >= MIN_BULLET_COUNT {
                sprays.push(build_spray(game, tickrate, spray_shots));
            }
            spray_shots.clear();
        };

        for shot in group {
            let mut is_follow_up = false;
            let mut is_after_kill = false;
            if let Some(prev) = previous_shot {
                let previous_tick = prev.tick;
                is_follow_up = shot.tick - previous_tick <= max_tick_gap
                    && (shot.recoil_index - prev.recoil_index - 1.0).abs() < RECOIL_INDEX_TOLERANCE;
                is_after_kill = kill_ticks
                    .iter()
                    .any(|&tick| tick >= previous_tick && tick < shot.tick);
            }

            let time = if is_follow_up {
                previous_time + weapon.cycle_time
            } else {
                ((shot.tick as f64) / tickrate).max(previous_time + weapon.cycle_time)
            };

            if previous_shot.is_some() && time - previous_time > RECOIL_REST_SECONDS {
                if let Some(fresh_tracker) = create_spray_recoil_tracker(&weapon, tickrate) {
                    recoil_tracker = fresh_tracker;
                }
                is_recoil_unknown = false;
            }

            let recoil_index = get_recoil_index_before_shot(game, shot);
            let point = recoil_tracker.fire(TrackerShot {
                time,
                recoil_index,
                mode: get_fire_mode(shot),
            });

            if !is_follow_up {
                end_spray(&mut spray_shots, &mut sprays);
                is_spray_stopped = false;
            } else if is_after_kill {
                end_spray(&mut spray_shots, &mut sprays);
                is_spray_stopped = true;
            }

            match point {
                None => {
                    end_spray(&mut spray_shots, &mut sprays);
                    is_recoil_unknown = true;
                }
                Some(pt) if !is_spray_stopped && !is_recoil_unknown => {
                    spray_shots.push(FiredShot {
                        shot,
                        recoil_index,
                        point: pt,
                    });
                }
                Some(_) => {}
            }

            previous_shot = Some(shot);
            previous_time = time;
        }

        end_spray(&mut spray_shots, &mut sprays);
    }

    sprays.sort_by_key(|spray| spray.bullets[0].tick);
    sprays
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpraysSummary {
    pub spray_count: usize,
    pub average_bullet_count: f64,
    /// How much of the vertical recoil the mouse movement compensated; 1 is perfect.
    pub pull_down_ratio: f64,
    /// How much of the vertical recoil the player cancelled, from 0 to 1.
    pub vertical_control: f64,
}

/// Only the vertical recoil is used, the horizontal mouse movement of a spray is mostly the player following the target.
pub fn summarize_sprays(sprays: &[Spray]) -> SpraysSummary {
    let mut bullet_count: usize = 0;
    let mut recoil_square_sum = 0.0;
    let mut compensation_sum = 0.0;
    let mut recoil_sum = 0.0;
    let mut impact_sum = 0.0;

    for spray in sprays {
        bullet_count += spray.bullets.len();
        for bullet in &spray.bullets {
            recoil_square_sum += bullet.recoil.y * bullet.recoil.y;
            compensation_sum -= bullet.compensation.y * bullet.recoil.y;
            recoil_sum += bullet.recoil.y.abs();
            impact_sum += (bullet.recoil.y + bullet.compensation.y).abs();
        }
    }

    SpraysSummary {
        spray_count: sprays.len(),
        average_bullet_count: if sprays.is_empty() {
            0.0
        } else {
            bullet_count as f64 / sprays.len() as f64
        },
        pull_down_ratio: if recoil_square_sum > 0.0 {
            compensation_sum / recoil_square_sum
        } else {
            0.0
        },
        vertical_control: if recoil_sum > 0.0 {
            (1.0 - impact_sum / recoil_sum).max(0.0)
        } else {
            0.0
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CS2_AK47_PATTERN: [(f64, f64); 10] = [
        (0.0, 0.0),
        (-0.10852, 0.20998),
        (0.00145, 1.300936),
        (-0.146076, 2.91112),
        (-0.196873, 4.67456),
        (0.463034, 6.309806),
        (0.898777, 7.79085),
        (1.613073, 8.891864),
        (0.795023, 9.73851),
        (-1.513491, 9.533239),
    ];

    const CSGO_AK47_PATTERN: [(f64, f64); 10] = [
        (0.0, 0.0),
        (-0.204522, 0.395741),
        (0.013559, 1.438658),
        (-0.142253, 3.058895),
        (-0.18724, 4.755507),
        (0.499512, 6.542389),
        (0.947043, 8.079049),
        (1.668815, 9.147571),
        (0.74523, 9.922194),
        (-1.589128, 9.698222),
    ];

    const AK47_CYCLE_TIME: f64 = 0.1;
    const START_TICK: i64 = 1000;
    const START_YAW: f64 = 179.0;
    const START_PITCH: f64 = 2.0;

    fn assert_close(actual: f64, expected: f64, digits: i32) {
        let tol = 0.5 * 10_f64.powi(-digits);
        assert!(
            (actual - expected).abs() < tol,
            "expected {actual} to be close to {expected} within {tol}"
        );
    }

    fn build_shots(
        bullet_count: usize,
        compensation_scale: f64,
        pattern: &[(f64, f64)],
        tickrate: f64,
        ticks_per_frame: i64,
        first_recoil_index: f64,
    ) -> Vec<SprayAnalysisShot> {
        (0..bullet_count)
            .map(|index| {
                let (px, py) = pattern[index];
                let tick = START_TICK + ((index as f64) * AK47_CYCLE_TIME * tickrate).ceil() as i64;
                let frame_tick =
                    (((tick as f64) / (ticks_per_frame as f64)).ceil() as i64) * ticks_per_frame;
                SprayAnalysisShot {
                    tick: frame_tick,
                    round_number: 3,
                    weapon_name: WeaponName::AK47,
                    weapon_id: "weapon".into(),
                    player_name: "player".into(),
                    player_steam_id: "76561198000000001".into(),
                    player_yaw: ((START_YAW - compensation_scale * px + 540.0) % 360.0) - 180.0,
                    player_pitch: START_PITCH + compensation_scale * py,
                    recoil_index: first_recoil_index + index as f64,
                    fire_mode: 0,
                }
            })
            .collect()
    }

    fn build_cs2_shots(bullet_count: usize, compensation_scale: f64) -> Vec<SprayAnalysisShot> {
        build_shots(bullet_count, compensation_scale, &CS2_AK47_PATTERN, 64.0, 1, 1.0)
    }

    fn build_csgo_shots(
        compensation_scale: f64,
        tickrate: f64,
        ticks_per_frame: i64,
        first_recoil_index: f64,
    ) -> Vec<SprayAnalysisShot> {
        build_shots(
            10,
            compensation_scale,
            &CSGO_AK47_PATTERN,
            tickrate,
            ticks_per_frame,
            first_recoil_index,
        )
    }

    fn analyze_cs2_sprays(
        shots: Vec<SprayAnalysisShot>,
        kills: Vec<SprayAnalysisKill>,
    ) -> Vec<Spray> {
        analyze_sprays(&SprayAnalysisMatch {
            game: Game::CS2,
            tickrate: 64.0,
            shots,
            kills,
        })
    }

    fn analyze_csgo_sprays(shots: Vec<SprayAnalysisShot>, tickrate: f64) -> Vec<Spray> {
        analyze_sprays(&SprayAnalysisMatch {
            game: Game::CSGO,
            tickrate,
            shots,
            kills: vec![],
        })
    }

    #[test]
    fn rebuilds_recoil_of_cs2_spray() {
        let sprays = analyze_cs2_sprays(build_cs2_shots(10, 0.0), vec![]);
        assert_eq!(sprays.len(), 1);
        let spray = &sprays[0];
        assert_eq!(spray.game, Game::CS2);
        assert_eq!(spray.tickrate, 64.0);
        assert_eq!(spray.weapon_name, WeaponName::AK47);
        assert_eq!(spray.round_number, 3);
        assert!(spray.starts_from_rest);
        assert_eq!(spray.bullets.len(), 10);
        for (index, bullet) in spray.bullets.iter().enumerate() {
            assert_close(bullet.recoil.x, -CS2_AK47_PATTERN[index].0, 5);
            assert_close(bullet.recoil.y, CS2_AK47_PATTERN[index].1, 5);
            assert_close(bullet.compensation.x, 0.0, 5);
            assert_close(bullet.compensation.y, 0.0, 5);
        }
    }

    #[test]
    fn measures_mouse_movement_since_first_bullet() {
        let sprays = analyze_cs2_sprays(build_cs2_shots(10, 1.0), vec![]);
        for bullet in &sprays[0].bullets {
            assert_close(bullet.compensation.x, -bullet.recoil.x, 4);
            assert_close(bullet.compensation.y, -bullet.recoil.y, 4);
        }
    }

    #[test]
    fn ignores_bursts_shorter_than_a_spray() {
        assert_eq!(analyze_cs2_sprays(build_cs2_shots(2, 0.0), vec![]).len(), 0);
        assert_eq!(analyze_cs2_sprays(build_cs2_shots(3, 0.0), vec![]).len(), 1);
    }

    #[test]
    fn splits_sprays_when_trigger_was_released() {
        let mut shots = build_cs2_shots(10, 0.0);
        for shot in &mut shots[5..] {
            shot.tick += 64;
            shot.recoil_index -= 4.0;
        }
        let expected_second_tick = shots[5].tick;

        let sprays = analyze_cs2_sprays(shots, vec![]);
        assert_eq!(sprays.len(), 2);
        assert_eq!(sprays[0].bullets.len(), 5);
        assert_eq!(sprays[1].bullets.len(), 5);
        assert_eq!(sprays[1].bullets[0].tick, expected_second_tick);
        assert!(sprays[0].starts_from_rest);
        assert!(!sprays[1].starts_from_rest);
    }

    #[test]
    fn rebuilds_spray_fired_after_long_pause_from_rest() {
        let first_shots = build_cs2_shots(10, 0.0);
        let second_shots: Vec<SprayAnalysisShot> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.tick += 64 * 60;
                s
            })
            .collect();
        let mut all = first_shots;
        all.extend(second_shots);

        let sprays = analyze_cs2_sprays(all, vec![]);
        assert_eq!(sprays.len(), 2);
        assert!(sprays[1].starts_from_rest);
        for (i, bullet) in sprays[1].bullets.iter().enumerate() {
            assert_close(bullet.recoil.x, sprays[0].bullets[i].recoil.x, 5);
            assert_close(bullet.recoil.y, sprays[0].bullets[i].recoil.y, 5);
        }
    }

    #[test]
    fn stops_spray_at_kill() {
        let shots = build_cs2_shots(10, 0.0);
        let kill = SprayAnalysisKill {
            killer_steam_id: shots[0].player_steam_id.clone(),
            tick: shots[5].tick,
        };
        let sprays = analyze_cs2_sprays(shots, vec![kill]);
        assert_eq!(sprays.len(), 1);
        assert_eq!(sprays[0].bullets.len(), 6);
    }

    #[test]
    fn ignores_invalid_recoil_weapon_and_fire_mode_and_handles_modes() {
        // CS2 recoilIndex == 0 ignored
        let zero_recoil: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.recoil_index = 0.0;
                s
            })
            .collect();
        assert!(analyze_cs2_sprays(zero_recoil, vec![]).is_empty());

        // Glock ignored
        let glock: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::Glock;
                s
            })
            .collect();
        assert!(analyze_cs2_sprays(glock, vec![]).is_empty());

        // Unknown fire mode ignored
        for weapon_name in [WeaponName::AK47, WeaponName::M4A1, WeaponName::AUG] {
            let cs2: Vec<_> = build_cs2_shots(10, 0.0)
                .into_iter()
                .map(|mut s| {
                    s.weapon_name = weapon_name;
                    s.fire_mode = -1;
                    s
                })
                .collect();
            let csgo: Vec<_> = build_csgo_shots(0.0, 64.0, 2, 0.0)
                .into_iter()
                .map(|mut s| {
                    s.weapon_name = weapon_name;
                    s.fire_mode = -1;
                    s
                })
                .collect();
            assert!(analyze_cs2_sprays(cs2, vec![]).is_empty());
            assert!(analyze_csgo_sprays(csgo, 64.0).is_empty());
        }

        // Scoped AUG has less recoil than unscoped AUG
        let aug_unscoped: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::AUG;
                s.fire_mode = 0;
                s
            })
            .collect();
        let aug_scoped: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::AUG;
                s.fire_mode = 1;
                s
            })
            .collect();
        let unscoped = &analyze_cs2_sprays(aug_unscoped, vec![])[0];
        let scoped = &analyze_cs2_sprays(aug_scoped, vec![])[0];
        assert!(scoped.bullets[9].recoil.y > 1.0);
        assert!(scoped.bullets[9].recoil.y < unscoped.bullets[9].recoil.y * 0.9);

        // Unsilenced M4A1-S has stronger recoil than silenced
        let m4_silenced: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::M4A1;
                s.fire_mode = 1;
                s
            })
            .collect();
        let m4_unsilenced: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::M4A1;
                s.fire_mode = 0;
                s
            })
            .collect();
        let sil = &analyze_cs2_sprays(m4_silenced, vec![])[0];
        let unsil = &analyze_cs2_sprays(m4_unsilenced, vec![])[0];
        assert!(sil.bullets[9].recoil.y > 1.0);
        assert!(unsil.bullets[9].recoil.y > sil.bullets[9].recoil.y);

        // Famas burst invalidates shots until back at rest
        let mut famas: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::Famas;
                s
            })
            .collect();
        for s in &mut famas[4..7] {
            s.fire_mode = 1;
        }
        let famas_after_rest: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::Famas;
                s.tick += 64 * 60;
                s
            })
            .collect();
        let expected_after_tick = famas_after_rest[0].tick;
        famas.extend(famas_after_rest);
        let famas_sprays = analyze_cs2_sprays(famas, vec![]);
        assert_eq!(famas_sprays.len(), 2);
        assert_eq!(famas_sprays[0].bullets.len(), 4);
        assert_eq!(famas_sprays[1].bullets.len(), 10);
        assert_eq!(famas_sprays[1].bullets[0].tick, expected_after_tick);
    }

    #[test]
    fn csgo_spray_recoil_tickrate_and_cz75_rules() {
        let sprays = analyze_csgo_sprays(build_csgo_shots(0.0, 64.0, 2, 0.0), 64.0);
        assert_eq!(sprays.len(), 1);
        assert_eq!(sprays[0].game, Game::CSGO);
        assert!(sprays[0].starts_from_rest);
        for (i, bullet) in sprays[0].bullets.iter().enumerate() {
            assert_close(bullet.recoil.x, -CSGO_AK47_PATTERN[i].0, 5);
            assert_close(bullet.recoil.y, CSGO_AK47_PATTERN[i].1, 5);
        }

        // 128 tick
        let sprays_128 = analyze_csgo_sprays(build_csgo_shots(0.0, 128.0, 2, 0.0), 128.0);
        assert_eq!(sprays_128[0].tickrate, 128.0);
        assert_close(sprays_128[0].bullets[1].recoil.x, 0.104026, 5);
        assert_close(sprays_128[0].bullets[1].recoil.y, 0.201286, 5);
        assert_close(sprays_128[0].bullets[9].recoil.x, 1.574379, 5);
        assert_close(sprays_128[0].bullets[9].recoil.y, 9.374841, 5);

        // Late frame recording doesn't split
        let late = analyze_csgo_sprays(build_csgo_shots(0.0, 128.0, 8, 0.0), 128.0);
        assert_eq!(late.len(), 1);
        assert_eq!(late[0].bullets.len(), 10);

        // Not starting from rest
        let mid = analyze_csgo_sprays(build_csgo_shots(0.0, 64.0, 2, 1.0), 64.0);
        assert!(!mid[0].starts_from_rest);

        // Pitch wrap around [0, 360)
        let wrapped_shots: Vec<_> = build_csgo_shots(1.0, 64.0, 2, 0.0)
            .into_iter()
            .map(|mut s| {
                s.player_yaw = (s.player_yaw + 360.0) % 360.0;
                s.player_pitch = (s.player_pitch + 356.0) % 360.0;
                s
            })
            .collect();
        let wrapped = analyze_csgo_sprays(wrapped_shots, 64.0);
        for b in &wrapped[0].bullets {
            assert_close(b.compensation.x, -b.recoil.x, 4);
            assert_close(b.compensation.y, -b.recoil.y, 4);
        }

        // CZ75 ignored in CS:GO, supported in CS2
        let cz_csgo: Vec<_> = build_csgo_shots(0.0, 64.0, 2, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::CZ75;
                s
            })
            .collect();
        let cz_cs2: Vec<_> = build_cs2_shots(10, 0.0)
            .into_iter()
            .map(|mut s| {
                s.weapon_name = WeaponName::CZ75;
                s
            })
            .collect();
        assert_eq!(analyze_csgo_sprays(cz_csgo, 64.0).len(), 0);
        assert_eq!(analyze_cs2_sprays(cz_cs2, vec![]).len(), 1);
    }

    #[test]
    fn summarize_sprays_metrics() {
        let perfect = summarize_sprays(&analyze_cs2_sprays(build_cs2_shots(10, 1.0), vec![]));
        assert_eq!(perfect.spray_count, 1);
        assert_eq!(perfect.average_bullet_count, 10.0);
        assert_close(perfect.pull_down_ratio, 1.0, 3);
        assert_close(perfect.vertical_control, 1.0, 3);

        let none = summarize_sprays(&analyze_cs2_sprays(build_cs2_shots(10, 0.0), vec![]));
        assert_close(none.pull_down_ratio, 0.0, 3);
        assert_close(none.vertical_control, 0.0, 3);

        let over = summarize_sprays(&analyze_cs2_sprays(build_cs2_shots(10, 1.5), vec![]));
        assert_close(over.pull_down_ratio, 1.5, 3);
        assert_close(over.vertical_control, 0.5, 3);

        let csgo_perfect =
            summarize_sprays(&analyze_csgo_sprays(build_csgo_shots(1.0, 64.0, 2, 0.0), 64.0));
        assert_close(csgo_perfect.pull_down_ratio, 1.0, 3);
        assert_close(csgo_perfect.vertical_control, 1.0, 3);

        assert_eq!(
            summarize_sprays(&[]),
            SpraysSummary {
                spray_count: 0,
                average_bullet_count: 0.0,
                pull_down_ratio: 0.0,
                vertical_control: 0.0,
            }
        );
    }
}
