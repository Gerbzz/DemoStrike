// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/clutch-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/economy-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/maps-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/multiple-player-export-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/players-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/players-xlsx-export.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/rounds-sheet.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/players-export/utility-sheet.ts

use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use super::{CellValue, Column, PlayerSheetName, Sheet};
use super::matches_export::AggregatedPlayerRow;
use super::player_export::{MapStatsRow, PlayerEconomyStatsRow, PlayerUtilityStatsRow};
use super::workbook::{Workbook, WorkbookError};
use super::super::types::round_number;

/// Multi-player XLSX sheet selection flags (`node/xlsx/players-export/players-xlsx-export.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayersXlsxSheetsSelection {
    #[serde(rename = "players")]
    pub players: bool,
    #[serde(rename = "maps")]
    pub maps: bool,
    #[serde(rename = "rounds")]
    pub rounds: bool,
    #[serde(rename = "utility")]
    pub utility: bool,
    #[serde(rename = "clutch")]
    pub clutch: bool,
    #[serde(rename = "economy")]
    pub economy: bool,
}

impl Default for PlayersXlsxSheetsSelection {
    fn default() -> Self {
        Self {
            players: true,
            maps: true,
            rounds: true,
            utility: true,
            clutch: true,
            economy: true,
        }
    }
}

/// Export options ported from `PlayersXlsxExportOptions`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayersXlsxExportOptions {
    pub steam_ids: Vec<String>,
    pub output_file_path: PathBuf,
    pub sheets: PlayersXlsxSheetsSelection,
}

/// Player maps row including `steam_id` (`common/types/map-stats.ts`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerMapsStatsRow {
    pub steam_id: String,
    #[serde(flatten)]
    pub stats: MapStatsRow,
}

/// Player round count row (`fetch-players-round-count-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerRoundCountStatsRow {
    pub steam_id: String,
    pub total_count: u32,
    pub round_count_as_ct: u32,
    pub round_count_as_t: u32,
}

/// Player clutch counts row (`fetch-players-clutch-stats.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerClutchStatsRow {
    pub clutcher_steam_id: String,
    pub total_count: u32,
    pub vs_one_count: u32,
    pub vs_one_won_count: u32,
    pub vs_one_lost_count: u32,
    pub vs_two_count: u32,
    pub vs_two_won_count: u32,
    pub vs_two_lost_count: u32,
    pub vs_three_count: u32,
    pub vs_three_won_count: u32,
    pub vs_three_lost_count: u32,
    pub vs_four_count: u32,
    pub vs_four_won_count: u32,
    pub vs_four_lost_count: u32,
    pub vs_five_count: u32,
    pub vs_five_won_count: u32,
    pub vs_five_lost_count: u32,
}

/// Complete dataset for multi-player XLSX export.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MultiplePlayersExportData {
    pub players: Vec<AggregatedPlayerRow>,
    pub maps: Vec<PlayerMapsStatsRow>,
    pub rounds: Vec<PlayerRoundCountStatsRow>,
    pub utility: Vec<PlayerUtilityStatsRow>,
    pub clutches: Vec<PlayerClutchStatsRow>,
    pub economy: Vec<PlayerEconomyStatsRow>,
}

/// Marker trait corresponding to `MultiplePlayerExportSheet<RowType>` (`multiple-player-export-sheet.ts`).
pub trait MultiplePlayerExportSheet<RowType>: Sheet<RowType> {}

/// Ported from `node/xlsx/players-export/players-sheet.ts`.
pub struct PlayersSheet;
impl MultiplePlayerExportSheet<AggregatedPlayerRow> for PlayersSheet {}
impl Sheet<AggregatedPlayerRow> for PlayersSheet {
    fn name(&self) -> &'static str {
        "Players"
    }

    fn columns(&self) -> Vec<Column<AggregatedPlayerRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("name", |r| r.name.clone().into()),
            Column::new("match_count", |r| r.match_count.into()),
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
            Column::new("rank", |r| r.rank.into()),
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
            Column::new("enemies_flashed", |r| r.enemies_flashed_count.into()),
            Column::new("avg_kills_per_round", |r| {
                round_number(r.average_kills_per_round, Some(1)).into()
            }),
            Column::new("avg_deaths_per_round", |r| {
                round_number(r.average_deaths_per_round, Some(1)).into()
            }),
            Column::new("2k", |r| r.two_kill_count.into()),
            Column::new("3k", |r| r.three_kill_count.into()),
            Column::new("4k", |r| r.four_kill_count.into()),
            Column::new("5k", |r| r.five_kill_count.into()),
            Column::new("game_ban_count", |r| r.game_ban_count.into()),
            Column::new("community_banned", |r| r.is_community_banned.into()),
            Column::new("vac_ban_count", |r| r.vac_ban_count.into()),
            Column::new("last_ban_date", |r| {
                r.last_ban_date.as_deref().unwrap_or("").into()
            }),
        ]
    }
}

/// Ported from `node/xlsx/players-export/maps-sheet.ts`.
pub struct MapsSheet;
impl MultiplePlayerExportSheet<PlayerMapsStatsRow> for MapsSheet {}
impl Sheet<PlayerMapsStatsRow> for MapsSheet {
    fn name(&self) -> &'static str {
        "Maps"
    }

    fn columns(&self) -> Vec<Column<PlayerMapsStatsRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("map", |r| r.stats.map_name.clone().into()),
            Column::new("match_count", |r| r.stats.match_count.into()),
            Column::new("win_count", |r| r.stats.win_count.into()),
            Column::new("lost_count", |r| r.stats.lost_count.into()),
            Column::new("tied_count", |r| r.stats.tied_count.into()),
            Column::new("round_count", |r| r.stats.round_count.into()),
            Column::new("round_count_as_ct", |r| r.stats.round_count_as_ct.into()),
            Column::new("round_count_as_t", |r| r.stats.round_count_as_t.into()),
            Column::new("round_win_count", |r| r.stats.round_win_count.into()),
            Column::new("round_lost_count", |r| r.stats.round_lost_count.into()),
            Column::new("round_win_count_as_ct", |r| {
                r.stats.round_win_count_as_ct.into()
            }),
            Column::new("round_win_count_as_t", |r| r.stats.round_win_count_as_t.into()),
            Column::new("kd", |r| round_number(r.stats.kill_death_ratio, Some(1)).into()),
            Column::new("hs_percentage", |r| {
                round_number(r.stats.headshot_percentage, Some(1)).into()
            }),
            Column::new("kast", |r| round_number(r.stats.kast, Some(1)).into()),
            Column::new("avg_damages_per_round", |r| {
                round_number(r.stats.average_damages_per_round, None).into()
            }),
        ]
    }
}

/// Ported from `node/xlsx/players-export/rounds-sheet.ts`.
pub struct RoundsSheet;
impl MultiplePlayerExportSheet<PlayerRoundCountStatsRow> for RoundsSheet {}
impl Sheet<PlayerRoundCountStatsRow> for RoundsSheet {
    fn name(&self) -> &'static str {
        "Rounds"
    }

    fn columns(&self) -> Vec<Column<PlayerRoundCountStatsRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("total_count", |r| r.total_count.into()),
            Column::new("round_count_as_ct", |r| r.round_count_as_ct.into()),
            Column::new("round_count_as_t", |r| r.round_count_as_t.into()),
        ]
    }
}

/// Ported from `node/xlsx/players-export/utility-sheet.ts`.
pub struct UtilitySheet;
impl MultiplePlayerExportSheet<PlayerUtilityStatsRow> for UtilitySheet {}
impl Sheet<PlayerUtilityStatsRow> for UtilitySheet {
    fn name(&self) -> &'static str {
        "Utility"
    }

    fn columns(&self) -> Vec<Column<PlayerUtilityStatsRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
            Column::new("avg_blind_time", |r| r.average_blind_time.into()),
            Column::new("avg_enemies_flashed", |r| r.average_enemies_flashed.into()),
            Column::new("avg_he_grenade_damage", |r| r.average_he_grenade_damage.into()),
            Column::new("avg_smokes_thrown_per_match", |r| {
                r.average_smokes_thrown_per_match.into()
            }),
        ]
    }
}

/// Ported from `node/xlsx/players-export/clutch-sheet.ts`.
pub struct ClutchSheet;
impl MultiplePlayerExportSheet<PlayerClutchStatsRow> for ClutchSheet {}
impl Sheet<PlayerClutchStatsRow> for ClutchSheet {
    fn name(&self) -> &'static str {
        "Clutch"
    }

    fn columns(&self) -> Vec<Column<PlayerClutchStatsRow>> {
        vec![
            Column::new("steam_id", |r| r.clutcher_steam_id.clone().into()),
            Column::new("clutch_count", |r| r.total_count.into()),
            Column::new("1v5_count", |r| r.vs_five_count.into()),
            Column::new("1v5_won_count", |r| r.vs_five_won_count.into()),
            Column::new("1v5_lost_count", |r| r.vs_five_lost_count.into()),
            Column::new("1v4_count", |r| r.vs_four_count.into()),
            Column::new("1v4_won_count", |r| r.vs_four_won_count.into()),
            Column::new("1v4_lost_count", |r| r.vs_four_lost_count.into()),
            Column::new("1v3_count", |r| r.vs_three_count.into()),
            Column::new("1v3_won_count", |r| r.vs_three_won_count.into()),
            Column::new("1v3_lost_count", |r| r.vs_three_lost_count.into()),
            Column::new("1v2_count", |r| r.vs_two_count.into()),
            Column::new("1v2_won_count", |r| r.vs_two_won_count.into()),
            Column::new("1v2_lost_count", |r| r.vs_two_lost_count.into()),
            Column::new("1v1_count", |r| r.vs_one_count.into()),
            Column::new("1v1_won_count", |r| r.vs_one_won_count.into()),
            Column::new("1v1_lost_count", |r| r.vs_one_lost_count.into()),
        ]
    }
}

/// Ported from `node/xlsx/players-export/economy-sheet.ts`.
pub struct EconomySheet;
impl MultiplePlayerExportSheet<PlayerEconomyStatsRow> for EconomySheet {}
impl Sheet<PlayerEconomyStatsRow> for EconomySheet {
    fn name(&self) -> &'static str {
        "Economy"
    }

    fn columns(&self) -> Vec<Column<PlayerEconomyStatsRow>> {
        vec![
            Column::new("steam_id", |r| r.steam_id.clone().into()),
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

/// Generates a populated multi-player `Workbook` matching `PlayersXlsxExport.generate()`
/// (`node/xlsx/players-export/players-xlsx-export.ts`).
pub fn generate_players_xlsx_workbook<F>(
    data: &MultiplePlayersExportData,
    selection: &PlayersXlsxSheetsSelection,
    mut on_sheet_start: F,
) -> Result<Workbook, WorkbookError>
where
    F: FnMut(PlayerSheetName),
{
    let mut wb = Workbook::new();

    if selection.players {
        on_sheet_start(PlayerSheetName::Players);
        PlayersSheet.initialize_sheet(&mut wb)?;
        for row in &data.players {
            PlayersSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.maps {
        on_sheet_start(PlayerSheetName::Maps);
        MapsSheet.initialize_sheet(&mut wb)?;
        for row in &data.maps {
            MapsSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.rounds {
        on_sheet_start(PlayerSheetName::Rounds);
        RoundsSheet.initialize_sheet(&mut wb)?;
        for row in &data.rounds {
            RoundsSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.utility {
        on_sheet_start(PlayerSheetName::Utility);
        UtilitySheet.initialize_sheet(&mut wb)?;
        for row in &data.utility {
            UtilitySheet.write_row(&mut wb, row)?;
        }
    }
    if selection.clutch {
        on_sheet_start(PlayerSheetName::Clutch);
        ClutchSheet.initialize_sheet(&mut wb)?;
        for row in &data.clutches {
            ClutchSheet.write_row(&mut wb, row)?;
        }
    }
    if selection.economy {
        on_sheet_start(PlayerSheetName::Economy);
        EconomySheet.initialize_sheet(&mut wb)?;
        for row in &data.economy {
            EconomySheet.write_row(&mut wb, row)?;
        }
    }

    Ok(wb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::match_export::{
        self, FlashbangMatrixRow, MatchClutchRow, MatchXlsxSheetsSelection, SingleMatchExportData,
        generate_match_xlsx_workbook,
    };
    use super::super::matches_export::{
        self, MatchesXlsxSheetsSelection, MultipleMatchesExportData, generate_matches_xlsx_workbook,
    };
    use super::super::player_export::{
        self, PlayerOpeningDuelsExportStats, PlayerXlsxSheetsSelection, SinglePlayerExportData,
        SinglePlayerGeneralRow, generate_player_xlsx_workbook, summarize_player_clutches,
    };
    use super::super::SheetName;
    use super::super::super::types::{TEAM_CT, TEAM_T};

    #[test]
    fn all_xlsx_sheet_schemas_have_exact_upstream_column_counts_and_names() {
        assert_eq!(match_export::GeneralSheet.column_names().len(), 22);
        assert_eq!(match_export::RoundsSheet.column_names().len(), 16);
        assert_eq!(match_export::PlayersSheet.column_names().len(), 50);
        assert_eq!(match_export::KillsSheet.column_names().len(), 37);
        assert_eq!(match_export::WeaponsSheet.column_names().len(), 6);
        assert_eq!(match_export::WeaponsSheet.column_names()[0], "weapon_name");
        assert_eq!(match_export::ClutchesSheet.column_names().len(), 7);
        assert_eq!(match_export::PlayersFlashbangMatrixSheet.column_names().len(), 0);

        assert_eq!(matches_export::MatchesSheet.column_names().len(), 22);
        assert_eq!(matches_export::RoundsSheet.column_names().len(), 15);
        assert_eq!(matches_export::PlayersSheet.column_names().len(), 50);
        assert_eq!(matches_export::KillsSheet.column_names().len(), 38);
        assert_eq!(matches_export::WeaponsSheet.column_names().len(), 6);
        assert_eq!(matches_export::WeaponsSheet.column_names()[0], "name");
        assert_eq!(matches_export::ClutchesSheet.column_names().len(), 9);

        assert_eq!(player_export::GeneralSheet.column_names().len(), 49);
        assert_eq!(player_export::MapsSheet.column_names().len(), 16);
        assert_eq!(player_export::UtilitySheet.column_names().len(), 4);
        assert_eq!(player_export::ClutchSheet.column_names().len(), 7);
        assert_eq!(player_export::EconomySheet.column_names().len(), 5);

        assert_eq!(PlayersSheet.column_names().len(), 33);
        assert_eq!(MapsSheet.column_names().len(), 17);
        assert_eq!(RoundsSheet.column_names().len(), 4);
        assert_eq!(UtilitySheet.column_names().len(), 5);
        assert_eq!(ClutchSheet.column_names().len(), 17);
        assert_eq!(EconomySheet.column_names().len(), 6);
    }

    #[test]
    fn match_player_and_multi_exports_generate_complete_workbooks() {
        let single_match = SingleMatchExportData {
            checksum: "chk1".to_string(),
            name: "mirage".to_string(),
            demo_file_path: "/demos/mirage.dem".to_string(),
            date: "2026-02-10T12:00:00.000Z".to_string(),
            source: "valve".to_string(),
            map_name: "de_mirage".to_string(),
            server_name: "Valve EU".to_string(),
            client_name: "GOTV".to_string(),
            duration: 2100.0,
            tickrate: 64.0,
            tick_count: 134_400,
            frame_rate: 64.0,
            team_a_name: "CT".to_string(),
            team_b_name: "T".to_string(),
            team_a_score: 13,
            team_b_score: 10,
            kill_count: 140,
            assist_count: 30,
            death_count: 140,
            bomb_planted_count: 12,
            bomb_defused_count: 4,
            clutches: vec![MatchClutchRow {
                round_number: 10,
                clutcher_steam_id: "76561198000000001".to_string(),
                clutcher_name: "ClutchKing".to_string(),
                side: TEAM_CT,
                won: true,
                opponent_count: 2,
                clutcher_kill_count: 2,
                has_clutcher_survived: true,
            }],
            rounds: vec![],
            players: vec![],
            kills: vec![],
            weapons: vec![],
            flashbang_matrix: vec![
                FlashbangMatrixRow {
                    flasher_steam_id: "1".to_string(),
                    flasher_name: "Alice".to_string(),
                    flasher_team_side: TEAM_CT,
                    flashed_steam_id: "1".to_string(),
                    flashed_name: "Alice".to_string(),
                    flashed_team_side: TEAM_CT,
                    duration: 0.0,
                },
                FlashbangMatrixRow {
                    flasher_steam_id: "1".to_string(),
                    flasher_name: "Alice".to_string(),
                    flasher_team_side: TEAM_CT,
                    flashed_steam_id: "2".to_string(),
                    flashed_name: "Bob".to_string(),
                    flashed_team_side: TEAM_T,
                    duration: 4.5,
                },
                FlashbangMatrixRow {
                    flasher_steam_id: "2".to_string(),
                    flasher_name: "Bob".to_string(),
                    flasher_team_side: TEAM_T,
                    flashed_steam_id: "1".to_string(),
                    flashed_name: "Alice".to_string(),
                    flashed_team_side: TEAM_CT,
                    duration: 2.1,
                },
                FlashbangMatrixRow {
                    flasher_steam_id: "2".to_string(),
                    flasher_name: "Bob".to_string(),
                    flasher_team_side: TEAM_T,
                    flashed_steam_id: "2".to_string(),
                    flashed_name: "Bob".to_string(),
                    flashed_team_side: TEAM_T,
                    duration: 0.0,
                },
            ],
        };

        let wb = generate_match_xlsx_workbook(&single_match, &MatchXlsxSheetsSelection::default())
            .expect("match wb");
        assert_eq!(
            wb.sheet_names(),
            vec![
                "General",
                "Rounds",
                "Players",
                "Kills",
                "Weapons",
                "Players Flashbang matrix",
                "Clutches",
            ]
        );
        let matrix_xml = wb.get_sheet_xml("Players Flashbang matrix").expect("matrix");
        assert!(matrix_xml.contains("Flasher/Flashed"));
        assert!(matrix_xml.contains("4.5"));

        // Verify clutch summary aggregation (overall + 1v1..1v5)
        let summaries = summarize_player_clutches(&[
            MatchClutchRow {
                round_number: 1,
                clutcher_steam_id: "1".into(),
                clutcher_name: "P".into(),
                side: TEAM_CT,
                won: true,
                opponent_count: 1,
                clutcher_kill_count: 1,
                has_clutcher_survived: true,
            },
            MatchClutchRow {
                round_number: 2,
                clutcher_steam_id: "1".into(),
                clutcher_name: "P".into(),
                side: TEAM_CT,
                won: false,
                opponent_count: 1,
                clutcher_kill_count: 0,
                has_clutcher_survived: true,
            },
        ]);
        assert_eq!(summaries.len(), 6);
        assert_eq!(summaries[0].total_count, 2);
        assert_eq!(summaries[0].win_rate, 50.0);
        assert_eq!(summaries[0].save_rate, 100.0);
        assert_eq!(summaries[1].opponent_count, 1);
        assert_eq!(summaries[1].average_kill, 0.5);
        assert_eq!(summaries[5].win_rate, 0.0);

        // Verify single player workbook
        let player_data = SinglePlayerExportData {
            general: SinglePlayerGeneralRow {
                steam_id: "1".into(),
                name: "Alice".into(),
                match_count: 10,
                won_match_count: 6,
                lost_match_count: 3,
                tied_match_count: 1,
                kill_count: 200,
                assist_count: 40,
                death_count: 150,
                bomb_planted_count: 15,
                bomb_defused_count: 5,
                hostage_rescued_count: 0,
                kill_death_ratio: 1.333,
                mvp_count: 22,
                headshot_count: 100,
                headshot_percentage: 50.0,
                competitive_rank: 14,
                premier_rank: 18500,
                hltv_rating: 1.184,
                hltv_rating2: 1.216,
                kast: 74.25,
                average_damage_per_round: 88.45,
                average_time_to_damage: Some(412.6),
                average_time_to_kill: None,
                utility_damage: 900,
                average_utility_damage_per_round: 4.5,
                wallbang_kill_count: 4,
                collateral_kill_count: 1,
                average_kills_per_round: 0.86,
                average_deaths_per_round: 0.65,
                opening_duels_stats: PlayerOpeningDuelsExportStats {
                    success_percentage: 55.0,
                    trade_percentage: 20.0,
                },
                one_kill_count: 50,
                two_kill_count: 20,
                three_kill_count: 6,
                four_kill_count: 1,
                five_kill_count: 0,
                inspect_weapon_count: 30,
                death_while_inspecting_weapon_count: 1,
                round_count: 230,
                round_count_as_ct: 115,
                round_count_as_t: 115,
                game_ban_count: 0,
                is_community_banned: false,
                vac_ban_count: 0,
                last_ban_date: None,
            },
            maps: vec![],
            utility: PlayerUtilityStatsRow {
                steam_id: "1".into(),
                average_blind_time: 2.4,
                average_enemies_flashed: 1.2,
                average_he_grenade_damage: 14.5,
                average_smokes_thrown_per_match: 7.3,
            },
            clutches: vec![],
            economy: vec![],
        };
        let player_wb =
            generate_player_xlsx_workbook(&player_data, &PlayerXlsxSheetsSelection::default())
                .expect("player wb");
        assert_eq!(
            player_wb.sheet_names(),
            vec!["General", "Maps", "Utility", "Clutch", "Economy"]
        );

        // Verify multi-match and multi-player sheet generation callbacks & order
        let mut match_callbacks = Vec::new();
        let multi_match_wb = generate_matches_xlsx_workbook(
            &MultipleMatchesExportData::default(),
            &MatchesXlsxSheetsSelection::default(),
            |name| match_callbacks.push(name),
        )
        .expect("matches wb");
        assert_eq!(
            match_callbacks,
            vec![
                SheetName::General,
                SheetName::Rounds,
                SheetName::Players,
                SheetName::Kills,
                SheetName::Weapons,
                SheetName::Clutches,
            ]
        );
        assert_eq!(multi_match_wb.sheet_names().len(), 6);

        let mut player_callbacks = Vec::new();
        let multi_players_wb = generate_players_xlsx_workbook(
            &MultiplePlayersExportData::default(),
            &PlayersXlsxSheetsSelection::default(),
            |name| player_callbacks.push(name),
        )
        .expect("players wb");
        assert_eq!(
            player_callbacks,
            vec![
                PlayerSheetName::Players,
                PlayerSheetName::Maps,
                PlayerSheetName::Rounds,
                PlayerSheetName::Utility,
                PlayerSheetName::Clutch,
                PlayerSheetName::Economy,
            ]
        );
        assert_eq!(multi_players_wb.sheet_names().len(), 6);
    }
}
