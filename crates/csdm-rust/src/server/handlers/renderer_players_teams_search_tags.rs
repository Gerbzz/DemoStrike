// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/export-players-to-xlsx-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-heatmap-points-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-sprays-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-players-table-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/update-player-comment-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-heatmap-points-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-teams-table-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-map-names-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-players-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/delete-tag-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/insert-tag-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-checksums-tags-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-players-tags-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-round-tags-handler.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-tag-handler.ts

use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use super::error::{handle_error, HandlerResult, RuntimeError};
use super::runtime::HandlerRuntime;
use super::types::{
    DemoSource, ExportToXlsxOutputType, ExportToXlsxProgressPayload, ExportToXlsxSuccessPayload,
    HeatmapEvent, InsertTagPayload, MapNamesFilter, MatchFilters, PlayerHeatmapFilter,
    PlayerResult, PlayersFilter, PlayersTableFilter, Point, SearchEvent, SearchFilter,
    ServerPushMessage, ServerPushMessageName, Tag, TeamFilters, TeamHeatmapFilter,
    TeamsTableFilter, TriStateFilter,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/export-players-to-xlsx-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSheetsVisibility {
    pub general: bool,
    pub players: bool,
    pub maps: bool,
    pub rounds: bool,
    pub clutch: bool,
    pub utility: bool,
    pub economy: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportPlayersToXlsxPayload {
    SingleFilePerPlayer {
        output_folder_path: String,
        sheets: PlayerSheetsVisibility,
        steam_ids: Vec<String>,
        filters: Option<MatchFilters>,
    },
    CombinedFile {
        output_file_path: String,
        sheets: PlayerSheetsVisibility,
        steam_ids: Vec<String>,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawExportPlayersToXlsxPayload {
    export_each_player_to_single_file: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_folder_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    output_file_path: Option<String>,
    sheets: PlayerSheetsVisibility,
    steam_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    filters: Option<MatchFilters>,
}

impl Serialize for ExportPlayersToXlsxPayload {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let raw = match self {
            Self::SingleFilePerPlayer {
                output_folder_path,
                sheets,
                steam_ids,
                filters,
            } => RawExportPlayersToXlsxPayload {
                export_each_player_to_single_file: true,
                output_folder_path: Some(output_folder_path.clone()),
                output_file_path: None,
                sheets: sheets.clone(),
                steam_ids: steam_ids.clone(),
                filters: filters.clone(),
            },
            Self::CombinedFile {
                output_file_path,
                sheets,
                steam_ids,
            } => RawExportPlayersToXlsxPayload {
                export_each_player_to_single_file: false,
                output_folder_path: None,
                output_file_path: Some(output_file_path.clone()),
                sheets: sheets.clone(),
                steam_ids: steam_ids.clone(),
                filters: None,
            },
        };
        raw.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ExportPlayersToXlsxPayload {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = RawExportPlayersToXlsxPayload::deserialize(deserializer)?;
        if raw.export_each_player_to_single_file {
            Ok(Self::SingleFilePerPlayer {
                output_folder_path: raw
                    .output_folder_path
                    .ok_or_else(|| de::Error::missing_field("outputFolderPath"))?,
                sheets: raw.sheets,
                steam_ids: raw.steam_ids,
                filters: raw.filters,
            })
        } else {
            Ok(Self::CombinedFile {
                output_file_path: raw
                    .output_file_path
                    .ok_or_else(|| de::Error::missing_field("outputFilePath"))?,
                sheets: raw.sheets,
                steam_ids: raw.steam_ids,
            })
        }
    }
}

pub fn export_players_to_xlsx_handler(
    runtime: &mut impl HandlerRuntime,
    payload: ExportPlayersToXlsxPayload,
) -> HandlerResult<()> {
    let result: Result<ExportToXlsxSuccessPayload, RuntimeError> = match payload {
        ExportPlayersToXlsxPayload::SingleFilePerPlayer {
            output_folder_path,
            sheets,
            steam_ids,
            filters,
        } => {
            let total_count = steam_ids.len();
            let mut export_err: Option<RuntimeError> = None;
            for (index, steam_id) in steam_ids.iter().enumerate() {
                runtime.send_push_message(ServerPushMessage::with_payload(
                    ServerPushMessageName::ExportToXlsxProgress,
                    &ExportToXlsxProgressPayload {
                        count: index + 1,
                        total_count,
                    },
                ));
                let output_file_path = format!("{output_folder_path}/{steam_id}.xlsx");
                if let Err(err) = runtime.export_single_player_to_xlsx(
                    steam_id,
                    filters.as_ref(),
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
        ExportPlayersToXlsxPayload::CombinedFile {
            output_file_path,
            sheets,
            steam_ids,
        } => {
            let mut sheet_names: Vec<String> = Vec::new();
            let res = runtime.export_players_to_single_xlsx(
                &steam_ids,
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

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FetchPlayerPayload {
    pub steam_id: String,
    #[serde(flatten)]
    pub match_filters: MatchFilters,
}

pub fn fetch_player_handler(
    runtime: &impl HandlerRuntime,
    payload: FetchPlayerPayload,
) -> HandlerResult<Value> {
    runtime.fetch_player_profile(&payload).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while fetching player with steamID {}", payload.steam_id),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-heatmap-points-handler.ts
pub fn fetch_player_heatmap_points_handler(
    runtime: &impl HandlerRuntime,
    filter: PlayerHeatmapFilter,
) -> HandlerResult<Vec<Point>> {
    let res = match filter.event {
        HeatmapEvent::Kills | HeatmapEvent::Deaths => runtime.fetch_player_kills_points(&filter),
        HeatmapEvent::Shots => runtime.fetch_player_shots_points(&filter),
        HeatmapEvent::Molotov
        | HeatmapEvent::HeGrenade
        | HeatmapEvent::Flashbang
        | HeatmapEvent::Smoke
        | HeatmapEvent::Decoy => runtime.fetch_player_grenade_points(&filter),
        HeatmapEvent::Positions => runtime.fetch_player_positions_points(&filter),
    };

    res.map_err(|err| handle_error(&err, "Error while fetching player heatmap points"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-player-sprays-handler.ts
pub fn fetch_player_sprays_handler(
    runtime: &impl HandlerRuntime,
    payload: FetchPlayerPayload,
) -> HandlerResult<Vec<Value>> {
    runtime.fetch_player_sprays(&payload).map_err(|err| {
        handle_error(
            &err,
            &format!(
                "Error while fetching sprays of player with steamID {}",
                payload.steam_id
            ),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/fetch-players-table-handler.ts
pub fn fetch_players_handler(
    runtime: &impl HandlerRuntime,
    filter: PlayersTableFilter,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_players_table(&filter)
        .map_err(|err| handle_error(&err, "Error while fetching players table"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/player/update-player-comment-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlayerCommentPayload {
    pub steam_id: String,
    pub comment: String,
}

pub fn update_player_comment_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdatePlayerCommentPayload,
) -> HandlerResult<()> {
    runtime
        .insert_or_update_player_comment(&payload.steam_id, &payload.comment)
        .map_err(|err| {
            handle_error(
                &err,
                &format!(
                    "Error while updating player comment with steamID {}",
                    payload.steam_id
                ),
            )
        })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-handler.ts
pub fn fetch_team_handler(
    runtime: &impl HandlerRuntime,
    payload: TeamFilters,
) -> HandlerResult<Value> {
    runtime.fetch_team(&payload).map_err(|err| {
        handle_error(
            &err,
            &format!("Error while fetching team with name {}", payload.name),
        )
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-team-heatmap-points-handler.ts
pub fn fetch_team_heatmap_points_handler(
    runtime: &impl HandlerRuntime,
    filter: TeamHeatmapFilter,
) -> HandlerResult<Vec<Point>> {
    let res = match filter.event {
        HeatmapEvent::Kills | HeatmapEvent::Deaths => runtime.fetch_team_kills_points(&filter),
        HeatmapEvent::Shots => runtime.fetch_team_shots_points(&filter),
        HeatmapEvent::Molotov
        | HeatmapEvent::HeGrenade
        | HeatmapEvent::Flashbang
        | HeatmapEvent::Smoke
        | HeatmapEvent::Decoy => runtime.fetch_team_grenade_points(&filter),
        HeatmapEvent::Positions => runtime.fetch_team_positions_points(&filter),
    };

    res.map_err(|err| handle_error(&err, "Error while fetching team heatmap points"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/team/fetch-teams-table-handler.ts
pub fn fetch_teams_table_handler(
    runtime: &impl HandlerRuntime,
    filter: TeamsTableFilter,
) -> HandlerResult<Vec<Value>> {
    runtime
        .fetch_teams_table(&filter)
        .map_err(|err| handle_error(&err, "Error while fetching teams table"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-handler.ts
fn default_tri_state() -> TriStateFilter {
    TriStateFilter::All
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPayload {
    pub event: SearchEvent,
    #[serde(default)]
    pub steam_ids: Vec<String>,
    #[serde(default)]
    pub victim_steam_ids: Vec<String>,
    #[serde(default)]
    pub map_names: Vec<String>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub demo_sources: Vec<DemoSource>,
    #[serde(default)]
    pub weapon_names: Vec<String>,
    #[serde(default)]
    pub round_tag_ids: Vec<String>,
    #[serde(default)]
    pub match_tag_ids: Vec<String>,
    #[serde(default = "default_tri_state")]
    pub headshot: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub no_scope: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub wallbang: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub jump: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub through_smoke: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub team_kill: TriStateFilter,
    #[serde(default = "default_tri_state")]
    pub collateral_kill: TriStateFilter,
}

impl SearchPayload {
    pub fn base_filter(&self) -> SearchFilter {
        SearchFilter {
            steam_ids: self.steam_ids.clone(),
            victim_steam_ids: self.victim_steam_ids.clone(),
            map_names: self.map_names.clone(),
            weapon_names: self.weapon_names.clone(),
            start_date: self.start_date.clone(),
            end_date: self.end_date.clone(),
            demo_sources: self.demo_sources.clone(),
            round_tag_ids: self.round_tag_ids.clone(),
            match_tag_ids: self.match_tag_ids.clone(),
        }
    }
}

pub fn search_handler(
    runtime: &impl HandlerRuntime,
    payload: SearchPayload,
) -> HandlerResult<Vec<Value>> {
    let filter = payload.base_filter();
    let res = match payload.event {
        SearchEvent::FiveKill => runtime.search_multi_kills(&filter, 5),
        SearchEvent::FourKill => runtime.search_multi_kills(&filter, 4),
        SearchEvent::OneVsFive => runtime.search_clutches(&filter, 5),
        SearchEvent::OneVsFour => runtime.search_clutches(&filter, 4),
        SearchEvent::OneVsThree => runtime.search_clutches(&filter, 3),
        SearchEvent::NinjaDefuse => runtime.search_ninja_defuse(&filter),
        SearchEvent::RoundStart => runtime.search_rounds(&filter),
        SearchEvent::Kills => runtime.search_kills(&payload),
    };

    res.map_err(|err| handle_error(&err, "Error while searching"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-map-names-handler.ts
pub fn search_map_names_handler(
    runtime: &impl HandlerRuntime,
    filter: MapNamesFilter,
) -> HandlerResult<Vec<String>> {
    runtime
        .search_map_names(&filter)
        .map_err(|err| handle_error(&err, "Error while searching map names"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/search/search-players-handler.ts
pub fn search_players_handler(
    runtime: &impl HandlerRuntime,
    filter: PlayersFilter,
) -> HandlerResult<Vec<PlayerResult>> {
    runtime
        .search_players(&filter)
        .map_err(|err| handle_error(&err, "Error while searching players"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/delete-tag-handler.ts
pub fn delete_tag_handler(
    runtime: &mut impl HandlerRuntime,
    tag_id: String,
) -> HandlerResult<()> {
    let mut run = || -> Result<(), RuntimeError> {
        runtime.delete_tag(&tag_id)?;
        runtime.remove_tag_id_from_settings(&tag_id)
    };

    run().map_err(|err| handle_error(&err, "Error while deleting tag"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/insert-tag-handler.ts
pub fn insert_tag_handler(
    runtime: &mut impl HandlerRuntime,
    tag: InsertTagPayload,
) -> HandlerResult<Tag> {
    runtime
        .insert_tag(&tag)
        .map_err(|err| handle_error(&err, "Error while inserting tag"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-checksums-tags-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChecksumsTagsPayload {
    pub checksums: Vec<String>,
    pub tag_ids: Vec<String>,
}

pub fn update_checksums_tags_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateChecksumsTagsPayload,
) -> HandlerResult<()> {
    runtime
        .update_checksums_tags(&payload.checksums, &payload.tag_ids)
        .map_err(|err| handle_error(&err, "Error while updating checksums tags"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-players-tags-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePlayersTagsPayload {
    pub steam_ids: Vec<String>,
    pub tag_ids: Vec<String>,
}

pub fn update_players_tags_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdatePlayersTagsPayload,
) -> HandlerResult<()> {
    runtime
        .update_players_tags(&payload.steam_ids, &payload.tag_ids)
        .map_err(|err| handle_error(&err, "Error while updating players tags"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-round-tags-handler.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateRoundTagsPayload {
    pub checksum: String,
    pub round_number: i32,
    pub tag_ids: Vec<String>,
}

pub fn update_round_tags_handler(
    runtime: &mut impl HandlerRuntime,
    payload: UpdateRoundTagsPayload,
) -> HandlerResult<()> {
    runtime
        .update_round_tags(&payload.checksum, payload.round_number, &payload.tag_ids)
        .map_err(|err| handle_error(&err, "Error while updating round tags"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/handlers/renderer-process/tags/update-tag-handler.ts
pub fn update_tag_handler(runtime: &mut impl HandlerRuntime, tag: Tag) -> HandlerResult<()> {
    runtime
        .update_tag(&tag)
        .map_err(|err| handle_error(&err, "Error while updating tag"))
}
