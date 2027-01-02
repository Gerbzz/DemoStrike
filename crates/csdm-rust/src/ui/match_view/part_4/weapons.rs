//! Match weapons accuracy filters, hit-group body heat map model, stats builders, and sorting.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/body.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/weapons-accuracy.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/weapons/weapons.tsx

use super::types::{round_number, sum_by, Damage, HitGroup, Kill, MatchSnapshot, Shot, TeamNumber, WeaponType};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// weapons/body.tsx
// ---------------------------------------------------------------------------

pub const BODY_SVG_VIEWBOX: &str = "0 0 604.502 1628.762";
pub const BODY_SVG_HEIGHT: u32 = 400;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitGroupData {
    pub kill_count: usize,
    pub hit_count: usize,
    pub damage_count: i32,
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HumanBodyData {
    pub head: HitGroupData,
    pub neck: HitGroupData,
    pub chest: HitGroupData,
    pub stomach: HitGroupData,
    pub left_leg: HitGroupData,
    pub right_leg: HitGroupData,
    pub left_arm: HitGroupData,
    pub right_arm: HitGroupData,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyPartVisual {
    pub part: String,
    pub percentage: f64,
    pub opacity: f64,
    pub tooltip_text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BodyViewModel {
    pub width: u32,
    pub height: u32,
    pub view_box: String,
    pub max_accuracy: f64,
    pub parts: Vec<BodyPartVisual>,
}

pub fn build_body_view_model(width: u32, data: &HumanBodyData) -> BodyViewModel {
    let entries = [
        ("head", data.head.accuracy, format!("Head {}% of hits", data.head.accuracy)),
        ("chest", data.chest.accuracy, format!("Chest {}% of hits", data.chest.accuracy)),
        (
            "rightArm",
            data.right_arm.accuracy,
            format!("Right arm {} % of hits", data.right_arm.accuracy),
        ),
        (
            "stomach",
            data.stomach.accuracy,
            format!("Stomach {}% of hits", data.stomach.accuracy),
        ),
        (
            "leftArm",
            data.left_arm.accuracy,
            format!("Left arm {}% of hits", data.left_arm.accuracy),
        ),
        (
            "rightLeg",
            data.right_leg.accuracy,
            format!("Right leg {}% of hits", data.right_leg.accuracy),
        ),
        (
            "leftLeg",
            data.left_leg.accuracy,
            format!("Left leg {}% of hits", data.left_leg.accuracy),
        ),
    ];

    let mut max_accuracy = 1.0_f64;
    for candidate in [
        data.head.accuracy,
        data.neck.accuracy,
        data.chest.accuracy,
        data.stomach.accuracy,
        data.left_leg.accuracy,
        data.right_leg.accuracy,
        data.left_arm.accuracy,
        data.right_arm.accuracy,
    ] {
        if candidate > max_accuracy {
            max_accuracy = candidate;
        }
    }

    let parts = entries
        .into_iter()
        .map(|(part, percentage, tooltip_text)| BodyPartVisual {
            part: part.to_string(),
            percentage,
            opacity: percentage / max_accuracy,
            tooltip_text,
        })
        .collect();

    BodyViewModel {
        width,
        height: BODY_SVG_HEIGHT,
        view_box: BODY_SVG_VIEWBOX.to_string(),
        max_accuracy,
        parts,
    }
}

// ---------------------------------------------------------------------------
// weapons/weapons-accuracy.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeaponsFilter {
    pub rounds_number: Vec<u32>,
    pub team_names: Vec<String>,
    pub sides: Vec<TeamNumber>,
    pub steam_ids: Vec<String>,
    pub weapon_types: Vec<WeaponType>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStat {
    pub weapon_type: WeaponType,
    pub name: String,
    pub kill_count: usize,
    pub shot_count: usize,
    pub hit_count: usize,
    pub damage_count: i32,
    pub headshot_count: usize,
    pub accuracy: f64,
    pub headshot_percentage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupedWeaponStats {
    pub rifles: Vec<WeaponStat>,
    pub pistols: Vec<WeaponStat>,
    pub smgs: Vec<WeaponStat>,
    pub snipers: Vec<WeaponStat>,
    pub machine_guns: Vec<WeaponStat>,
    pub melee: Vec<WeaponStat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponSortColumn {
    Name,
    KillCount,
    DamageCount,
    HitCount,
    Accuracy,
    HeadshotPercentage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponTableSort {
    pub column: WeaponSortColumn,
    pub direction: SortDirection,
}

impl Default for WeaponTableSort {
    fn default() -> Self {
        Self {
            column: WeaponSortColumn::KillCount,
            direction: SortDirection::Desc,
        }
    }
}

impl WeaponTableSort {
    /// Mirrors upstream `updateSort`: flips direction on every click regardless of column.
    pub fn update(&self, column: WeaponSortColumn) -> Self {
        Self {
            column,
            direction: match self.direction {
                SortDirection::Asc => SortDirection::Desc,
                SortDirection::Desc => SortDirection::Asc,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponColumnDef {
    pub column: WeaponSortColumn,
    pub header: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponColumnModel {
    pub column: WeaponSortColumn,
    pub header: String,
}

pub const WEAPON_TABLE_COLUMNS: [WeaponColumnDef; 6] = [
    WeaponColumnDef {
        column: WeaponSortColumn::Name,
        header: "Name",
    },
    WeaponColumnDef {
        column: WeaponSortColumn::KillCount,
        header: "Kills",
    },
    WeaponColumnDef {
        column: WeaponSortColumn::DamageCount,
        header: "Damage",
    },
    WeaponColumnDef {
        column: WeaponSortColumn::HitCount,
        header: "Hits",
    },
    WeaponColumnDef {
        column: WeaponSortColumn::Accuracy,
        header: "Accuracy",
    },
    WeaponColumnDef {
        column: WeaponSortColumn::HeadshotPercentage,
        header: "HS%",
    },
];

pub fn sort_weapon_stats(weapons: &[WeaponStat], sort: WeaponTableSort) -> Vec<WeaponStat> {
    let mut sorted = weapons.to_vec();
    let is_asc = sort.direction == SortDirection::Asc;
    sorted.sort_by(|a, b| {
        let ord = match sort.column {
            WeaponSortColumn::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            WeaponSortColumn::KillCount => a.kill_count.cmp(&b.kill_count),
            WeaponSortColumn::DamageCount => a.damage_count.cmp(&b.damage_count),
            WeaponSortColumn::HitCount => a.hit_count.cmp(&b.hit_count),
            WeaponSortColumn::Accuracy => a.accuracy.total_cmp(&b.accuracy),
            WeaponSortColumn::HeadshotPercentage => {
                a.headshot_percentage.total_cmp(&b.headshot_percentage)
            }
        };
        if is_asc { ord } else { ord.reverse() }
    });
    sorted
}

fn build_hit_group_data(damages: &[&Damage], total_damage_count: usize) -> HitGroupData {
    let hit_count = damages.len();
    let kill_count = damages.iter().filter(|d| d.victim_new_health == 0).count();
    let damage_count = sum_by(damages, |d| d.health_damage);
    let accuracy = if total_damage_count == 0 {
        0.0
    } else {
        round_number((hit_count as f64 / total_damage_count as f64) * 100.0, Some(1))
    };
    HitGroupData {
        kill_count,
        hit_count,
        damage_count,
        accuracy,
    }
}

pub fn get_filtered_damages<'a>(
    filters: &WeaponsFilter,
    damages: &'a [Damage],
    weapon_name: Option<&str>,
) -> Vec<&'a Damage> {
    damages
        .iter()
        .filter(|damage| {
            if damage.weapon_type != WeaponType::Melee
                && (damage.hitgroup == HitGroup::Generic || damage.hitgroup == HitGroup::Gear)
            {
                return false;
            }
            if let Some(name) = weapon_name
                && damage.weapon_name != name
            {
                return false;
            }
            if !filters.rounds_number.is_empty()
                && !filters.rounds_number.contains(&damage.round_number)
            {
                return false;
            }
            if !filters.team_names.is_empty()
                && !filters.team_names.contains(&damage.attacker_team_name)
            {
                return false;
            }
            if !filters.sides.is_empty() && !filters.sides.contains(&damage.attacker_side) {
                return false;
            }
            if !filters.steam_ids.is_empty()
                && !filters.steam_ids.contains(&damage.attacker_steam_id)
            {
                return false;
            }
            if !filters.weapon_types.is_empty()
                && !filters.weapon_types.contains(&damage.weapon_type)
            {
                return false;
            }
            true
        })
        .collect()
}

pub fn get_weapon_kills<'a>(
    weapon_name: &str,
    filters: &WeaponsFilter,
    match_data: &'a MatchSnapshot,
) -> Vec<&'a Kill> {
    match_data
        .kills
        .iter()
        .filter(|kill| {
            if kill.weapon_name != weapon_name {
                return false;
            }
            if !filters.rounds_number.is_empty()
                && !filters.rounds_number.contains(&kill.round_number)
            {
                return false;
            }
            if !filters.team_names.is_empty()
                && !filters.team_names.contains(&kill.killer_team_name)
            {
                return false;
            }
            if !filters.sides.is_empty() && !filters.sides.contains(&kill.killer_side) {
                return false;
            }
            if !filters.steam_ids.is_empty() && !filters.steam_ids.contains(&kill.killer_steam_id) {
                return false;
            }
            if !filters.weapon_types.is_empty()
                && !filters.weapon_types.contains(&kill.weapon_type)
            {
                return false;
            }
            true
        })
        .collect()
}

pub fn get_weapon_shots<'a>(
    weapon_name: &str,
    filters: &WeaponsFilter,
    match_data: &'a MatchSnapshot,
) -> Vec<&'a Shot> {
    match_data
        .shots
        .iter()
        .filter(|shot| {
            if shot.weapon_name != weapon_name {
                return false;
            }
            if !filters.rounds_number.is_empty()
                && !filters.rounds_number.contains(&shot.round_number)
            {
                return false;
            }
            if !filters.team_names.is_empty()
                && !filters.team_names.contains(&shot.player_team_name)
            {
                return false;
            }
            if !filters.sides.is_empty() && !filters.sides.contains(&shot.player_side) {
                return false;
            }
            if !filters.steam_ids.is_empty() && !filters.steam_ids.contains(&shot.player_steam_id) {
                return false;
            }
            true
        })
        .collect()
}

pub fn get_body_data_from_filters(filters: &WeaponsFilter, damages: &[Damage]) -> HumanBodyData {
    let filtered = get_filtered_damages(filters, damages, None);
    let total = filtered.len();
    let pick = |group: HitGroup| -> Vec<&Damage> {
        filtered.iter().copied().filter(|d| d.hitgroup == group).collect()
    };

    HumanBodyData {
        left_arm: build_hit_group_data(&pick(HitGroup::LeftArm), total),
        right_arm: build_hit_group_data(&pick(HitGroup::RightArm), total),
        chest: build_hit_group_data(&pick(HitGroup::Chest), total),
        head: build_hit_group_data(&pick(HitGroup::Head), total),
        neck: build_hit_group_data(&pick(HitGroup::Neck), total),
        left_leg: build_hit_group_data(&pick(HitGroup::LeftLeg), total),
        right_leg: build_hit_group_data(&pick(HitGroup::RightLeg), total),
        stomach: build_hit_group_data(&pick(HitGroup::Stomach), total),
    }
}

pub fn build_weapons_stats(filters: &WeaponsFilter, match_data: &MatchSnapshot) -> GroupedWeaponStats {
    let mut stats_by_name: BTreeMap<String, WeaponStat> = BTreeMap::new();
    for dmg in &match_data.damages {
        if stats_by_name.contains_key(&dmg.weapon_name) {
            continue;
        }
        let damages = get_filtered_damages(filters, &match_data.damages, Some(&dmg.weapon_name));
        let damage_count = sum_by(&damages, |d| d.health_damage);
        if damage_count == 0 {
            continue;
        }
        let kill_count = get_weapon_kills(&dmg.weapon_name, filters, match_data).len();
        let shot_count = get_weapon_shots(&dmg.weapon_name, filters, match_data).len();
        let hit_count = damages.len();
        let headshot_count = damages.iter().filter(|d| d.hitgroup == HitGroup::Head).count();
        let accuracy = if shot_count == 0 {
            0.0
        } else {
            round_number((hit_count as f64 / shot_count as f64) * 100.0, Some(1))
        };
        let headshot_percentage = if hit_count == 0 {
            0.0
        } else {
            round_number((headshot_count as f64 / hit_count as f64) * 100.0, Some(1))
        };

        stats_by_name.insert(
            dmg.weapon_name.clone(),
            WeaponStat {
                weapon_type: dmg.weapon_type,
                name: dmg.weapon_name.clone(),
                kill_count,
                shot_count,
                hit_count,
                damage_count,
                headshot_count,
                accuracy,
                headshot_percentage,
            },
        );
    }

    let collect_type = |t: WeaponType| -> Vec<WeaponStat> {
        stats_by_name
            .values()
            .filter(|w| w.weapon_type == t)
            .cloned()
            .collect()
    };

    GroupedWeaponStats {
        rifles: collect_type(WeaponType::Rifle),
        pistols: collect_type(WeaponType::Pistol),
        smgs: collect_type(WeaponType::Smg),
        snipers: collect_type(WeaponType::Sniper),
        machine_guns: collect_type(WeaponType::MachineGun),
        melee: collect_type(WeaponType::Melee),
    }
}

// ---------------------------------------------------------------------------
// weapons/weapons.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponsPageViewModel {
    pub body_data: HumanBodyData,
    pub body_visual: BodyViewModel,
    pub stats: GroupedWeaponStats,
    pub columns: Vec<WeaponColumnModel>,
}

pub fn build_weapons_page_view_model(
    filters: &WeaponsFilter,
    match_data: &MatchSnapshot,
) -> WeaponsPageViewModel {
    let body_data = get_body_data_from_filters(filters, &match_data.damages);
    let body_visual = build_body_view_model(200, &body_data);
    let stats = build_weapons_stats(filters, match_data);
    WeaponsPageViewModel {
        body_data,
        body_visual,
        stats,
        columns: WEAPON_TABLE_COLUMNS
            .iter()
            .map(|c| WeaponColumnModel {
                column: c.column,
                header: c.header.to_string(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::{DemoSource, Game, TeamInfo};

    fn sample_match() -> MatchSnapshot {
        MatchSnapshot {
            checksum: "chk".to_string(),
            demo_file_path: "/d.dem".to_string(),
            map_name: "de_mirage".to_string(),
            game: Game::Cs2,
            source: DemoSource::Valve,
            tickrate: 64.0,
            network_protocol: 14000,
            team_a: TeamInfo {
                name: "Team A".to_string(),
            },
            team_b: TeamInfo {
                name: "Team B".to_string(),
            },
            rounds: vec![],
            kills: vec![Kill {
                id: 1,
                tick: 100,
                round_number: 1,
                killer_steam_id: "s1".to_string(),
                killer_name: "A".to_string(),
                killer_team_name: "Team A".to_string(),
                killer_side: TeamNumber::T,
                victim_steam_id: "s2".to_string(),
                victim_name: "B".to_string(),
                victim_side: TeamNumber::CT,
                victim_x: 0.0,
                victim_y: 0.0,
                victim_z: 0.0,
                weapon_name: "AK-47".to_string(),
                weapon_type: WeaponType::Rifle,
            }],
            shots: vec![
                Shot {
                    tick: 90,
                    round_number: 1,
                    player_steam_id: "s1".to_string(),
                    player_team_name: "Team A".to_string(),
                    player_side: TeamNumber::T,
                    player_yaw: 0.0,
                    weapon_name: "AK-47".to_string(),
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Shot {
                    tick: 95,
                    round_number: 1,
                    player_steam_id: "s1".to_string(),
                    player_team_name: "Team A".to_string(),
                    player_side: TeamNumber::T,
                    player_yaw: 0.0,
                    weapon_name: "AK-47".to_string(),
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
            ],
            damages: vec![
                Damage {
                    round_number: 1,
                    attacker_steam_id: "s1".to_string(),
                    attacker_team_name: "Team A".to_string(),
                    attacker_side: TeamNumber::T,
                    weapon_name: "AK-47".to_string(),
                    weapon_type: WeaponType::Rifle,
                    hitgroup: HitGroup::Head,
                    health_damage: 100,
                    victim_new_health: 0,
                },
                Damage {
                    round_number: 1,
                    attacker_steam_id: "s1".to_string(),
                    attacker_team_name: "Team A".to_string(),
                    attacker_side: TeamNumber::T,
                    weapon_name: "AK-47".to_string(),
                    weapon_type: WeaponType::Rifle,
                    hitgroup: HitGroup::Gear,
                    health_damage: 5,
                    victim_new_health: 95,
                },
                Damage {
                    round_number: 2,
                    attacker_steam_id: "s2".to_string(),
                    attacker_team_name: "Team B".to_string(),
                    attacker_side: TeamNumber::CT,
                    weapon_name: "Knife".to_string(),
                    weapon_type: WeaponType::Melee,
                    hitgroup: HitGroup::Generic,
                    health_damage: 40,
                    victim_new_health: 60,
                },
            ],
        }
    }

    #[test]
    fn weapons_accuracy_filters_groups_body_and_sorts() {
        let m = sample_match();
        let all_page = build_weapons_page_view_model(&WeaponsFilter::default(), &m);
        assert_eq!(all_page.stats.rifles.len(), 1);
        assert_eq!(all_page.stats.melee.len(), 1);
        assert_eq!(all_page.stats.rifles[0].hit_count, 1);
        assert_eq!(all_page.stats.rifles[0].accuracy, 50.0);
        assert_eq!(all_page.stats.rifles[0].headshot_percentage, 100.0);
        assert_eq!(all_page.body_data.head.accuracy, 50.0);
        assert_eq!(all_page.body_visual.max_accuracy, 50.0);
        assert_eq!(all_page.body_visual.parts[0].opacity, 1.0);
        assert_eq!(all_page.columns.len(), 6);

        let r1_filter = WeaponsFilter {
            rounds_number: vec![1],
            sides: vec![TeamNumber::T],
            ..WeaponsFilter::default()
        };
        let r1_stats = build_weapons_stats(&r1_filter, &m);
        assert_eq!(r1_stats.rifles.len(), 1);
        assert!(r1_stats.melee.is_empty());

        let sort_desc = WeaponTableSort::default();
        let sort_asc = sort_desc.update(WeaponSortColumn::Name);
        assert_eq!(sort_asc.direction, SortDirection::Asc);
        let items = vec![r1_stats.rifles[0].clone(), all_page.stats.melee[0].clone()];
        let sorted = sort_weapon_stats(&items, sort_asc);
        assert_eq!(sorted[0].name, "AK-47");
        assert_eq!(sorted[1].name, "Knife");
    }
}
