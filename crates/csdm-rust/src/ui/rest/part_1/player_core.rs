//! Pure-Rust port of root `ui/player/` and `ui/player/maps/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/export-player-as-xlsx-button.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/load-player-error.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/maps/player-maps.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/pinned-player.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-action-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-filter-dropdown.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-loader.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-steam-link.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player-tabs.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/player.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-active-player-filters.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-current-player-steam-id.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-fetch-player.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-player-state.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-player.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-unsafe-player.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/use-update-player-comment.tsx

use serde::{Deserialize, Serialize};

use super::player_heatmap::{PlayerHeatmapAction, PlayerHeatmapState, apply_heatmap_action};
use super::types::{
    DemoType, ErrorCode, FetchPlayerPayload, MapStats, PlayerMatchFiltersPatch, PlayerProfile,
    PlayerProfileSettings, Status, UiRestPart1Error, are_arrays_values_the_same,
    build_player_path, build_player_steam_profile_url, is_blank_string, is_defuse_map_from_name,
};

/// Redux state slice matching `PlayerState` in `player-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub status: Status,
    pub error_code: ErrorCode,
    pub player: Option<PlayerProfile>,
    pub selected_match_checksums: Vec<String>,
    pub heatmap: PlayerHeatmapState,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            player: None,
            status: Status::Idle,
            error_code: ErrorCode::UnknownError,
            selected_match_checksums: Vec::new(),
            heatmap: PlayerHeatmapState::default(),
        }
    }
}

/// Payload matching `UpdateSteamAccountNamePayload` referenced in `player-actions.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateSteamAccountNamePayload {
    pub steam_id: String,
    pub name: String,
}

/// Payload matching `UpdatePlayerCommentPayload` in `use-update-player-comment.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePlayerCommentPayload {
    pub steam_id: String,
    pub comment: String,
}

/// Actions handled by `player_reducer`, mirroring `player-actions.ts` and cross-slice cases.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlayerAction {
    FetchPlayerStart,
    FetchPlayerSuccess(Box<PlayerProfile>),
    FetchPlayerError { error_code: ErrorCode },
    SelectedMatchesChanged { selected_checksums: Vec<String> },
    PlayerCommentUpdated(UpdatePlayerCommentPayload),
    SteamAccountNameUpdated(UpdateSteamAccountNamePayload),
    // External actions handled in player-reducer.ts:
    DeleteMatchesSuccess { deleted_checksums: Vec<String> },
    MatchCommentUpdated { checksum: String, comment: String },
    ChecksumsTagsUpdated { checksums: Vec<String>, tag_ids: Vec<String> },
    MatchesTypeUpdated { checksums: Vec<String>, demo_type: DemoType },
    PlayersTagsUpdated { steam_ids: Vec<String>, tag_ids: Vec<String> },
    DemoRenamed { checksum: String, name: String },
    Heatmap(PlayerHeatmapAction),
    TagDeleted,
}

/// Exact port of `playerReducer` in `player-reducer.ts`.
pub fn player_reducer(state: &PlayerState, action: PlayerAction) -> PlayerState {
    let mut next = state.clone();
    match action {
        PlayerAction::FetchPlayerStart => {
            next.status = Status::Loading;
        }
        PlayerAction::FetchPlayerSuccess(player) => {
            next.status = Status::Success;
            if let Some(first_map) = player.maps_stats.first() {
                let first_defuse = player
                    .maps_stats
                    .iter()
                    .find(|m| is_defuse_map_from_name(&m.map_name));
                next.heatmap.map_name = first_defuse
                    .map(|m| m.map_name.clone())
                    .unwrap_or_else(|| first_map.map_name.clone());
            }
            next.player = Some(*player);
        }
        PlayerAction::FetchPlayerError { error_code } => {
            next.status = Status::Error;
            next.error_code = error_code;
        }
        PlayerAction::DeleteMatchesSuccess { deleted_checksums } => {
            if let Some(player) = &mut next.player {
                player
                    .matches
                    .retain(|m| !deleted_checksums.contains(&m.checksum));
            }
            next.selected_match_checksums
                .retain(|checksum| !deleted_checksums.contains(checksum));
        }
        PlayerAction::SelectedMatchesChanged { selected_checksums } => {
            next.selected_match_checksums = selected_checksums;
        }
        PlayerAction::MatchCommentUpdated { checksum, comment } => {
            if let Some(player) = &mut next.player
                && let Some(m) = player.matches.iter_mut().find(|m| m.checksum == checksum)
            {
                m.comment = comment;
            }
        }
        PlayerAction::PlayerCommentUpdated(payload) => {
            if let Some(player) = &mut next.player
                && player.steam_id == payload.steam_id
            {
                player.comment = payload.comment;
            }
        }
        PlayerAction::ChecksumsTagsUpdated { checksums, tag_ids } => {
            if let Some(player) = &mut next.player {
                for m in &mut player.matches {
                    if checksums.contains(&m.checksum) {
                        m.tag_ids = tag_ids.clone();
                    }
                }
            }
        }
        PlayerAction::MatchesTypeUpdated { checksums, demo_type } => {
            if let Some(player) = &mut next.player {
                for m in &mut player.matches {
                    if checksums.contains(&m.checksum) {
                        m.demo_type = demo_type.clone();
                    }
                }
            }
        }
        PlayerAction::PlayersTagsUpdated { steam_ids, tag_ids } => {
            if let Some(player) = &mut next.player
                && steam_ids.contains(&player.steam_id)
            {
                player.tag_ids = tag_ids;
            }
        }
        PlayerAction::DemoRenamed { checksum, name } => {
            if let Some(player) = &mut next.player {
                for m in &mut player.matches {
                    // Preserves upstream `action.payload.checksum.includes(match.checksum)`.
                    if checksum.contains(&m.checksum) {
                        m.name = name.clone();
                    }
                }
            }
        }
        PlayerAction::SteamAccountNameUpdated(_payload) => {
            // Declared in player-actions.ts; not handled directly in player-reducer.ts.
        }
        PlayerAction::Heatmap(heatmap_action) => {
            apply_heatmap_action(&mut next.heatmap, heatmap_action);
        }
        PlayerAction::TagDeleted => {
            return PlayerState::default();
        }
    }
    next
}

/// Selector matching `usePlayerState`.
pub fn select_player_state(state: &PlayerState) -> &PlayerState {
    state
}

/// Selector matching `useUnsafePlayer`.
pub fn select_unsafe_player(state: &PlayerState) -> Option<&PlayerProfile> {
    state.player.as_ref()
}

/// Selector matching `usePlayer` (errors if `player` is undefined).
pub fn select_player(state: &PlayerState) -> Result<&PlayerProfile, UiRestPart1Error> {
    state
        .player
        .as_ref()
        .ok_or(UiRestPart1Error::PlayerNotDefined)
}

/// Selector matching `useCurrentPlayerSteamId`.
pub fn extract_current_player_steam_id(
    route_steam_id: Option<&str>,
) -> Result<&str, UiRestPart1Error> {
    route_steam_id.ok_or(UiRestPart1Error::MissingSteamId)
}

/// Active filter flags matching `useActivePlayerFilters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ActivePlayerFilters {
    pub has_active_filter: bool,
    pub has_active_sources_filter: bool,
    pub has_active_games_filter: bool,
    pub has_active_demo_types_filter: bool,
    pub has_active_game_modes_filter: bool,
    pub has_active_tags_filter: bool,
    pub has_active_game_length_filter: bool,
}

/// Exact port of `useActivePlayerFilters`.
pub fn compute_active_player_filters(settings: &PlayerProfileSettings) -> ActivePlayerFilters {
    let defaults = PlayerProfileSettings::default();
    let has_active_sources_filter =
        !are_arrays_values_the_same(&defaults.demo_sources, &settings.demo_sources);
    let has_active_games_filter = !are_arrays_values_the_same(&defaults.games, &settings.games);
    let has_active_game_modes_filter =
        !are_arrays_values_the_same(&defaults.game_modes, &settings.game_modes);
    let has_active_demo_types_filter =
        !are_arrays_values_the_same(&defaults.demo_types, &settings.demo_types);
    let has_active_tags_filter = !are_arrays_values_the_same(&defaults.tag_ids, &settings.tag_ids);
    let has_active_game_length_filter =
        !are_arrays_values_the_same(&defaults.max_rounds, &settings.max_rounds);
    let has_active_ranking_filter = defaults.ranking != settings.ranking;
    let has_active_period_filter =
        defaults.start_date != settings.start_date || defaults.end_date != settings.end_date;

    let has_active_filter = has_active_sources_filter
        || has_active_games_filter
        || has_active_game_modes_filter
        || has_active_demo_types_filter
        || has_active_tags_filter
        || has_active_game_length_filter
        || has_active_ranking_filter
        || has_active_period_filter;

    ActivePlayerFilters {
        has_active_filter,
        has_active_sources_filter,
        has_active_games_filter,
        has_active_demo_types_filter,
        has_active_game_modes_filter,
        has_active_tags_filter,
        has_active_game_length_filter,
    }
}

/// Builds updated settings and fetch payload matching `useFetchPlayer`.
pub fn prepare_fetch_player_request(
    steam_id: &str,
    current_settings: &PlayerProfileSettings,
    filters: Option<&PlayerMatchFiltersPatch>,
) -> (PlayerProfileSettings, FetchPlayerPayload) {
    let mut updated = current_settings.clone();
    if let Some(patch) = filters {
        if let Some(demo_sources) = &patch.demo_sources {
            updated.demo_sources = demo_sources.clone();
        }
        if let Some(games) = &patch.games {
            updated.games = games.clone();
        }
        if let Some(game_modes) = &patch.game_modes {
            updated.game_modes = game_modes.clone();
        }
        if let Some(demo_types) = &patch.demo_types {
            updated.demo_types = demo_types.clone();
        }
        if let Some(ranking) = patch.ranking {
            updated.ranking = ranking;
        }
        if let Some(tag_ids) = &patch.tag_ids {
            updated.tag_ids = tag_ids.clone();
        }
        if let Some(max_rounds) = &patch.max_rounds {
            updated.max_rounds = max_rounds.clone();
        }
        if let Some(start_date) = &patch.start_date {
            updated.start_date = start_date.clone();
        }
        if let Some(end_date) = &patch.end_date {
            updated.end_date = end_date.clone();
        }
    }
    let payload = FetchPlayerPayload {
        steam_id: steam_id.to_string(),
        start_date: updated.start_date.clone(),
        end_date: updated.end_date.clone(),
        demo_sources: updated.demo_sources.clone(),
        games: updated.games.clone(),
        demo_types: updated.demo_types.clone(),
        ranking: updated.ranking,
        game_modes: updated.game_modes.clone(),
        tag_ids: updated.tag_ids.clone(),
        max_rounds: updated.max_rounds.clone(),
    };
    (updated, payload)
}

/// Builds comment update result matching `useUpdatePlayerComment`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UpdatePlayerCommentOutcome {
    pub dispatched_action: Option<PlayerAction>,
    pub toast_error_id: Option<&'static str>,
    pub toast_error_message: Option<&'static str>,
}

pub fn handle_update_player_comment_result(
    payload: UpdatePlayerCommentPayload,
    succeeded: bool,
) -> UpdatePlayerCommentOutcome {
    if succeeded {
        UpdatePlayerCommentOutcome {
            dispatched_action: Some(PlayerAction::PlayerCommentUpdated(payload)),
            toast_error_id: None,
            toast_error_message: None,
        }
    } else {
        UpdatePlayerCommentOutcome {
            dispatched_action: None,
            toast_error_id: Some("comment-update-error"),
            toast_error_message: Some("An error occurred"),
        }
    }
}

/// Error message matching `LoadPlayerError`.
pub fn load_player_error_message(error_code: ErrorCode, has_active_filter: bool) -> &'static str {
    match error_code {
        ErrorCode::PlayerNotFound if has_active_filter => "No data was found with active filters.",
        ErrorCode::PlayerNotFound => "This player is not in any analyzed demos.",
        _ => "An error occurred.",
    }
}

/// Route resolution matching `PinnedPlayer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PinnedPlayerView {
    Empty {
        title: &'static str,
        hint: &'static str,
    },
    Redirect {
        to: String,
    },
}

pub fn build_pinned_player_view(pinned_player_steam_id: Option<&str>) -> PinnedPlayerView {
    match pinned_player_steam_id {
        Some(steam_id) if !is_blank_string(steam_id) => PinnedPlayerView::Redirect {
            to: build_player_path(steam_id),
        },
        _ => PinnedPlayerView::Empty {
            title: "No pinned player found.",
            hint: "You can pin a player from scoreboards or the players list.",
        },
    }
}

/// Export button descriptor matching `ExportPlayerAsXlsxButton`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportPlayerAsXlsxButtonModel {
    pub steam_ids: Vec<String>,
    pub filters: PlayerProfileSettings,
}

pub fn build_export_player_as_xlsx_button(
    state: &PlayerState,
    filters: &PlayerProfileSettings,
) -> Option<ExportPlayerAsXlsxButtonModel> {
    if state.status == Status::Error {
        return None;
    }
    let player = state.player.as_ref()?;
    Some(ExportPlayerAsXlsxButtonModel {
        steam_ids: vec![player.steam_id.clone()],
        filters: filters.clone(),
    })
}

/// Steam link descriptor matching `PlayerSteamLink`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerSteamLinkView {
    pub href: String,
    pub avatar_url: Option<String>,
    pub avatar_size: u32,
    pub name: String,
}

pub fn build_player_steam_link(player: &PlayerProfile) -> PlayerSteamLinkView {
    PlayerSteamLinkView {
        href: build_player_steam_profile_url(&player.steam_id),
        avatar_url: player.avatar.clone(),
        avatar_size: 30,
        name: player.name.clone(),
    }
}

/// Action bar descriptor matching `PlayerActionBar`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerActionBarView {
    pub steam_link: Option<PlayerSteamLinkView>,
    pub tag_ids: Vec<String>,
    pub export_xlsx: Option<ExportPlayerAsXlsxButtonModel>,
    pub active_filters: ActivePlayerFilters,
}

pub fn build_player_action_bar_view(
    state: &PlayerState,
    settings: &PlayerProfileSettings,
) -> PlayerActionBarView {
    PlayerActionBarView {
        steam_link: state.player.as_ref().map(build_player_steam_link),
        tag_ids: state
            .player
            .as_ref()
            .map(|p| p.tag_ids.clone())
            .unwrap_or_default(),
        export_xlsx: build_export_player_as_xlsx_button(state, settings),
        active_filters: compute_active_player_filters(settings),
    }
}

/// Filter dropdown descriptor matching `PlayerFilterDropdown`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerFilterDropdownView {
    pub settings: PlayerProfileSettings,
    pub active_filters: ActivePlayerFilters,
}

pub fn build_player_filter_dropdown_view(
    settings: &PlayerProfileSettings,
) -> PlayerFilterDropdownView {
    PlayerFilterDropdownView {
        settings: settings.clone(),
        active_filters: compute_active_player_filters(settings),
    }
}

/// Loader view state matching `PlayerLoader`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum PlayerLoaderView {
    Loading {
        message: &'static str,
    },
    Error {
        error_code: ErrorCode,
        message: &'static str,
    },
    Ready,
}

pub fn build_player_loader_view(
    state: &PlayerState,
    settings: &PlayerProfileSettings,
) -> PlayerLoaderView {
    match state.status {
        Status::Idle | Status::Loading => PlayerLoaderView::Loading {
            message: "Loading player…",
        },
        Status::Error => {
            let active = compute_active_player_filters(settings);
            PlayerLoaderView::Error {
                error_code: state.error_code,
                message: load_player_error_message(state.error_code, active.has_active_filter),
            }
        }
        Status::Success => PlayerLoaderView::Ready,
    }
}

/// Tab descriptor matching `PlayerTabs`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerTabDescriptor {
    pub url: &'static str,
    pub label: &'static str,
}

pub fn player_tabs() -> [PlayerTabDescriptor; 7] {
    [
        PlayerTabDescriptor {
            url: "",
            label: "Overview",
        },
        PlayerTabDescriptor {
            url: "charts",
            label: "Graphs",
        },
        PlayerTabDescriptor {
            url: "maps",
            label: "Maps",
        },
        PlayerTabDescriptor {
            url: "heatmap",
            label: "Heatmap",
        },
        PlayerTabDescriptor {
            url: "aim",
            label: "Aim",
        },
        PlayerTabDescriptor {
            url: "rank",
            label: "Rank",
        },
        PlayerTabDescriptor {
            url: "matches",
            label: "Matches",
        },
    ]
}

/// Maps stats view model matching `PlayerMaps` (`ui/player/maps/player-maps.tsx`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerMapsView {
    pub maps_stats: Vec<MapStats>,
}

pub fn build_player_maps_view(player: &PlayerProfile) -> PlayerMapsView {
    PlayerMapsView {
        maps_stats: player.maps_stats.clone(),
    }
}

/// Top-level route shell view model matching `Player` (`ui/player/player.tsx`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerShellView {
    pub tabs: Vec<PlayerTabDescriptor>,
    pub action_bar: PlayerActionBarView,
    pub loader: PlayerLoaderView,
}

pub fn build_player_shell_view(
    state: &PlayerState,
    settings: &PlayerProfileSettings,
) -> PlayerShellView {
    PlayerShellView {
        tabs: player_tabs().to_vec(),
        action_bar: build_player_action_bar_view(state, settings),
        loader: build_player_loader_view(state, settings),
    }
}
