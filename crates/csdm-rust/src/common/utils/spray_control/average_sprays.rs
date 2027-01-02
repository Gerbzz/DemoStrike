// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/average-sprays.test.ts

use super::analyze_sprays::{Spray, SprayPoint, SpraysSummary, summarize_sprays};
use super::recoil_model::TrackerShot;
use super::spray_weapons::{create_spray_recoil_tracker, get_spray_weapon};
use super::super::counter_strike::{Game, WeaponName};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// With fewer sprays, the average says more about these sprays than about the player.
const MIN_SPRAY_COUNT: usize = 3;

/// Sprays below this many degrees of vertical recoil are ignored.
const MIN_SPRAY_RECOIL: f64 = 2.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponAverageSpray {
    pub game: Game,
    pub weapon_name: WeaponName,
    pub weapon: Vec<SprayPoint>,
    pub player: Vec<SprayPoint>,
    pub spray_count: usize,
    pub average_bullet_count: f64,
    pub pull_down_ratio: f64,
    pub vertical_control: f64,
}

fn get_weapon_compensation(
    game: Game,
    weapon_name: WeaponName,
    tickrate: f64,
    bullet_count: usize,
) -> Vec<SprayPoint> {
    let Some(weapon) = get_spray_weapon(game, weapon_name) else {
        return Vec::new();
    };
    let Some(mut recoil_tracker) = create_spray_recoil_tracker(&weapon, tickrate) else {
        return Vec::new();
    };

    let mut points = Vec::with_capacity(bullet_count);
    for index in 0..bullet_count {
        let Some(point) = recoil_tracker.fire(TrackerShot {
            time: (index as f64) * weapon.cycle_time,
            recoil_index: index as f64,
            mode: None,
        }) else {
            return Vec::new();
        };

        // The recoil is positive to the left while the mouse movement is positive to the right,
        // so cancelling it only changes the sign of y.
        let y = -point.y;
        points.push(SprayPoint {
            x: point.x,
            y: if y == 0.0 { 0.0 } else { y },
        });
    }

    points
}

/// The CS:GO recoil depends on the tickrate, so the weapon uses the one that most of the sprays were fired at.
fn get_most_common_tickrate(sprays: &[&Spray]) -> f64 {
    let mut counts: HashMap<u64, (f64, usize)> = HashMap::new();
    let mut most_common_tickrate = 0.0;
    let mut max_spray_count = 0usize;

    for spray in sprays {
        let bits = spray.tickrate.to_bits();
        let entry = counts.entry(bits).or_insert((spray.tickrate, 0));
        entry.1 += 1;
        if entry.1 > max_spray_count {
            most_common_tickrate = entry.0;
            max_spray_count = entry.1;
        }
    }

    most_common_tickrate
}

fn get_median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    }
}

fn has_enough_recoil(spray: &Spray) -> bool {
    spray
        .bullets
        .iter()
        .any(|bullet| bullet.recoil.y.abs() >= MIN_SPRAY_RECOIL)
}

/// Uses the median because a few sprays where the player flicked to another target would drag a mean away.
fn get_player_average(sprays: &[&Spray]) -> Vec<SprayPoint> {
    let mut points = Vec::new();
    let mut index = 0usize;

    loop {
        let mut xs = Vec::with_capacity(sprays.len());
        let mut ys = Vec::with_capacity(sprays.len());
        for spray in sprays {
            if let Some(bullet) = spray.bullets.get(index) {
                xs.push(bullet.compensation.x);
                ys.push(bullet.compensation.y);
            }
        }

        if xs.len() < MIN_SPRAY_COUNT {
            return points;
        }

        points.push(SprayPoint {
            x: get_median(&xs),
            y: get_median(&ys),
        });
        index += 1;
    }
}

const fn game_sort_rank(game: Game) -> usize {
    match game {
        Game::CS2 => 0,
        Game::CS2LT => 1,
        Game::CSGO => 2,
    }
}

pub fn average_sprays(sprays: &[Spray]) -> Vec<WeaponAverageSpray> {
    let mut group_indices: HashMap<(Game, WeaponName), usize> = HashMap::new();
    let mut groups: Vec<Vec<&Spray>> = Vec::new();

    for spray in sprays {
        if !spray.starts_from_rest || !has_enough_recoil(spray) {
            continue;
        }

        let key = (spray.game, spray.weapon_name);
        if let Some(&idx) = group_indices.get(&key) {
            groups[idx].push(spray);
        } else {
            let idx = groups.len();
            group_indices.insert(key, idx);
            groups.push(vec![spray]);
        }
    }

    let mut averages = Vec::new();
    for weapon_sprays in groups {
        if weapon_sprays.len() < MIN_SPRAY_COUNT {
            continue;
        }

        let game = weapon_sprays[0].game;
        let weapon_name = weapon_sprays[0].weapon_name;
        let tickrate = get_most_common_tickrate(&weapon_sprays);
        let longest_spray_bullet_count = weapon_sprays
            .iter()
            .map(|spray| spray.bullets.len())
            .max()
            .unwrap_or(0);

        let owned_for_summary: Vec<Spray> = weapon_sprays.iter().map(|s| (*s).clone()).collect();
        let SpraysSummary {
            spray_count,
            average_bullet_count,
            pull_down_ratio,
            vertical_control,
        } = summarize_sprays(&owned_for_summary);

        averages.push(WeaponAverageSpray {
            game,
            weapon_name,
            weapon: get_weapon_compensation(game, weapon_name, tickrate, longest_spray_bullet_count),
            player: get_player_average(&weapon_sprays),
            spray_count,
            average_bullet_count,
            pull_down_ratio,
            vertical_control,
        });
    }

    averages.sort_by(|a, b| {
        game_sort_rank(a.game)
            .cmp(&game_sort_rank(b.game))
            .then_with(|| b.spray_count.cmp(&a.spray_count))
    });

    averages
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::analyze_sprays::SprayBullet;

    const AK47_PATTERN: [(f64, f64); 10] = [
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

    fn assert_close(actual: f64, expected: f64, digits: i32) {
        let tol = 0.5 * 10_f64.powi(-digits);
        assert!(
            (actual - expected).abs() < tol,
            "expected {actual} to be close to {expected} within {tol}"
        );
    }

    fn build_spray(
        bullet_count: usize,
        step: f64,
        weapon_name: WeaponName,
        starts_from_rest: bool,
        game: Game,
        tickrate: f64,
    ) -> Spray {
        Spray {
            game,
            tickrate,
            player_steam_id: "1".into(),
            player_name: "player".into(),
            weapon_name,
            round_number: 1,
            starts_from_rest,
            bullets: (0..bullet_count)
                .map(|index| SprayBullet {
                    tick: index as i64,
                    recoil: SprayPoint {
                        x: 0.0,
                        y: index as f64,
                    },
                    compensation: SprayPoint {
                        x: (index as f64) * step,
                        y: -(index as f64) * step,
                    },
                })
                .collect(),
        }
    }

    fn build_sprays(
        count: usize,
        bullet_count: usize,
        step: f64,
        weapon_name: WeaponName,
        game: Game,
    ) -> Vec<Spray> {
        (0..count)
            .map(|_| build_spray(bullet_count, step, weapon_name, true, game, 64.0))
            .collect()
    }

    #[test]
    fn computes_weapon_compensation_up_to_longest_spray() {
        let averages = average_sprays(&[
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(10, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
        ]);
        let average = &averages[0];
        assert_eq!(average.weapon.len(), 10);
        for (index, point) in average.weapon.iter().enumerate() {
            assert_close(point.x, AK47_PATTERN[index].0, 5);
            assert_close(point.y, -AK47_PATTERN[index].1, 5);
        }
    }

    #[test]
    fn uses_median_mouse_movement_of_bullets_most_sprays_reached() {
        let averages = average_sprays(&[
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(6, 2.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(6, 3.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(10, 6.0, WeaponName::AK47, true, Game::CS2, 64.0),
        ]);
        let average = &averages[0];
        assert_eq!(average.spray_count, 4);
        assert_eq!(average.player.len(), 6);
        assert_eq!(average.player[4], SprayPoint { x: 10.0, y: -10.0 });
        assert_eq!(average.player[5], SprayPoint { x: 15.0, y: -15.0 });
    }

    #[test]
    fn ignores_low_recoil_and_too_few_sprays_and_non_rest_sprays() {
        let mut sprays = vec![build_spray(2, 9.0, WeaponName::AK47, true, Game::CS2, 64.0)];
        sprays.extend(build_sprays(3, 3, 1.0, WeaponName::AK47, Game::CS2));
        let averages = average_sprays(&sprays);
        assert_eq!(averages.len(), 1);
        assert_eq!(averages[0].spray_count, 3);
        assert_close(averages[0].pull_down_ratio, 1.0, 5);

        let averages = average_sprays(&[
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::AK47, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::MP9, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::M4A4, true, Game::CS2, 64.0),
            build_spray(5, 1.0, WeaponName::M4A4, true, Game::CS2, 64.0),
            build_spray(2, 1.0, WeaponName::M4A4, true, Game::CS2, 64.0),
        ]);
        let names: Vec<_> = averages.iter().map(|a| a.weapon_name).collect();
        assert_eq!(names, vec![WeaponName::AK47]);

        let mut non_rest = build_sprays(3, 5, 1.0, WeaponName::AK47, Game::CS2);
        non_rest.push(build_spray(5, 3.0, WeaponName::AK47, false, Game::CS2, 64.0));
        let averages = average_sprays(&non_rest);
        assert_eq!(averages.len(), 1);
        assert_eq!(averages[0].spray_count, 3);
        assert_eq!(averages[0].player[4], SprayPoint { x: 4.0, y: -4.0 });
    }

    #[test]
    fn sorts_by_game_then_spray_count_and_uses_most_common_tickrate() {
        let mut sprays = Vec::new();
        sprays.extend(build_sprays(5, 5, 1.0, WeaponName::AK47, Game::CSGO));
        sprays.extend(build_sprays(3, 5, 1.0, WeaponName::M4A4, Game::CS2));
        sprays.extend(build_sprays(3, 2, 1.0, WeaponName::M4A4, Game::CS2));
        sprays.extend(build_sprays(4, 5, 1.0, WeaponName::AK47, Game::CS2));

        let averages = average_sprays(&sprays);
        let order: Vec<_> = averages.iter().map(|a| (a.game, a.weapon_name)).collect();
        assert_eq!(
            order,
            vec![
                (Game::CS2, WeaponName::AK47),
                (Game::CS2, WeaponName::M4A4),
                (Game::CSGO, WeaponName::AK47),
            ]
        );

        let mut per_game = build_sprays(3, 5, 1.0, WeaponName::AK47, Game::CS2);
        per_game.extend(build_sprays(4, 5, 3.0, WeaponName::AK47, Game::CSGO));
        let averages = average_sprays(&per_game);
        assert_eq!(averages[0].player[4], SprayPoint { x: 4.0, y: -4.0 });
        assert_eq!(averages[1].player[4], SprayPoint { x: 12.0, y: -12.0 });
        assert_close(averages[0].weapon[1].y, -0.20998, 5);
        assert_close(averages[1].weapon[1].y, -0.395741, 5);

        let tickrate_averages = average_sprays(&[
            build_spray(10, 1.0, WeaponName::AK47, true, Game::CSGO, 64.0),
            build_spray(10, 1.0, WeaponName::AK47, true, Game::CSGO, 128.0),
            build_spray(10, 1.0, WeaponName::AK47, true, Game::CSGO, 128.0),
        ]);
        assert_eq!(tickrate_averages[0].spray_count, 3);
        assert_close(tickrate_averages[0].weapon[9].x, -1.574379, 5);
        assert_close(tickrate_averages[0].weapon[9].y, -9.374841, 5);
    }
}
