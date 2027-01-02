// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-xlsx-export.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/clutches-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/general-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/kills-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/players-flashbang-matrix-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/players-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/rounds-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/single-match-export-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/match-export/weapons-sheet.ts

use std::path::PathBuf;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use super::{CellValue, Column, Sheet};
use super::workbook::{Workbook, WorkbookError};
use super::super::types::{PlayerColor, TeamNumber, player_color_to_string, round_number};

/// Single-match XLSX sheet selection flags (`node/xlsx/match-xlsx-export.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchXlsxSheetsSelection {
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
    #[serde(rename = "players-flashbang-matrix")]
    pub players_flashbang_matrix: bool,
}

impl Default for MatchXlsxSheetsSelection {
    fn default() -> Self {
        Self {
            general: true,
            players: true,
            rounds: true,
            kills: true,
            weapons: true,
            clutches: true,
            players_flashbang_matrix: true,
        }
    }
}

/// Export options ported from `MatchXlsxExportOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchXlsxExportOptions {
    pub checksum: String,
    pub output_file_path: PathBuf,
    pub sheets: MatchXlsxSheetsSelection,
}

/// Clutch row for single-match export (`match-export/clutches-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchClutchRow {
    pub round_number: u32,
    pub clutcher_steam_id: String,
    pub clutcher_name: String,
    pub side: TeamNumber,
    pub won: bool,
    pub opponent_count: u32,
    pub clutcher_kill_count: u32,
    #[serde(default)]
    pub has_clutcher_survived: bool,
}

/// Round row for single-match export (`match-export/rounds-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchRoundRow {
    pub number: u32,
    pub start_tick: i64,
    pub freezetime_end_tick: i64,
    pub end_tick: i64,
    pub duration: f64,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub team_a_side: TeamNumber,
    pub team_b_side: TeamNumber,
    pub winner_side: TeamNumber,
    pub winner_team_name: Option<String>,
    pub end_reason: i32,
    pub team_a_start_money: i32,
    pub team_b_start_money: i32,
    pub team_a_equipment_value: i32,
    pub team_b_equipment_value: i32,
}

/// Kill row for single-match export (`match-export/kills-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchKillRow {
    pub round_number: u32,
    pub tick: i64,
    pub killer_steam_id: String,
    pub killer_name: String,
    pub killer_side: TeamNumber,
    pub victim_steam_id: String,
    pub victim_name: String,
    pub victim_side: TeamNumber,
    pub assister_steam_id: String,
    pub assister_name: String,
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

/// Player row for single-match export (`match-export/players-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchPlayerExportRow {
    pub steam_id: String,
    pub name: String,
    pub team_name: String,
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
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub utility_damage: i64,
    pub enemies_flashed_count: u32,
    pub rank: i32,
    pub old_rank: i32,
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
    pub color: PlayerColor,
}

/// Weapon row shared by single-match and multi-match exports (`fetch-weapons-rows.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponExportRow {
    pub weapon_name: String,
    pub kill_count: u32,
    pub shot_count: u32,
    pub hit_count: u32,
    pub health_damage: i64,
    pub armor_damage: i64,
}

/// Flashbang matrix cell row (`common/types/flashbang-matrix-row.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlashbangMatrixRow {
    pub flasher_steam_id: String,
    pub flasher_name: String,
    pub flasher_team_side: TeamNumber,
    pub flashed_steam_id: String,
    pub flashed_name: String,
    pub flashed_team_side: TeamNumber,
    pub duration: f64,
}

/// General match metadata for `match-export/general-sheet.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SingleMatchExportData {
    pub checksum: String,
    pub name: String,
    pub demo_file_path: String,
    pub date: String,
    pub source: String,
    pub map_name: String,
    pub server_name: String,
    pub client_name: String,
    pub duration: f64,
    pub tickrate: f64,
    pub tick_count: i64,
    pub frame_rate: f64,
    pub team_a_name: String,
    pub team_b_name: String,
    pub team_a_score: i32,
    pub team_b_score: i32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub bomb_planted_count: usize,
    pub bomb_defused_count: usize,
    pub clutches: Vec<MatchClutchRow>,
    pub rounds: Vec<MatchRoundRow>,
    pub players: Vec<MatchPlayerExportRow>,
    pub kills: Vec<MatchKillRow>,
    pub weapons: Vec<WeaponExportRow>,
    pub flashbang_matrix: Vec<FlashbangMatrixRow>,
}

fn parse_match_date(date_str: &str) -> CellValue {
    if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
        return CellValue::Date(dt.with_timezone(&Utc).date_naive());
    }
    if let Ok(d) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
        return CellValue::Date(d);
    }
    CellValue::String(date_str.to_string())
}

/// Marker trait corresponding to `SingleMatchExportSheet<RowType>` (`single-match-export-sheet.ts`).
pub trait SingleMatchExportSheet<RowType>: Sheet<RowType> {}

/// Ported from `node/xlsx/match-export/general-sheet.ts`.
pub struct GeneralSheet;
impl SingleMatchExportSheet<SingleMatchExportData> for GeneralSheet {}
impl Sheet<SingleMatchExportData> for GeneralSheet {
    fn name(&self) -> &'static str {
        "General"
    }

    fn columns(&self) -> Vec<Column<SingleMatchExportData>> {
        vec![
            Column::new("checksum", |r| r.checksum.clone().into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("demo_path", |r| r.demo_file_path.clone().into()),
            Column::new("date", |r| parse_match_date(&r.date)),
            Column::new("source", |r| r.source.clone().into()),
            Column::new("map", |r| r.map_name.clone().into()),
            Column::new("server_name", |r| r.server_name.clone().into()),
            Column::new("clientname", |r| r.client_name.clone().into()),
            Column::new("duration", |r| r.duration.into()),
            Column::new("tickrate", |r| r.tickrate.into()),
            Column::new("tick_count", |r| r.tick_count.into()),
            Column::new("frame_rate", |r| r.frame_rate.into()),
            Column::new("name_team_a", |r| r.team_a_name.clone().into()),
            Column::new("name_team_b", |r| r.team_b_name.clone().into()),
            Column::new("score_team_a", |r| r.team_a_score.into()),
            Column::new("score_team_b", |r| r.team_b_score.into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("assist_count", |r| r.assist_count.into()),
            Column::new("death_count", |r| r.death_count.into()),
            Column::new("bomb_planted_count", |r| r.bomb_planted_count.into()),
            Column::new("bomb_defused_count", |r| r.bomb_defused_count.into()),
            Column::new("clutch_count", |r| r.clutches.len().into()),
        ]
    }
}

/// Ported from `node/xlsx/match-export/rounds-sheet.ts`.
pub struct RoundsSheet;
impl SingleMatchExportSheet<MatchRoundRow> for RoundsSheet {}
impl Sheet<MatchRoundRow> for RoundsSheet {
    fn name(&self) -> &'static str {
        "Rounds"
    }

    fn columns(&self) -> Vec<Column<MatchRoundRow>> {
        vec![
            Column::new("number", |r| r.number.into()),
            Column::new("start_tick", |r| r.start_tick.into()),
            Column::new("freeze_time_end_tick", |r| r.freezetime_end_tick.into()),
            Column::new("end_tick", |r| r.end_tick.into()),
            Column::new("duration", |r| r.duration.into()),
            Column::new("score_team_a", |r| r.team_a_score.into()),
            Column::new("score_team_b", |r| r.team_b_score.into()),
            Column::new("team_a_side", |r| r.team_a_side.into()),
            Column::new("team_b_side", |r| r.team_b_side.into()),
            Column::new("winner_side", |r| r.winner_side.into()),
            Column::new("winner_name", |r| {
                r.winner_team_name
                    .as_deref()
                    .unwrap_or("Unknown")
                    .into()
            }),
            Column::new("end_reason", |r| r.end_reason.into()),
            Column::new("start_money_team_a", |r| r.team_a_start_money.into()),
            Column::new("start_money_team_b", |r| r.team_b_start_money.into()),
            Column::new("team_a_equipment_value", |r| r.team_a_equipment_value.into()),
            Column::new("team_b_equipment_value", |r| r.team_b_equipment_value.into()),
        ]
    }
}

/// Ported from `node/xlsx/match-export/players-sheet.ts`.
pub struct PlayersSheet;
impl SingleMatchExportSheet<MatchPlayerExportRow> for PlayersSheet {}
impl Sheet<MatchPlayerExportRow> for PlayersSheet {
    fn name(&self) -> &'static str {
        "Players"
    }

    fn columns(&self) -> Vec<Column<MatchPlayerExportRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("team_name", |r| r.team_name.clone().into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("assist_count", |r| r.assist_count.into()),
            Column::new("death_count", |r| r.death_count.into()),
            Column::new("kd", |r| r.kill_death_ratio.into()),
            Column::new("score", |r| r.score.into()),
            Column::new("mvp", |r| r.mvp_count.into()),
            Column::new("headshot_count", |r| r.headshot_count.into()),
            Column::new("headshot_percentage", |r| r.headshot_percentage.into()),
            Column::new("HLTV", |r| r.hltv_rating.into()),
            Column::new("HLTV 2.0", |r| r.hltv_rating2.into()),
            Column::new("kast", |r| r.kast.into()),
            Column::new("damage_health", |r| r.damage_health.into()),
            Column::new("damage_armor", |r| r.damage_armor.into()),
            Column::new("first_kill_count", |r| r.first_kill_count.into()),
            Column::new("first_death_count", |r| r.first_death_count.into()),
            Column::new("adr", |r| r.average_damage_per_round.into()),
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
            Column::new("old_rank", |r| r.old_rank.into()),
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
            Column::new("color", |r| player_color_to_string(r.color).into()),
        ]
    }
}

/// Ported from `node/xlsx/match-export/kills-sheet.ts`.
pub struct KillsSheet;
impl SingleMatchExportSheet<MatchKillRow> for KillsSheet {}
impl Sheet<MatchKillRow> for KillsSheet {
    fn name(&self) -> &'static str {
        "Kills"
    }

    fn columns(&self) -> Vec<Column<MatchKillRow>> {
        vec![
            Column::new("round_number", |r| r.round_number.into()),
            Column::new("tick", |r| r.tick.into()),
            Column::new("killer_steam_id", |r| r.killer_steam_id.clone().into()),
            Column::new("killer_name", |r| r.killer_name.clone().into()),
            Column::new("killer_side", |r| r.killer_side.into()),
            Column::new("victim_steam_id", |r| r.victim_steam_id.clone().into()),
            Column::new("victim_name", |r| r.victim_name.clone().into()),
            Column::new("victim_side", |r| r.victim_side.into()),
            Column::new("assister_steam_id", |r| r.assister_steam_id.clone().into()),
            Column::new("assister_name", |r| r.assister_name.clone().into()),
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

/// Ported from `node/xlsx/match-export/weapons-sheet.ts`.
pub struct WeaponsSheet;
impl SingleMatchExportSheet<WeaponExportRow> for WeaponsSheet {}
impl Sheet<WeaponExportRow> for WeaponsSheet {
    fn name(&self) -> &'static str {
        "Weapons"
    }

    fn columns(&self) -> Vec<Column<WeaponExportRow>> {
        vec![
            Column::new("weapon_name", |r| r.weapon_name.clone().into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("shot_count", |r| r.shot_count.into()),
            Column::new("hit_count", |r| r.hit_count.into()),
            Column::new("health_damage", |r| r.health_damage.into()),
            Column::new("armor_damage", |r| r.armor_damage.into()),
        ]
    }
}

/// Ported from `node/xlsx/match-export/clutches-sheet.ts`.
pub struct ClutchesSheet;
impl SingleMatchExportSheet<MatchClutchRow> for ClutchesSheet {}
impl Sheet<MatchClutchRow> for ClutchesSheet {
    fn name(&self) -> &'static str {
        "Clutches"
    }

    fn columns(&self) -> Vec<Column<MatchClutchRow>> {
        vec![
            Column::new("round_number", |r| r.round_number.into()),
            Column::new("steam_id", |r| r.clutcher_steam_id.clone().into()),
            Column::new("name", |r| r.clutcher_name.clone().into()),
            Column::new("side", |r| r.side.into()),
            Column::new("has_won", |r| r.won.into()),
            Column::new("opponent_count", |r| r.opponent_count.into()),
            Column::new("kill_count", |r| r.clutcher_kill_count.into()),
        ]
    }
}

/// Ported from `node/xlsx/match-export/players-flashbang-matrix-sheet.ts`.
pub struct PlayersFlashbangMatrixSheet;
impl SingleMatchExportSheet<FlashbangMatrixRow> for PlayersFlashbangMatrixSheet {}
impl Sheet<FlashbangMatrixRow> for PlayersFlashbangMatrixSheet {
    fn name(&self) -> &'static str {
        "Players Flashbang matrix"
    }

    fn columns(&self) -> Vec<Column<FlashbangMatrixRow>> {
        Vec::new()
    }
}

impl PlayersFlashbangMatrixSheet {
    pub fn write_matrix(
        &self,
        workbook: &mut Workbook,
        rows: &[FlashbangMatrixRow],
    ) -> Result<(), WorkbookError> {
        self.initialize_sheet(workbook)?;

        let mut player_steam_ids: Vec<&str> = Vec::new();
        let mut player_names: Vec<&str> = Vec::new();
        for row in rows {
            if !player_steam_ids.contains(&row.flasher_steam_id.as_str()) {
                player_steam_ids.push(row.flasher_steam_id.as_str());
            }
            if !player_names.contains(&row.flasher_name.as_str()) {
                player_names.push(row.flasher_name.as_str());
            }
        }

        let mut header = Vec::with_capacity(player_names.len() + 1);
        header.push(CellValue::from("Flasher/Flashed"));
        for name in &player_names {
            header.push(CellValue::from(*name));
        }
        self.write_cells(workbook, &header)?;

        for &flasher_steam_id in &player_steam_ids {
            let flashed_rows: Vec<&FlashbangMatrixRow> = rows
                .iter()
                .filter(|r| r.flasher_steam_id == flasher_steam_id)
                .collect();
            let Some(first) = flashed_rows.first() else {
                continue;
            };
            let mut cells = Vec::with_capacity(player_steam_ids.len() + 1);
            cells.push(CellValue::from(first.flasher_name.as_str()));
            for &flashed_steam_id in &player_steam_ids {
                let duration = flashed_rows
                    .iter()
                    .find(|r| r.flashed_steam_id == flashed_steam_id)
                    .map(|r| r.duration.to_string())
                    .unwrap_or_else(|| "0".to_string());
                cells.push(CellValue::String(duration));
            }
            self.write_cells(workbook, &cells)?;
        }

        Ok(())
    }
}

/// Generates a populated single-match `Workbook` matching `MatchXlsxExport.generate()`
/// (`node/xlsx/match-xlsx-export.ts`).
pub fn generate_match_xlsx_workbook(
    match_data: &SingleMatchExportData,
    selection: &MatchXlsxSheetsSelection,
) -> Result<Workbook, WorkbookError> {
    let mut wb = Workbook::new();

    if selection.general {
        GeneralSheet.initialize_sheet(&mut wb)?;
        GeneralSheet.write_row(&mut wb, match_data)?;
    }
    if selection.rounds {
        RoundsSheet.initialize_sheet(&mut wb)?;
        for round in &match_data.rounds {
            RoundsSheet.write_row(&mut wb, round)?;
        }
    }
    if selection.players {
        PlayersSheet.initialize_sheet(&mut wb)?;
        for player in &match_data.players {
            PlayersSheet.write_row(&mut wb, player)?;
        }
    }
    if selection.kills {
        KillsSheet.initialize_sheet(&mut wb)?;
        for kill in &match_data.kills {
            KillsSheet.write_row(&mut wb, kill)?;
        }
    }
    if selection.weapons {
        WeaponsSheet.initialize_sheet(&mut wb)?;
        for weapon in &match_data.weapons {
            WeaponsSheet.write_row(&mut wb, weapon)?;
        }
    }
    if selection.players_flashbang_matrix {
        PlayersFlashbangMatrixSheet.write_matrix(&mut wb, &match_data.flashbang_matrix)?;
    }
    if selection.clutches {
        ClutchesSheet.initialize_sheet(&mut wb)?;
        for clutch in &match_data.clutches {
            ClutchesSheet.write_row(&mut wb, clutch)?;
        }
    }

    Ok(wb)
}
