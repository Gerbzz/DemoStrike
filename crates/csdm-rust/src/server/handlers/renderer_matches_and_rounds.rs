// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/delete-matches-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-match-chat-messages-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-chat-messages-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-json-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-xlsx-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-2d-viewer-data-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-map-bomb-damage-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-by-checksum-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-duels-matrix-rows-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-flashbang-matrix-rows-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-grenades-throw-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-heatmap-points-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-matches-table-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/generate-match-positions-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-comment-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-match-demo-location-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-team-names-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-type-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/round/update-round-comment-handler.ts

use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::error::{handle_error, ErrorCode, HandlerResult, RuntimeError};
use super::runtime::HandlerRuntime;
use super::types::{
    is_defuse_map_from_name, ChatMessage, Coordinates, DemoSource, DemoType,
    ExportToXlsxOutputType, ExportToXlsxProgressPayload, ExportToXlsxSuccessPayload, Game,
    GrenadeName, GrenadeThrow, HeatmapEvent, MapBombDamage, MatchFilters, MatchHeatmapFilter,
    Point, ServerPushMessage, ServerPushMessageName, TeamNamesPerChecksum,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/delete-matches-handler.ts
pub fn delete_matches_handler(
    runtime: &mut impl HandlerRuntime,
    checksums: Vec<String>,
) -> HandlerResult<()> {
    runtime
        .delete_matches_by_checksums(&checksums)
        .map_err(|err| handle_error(&err, "Error while deleting matches"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-match-chat-messages-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportChatMessagesPayload {
    pub checksum: String,
    pub file_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<ChatMessage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_ids: Option<Vec<String>>,
}

pub fn export_match_chat_messages_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportChatMessagesPayload,
) -> HandlerResult<bool> {
    runtime
        .export_match_chat_messages(&payload)
        .map_err(|err| handle_error(&err, "Error while exporting chat messages"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-chat-messages-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchesChatMessagesPayload {
    pub output_folder_path: String,
    pub checksums: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_ids: Option<Vec<String>>,
}

pub fn export_matches_chat_messages_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportMatchesChatMessagesPayload,
) -> HandlerResult<bool> {
    runtime
        .export_matches_chat_messages(&payload)
        .map_err(|err| handle_error(&err, "Error while exporting matches chat messages"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-json-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchesToJsonPayload {
    pub output_folder_path: String,
    pub checksums: Vec<String>,
    pub minify: bool,
}

pub fn export_matches_to_json_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportMatchesToJsonPayload,
) -> HandlerResult<()> {
    runtime
        .export_matches_to_json(&payload)
        .map_err(|err| handle_error(&err, "Error while exporting matches to JSON"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/export-matches-to-xlsx-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchSheetsVisibility {
    pub general: bool,
    pub players: bool,
    pub rounds: bool,
    pub kills: bool,
    pub weapons: bool,
    pub clutches: bool,
    #[serde(rename = "players-flashbang-matrix")]
    pub players_flashbang_matrix: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportMatchXlsxEntry {
    pub checksum: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportMatchesToXlsxPayload {
    SingleFilePerMatch {
        output_folder_path: String,
        sheets: MatchSheetsVisibility,
        matches: Vec<ExportMatchXlsxEntry>,
    },
    CombinedFile {
        output_file_path: String,
        sheets: MatchSheetsVisibility,
        checksums: Vec<String>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawExportMatchesToXlsxPayload {
    export_each_match_to_single_file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_folder_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_file_path: Option<String>,
    sheets: MatchSheetsVisibility,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    matches: Option<Vec<ExportMatchXlsxEntry>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    checksums: Option<Vec<String>>,
}

impl Serialize for ExportMatchesToXlsxPayload {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let raw = match self {
            Self::SingleFilePerMatch {
                output_folder_path,
                sheets,
                matches,
            } => RawExportMatchesToXlsxPayload {
                export_each_match_to_single_file: true,
                output_folder_path: Some(output_folder_path.clone()),
                output_file_path: None,
                sheets: sheets.clone(),
                matches: Some(matches.clone()),
                checksums: None,
            },
            Self::CombinedFile {
                output_file_path,
                sheets,
                checksums,
            } => RawExportMatchesToXlsxPayload {
                export_each_match_to_single_file: false,
                output_folder_path: None,
                output_file_path: Some(output_file_path.clone()),
                sheets: sheets.clone(),
                matches: None,
                checksums: Some(checksums.clone()),
            },
        };
        raw.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ExportMatchesToXlsxPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawExportMatchesToXlsxPayload::deserialize(deserializer)?;
        if raw.export_each_match_to_single_file {
            Ok(Self::SingleFilePerMatch {
                output_folder_path: raw
                    .output_folder_path
                    .ok_or_else(|| de::Error::missing_field("outputFolderPath"))?,
                sheets: raw.sheets,
                matches: raw
                    .matches
                    .ok_or_else(|| de::Error::missing_field("matches"))?,
            })
        } else {
            Ok(Self::CombinedFile {
                output_file_path: raw
                    .output_file_path
                    .ok_or_else(|| de::Error::missing_field("outputFilePath"))?,
                sheets: raw.sheets,
                checksums: raw
                    .checksums
                    .ok_or_else(|| de::Error::missing_field("checksums"))?,
            })
        }
    }
}

pub fn export_matches_to_xlsx_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportMatchesToXlsxPayload,
) -> HandlerResult<()> {
    let result: Result<ExportToXlsxSuccessPayload, RuntimeError> = match payload {
        ExportMatchesToXlsxPayload::SingleFilePerMatch {
            output_folder_path,
            sheets,
            matches,
        } => {
            let total_count = matches.len();
            let mut export_err: Option<RuntimeError> = None;
            for (index, entry) in matches.iter().enumerate() {
                runtime.send_push_message(ServerPushMessage::with_payload(
                    ServerPushMessageName::ExportToXlsxProgress,
                    &ExportToXlsxProgressPayload {
                        count: index + 1,
                        total_count,
                    },
                ));
                let output_file_path = format!("{output_folder_path}/{}.xlsx", entry.name);
                if let Err(err) = runtime.export_single_match_to_xlsx(
                    &entry.checksum,
                    &output_file_path,
                    &sheets,
                ) {
                    export_err = Some(err);
                    break;
                }
            }
            match export_err {
                Some(err) => Err(err),
                None => Ok(ExportToXlsxSuccessPayload {
                    output_type: ExportToXlsxOutputType::Folder,
                    output_path: output_folder_path,
                }),
            }
        }
        ExportMatchesToXlsxPayload::CombinedFile {
            output_file_path,
            sheets,
            checksums,
        } => {
            let mut sheet_names: Vec<String> = Vec::new();
            let res = runtime.export_matches_to_single_xlsx(
                &checksums,
                &output_file_path,
                &sheets,
                &mut |sheet_name| sheet_names.push(sheet_name.to_string()),
            );
            for sheet_name in sheet_names {
                runtime.send_push_message(ServerPushMessage::with_payload(
                    ServerPushMessageName::ExportToXlsxSheetProgress,
                    &sheet_name,
                ));
            }
            res.map(|()| ExportToXlsxSuccessPayload {
                output_type: ExportToXlsxOutputType::File,
                output_path: output_file_path,
            })
        }
    };

    match result {
        Ok(success_payload) => {
            runtime.send_push_message(ServerPushMessage::with_payload(
                ServerPushMessageName::ExportToXlsxSuccess,
                &success_payload,
            ));
        }
        Err(_) => {
            runtime.send_push_message(ServerPushMessage::empty(
                ServerPushMessageName::ExportToXlsxError,
            ));
        }
    }

    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-2d-viewer-data-handler.ts
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetch2dViewerDataPayload {
    pub checksum: String,
    pub round_number: i32,
    pub demo_file_path: String,
    pub tickrate: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fetch2dViewerDataSuccessPayload {
    pub player_timelines: Vec<Value>,
    pub kills: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub round: Option<Value>,
    pub shots: Vec<Value>,
    pub grenade_timelines: Vec<Value>,
    pub inferno_timelines: Vec<Value>,
    pub hostages_pick_up_start: Vec<Value>,
    pub hostages_picked_up: Vec<Value>,
    pub hostage_timelines: Vec<Value>,
    pub bomb_exploded: Option<Value>,
    pub bomb_planted: Option<Value>,
    pub bomb_defused: Option<Value>,
    pub bombs_defuse_start: Vec<Value>,
    pub bombs_plant_start: Vec<Value>,
    pub chicken_timelines: Vec<Value>,
    pub he_grenades_explode: Vec<Value>,
    pub flashbangs_explode: Vec<Value>,
    pub decoys_start: Vec<Value>,
    pub smokes_start: Vec<Value>,
    pub audio_file_path: Option<String>,
}

pub fn fetch_2d_viewer_data_handler(
    runtime: &impl HandlerRuntime,
    payload: Fetch2dViewerDataPayload,
) -> HandlerResult<Fetch2dViewerDataSuccessPayload> {
    runtime
        .fetch_2d_viewer_data(
            &payload.checksum,
            payload.round_number,
            &payload.demo_file_path,
            payload.tickrate,
        )
        .map_err(|err| handle_error(&err, "Error while fetching 2D viewer data"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-map-bomb-damage-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchMapBombDamagePayload {
    pub map_name: String,
    pub game: Game,
    pub network_protocol: i32,
}

pub fn fetch_map_bomb_damage_handler(
    runtime: &impl HandlerRuntime,
    payload: FetchMapBombDamagePayload,
) -> HandlerResult<Option<MapBombDamage>> {
    if payload.game != Game::Cs2 || !is_defuse_map_from_name(&payload.map_name) {
        return Ok(None);
    }

    let data = runtime
        .read_map_bomb_damage(&payload.map_name, payload.game)
        .map_err(|err| handle_error(&err, "Error while fetching map bomb damage"))?;

    match data {
        Some(d) if payload.network_protocol >= d.min_network_protocol => Ok(Some(d)),
        _ => Ok(None),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-by-checksum-handler.ts
pub fn fetch_match_by_checksum_handler(
    runtime: &impl HandlerRuntime,
    checksum: String,
) -> HandlerResult<Value> {
    let run = || -> Result<Value, RuntimeError> {
        let mut matches = runtime.fetch_matches_by_checksums(std::slice::from_ref(&checksum))?;
        if matches.is_empty() {
            return Err(RuntimeError::coded(
                ErrorCode::MatchNotFound,
                "Match not found",
            ));
        }
        Ok(matches.remove(0))
    };

    run().map_err(|err| {
        handle_error(
            &err,
            &format!("Error while fetching match with id {checksum}"),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-duels-matrix-rows-handler.ts
pub fn fetch_match_duels_matrix_rows_handler(
    runtime: &impl HandlerRuntime,
    checksum: String,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_match_duels_matrix_rows(&checksum)
        .map_err(|err| handle_error(&err, "Error while fetching duels matrix rows"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-flashbang-matrix-rows-handler.ts
pub fn fetch_match_flashbang_matrix_rows_handler(
    runtime: &impl HandlerRuntime,
    checksum: String,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_match_flashbang_matrix_rows(&checksum)
        .map_err(|err| handle_error(&err, "Error while fetching flashbang matrix rows"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-grenades-throw-handler.ts
pub fn fetch_match_grenades_throw_handler(
    runtime: &impl HandlerRuntime,
    checksum: String,
) -> HandlerResult<Vec<GrenadeThrow>> {
    let run = || -> Result<Vec<GrenadeThrow>, RuntimeError> {
        let grenade_shots = runtime.fetch_grenade_shots(&checksum)?;
        let grenade_bounces = runtime.fetch_grenade_bounces(&checksum)?;
        let projectiles_destroy = runtime.fetch_grenade_projectiles_destroy(&checksum)?;

        let mut grenades_throw = Vec::with_capacity(grenade_shots.len());
        for shot in grenade_shots {
            let Some(grenade_name) = GrenadeName::from_weapon_name(&shot.weapon_name) else {
                continue;
            };
            let mut positions = vec![Coordinates {
                x: shot.x,
                y: shot.y,
                z: shot.z,
            }];
            for bounce in grenade_bounces
                .iter()
                .filter(|b| b.projectile_id == shot.projectile_id && b.round_number == shot.round_number)
            {
                positions.push(Coordinates {
                    x: bounce.x,
                    y: bounce.y,
                    z: bounce.z,
                });
            }
            if let Some(destroy) = projectiles_destroy
                .iter()
                .find(|p| p.projectile_id == shot.projectile_id && p.round_number == shot.round_number)
            {
                positions.push(Coordinates {
                    x: destroy.x,
                    y: destroy.y,
                    z: destroy.z,
                });
            }

            grenades_throw.push(GrenadeThrow {
                id: shot.id,
                tick: shot.tick,
                round_number: shot.round_number,
                projectile_id: shot.projectile_id,
                grenade_name,
                positions,
                thrower_steam_id: shot.player_steam_id,
                thrower_name: shot.player_name,
                thrower_side: shot.player_side,
                thrower_velocity_x: shot.player_velocity_x,
                thrower_velocity_y: shot.player_velocity_y,
                thrower_velocity_z: shot.player_velocity_z,
                thrower_yaw: shot.player_yaw,
                thrower_pitch: shot.player_pitch,
            });
        }

        Ok(grenades_throw)
    };

    run().map_err(|err| handle_error(&err, "Error while fetching grenades throw"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-match-heatmap-points-handler.ts
pub fn fetch_match_heatmap_points_handler(
    runtime: &impl HandlerRuntime,
    filter: MatchHeatmapFilter,
) -> HandlerResult<Vec<Point>> {
    let result = match filter.event {
        HeatmapEvent::Kills | HeatmapEvent::Deaths => runtime.fetch_match_kills_points(&filter),
        HeatmapEvent::Shots => runtime.fetch_match_shots_points(&filter),
        HeatmapEvent::Positions => runtime.fetch_match_positions_points(&filter),
        HeatmapEvent::Molotov
        | HeatmapEvent::HeGrenade
        | HeatmapEvent::Flashbang
        | HeatmapEvent::Smoke
        | HeatmapEvent::Decoy => runtime.fetch_match_grenade_points(&filter),
    };

    result.map_err(|err| handle_error(&err, "Error while fetching match heatmap points"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/fetch-matches-table-handler.ts
pub type FetchMatchesTablePayload = MatchFilters;

pub fn fetch_matches_table_handler(
    runtime: &impl HandlerRuntime,
    payload: FetchMatchesTablePayload,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_matches_table(&payload)
        .map_err(|err| handle_error(&err, "Error while fetching matches table"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/generate-match-positions-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateMatchPositionsPayload {
    pub checksum: String,
    pub demo_path: String,
    pub source: DemoSource,
}

pub fn generate_match_positions_handler(
    runtime: &mut impl HandlerRuntime,
    payload: GenerateMatchPositionsPayload,
) -> HandlerResult<()> {
    let mut insertion_started = false;
    let res = runtime.generate_match_positions(
        &payload.demo_path,
        &payload.checksum,
        payload.source,
        &mut || {
            insertion_started = true;
        },
    );
    if insertion_started {
        runtime.send_push_message(ServerPushMessage::empty(
            ServerPushMessageName::InsertingMatchPositions,
        ));
    }

    res.map_err(|err| handle_error(&err, "Error while generating match positions"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-comment-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCommentPayload {
    pub checksum: String,
    pub comment: String,
}

pub fn update_comment_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateCommentPayload,
) -> HandlerResult<()> {
    runtime
        .insert_or_update_comment(&payload.checksum, &payload.comment)
        .map_err(|err| {
            handle_error(
                &err,
                &format!("Error while updating comment with checksum {}", payload.checksum),
            )
        })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-match-demo-location-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMatchDemoLocationPayload {
    pub checksum: String,
    pub demo_file_path: String,
}

pub fn update_match_demo_location_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateMatchDemoLocationPayload,
) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        let demo_checksum = runtime.get_demo_checksum_from_demo_path(&payload.demo_file_path)?;
        if demo_checksum != payload.checksum {
            return Err(RuntimeError::coded(
                ErrorCode::ChecksumsMismatch,
                "Checksums mismatch",
            ));
        }
        runtime.update_match_demo_location(&payload.checksum, &payload.demo_file_path)
    };

    run().map_err(|err| {
        handle_error(
            &err,
            &format!(
                "Error while updating match demo location with checksum {}",
                payload.checksum
            ),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-team-names-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMatchesTeamNamesPayload {
    pub checksums: Vec<String>,
    pub team_name_a: String,
    pub team_name_b: String,
}

pub type MatchesTeamNamesUpdatedPayload = TeamNamesPerChecksum;

pub fn update_matches_team_names_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateMatchesTeamNamesPayload,
) -> HandlerResult<MatchesTeamNamesUpdatedPayload> {
    runtime.create_renderer_abort_controller();
    let mut progress_counts: Vec<usize> = Vec::new();
    let res = runtime.update_matches_team_names(
        &payload.checksums,
        &payload.team_name_a,
        &payload.team_name_b,
        &mut |updated_count| progress_counts.push(updated_count),
    );
    for count in progress_counts {
        runtime.send_push_message(ServerPushMessage::with_payload(
            ServerPushMessageName::TeamNamesUpdated,
            &count,
        ));
    }
    runtime.abort_renderer_controller();

    res.map_err(|err| handle_error(&err, "Error while updating matches team names"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/match/update-matches-type-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMatchesTypePayload {
    pub checksums: Vec<String>,
    #[serde(rename = "type")]
    pub demo_type: DemoType,
}

pub fn update_matches_type_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateMatchesTypePayload,
) -> HandlerResult<()> {
    runtime
        .update_demos_type(&payload.checksums, payload.demo_type)
        .map_err(|err| handle_error(&err, "Error while updating matches type"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/round/update-round-comment-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoundCommentPayload {
    pub checksum: String,
    pub number: i32,
    pub comment: String,
}

pub fn update_round_comment_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateRoundCommentPayload,
) -> HandlerResult<()> {
    runtime
        .insert_or_update_round_comment(&payload.checksum, payload.number, &payload.comment)
        .map_err(|err| {
            handle_error(
                &err,
                &format!(
                    "Error while updating round comment #{} for match {}",
                    payload.number, payload.checksum
                ),
            )
        })
}
