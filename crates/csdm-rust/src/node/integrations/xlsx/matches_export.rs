// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-xlsx-export.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/clutches-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/kills-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/matches-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/multiple-match-export-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/players-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/rounds-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/matches-export/weapons-sheet.ts

use std::path::PathBuf;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use super::{CellValue, Column, Sheet, SheetName};
use super::match_export::WeaponExportRow;
use super::workbook::{Workbook, WorkbookError};
use super::super::types::{TeamNumber, round_number};

/// Multi-match XLSX sheet selection flags (`node/xlsx/matches-xlsx-export.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchesXlsxSheetsSelection {
    #[serde(rename = "general")]
    pub general: bool,
    #[serde(rename = "players")]
    pub players: bool,
    #[serde(rename = "rounds")]
    pub rounds: bool,
    #[serde(rename = "kills")]
    pub kills: bool,
    #[serde(rename = "weapons")]
    pub weapons: bool,
    #[serde(rename = "clutches")]
    pub clutches: bool,
}

impl Default for MatchesXlsxSheetsSelection {
    fn default() -> Self {
        Self {
            general: true,
            players: true,
            rounds: true,
            kills: true,
            weapons: true,
            clutches: true,
        }
    }
}

/// Export options ported from `MatchesXlsxExportOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesXlsxExportOptions {
    pub checksums: Vec<String>,
    pub output_file_path: PathBuf,
    pub sheets: MatchesXlsxSheetsSelection,
}

/// Row schema matching `fetch-matches-rows.ts` (`matches-export/matches-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesRow {
    pub checksum: String,
    pub name: String,
    pub demo_path: String,
    pub date: NaiveDate,
    pub source: String,
    pub map_name: String,
    pub server_name: String,
    pub client_name: String,
    pub duration: f64,
    pub tickrate: f64,
    pub tick_count: i64,
    pub frame_rate: f64,
    pub name_team_a: String,
    pub name_team_b: String,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub bomb_planted_count: u32,
    pub bomb_defused_count: u32,
    pub clutch_count: u32,
}

/// Row schema matching `fetch-rounds-rows.ts` (`matches-export/rounds-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesRoundRow {
    pub match_checksum: String,
    pub number: u32,
    pub start_tick: i64,
    pub freeze_time_end_tick: i64,
    pub end_tick: i64,
    pub duration: f64,
    pub score_team_a: i32,
    pub score_team_b: i32,
    pub side_team_a: TeamNumber,
    pub side_team_b: TeamNumber,
    pub winner_side: TeamNumber,
    pub winner_name: Option<String>,
    pub end_reason: i32,
    pub start_money_team_a: i32,
    pub start_money_team_b: i32,
}

/// Row schema matching `fetch-players-rows.ts` (shared by `matches-export/players-sheet.ts` and `players-export/players-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregatedPlayerRow {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
    pub match_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub kill_death_ratio: f64,
    pub score: i32,
    pub mvp_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub kast: f64,
    pub damage_health: i64,
    pub damage_armor: i64,
    pub first_kill_count: u32,
    pub first_death_count: u32,
    pub average_damage_per_round: f64,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub average_utility_damage_per_round: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub utility_damage: i64,
    pub enemies_flashed_count: u32,
    pub rank: i32,
    pub wins_count: u32,
    pub inspect_weapon_count: u32,
    pub death_while_inspecting_weapon_count: u32,
    pub vs_one_count: u32,
    pub vs_two_count: u32,
    pub vs_three_count: u32,
    pub vs_four_count: u32,
    pub vs_five_count: u32,
    pub vs_one_won_count: u32,
    pub vs_two_won_count: u32,
    pub vs_three_won_count: u32,
    pub vs_four_won_count: u32,
    pub vs_five_won_count: u32,
    pub vs_one_lost_count: u32,
    pub vs_two_lost_count: u32,
    pub vs_three_lost_count: u32,
    pub vs_four_lost_count: u32,
    pub vs_five_lost_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub bomb_planted_count: u32,
    pub bomb_defused_count: u32,
    pub hostage_rescued_count: u32,
    pub game_ban_count: u32,
    pub is_community_banned: bool,
    pub vac_ban_count: u32,
    pub last_ban_date: Option<String>,
}

/// Row schema matching `fetch-kills-rows.ts` (`matches-export/kills-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesKillRow {
    pub match_checksum: String,
    pub round_number: u32,
    pub tick: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub assister_steam_id: String,
    pub assister_name: Option<String>,
    pub assister_side: TeamNumber,
    pub weapon_name: String,
    pub penetrated_objects: u32,
    pub distance: f64,
    pub time_to_kill: Option<f64>,
    pub is_headshot: bool,
    pub is_assisted_flash: bool,
    pub is_trade_kill: bool,
    pub is_trade_death: bool,
    pub is_no_scope: bool,
    pub is_through_smoke: bool,
    pub is_killer_airborne: bool,
    pub is_victim_airborne: bool,
    pub is_killer_blinded: bool,
    pub is_victim_blinded: bool,
    pub is_killer_controlling_bot: bool,
    pub is_victim_controlling_bot: bool,
    pub is_assister_controlling_bot: bool,
    pub killer_x: f64,
    pub killer_y: f64,
    pub killer_z: f64,
    pub victim_x: f64,
    pub victim_y: f64,
    pub victim_z: f64,
    pub assister_x: f64,
    pub assister_y: f64,
    pub assister_z: f64,
}

/// Row schema matching `fetch-clutches-rows.ts` (`matches-export/clutches-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesClutchRow {
    pub match_checksum: String,
    pub round_number: u32,
    pub tick: i64,
    pub player_steam_id: String,
    pub player_name: String,
    pub player_side: TeamNumber,
    pub opponent_count: u32,
    pub kill_count: u32,
    pub has_won: bool,
}

/// Complete dataset for multi-match XLSX export.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MultipleMatchesExportData {
    pub matches: Vec<MatchesRow>,
    pub rounds: Vec<MatchesRoundRow>,
    pub players: Vec<AggregatedPlayerRow>,
    pub kills: Vec<MatchesKillRow>,
    pub weapons: Vec<WeaponExportRow>,
    pub clutches: Vec<MatchesClutchRow>,
}

/// Marker trait corresponding to `MultipleMatchExportSheet<RowType>` (`multiple-match-export-sheet.ts`).
pub trait MultipleMatchExportSheet<RowType>: Sheet<RowType> {}

/// Ported from `node/xlsx/matches-export/matches-sheet.ts`.
pub struct MatchesSheet;
impl MultipleMatchExportSheet<MatchesRow> for MatchesSheet {}
impl Sheet<MatchesRow> for MatchesSheet {
    fn name(&self) -> &'static str {
        "Matches"
    }

    fn columns(&self) -> Vec<Column<MatchesRow>> {
        vec![
            Column::new("checksum", |r| r.checksum.clone().into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("demo_path", |r| r.demo_path.clone().into()),
            Column::new("date", |r| CellValue::Date(r.date)),
            Column::new("source", |r| r.source.clone().into()),
            Column::new("map", |r| r.map_name.clone().into()),
            Column::new("server_name", |r| r.server_name.clone().into()),
            Column::new("clientname", |r| r.client_name.clone().into()),
            Column::new("duration", |r| r.duration.into()),
            Column::new("tickrate", |r| round_number(r.tickrate, None).into()),
            Column::new("tick_count", |r| r.tick_count.into()),
            Column::new("frame_rate", |r| round_number(r.frame_rate, None).into()),
            Column::new("name_team_a", |r| r.name_team_a.clone().into()),
            Column::new("name_team_b", |r| r.name_team_b.clone().into()),
            Column::new("score_team_a", |r| r.score_team_a.into()),
            Column::new("score_team_b", |r| r.score_team_b.into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("assist_count", |r| r.assist_count.into()),
            Column::new("death_count", |r| r.death_count.into()),
            Column::new("bomb_planted_count", |r| r.bomb_planted_count.into()),
            Column::new("bomb_defused_count", |r| r.bomb_defused_count.into()),
            Column::new("clutch_count", |r| r.clutch_count.into()),
        ]
    }
}

/// Ported from `node/xlsx/matches-export/rounds-sheet.ts`.
pub struct RoundsSheet;
impl MultipleMatchExportSheet<MatchesRoundRow> for RoundsSheet {}
impl Sheet<MatchesRoundRow> for RoundsSheet {
    fn name(&self) -> &'static str {
        "Rounds"
    }

    fn columns(&self) -> Vec<Column<MatchesRoundRow>> {
        vec![
            Column::new("match_checksum", |r| r.match_checksum.clone().into()),
            Column::new("number", |r| r.number.into()),
            Column::new("start_tick", |r| r.start_tick.into()),
            Column::new("freeze_time_end_tick", |r| r.freeze_time_end_tick.into()),
            Column::new("end_tick", |r| r.end_tick.into()),
            Column::new("duration", |r| r.duration.into()),
            Column::new("score_team_a", |r| r.score_team_a.into()),
            Column::new("score_team_b", |r| r.score_team_b.into()),
            Column::new("team_a_side", |r| r.side_team_a.into()),
            Column::new("team_b_side", |r| r.side_team_b.into()),
            Column::new("winner_side", |r| r.winner_side.into()),
            Column::new("winner_name", |r| {
                r.winner_name.as_deref().unwrap_or("Unknown").into()
            }),
            Column::new("end_reason", |r| r.end_reason.into()),
            Column::new("start_money_team_a", |r| r.start_money_team_a.into()),
            Column::new("start_money_team_b", |r| r.start_money_team_b.into()),
        ]
    }
}

/// Ported from `node/xlsx/matches-export/players-sheet.ts`.
pub struct PlayersSheet;
impl MultipleMatchExportSheet<AggregatedPlayerRow> for PlayersSheet {}
impl Sheet<AggregatedPlayerRow> for PlayersSheet {
    fn name(&self) -> &'static str {
        "Players"
    }

    fn columns(&self) -> Vec<Column<AggregatedPlayerRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("match_count", |r| r.match_count.into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("team_name", |r| r.team_name.clone().into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("assist_count", |r| r.assist_count.into()),
            Column::new("death_count", |r| r.death_count.into()),
            Column::new("kd", |r| round_number(r.kill_death_ratio, Some(1)).into()),
            Column::new("score", |r| r.score.into()),
            Column::new("mvp", |r| r.mvp_count.into()),
            Column::new("headshot_count", |r| r.headshot_count.into()),
            Column::new("headshot_percentage", |r| {
                round_number(r.headshot_percentage, Some(1)).into()
            }),
            Column::new("HLTV", |r| r.hltv_rating.into()),
            Column::new("HLTV 2.0", |r| r.hltv_rating2.into()),
            Column::new("kast", |r| round_number(r.kast, Some(1)).into()),
            Column::new("damage_health", |r| r.damage_health.into()),
            Column::new("damage_armor", |r| r.damage_armor.into()),
            Column::new("first_kill_count", |r| r.first_kill_count.into()),
            Column::new("first_death_count", |r| r.first_death_count.into()),
            Column::new("adr", |r| {
                round_number(r.average_damage_per_round, Some(1)).into()
            }),
            Column::new("average_time_to_damage", |r| match r.average_time_to_damage {
                Some(v) => round_number(v, None).into(),
                None => CellValue::from(""),
            }),
            Column::new("average_time_to_kill", |r| match r.average_time_to_kill {
                Some(v) => round_number(v, None).into(),
                None => CellValue::from(""),
            }),
            Column::new("utility_damage", |r| r.utility_damage.into()),
            Column::new("enemies_flashed", |r| r.enemies_flashed_count.into()),
            Column::new("rank", |r| r.rank.into()),
            Column::new("wins_count", |r| r.wins_count.into()),
            Column::new("weapon_inspection_count", |r| r.inspect_weapon_count.into()),
            Column::new("deaths_while_inspecting_weapon", |r| {
                r.death_while_inspecting_weapon_count.into()
            }),
            Column::new("1v1", |r| r.vs_one_count.into()),
            Column::new("1v2", |r| r.vs_two_count.into()),
            Column::new("1v3", |r| r.vs_three_count.into()),
            Column::new("1v4", |r| r.vs_four_count.into()),
            Column::new("1v5", |r| r.vs_five_count.into()),
            Column::new("1v1_won", |r| r.vs_one_won_count.into()),
            Column::new("1v2_won", |r| r.vs_two_won_count.into()),
            Column::new("1v3_won", |r| r.vs_three_won_count.into()),
            Column::new("1v4_won", |r| r.vs_four_won_count.into()),
            Column::new("1v5_won", |r| r.vs_five_won_count.into()),
            Column::new("1v1_lost", |r| r.vs_one_lost_count.into()),
            Column::new("1v2_lost", |r| r.vs_two_lost_count.into()),
            Column::new("1v3_lost", |r| r.vs_three_lost_count.into()),
            Column::new("1v4_lost", |r| r.vs_four_lost_count.into()),
            Column::new("1v5_lost", |r| r.vs_five_lost_count.into()),
            Column::new("2k", |r| r.two_kill_count.into()),
            Column::new("3k", |r| r.three_kill_count.into()),
            Column::new("4k", |r| r.four_kill_count.into()),
            Column::new("5k", |r| r.five_kill_count.into()),
            Column::new("bomb_planted_count", |r| r.bomb_planted_count.into()),
            Column::new("bomb_defused_count", |r| r.bomb_defused_count.into()),
            Column::new("hostage_rescued_count", |r| r.hostage_rescued_count.into()),
        ]
    }
}

/// Ported from `node/xlsx/matches-export/kills-sheet.ts`.
pub struct KillsSheet;
impl MultipleMatchExportSheet<MatchesKillRow> for KillsSheet {}
impl Sheet<MatchesKillRow> for KillsSheet {
    fn name(&self) -> &'static str {
        "Kills"
    }

    fn columns(&self) -> Vec<Column<MatchesKillRow>> {
        vec![
            Column::new("match_checksum", |r| r.match_checksum.clone().into()),
            Column::new("round_number", |r| r.round_number.into()),
            Column::new("tick", |r| r.tick.into()),
            Column::new("killer_steam_id", |r| r.killer_steam_id.clone().into()),
            Column::new("killer_name", |r| r.killer_name.clone().into()),
            Column::new("killer_side", |r| r.killer_side.into()),
            Column::new("victim_steam_id", |r| r.victim_steam_id.clone().into()),
            Column::new("victim_name", |r| r.victim_name.clone().into()),
            Column::new("victim_side", |r| r.victim_side.into()),
            Column::new("assister_steam_id", |r| r.assister_steam_id.clone().into()),
            Column::new("assister_name", |r| {
                r.assister_name.as_deref().unwrap_or("").into()
            }),
            Column::new("assister_side", |r| r.assister_side.into()),
            Column::new("weapon_name", |r| r.weapon_name.clone().into()),
            Column::new("penetrated_objects", |r| r.penetrated_objects.into()),
            Column::new("distance", |r| r.distance.into()),
            Column::new("time_to_kill", |r| match r.time_to_kill {
                Some(v) => v.into(),
                None => CellValue::from(""),
            }),
            Column::new("is_headshot", |r| r.is_headshot.into()),
            Column::new("is_assisted_flash", |r| r.is_assisted_flash.into()),
            Column::new("is_trade_kill", |r| r.is_trade_kill.into()),
            Column::new("is_trade_death", |r| r.is_trade_death.into()),
            Column::new("is_no_scope", |r| r.is_no_scope.into()),
            Column::new("is_through_smoke", |r| r.is_through_smoke.into()),
            Column::new("is_killer_airbone", |r| r.is_killer_airborne.into()),
            Column::new("is_victim_airbone", |r| r.is_victim_airborne.into()),
            Column::new("is_killer_blinded", |r| r.is_killer_blinded.into()),
            Column::new("is_victim_blinded", |r| r.is_victim_blinded.into()),
            Column::new("is_killer_controlling_bot", |r| r.is_killer_controlling_bot.into()),
            Column::new("is_victim_controlling_bot", |r| r.is_victim_controlling_bot.into()),
            Column::new("is_assister_controlling_bot", |r| r.is_assister_controlling_bot.into()),
            Column::new("killer_x", |r| r.killer_x.into()),
            Column::new("killer_y", |r| r.killer_y.into()),
            Column::new("killer_z", |r| r.killer_z.into()),
            Column::new("victim_x", |r| r.victim_x.into()),
            Column::new("victim_y", |r| r.victim_y.into()),
            Column::new("victim_z", |r| r.victim_z.into()),
            Column::new("assister_x", |r| r.assister_x.into()),
            Column::new("assister_y", |r| r.assister_y.into()),
            Column::new("assister_z", |r| r.assister_z.into()),
        ]
    }
}

/// Ported from `node/xlsx/matches-export/weapons-sheet.ts`.
pub struct WeaponsSheet;
impl MultipleMatchExportSheet<WeaponExportRow> for WeaponsSheet {}
impl Sheet<WeaponExportRow> for WeaponsSheet {
    fn name(&self) -> &'static str {
        "Weapons"
    }

    fn columns(&self) -> Vec<Column<WeaponExportRow>> {
        vec![
            Column::new("name", |r| r.weapon_name.clone().into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("shot_count", |r| r.shot_count.into()),
            Column::new("hit_count", |r| r.hit_count.into()),
            Column::new("health_damage", |r| r.health_damage.into()),
            Column::new("armor_damage", |r| r.armor_damage.into()),
        ]
    }
}

/// Ported from `node/xlsx/matches-export/clutches-sheet.ts`.
pub struct ClutchesSheet;
impl MultipleMatchExportSheet<MatchesClutchRow> for ClutchesSheet {}
impl Sheet<MatchesClutchRow> for ClutchesSheet {
    fn name(&self) -> &'static str {
        "Clutches"
    }

    fn columns(&self) -> Vec<Column<MatchesClutchRow>> {
        vec![
            Column::new("match_checksum", |r| r.match_checksum.clone().into()),
            Column::new("round_number", |r| r.round_number.into()),
            Column::new("tick", |r| r.tick.into()),
            Column::new("clutcher_steam_id", |r| r.player_steam_id.clone().into()),
            Column::new("clutcher_name", |r| r.player_name.clone().into()),
            Column::new("clutcher_side", |r| r.player_side.into()),
            Column::new("opponent_count", |r| r.opponent_count.into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("has_won", |r| r.has_won.into()),
        ]
    }
}

/// Generates a populated multi-match `Workbook` matching `MatchesXlsxExport.generate()`
/// (`node/xlsx/matches-xlsx-export.ts`), invoking `on_sheet_start` in exact upstream order.
pub fn generate_matches_xlsx_workbook<F>(
    data: &MultipleMatchesExportData,
    selection: &MatchesXlsxSheetsSelection,
    mut on_sheet_start: F,
) -> Result<Workbook, WorkbookError>
where
    F: FnMut(SheetName),
{
    let mut wb = Workbook::new();

    if selection.general {
        on_sheet_start(SheetName::General);
        MatchesSheet.initialize_sheet(&mut wb)?;
        for row in &data.matches {
            MatchesSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.rounds {
        on_sheet_start(SheetName::Rounds);
        RoundsSheet.initialize_sheet(&mut wb)?;
        for row in &data.rounds {
            RoundsSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.players {
        on_sheet_start(SheetName::Players);
        PlayersSheet.initialize_sheet(&mut wb)?;
        for row in &data.players {
            PlayersSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.kills {
        on_sheet_start(SheetName::Kills);
        KillsSheet.initialize_sheet(&mut wb)?;
        for row in &data.kills {
            KillsSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.weapons {
        on_sheet_start(SheetName::Weapons);
        WeaponsSheet.initialize_sheet(&mut wb)?;
        for row in &data.weapons {
            WeaponsSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.clutches {
        on_sheet_start(SheetName::Clutches);
        ClutchesSheet.initialize_sheet(&mut wb)?;
        for row in &data.clutches {
            ClutchesSheet.write_row(&mut wb, row)?;
        }
    }

    Ok(wb)
}
