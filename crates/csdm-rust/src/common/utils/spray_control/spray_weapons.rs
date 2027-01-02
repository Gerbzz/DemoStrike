// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/spray-control/spray-weapons.ts

use super::recoil_model::{RecoilModel, RecoilTracker, create_recoil_tracker, get_weapons};
use super::super::counter_strike::{Game, WeaponName};

const fn recoil_model_for_game(game: Game) -> RecoilModel {
    match game {
        Game::CSGO => RecoilModel::Csgo,
        Game::CS2 => RecoilModel::Cs2,
        Game::CS2LT => RecoilModel::Cs2, // Not checked against its demos.
    }
}

/// The full-auto weapons that have a fixed spray pattern, with their name in the game files.
/// Shotguns, auto snipers and the R8 that recovers before its next shot are not included.
const SPRAY_WEAPON_ENTITY_NAMES: [(WeaponName, &str); 17] = [
    (WeaponName::AK47, "weapon_ak47"),
    (WeaponName::M4A4, "weapon_m4a1"),
    (WeaponName::M4A1, "weapon_m4a1_silencer"),
    (WeaponName::GalilAR, "weapon_galilar"),
    (WeaponName::Famas, "weapon_famas"),
    (WeaponName::AUG, "weapon_aug"),
    (WeaponName::SG553, "weapon_sg556"),
    (WeaponName::Mac10, "weapon_mac10"),
    (WeaponName::MP9, "weapon_mp9"),
    (WeaponName::MP7, "weapon_mp7"),
    (WeaponName::MP5, "weapon_mp5sd"),
    (WeaponName::UMP45, "weapon_ump45"),
    (WeaponName::P90, "weapon_p90"),
    (WeaponName::PPBizon, "weapon_bizon"),
    (WeaponName::M249, "weapon_m249"),
    (WeaponName::Negev, "weapon_negev"),
    (WeaponName::CZ75, "weapon_cz75a"),
];

fn entity_name_for_weapon(weapon_name: WeaponName) -> Option<&'static str> {
    SPRAY_WEAPON_ENTITY_NAMES
        .iter()
        .find_map(|&(w, name)| (w == weapon_name).then_some(name))
}

/// The recoil of the CS:GO CZ75 changed over the years and the recoil model has only its last values.
fn is_unsupported_weapon(game: Game, weapon_name: WeaponName) -> bool {
    matches!((game, weapon_name), (Game::CSGO, WeaponName::CZ75))
}

fn get_cycle_time(recoil_model: RecoilModel, entity_name: &str) -> Option<f64> {
    get_weapons(recoil_model)
        .into_iter()
        .find(|w| w.name == entity_name)
        .map(|w| w.cycle_time)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SprayWeapon {
    pub recoil_model: RecoilModel,
    pub entity_name: &'static str,
    /// Seconds between 2 shots.
    pub cycle_time: f64,
}

pub fn get_spray_weapon(game: Game, weapon_name: WeaponName) -> Option<SprayWeapon> {
    let recoil_model = recoil_model_for_game(game);
    let entity_name = entity_name_for_weapon(weapon_name)?;
    if is_unsupported_weapon(game, weapon_name) {
        return None;
    }

    let cycle_time = get_cycle_time(recoil_model, entity_name)?;
    Some(SprayWeapon {
        recoil_model,
        entity_name,
        cycle_time,
    })
}

/// Follows the recoil of the shots a player fired with the weapon, starting at rest.
/// The recoil depends on the tickrate only in CS:GO.
pub fn create_spray_recoil_tracker(weapon: &SprayWeapon, tickrate: f64) -> Option<RecoilTracker> {
    create_recoil_tracker(weapon.recoil_model, weapon.entity_name, Some(tickrate))
}

pub fn get_spray_weapon_names() -> Vec<WeaponName> {
    SPRAY_WEAPON_ENTITY_NAMES.iter().map(|&(w, _)| w).collect()
}
