//! 2D viewer rounds bar and teams panel view models, weapon lists, and SVG circle math.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/rounds-bar/round-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/rounds-bar/rounds-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/armor-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/bomb-indicator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/current-weapon.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/health-armor-state.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/player-row.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/team-panel.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/viewer-2d/teams-panel/weapons.tsx

use super::timelines::build_player_id;
use super::types::{
    get_team_color, PlayerPosition, Round, TeamNumber, WEAPON_NAME_DEFUSE_KIT, WEAPON_NAME_KNIFE,
};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

// ---------------------------------------------------------------------------
// rounds-bar/round-button.tsx & rounds-bar.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundButtonModel {
    pub round_number: u32,
    pub winner_side: Option<TeamNumber>,
    pub is_current: bool,
}

pub fn build_round_button_model(round: &Round, current_round_number: u32) -> RoundButtonModel {
    RoundButtonModel {
        round_number: round.number,
        winner_side: round.winner_side,
        is_current: round.number == current_round_number,
    }
}

pub fn build_rounds_bar_models(rounds: &[Round], current_round_number: u32) -> Vec<RoundButtonModel> {
    rounds
        .iter()
        .map(|round| build_round_button_model(round, current_round_number))
        .collect()
}

// ---------------------------------------------------------------------------
// teams-panel/armor-indicator.tsx & bomb-indicator.tsx & current-weapon.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorIndicatorKind {
    None,
    Kevlar,
    HelmetAndKevlar,
}

pub fn resolve_armor_indicator(armor: i32, has_helmet: bool) -> ArmorIndicatorKind {
    if has_helmet {
        ArmorIndicatorKind::HelmetAndKevlar
    } else if armor > 0 {
        ArmorIndicatorKind::Kevlar
    } else {
        ArmorIndicatorKind::None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BombIndicatorProps {
    pub visible: bool,
    pub icon_size: u32,
}

pub fn build_bomb_indicator_props(has_bomb: bool) -> BombIndicatorProps {
    BombIndicatorProps {
        visible: has_bomb,
        icon_size: 18,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentWeaponModel {
    pub weapon_name: String,
    pub visible: bool,
}

pub fn build_current_weapon_model(weapon_name: &str, is_alive: bool) -> CurrentWeaponModel {
    CurrentWeaponModel {
        weapon_name: weapon_name.to_string(),
        visible: is_alive && !weapon_name.is_empty(),
    }
}

// ---------------------------------------------------------------------------
// teams-panel/health-armor-state.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthArmorSvgGeometry {
    pub block_size: f64,
    pub stroke_width: f64,
    pub center: f64,
    pub armor_circle_radius: f64,
    pub armor_circle_circumference: f64,
    pub armor_circle_offset: f64,
    pub health_circle_radius: f64,
    pub health_circle_circumference: f64,
    pub health_circle_offset: f64,
    pub skull_icon_size: f64,
    pub skull_center: f64,
    pub health_stroke_color: String,
    pub armor_indicator: ArmorIndicatorKind,
    pub show_bomb_indicator: bool,
    pub show_health_text: bool,
}

pub fn compute_health_armor_svg_geometry(
    health: i32,
    armor: i32,
    has_helmet: bool,
    has_bomb: bool,
    is_alive: bool,
    side: TeamNumber,
) -> HealthArmorSvgGeometry {
    let block_size = 50.0;
    let stroke_width = 2.0;

    let armor_circle_radius = block_size / 2.0 - stroke_width / 2.0;
    let armor_circle_circumference = 2.0 * PI * armor_circle_radius;
    let armor_circle_offset =
        armor_circle_circumference - (armor as f64 / 100.0) * armor_circle_circumference;

    let health_circle_radius = armor_circle_radius - 4.0;
    let health_circle_circumference = 2.0 * PI * health_circle_radius;
    let health_circle_offset =
        health_circle_circumference - (health as f64 / 100.0) * health_circle_circumference;

    let skull_icon_size = 20.0;
    let skull_center = (block_size - skull_icon_size) / 2.0;
    let center = block_size / 2.0;

    HealthArmorSvgGeometry {
        block_size,
        stroke_width,
        center,
        armor_circle_radius,
        armor_circle_circumference,
        armor_circle_offset,
        health_circle_radius,
        health_circle_circumference,
        health_circle_offset,
        skull_icon_size,
        skull_center,
        health_stroke_color: get_team_color(side).to_string(),
        armor_indicator: if is_alive {
            resolve_armor_indicator(armor, has_helmet)
        } else {
            ArmorIndicatorKind::None
        },
        show_bomb_indicator: has_bomb,
        show_health_text: is_alive,
    }
}

// ---------------------------------------------------------------------------
// teams-panel/weapons.tsx & player-row.tsx & team-panel.tsx
// ---------------------------------------------------------------------------

pub fn filter_inactive_weapons(weapons: &[String], current_weapon: &str) -> Vec<String> {
    weapons
        .iter()
        .filter(|w| !w.is_empty() && w.as_str() != current_weapon)
        .cloned()
        .collect()
}

pub fn build_weapons_from_player_position(player_position: &PlayerPosition) -> Vec<String> {
    let mut weapons = Vec::new();
    if player_position.has_defuse_kit {
        weapons.push(WEAPON_NAME_DEFUSE_KIT.to_string());
    }
    for weapon in player_position.equipments.split(',') {
        if weapon != WEAPON_NAME_KNIFE && !weapon.is_empty() {
            weapons.push(weapon.to_string());
        }
    }
    for group in [
        &player_position.grenades,
        &player_position.pistols,
        &player_position.smgs,
        &player_position.rifles,
        &player_position.heavy,
    ] {
        for weapon in group.split(',') {
            if !weapon.is_empty() {
                weapons.push(weapon.to_string());
            }
        }
    }
    weapons
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRowModel {
    pub player_id: String,
    pub steam_id: String,
    pub is_alive: bool,
    pub name: String,
    pub side: TeamNumber,
    pub health: i32,
    pub armor: i32,
    pub money: i32,
    pub has_helmet: bool,
    pub has_bomb: bool,
    pub weapons: Vec<String>,
    pub inactive_weapons: Vec<String>,
    pub current_weapon_name: String,
    pub is_focused: bool,
    pub health_armor: HealthArmorSvgGeometry,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamPanelModel {
    pub team_number: TeamNumber,
    pub team_name: String,
    pub team_score: u32,
    pub accent_color: String,
    pub players: Vec<PlayerRowModel>,
}

pub fn build_team_panel_model(
    player_positions: &[PlayerPosition],
    team_number: TeamNumber,
    team_name: &str,
    team_score: u32,
    focused_player_id: Option<&str>,
) -> TeamPanelModel {
    let players = player_positions
        .iter()
        .filter(|pos| pos.side == team_number)
        .map(|pos| {
            let player_id = build_player_id(&pos.player_steam_id, &pos.player_name);
            let weapons = build_weapons_from_player_position(pos);
            let inactive_weapons = filter_inactive_weapons(&weapons, &pos.active_weapon_name);
            let is_focused = focused_player_id == Some(player_id.as_str());
            let health_armor = compute_health_armor_svg_geometry(
                pos.health,
                pos.armor,
                pos.has_helmet,
                pos.has_bomb,
                pos.is_alive,
                pos.side,
            );
            PlayerRowModel {
                player_id,
                steam_id: pos.player_steam_id.clone(),
                is_alive: pos.is_alive,
                name: pos.player_name.clone(),
                side: pos.side,
                health: pos.health,
                armor: pos.armor,
                money: pos.money,
                has_helmet: pos.has_helmet,
                has_bomb: pos.has_bomb,
                weapons,
                inactive_weapons,
                current_weapon_name: pos.active_weapon_name.clone(),
                is_focused,
                health_armor,
            }
        })
        .collect();

    TeamPanelModel {
        team_number,
        team_name: team_name.to_string(),
        team_score,
        accent_color: get_team_color(team_number).to_string(),
        players,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_position(side: TeamNumber, name: &str) -> PlayerPosition {
        PlayerPosition {
            tick: 100,
            player_steam_id: "7656".to_string(),
            player_name: name.to_string(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            flash_duration_remaining: 0.0,
            is_ducking: false,
            is_airborne: false,
            is_alive: true,
            side,
            money: 4750,
            health: 75,
            armor: 100,
            has_helmet: true,
            has_bomb: side == TeamNumber::T,
            has_defuse_kit: side == TeamNumber::CT,
            is_scoping: false,
            is_defusing: false,
            is_planting: false,
            is_grabbing_hostage: false,
            active_weapon_name: "AK-47".to_string(),
            equipments: "Knife,Zeus x27".to_string(),
            grenades: "Flashbang,Smoke Grenade".to_string(),
            pistols: "Glock-18".to_string(),
            smgs: String::new(),
            rifles: "AK-47".to_string(),
            heavy: String::new(),
        }
    }

    #[test]
    fn rounds_bar_and_team_panel_builders() {
        let rounds = vec![
            Round {
                number: 1,
                start_tick: 0,
                freezetime_end_tick: 100,
                end_officially_tick: 500,
                team_a_side: TeamNumber::CT,
                team_b_side: TeamNumber::T,
                team_a_score: 1,
                team_b_score: 0,
                winner_side: Some(TeamNumber::CT),
            },
            Round {
                number: 2,
                start_tick: 500,
                freezetime_end_tick: 600,
                end_officially_tick: 1000,
                team_a_side: TeamNumber::CT,
                team_b_side: TeamNumber::T,
                team_a_score: 1,
                team_b_score: 1,
                winner_side: Some(TeamNumber::T),
            },
        ];
        let bar = build_rounds_bar_models(&rounds, 2);
        assert!(!bar[0].is_current);
        assert!(bar[1].is_current);

        let positions = vec![
            sample_position(TeamNumber::CT, "Alice"),
            sample_position(TeamNumber::T, "Bob"),
        ];
        let panel = build_team_panel_model(&positions, TeamNumber::CT, "Team A", 1, Some("7656-Alice"));
        assert_eq!(panel.accent_color, "#378ef0");
        assert_eq!(panel.players.len(), 1);
        let alice = &panel.players[0];
        assert!(alice.is_focused);
        assert_eq!(
            alice.weapons,
            vec!["Defuse Kit", "Zeus x27", "Flashbang", "Smoke Grenade", "Glock-18", "AK-47"]
        );
        assert!(!alice.inactive_weapons.contains(&"AK-47".to_string()));
        assert_eq!(alice.health_armor.armor_indicator, ArmorIndicatorKind::HelmetAndKevlar);
        assert_eq!(alice.health_armor.armor_circle_offset, 0.0);
        assert!((alice.health_armor.health_circle_offset - alice.health_armor.health_circle_circumference * 0.25).abs() < 1e-9);
    }

    #[test]
    fn armor_bomb_and_dead_player_indicators() {
        assert_eq!(resolve_armor_indicator(0, false), ArmorIndicatorKind::None);
        assert_eq!(resolve_armor_indicator(50, false), ArmorIndicatorKind::Kevlar);
        assert_eq!(resolve_armor_indicator(100, true), ArmorIndicatorKind::HelmetAndKevlar);
        assert!(build_bomb_indicator_props(true).visible);
        assert!(!build_current_weapon_model("AWP", false).visible);

        let dead = compute_health_armor_svg_geometry(0, 0, false, false, false, TeamNumber::T);
        assert!(!dead.show_health_text);
        assert_eq!(dead.armor_indicator, ArmorIndicatorKind::None);
        assert_eq!(dead.health_stroke_color, "#f29423");
    }
}
