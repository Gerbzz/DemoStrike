//! Pure-Rust port of `ui/player/aim/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/aim/player-aim.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/aim/weapon-spray-card.tsx

use serde::{Deserialize, Serialize};

use super::types::{
    Game, PlayerProfileSettings, SprayPoint, Status, WeaponAverageSpray, get_game_name,
    round_number_percentage,
};

pub const VIEW_ASPECT_RATIO: f64 = 3.0 / 4.0;
/// Without a minimum height in degrees, a short spray would be stretched to fill the chart.
pub const MIN_VIEW_HEIGHT: f64 = 4.0;
pub const VIEW_MARGIN: f64 = 0.15;
pub const PULL_DOWN_GOOD_TOLERANCE: f64 = 0.15;
pub const PULL_DOWN_OFF_TOLERANCE: f64 = 0.3;
/// The chart follows the player's line only within this share of the weapon line height.
pub const PLAYER_MAX_OVERFLOW: f64 = 0.5;

/// Payload for `RendererClientMessageName.FetchPlayerSprays`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FetchPlayerSpraysPayload {
    pub steam_id: String,
    pub settings: PlayerProfileSettings,
}

/// View state for `PlayerAim`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerAimView {
    pub status: Status,
    pub message: Option<&'static str>,
    pub groups: Vec<PlayerAimGameGroup>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerAimGameGroup {
    pub game: Game,
    pub title: Option<&'static str>,
    pub cards: Vec<WeaponSprayCardView>,
}

/// Builds the `PlayerAim` view descriptor matching `player-aim.tsx`.
pub fn build_player_aim_view(status: Status, averages: &[WeaponAverageSpray]) -> PlayerAimView {
    match status {
        Status::Idle | Status::Loading => PlayerAimView {
            status,
            message: Some("Loading sprays…"),
            groups: Vec::new(),
        },
        Status::Error => PlayerAimView {
            status,
            message: Some("An error occurred"),
            groups: Vec::new(),
        },
        Status::Success if averages.is_empty() => PlayerAimView {
            status,
            message: Some("Not enough long sprays found."),
            groups: Vec::new(),
        },
        Status::Success => {
            let mut spray_games: Vec<Game> = Vec::new();
            for avg in averages {
                if !spray_games.contains(&avg.game) {
                    spray_games.push(avg.game);
                }
            }
            let show_game_headers = spray_games.len() > 1;
            let groups = spray_games
                .into_iter()
                .map(|game| {
                    let cards = averages
                        .iter()
                        .filter(|avg| avg.game == game)
                        .map(build_weapon_spray_card_view)
                        .collect();
                    PlayerAimGameGroup {
                        game,
                        title: show_game_headers.then(|| get_game_name(game)),
                        cards,
                    }
                })
                .collect();
            PlayerAimView {
                status,
                message: None,
                groups,
            }
        }
    }
}

/// SVG viewBox geometry for a spray chart.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SprayViewBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GridLine {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SprayLineKind {
    Player,
    Weapon,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SprayPathDescriptor {
    pub line: SprayLineKind,
    pub is_dashed: bool,
    pub stroke_width: u32,
    pub radius: f64,
    pub points: Vec<SprayPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PullDownRating {
    Good,
    Off,
    Bad,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PullDownView {
    pub ratio: f64,
    pub percentage: f64,
    pub rating: PullDownRating,
    pub color_class: &'static str,
}

/// Complete view model for `WeaponSprayCard`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WeaponSprayCardView {
    pub weapon_name: String,
    pub view_box: SprayViewBox,
    pub dot_radius: f64,
    pub grid_lines: Vec<GridLine>,
    pub remaining_weapon_path: Option<SprayPathDescriptor>,
    pub compared_weapon_path: SprayPathDescriptor,
    pub player_path: SprayPathDescriptor,
    pub spray_count: usize,
    pub pull_down: PullDownView,
    pub vertical_control_percentage: f64,
}

fn get_range(weapon_values: &[f64], player_values: &[f64], overflow: f64) -> (f64, f64) {
    let weapon_min = weapon_values
        .iter()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let weapon_max = weapon_values
        .iter()
        .copied()
        .fold(f64::NEG_INFINITY, f64::max);
    let combined_min = player_values
        .iter()
        .copied()
        .fold(weapon_min, f64::min);
    let combined_max = player_values
        .iter()
        .copied()
        .fold(weapon_max, f64::max);

    (
        (weapon_min - overflow).max(combined_min),
        (weapon_max + overflow).min(combined_max),
    )
}

/// Computes the SVG `viewBox` for `WeaponSprayCard` matching `getViewBox`.
pub fn compute_spray_view_box(average: &WeaponAverageSpray) -> SprayViewBox {
    if average.weapon.is_empty() {
        let height = MIN_VIEW_HEIGHT * (1.0 + 2.0 * VIEW_MARGIN);
        let width = height * VIEW_ASPECT_RATIO;
        return SprayViewBox {
            x: -width / 2.0,
            y: -height / 2.0,
            width,
            height,
        };
    }

    let weapon_ys: Vec<f64> = average.weapon.iter().map(|p| -p.y).collect();
    let weapon_xs: Vec<f64> = average.weapon.iter().map(|p| p.x).collect();
    let player_ys: Vec<f64> = average.player.iter().map(|p| -p.y).collect();
    let player_xs: Vec<f64> = average.player.iter().map(|p| p.x).collect();

    let wy_min = weapon_ys.iter().copied().fold(f64::INFINITY, f64::min);
    let wy_max = weapon_ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let overflow = (wy_max - wy_min) * PLAYER_MAX_OVERFLOW;

    let (min_x, max_x) = get_range(&weapon_xs, &player_xs, overflow);
    let (min_y, max_y) = get_range(&weapon_ys, &player_ys, overflow);

    let height = MIN_VIEW_HEIGHT
        .max(max_y - min_y)
        .max((max_x - min_x) / VIEW_ASPECT_RATIO)
        * (1.0 + 2.0 * VIEW_MARGIN);
    let width = height * VIEW_ASPECT_RATIO;

    SprayViewBox {
        x: (min_x + max_x) / 2.0 - width / 2.0,
        y: (min_y + max_y) / 2.0 - height / 2.0,
        width,
        height,
    }
}

/// Computes 1-degree vertical and horizontal grid lines matching `Grid`.
pub fn build_spray_grid_lines(view_box: SprayViewBox) -> Vec<GridLine> {
    let mut lines = Vec::new();
    let mut x = view_box.x.ceil() as i64;
    let x_end = (view_box.x + view_box.width).floor() as i64;
    while x <= x_end {
        let xf = x as f64;
        lines.push(GridLine {
            x1: xf,
            y1: view_box.y,
            x2: xf,
            y2: view_box.y + view_box.height,
        });
        x += 1;
    }
    let mut y = view_box.y.ceil() as i64;
    let y_end = (view_box.y + view_box.height).floor() as i64;
    while y <= y_end {
        let yf = y as f64;
        lines.push(GridLine {
            x1: view_box.x,
            y1: yf,
            x2: view_box.x + view_box.width,
            y2: yf,
        });
        y += 1;
    }
    lines
}

/// Classifies pull-down ratio matching `PullDown`.
pub fn classify_pull_down(ratio: f64) -> PullDownView {
    let deviation = (ratio - 1.0).abs();
    let (rating, color_class) = if deviation <= PULL_DOWN_GOOD_TOLERANCE {
        (PullDownRating::Good, "text-green-700")
    } else if deviation <= PULL_DOWN_OFF_TOLERANCE {
        (PullDownRating::Off, "text-orange-700")
    } else {
        (PullDownRating::Bad, "text-red-600")
    };
    PullDownView {
        ratio,
        percentage: round_number_percentage(ratio, None),
        rating,
        color_class,
    }
}

fn invert_y(points: &[SprayPoint]) -> Vec<SprayPoint> {
    points
        .iter()
        .map(|p| SprayPoint { x: p.x, y: -p.y })
        .collect()
}

/// Builds the full `WeaponSprayCard` view model matching `weapon-spray-card.tsx`.
pub fn build_weapon_spray_card_view(average: &WeaponAverageSpray) -> WeaponSprayCardView {
    let view_box = compute_spray_view_box(average);
    let dot_radius = view_box.width * 0.01;
    let grid_lines = build_spray_grid_lines(view_box);

    let player_bullet_count = average.player.len();
    let compared_end = player_bullet_count.min(average.weapon.len());
    let compared_weapon = &average.weapon[..compared_end];
    let remaining_weapon = if player_bullet_count > 0 && player_bullet_count <= average.weapon.len() {
        &average.weapon[(player_bullet_count - 1)..]
    } else {
        &[]
    };

    let remaining_weapon_path = (remaining_weapon.len() > 1).then(|| SprayPathDescriptor {
        line: SprayLineKind::Weapon,
        is_dashed: true,
        stroke_width: 2,
        radius: dot_radius,
        points: invert_y(remaining_weapon),
    });

    WeaponSprayCardView {
        weapon_name: average.weapon_name.clone(),
        view_box,
        dot_radius,
        grid_lines,
        remaining_weapon_path,
        compared_weapon_path: SprayPathDescriptor {
            line: SprayLineKind::Weapon,
            is_dashed: false,
            stroke_width: 2,
            radius: dot_radius,
            points: invert_y(compared_weapon),
        },
        player_path: SprayPathDescriptor {
            line: SprayLineKind::Player,
            is_dashed: false,
            stroke_width: 2,
            radius: dot_radius,
            points: invert_y(&average.player),
        },
        spray_count: average.spray_count,
        pull_down: classify_pull_down(average.pull_down_ratio),
        vertical_control_percentage: round_number_percentage(average.vertical_control, None),
    }
}
