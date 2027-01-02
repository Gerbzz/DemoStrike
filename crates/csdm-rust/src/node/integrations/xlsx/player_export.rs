// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/clutch-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/economy-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/general-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/maps-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/player-export.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/single-player-export-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/player-export/utility-sheet.ts

use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use super::{CellValue, Column, Sheet};
use super::match_export::MatchClutchRow;
use super::workbook::{Workbook, WorkbookError};
use super::super::settings::MatchesSettings;
use super::super::types::{round_number, sum_by};

/// Single-player XLSX sheet selection (`node/xlsx/player-export/player-export.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerXlsxSheetsSelection {
    #[serde(rename = "general")]
    pub general: bool,
    #[serde(rename = "maps")]
    pub maps: bool,
    #[serde(rename = "clutch")]
    pub clutch: bool,
    #[serde(rename = "economy")]
    pub economy: bool,
    #[serde(rename = "utility")]
    pub utility: bool,
}

impl Default for PlayerXlsxSheetsSelection {
    fn default() -> Self {
        Self {
            general: true,
            maps: true,
            clutch: true,
            economy: true,
            utility: true,
        }
    }
}

/// Export options ported from `player-export/player-export.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerXlsxExportOptions {
    pub steam_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<MatchesSettings>,
    pub output_file_path: PathBuf,
    pub sheets: PlayerXlsxSheetsSelection,
}

/// Player opening duels stats (`common/types/player.ts`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerOpeningDuelsExportStats {
    pub success_percentage: f64,
    pub trade_percentage: f64,
}

/// Player profile stats row (`player-export/general-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SinglePlayerGeneralRow {
    pub steam_id: String,
    pub name: String,
    pub match_count: u32,
    pub won_match_count: u32,
    pub lost_match_count: u32,
    pub tied_match_count: u32,
    pub kill_count: u32,
    pub assist_count: u32,
    pub death_count: u32,
    pub bomb_planted_count: u32,
    pub bomb_defused_count: u32,
    pub hostage_rescued_count: u32,
    pub kill_death_ratio: f64,
    pub mvp_count: u32,
    pub headshot_count: u32,
    pub headshot_percentage: f64,
    pub competitive_rank: i32,
    pub premier_rank: i32,
    pub hltv_rating: f64,
    pub hltv_rating2: f64,
    pub kast: f64,
    pub average_damage_per_round: f64,
    pub average_time_to_damage: Option<f64>,
    pub average_time_to_kill: Option<f64>,
    pub utility_damage: i64,
    pub average_utility_damage_per_round: f64,
    pub wallbang_kill_count: u32,
    pub collateral_kill_count: u32,
    pub average_kills_per_round: f64,
    pub average_deaths_per_round: f64,
    pub opening_duels_stats: PlayerOpeningDuelsExportStats,
    pub one_kill_count: u32,
    pub two_kill_count: u32,
    pub three_kill_count: u32,
    pub four_kill_count: u32,
    pub five_kill_count: u32,
    pub inspect_weapon_count: u32,
    pub death_while_inspecting_weapon_count: u32,
    pub round_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
    pub game_ban_count: u32,
    pub is_community_banned: bool,
    pub vac_ban_count: u32,
    pub last_ban_date: Option<String>,
}

/// Map stats row (`common/types/map-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapStatsRow {
    pub map_name: String,
    pub match_count: u32,
    pub win_count: u32,
    pub lost_count: u32,
    pub tied_count: u32,
    pub round_count: u32,
    pub round_count_as_t: u32,
    pub round_count_as_ct: u32,
    pub round_win_count: u32,
    pub round_lost_count: u32,
    pub round_win_count_as_ct: u32,
    pub round_win_count_as_t: u32,
    pub kill_death_ratio: f64,
    pub average_damages_per_round: f64,
    pub kast: f64,
    pub headshot_percentage: f64,
}

/// Player utility stats (`fetch-players-utility-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerUtilityStatsRow {
    pub steam_id: String,
    pub average_blind_time: f64,
    pub average_enemies_flashed: f64,
    pub average_he_grenade_damage: f64,
    pub average_smokes_thrown_per_match: f64,
}

/// Player economy stats (`fetch-players-economy-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerEconomyStatsRow {
    pub steam_id: String,
    pub average_money_spent_per_round: f64,
    pub eco_count: u32,
    pub semi_eco_count: u32,
    pub force_buy_count: u32,
    pub full_buy_count: u32,
}

/// Aggregated clutch summary row (`player-export/clutch-sheet.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerClutchSummaryRow {
    pub opponent_count: u32,
    pub total_count: usize,
    pub won_count: usize,
    pub lost_count: usize,
    pub average_kill: f64,
    pub win_rate: f64,
    pub save_rate: f64,
}

/// Complete single-player export payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SinglePlayerExportData {
    pub general: SinglePlayerGeneralRow,
    pub maps: Vec<MapStatsRow>,
    pub utility: PlayerUtilityStatsRow,
    pub clutches: Vec<MatchClutchRow>,
    pub economy: Vec<PlayerEconomyStatsRow>,
}

/// Marker trait corresponding to `SinglePlayerExportSheet<RowType>` (`single-player-export-sheet.ts`).
pub trait SinglePlayerExportSheet<RowType>: Sheet<RowType> {}

/// Ported from `node/xlsx/player-export/general-sheet.ts`.
pub struct GeneralSheet;
impl SinglePlayerExportSheet<SinglePlayerGeneralRow> for GeneralSheet {}
impl Sheet<SinglePlayerGeneralRow> for GeneralSheet {
    fn name(&self) -> &'static str {
        "General"
    }

    fn columns(&self) -> Vec<Column<SinglePlayerGeneralRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("match_count", |r| r.match_count.into()),
            Column::new("match_won_count", |r| r.won_match_count.into()),
            Column::new("match_loss_count", |r| r.lost_match_count.into()),
            Column::new("match_tied_count", |r| r.tied_match_count.into()),
            Column::new("kill_count", |r| r.kill_count.into()),
            Column::new("assist_count", |r| r.assist_count.into()),
            Column::new("death_count", |r| r.death_count.into()),
            Column::new("bomb_planted_count", |r| r.bomb_planted_count.into()),
            Column::new("bomb_defused_count", |r| r.bomb_defused_count.into()),
            Column::new("hostage_rescued_count", |r| r.hostage_rescued_count.into()),
            Column::new("kd", |r| round_number(r.kill_death_ratio, Some(1)).into()),
            Column::new("mvp", |r| r.mvp_count.into()),
            Column::new("headshot_count", |r| r.headshot_count.into()),
            Column::new("headshot_percentage", |r| {
                round_number(r.headshot_percentage, Some(1)).into()
            }),
            Column::new("competitive_rank", |r| r.competitive_rank.into()),
            Column::new("premier_rank", |r| r.premier_rank.into()),
            Column::new("HLTV", |r| round_number(r.hltv_rating, Some(2)).into()),
            Column::new("HLTV 2.0", |r| round_number(r.hltv_rating2, Some(2)).into()),
            Column::new("kast", |r| round_number(r.kast, Some(1)).into()),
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
            Column::new("udr", |r| {
                round_number(r.average_utility_damage_per_round, Some(1)).into()
            }),
            Column::new("wallbang_kill_count", |r| r.wallbang_kill_count.into()),
            Column::new("collateral_kill_count", |r| r.collateral_kill_count.into()),
            Column::new("avg_kills_per_round", |r| {
                round_number(r.average_kills_per_round, Some(1)).into()
            }),
            Column::new("avg_deaths_per_round", |r| {
                round_number(r.average_deaths_per_round, Some(1)).into()
            }),
            Column::new("opening_duels_won_percentage", |r| {
                r.opening_duels_stats.success_percentage.into()
            }),
            Column::new("opening_duels_trade_percentage", |r| {
                r.opening_duels_stats.trade_percentage.into()
            }),
            Column::new("1k", |r| r.one_kill_count.into()),
            Column::new("2k", |r| r.two_kill_count.into()),
            Column::new("3k", |r| r.three_kill_count.into()),
            Column::new("4k", |r| r.four_kill_count.into()),
            Column::new("5k", |r| r.five_kill_count.into()),
            Column::new("weapon_inspection_count", |r| r.inspect_weapon_count.into()),
            Column::new("deaths_while_inspecting_weapon", |r| {
                r.death_while_inspecting_weapon_count.into()
            }),
            Column::new("round_count", |r| r.round_count.into()),
            Column::new("round_count_as_ct", |r| r.round_count_as_ct.into()),
            Column::new("round_count_as_t", |r| r.round_count_as_t.into()),
            // Upstream `player-export/general-sheet.ts` defines these three ban columns twice before `last_ban_date`.
            Column::new("game_ban_count", |r| r.game_ban_count.into()),
            Column::new("community_banned", |r| r.is_community_banned.into()),
            Column::new("vac_ban_count", |r| r.vac_ban_count.into()),
            Column::new("game_ban_count", |r| r.game_ban_count.into()),
            Column::new("community_banned", |r| r.is_community_banned.into()),
            Column::new("vac_ban_count", |r| r.vac_ban_count.into()),
            Column::new("last_ban_date", |r| {
                r.last_ban_date.as_deref().unwrap_or("").into()
            }),
        ]
    }
}

/// Ported from `node/xlsx/player-export/maps-sheet.ts`.
pub struct MapsSheet;
impl SinglePlayerExportSheet<MapStatsRow> for MapsSheet {}
impl Sheet<MapStatsRow> for MapsSheet {
    fn name(&self) -> &'static str {
        "Maps"
    }

    fn columns(&self) -> Vec<Column<MapStatsRow>> {
        vec![
            Column::new("name", |r| r.map_name.clone().into()),
            Column::new("match_count", |r| r.match_count.into()),
            Column::new("match_win_count", |r| r.win_count.into()),
            Column::new("match_loss_count", |r| r.lost_count.into()),
            Column::new("match_tie_count", |r| r.tied_count.into()),
            Column::new("round_count", |r| r.round_count.into()),
            Column::new("round_win_count", |r| r.round_win_count.into()),
            Column::new("round_loss_count", |r| r.round_lost_count.into()),
            Column::new("round_count_as_ct", |r| r.round_count_as_ct.into()),
            Column::new("round_win_count_as_ct", |r| r.round_win_count_as_ct.into()),
            Column::new("round_count_as_t", |r| r.round_count_as_t.into()),
            Column::new("round_win_count_as_t", |r| r.round_win_count_as_t.into()),
            Column::new("kd", |r| round_number(r.kill_death_ratio, Some(1)).into()),
            Column::new("adr", |r| {
                round_number(r.average_damages_per_round, Some(1)).into()
            }),
            Column::new("headshot_percentage", |r| {
                round_number(r.headshot_percentage, Some(1)).into()
            }),
            Column::new("kast", |r| round_number(r.kast, Some(1)).into()),
        ]
    }
}

/// Ported from `node/xlsx/player-export/utility-sheet.ts`.
pub struct UtilitySheet;
impl SinglePlayerExportSheet<PlayerUtilityStatsRow> for UtilitySheet {}
impl Sheet<PlayerUtilityStatsRow> for UtilitySheet {
    fn name(&self) -> &'static str {
        "Utility"
    }

    fn columns(&self) -> Vec<Column<PlayerUtilityStatsRow>> {
        vec![
            Column::new("avg_blind_time", |r| r.average_blind_time.into()),
            Column::new("avg_enemies_flashed", |r| r.average_enemies_flashed.into()),
            Column::new("avg_he_grenade_damage", |r| r.average_he_grenade_damage.into()),
            Column::new("avg_smokes_thrown_per_match", |r| {
                r.average_smokes_thrown_per_match.into()
            }),
        ]
    }
}

/// Ported from `node/xlsx/player-export/clutch-sheet.ts`.
pub struct ClutchSheet;
impl SinglePlayerExportSheet<PlayerClutchSummaryRow> for ClutchSheet {}
impl Sheet<PlayerClutchSummaryRow> for ClutchSheet {
    fn name(&self) -> &'static str {
        "Clutch"
    }

    fn columns(&self) -> Vec<Column<PlayerClutchSummaryRow>> {
        vec![
            Column::new("type", |r| {
                if r.opponent_count == 0 {
                    CellValue::from("overall")
                } else {
                    CellValue::String(format!("1v{}", r.opponent_count))
                }
            }),
            Column::new("total_count", |r| r.total_count.into()),
            Column::new("won_count", |r| r.won_count.into()),
            Column::new("lost_count", |r| r.lost_count.into()),
            Column::new("avg_kill_count", |r| r.average_kill.into()),
            Column::new("win_rate (%)", |r| r.win_rate.into()),
            Column::new("save_rate (%)", |r| r.save_rate.into()),
        ]
    }
}

/// Computes the 6 clutch summary rows (`overall`, `1v1`..`1v5`) matching `player-export/clutch-sheet.ts`.
pub fn summarize_player_clutches(all_clutches: &[MatchClutchRow]) -> Vec<PlayerClutchSummaryRow> {
    let mut rows = Vec::with_capacity(6);
    for opponent_count in 0..=5u32 {
        let filtered: Vec<&MatchClutchRow> = if opponent_count > 0 {
            all_clutches
                .iter()
                .filter(|c| c.opponent_count == opponent_count)
                .collect()
        } else {
            all_clutches.iter().collect()
        };
        let total_count = filtered.len();
        let won_count = filtered.iter().filter(|c| c.won).count();
        let lost_clutches: Vec<&&MatchClutchRow> = filtered.iter().filter(|c| !c.won).collect();
        let lost_count = lost_clutches.len();
        let win_rate = round_number((won_count as f64 / total_count as f64) * 100.0, Some(1));
        let save_count = lost_clutches
            .iter()
            .filter(|c| c.has_clutcher_survived)
            .count();
        let save_rate = round_number((save_count as f64 / lost_count as f64) * 100.0, Some(1));
        let kill_count = sum_by(&filtered, |c| c.clutcher_kill_count as f64);
        let average_kill = round_number(kill_count / total_count as f64, Some(1));

        rows.push(PlayerClutchSummaryRow {
            opponent_count,
            total_count,
            won_count,
            lost_count,
            average_kill,
            win_rate,
            save_rate,
        });
    }
    rows
}

/// Ported from `node/xlsx/player-export/economy-sheet.ts`.
pub struct EconomySheet;
impl SinglePlayerExportSheet<PlayerEconomyStatsRow> for EconomySheet {}
impl Sheet<PlayerEconomyStatsRow> for EconomySheet {
    fn name(&self) -> &'static str {
        "Economy"
    }

    fn columns(&self) -> Vec<Column<PlayerEconomyStatsRow>> {
        vec![
            Column::new("avg_money_spent_per_round", |r| {
                round_number(r.average_money_spent_per_round, None).into()
            }),
            Column::new("eco_count", |r| r.eco_count.into()),
            Column::new("semi_eco_count", |r| r.semi_eco_count.into()),
            Column::new("force_buy_count", |r| r.force_buy_count.into()),
            Column::new("full_buy_count", |r| r.full_buy_count.into()),
        ]
    }
}

/// Generates a populated single-player `Workbook` matching `PlayerXlsxExport.generate()`
/// (`node/xlsx/player-export/player-export.ts`).
pub fn generate_player_xlsx_workbook(
    data: &SinglePlayerExportData,
    selection: &PlayerXlsxSheetsSelection,
) -> Result<Workbook, WorkbookError> {
    let mut wb = Workbook::new();

    if selection.general {
        GeneralSheet.initialize_sheet(&mut wb)?;
        GeneralSheet.write_row(&mut wb, &data.general)?;
    }
    if selection.maps {
        MapsSheet.initialize_sheet(&mut wb)?;
        for map in &data.maps {
            MapsSheet.write_row(&mut wb, map)?;
        }
    }
    if selection.utility {
        UtilitySheet.initialize_sheet(&mut wb)?;
        UtilitySheet.write_row(&mut wb, &data.utility)?;
    }
    if selection.clutch {
        ClutchSheet.initialize_sheet(&mut wb)?;
        for row in summarize_player_clutches(&data.clutches) {
            ClutchSheet.write_row(&mut wb, &row)?;
        }
    }
    if selection.economy {
        EconomySheet.initialize_sheet(&mut wb)?;
        for econ in &data.economy {
            EconomySheet.write_row(&mut wb, econ)?;
        }
    }

    Ok(wb)
}
