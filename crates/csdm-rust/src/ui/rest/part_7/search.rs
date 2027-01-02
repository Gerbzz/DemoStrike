//! Ports of ALL 17 files in `ui/search/*`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/kills-filter.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-event-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-maps-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/filters/search-players-input.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/clutches-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/dot-separator.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/kills-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/multi-kills-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/ninja-defuse-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/result-row.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/rounds-result.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/results/virtual-list-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/search-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/search-reducer.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/search-results.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/search.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/search/use-search-state.ts

use serde::{Deserialize, Serialize};

use super::types::{
    format_date, is_ctrl_or_cmd_event, last_array_item, renderer_client_message_name,
    round_number, weapon_name, ClutchResult, DateRange, DemoSource, ErrorCode, Game, Kill,
    KillResult, MultiKillResult, NinjaDefuseResult, PlayerResult, RoundCommentUpdatedPayload,
    RoundResult, SearchEvent, SearchResultItem, SelectOption, Status, TeamNumber, TriStateFilter,
    WeaponName,
};

/// Separator glyph matching `dot-separator.tsx`.
pub const DOT_SEPARATOR: &str = "•";
/// Estimated row height in pixels matching `virtual-list-results.tsx`.
pub const VIRTUAL_LIST_ESTIMATE_SIZE: usize = 58;
/// Overscan count matching `virtual-list-results.tsx`.
pub const VIRTUAL_LIST_OVERSCAN: usize = 10;

/// Exact ordered list of 41 weapons offered in `search.tsx`.
pub const SEARCH_WEAPONS: [&str; 41] = [
    weapon_name::KNIFE,
    weapon_name::ZEUS,
    weapon_name::AK47,
    weapon_name::AUG,
    weapon_name::AWP,
    weapon_name::CZ75,
    weapon_name::DEAGLE,
    weapon_name::DUAL_BERETTAS,
    weapon_name::FAMAS,
    weapon_name::FIVE_SEVEN,
    weapon_name::G3SG1,
    weapon_name::GALIL_AR,
    weapon_name::GLOCK,
    weapon_name::M249,
    weapon_name::M4A1,
    weapon_name::M4A4,
    weapon_name::MAG7,
    weapon_name::MP5,
    weapon_name::MP7,
    weapon_name::MAC10,
    weapon_name::NEGEV,
    weapon_name::NOVA,
    weapon_name::P2000,
    weapon_name::P250,
    weapon_name::P90,
    weapon_name::PP_BIZON,
    weapon_name::REVOLVER,
    weapon_name::SG553,
    weapon_name::SAWED_OFF,
    weapon_name::SCAR20,
    weapon_name::SCOUT,
    weapon_name::TEC9,
    weapon_name::UMP45,
    weapon_name::USP,
    weapon_name::XM1014,
    weapon_name::DECOY,
    weapon_name::FLASHBANG,
    weapon_name::HE_GRENADE,
    weapon_name::INCENDIARY,
    weapon_name::MOLOTOV,
    weapon_name::SMOKE,
];

// ---------------------------------------------------------------------------
// search-actions.ts
// ---------------------------------------------------------------------------

/// Actions from `ui/search/search-actions.ts` plus `roundCommentUpdated`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum SearchAction {
    #[serde(rename = "search/searchEventChanged")]
    SearchEventChanged { event: SearchEvent },
    #[serde(rename = "search/playerSelected")]
    PlayerSelected { player: PlayerResult },
    #[serde(rename = "search/playerRemoved")]
    PlayerRemoved { steam_id: String },
    #[serde(rename = "search/victimSelected")]
    VictimSelected { victim: PlayerResult },
    #[serde(rename = "search/victimRemoved")]
    VictimRemoved { steam_id: String },
    #[serde(rename = "search/mapSelected")]
    MapSelected { map_name: String },
    #[serde(rename = "search/mapRemoved")]
    MapRemoved { map_name: String },
    #[serde(rename = "search/sourcesChanged")]
    DemoSourcesChanged { demo_sources: Vec<DemoSource> },
    #[serde(rename = "search/roundTagIdsChanged")]
    RoundTagIdsChanged { tag_ids: Vec<String> },
    #[serde(rename = "search/matchTagIdsChanged")]
    MatchTagIdsChanged { tag_ids: Vec<String> },
    #[serde(rename = "search/weaponNamesChanged")]
    WeaponNamesChanged { weapon_names: Vec<WeaponName> },
    #[serde(rename = "search/headshotChanged")]
    HeadshotChanged { headshot: TriStateFilter },
    #[serde(rename = "search/noScopeChanged")]
    NoScopeChanged { no_scope: TriStateFilter },
    #[serde(rename = "search/wallbangChanged")]
    WallbangChanged { wallbang: TriStateFilter },
    #[serde(rename = "search/jumpChanged")]
    JumpChanged { jump: TriStateFilter },
    #[serde(rename = "search/throughSmokeChanged")]
    ThroughSmokeChanged { through_smoke: TriStateFilter },
    #[serde(rename = "search/teamKillChanged")]
    TeamKillChanged { team_kill: TriStateFilter },
    #[serde(rename = "search/collateralKillChanged")]
    CollateralKillChanged { collateral_kill: TriStateFilter },
    #[serde(rename = "search/periodChanged")]
    PeriodChanged {
        start_date: Option<String>,
        end_date: Option<String>,
    },
    #[serde(rename = "round/commentUpdated")]
    RoundCommentUpdated(RoundCommentUpdatedPayload),
    #[serde(rename = "search/searchStart")]
    SearchStart,
    #[serde(rename = "search/searchSuccess")]
    SearchSuccess { result: Vec<SearchResultItem> },
    #[serde(rename = "search/searchError")]
    SearchError { error_code: ErrorCode },
}

// ---------------------------------------------------------------------------
// search-reducer.ts & use-search-state.ts
// ---------------------------------------------------------------------------

/// Redux search slice matching `FinderState` in `search-reducer.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinderState {
    pub status: Status,
    pub event: SearchEvent,
    pub result: Vec<SearchResultItem>,
    pub players: Vec<PlayerResult>,
    pub victims: Vec<PlayerResult>,
    pub map_names: Vec<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub round_tag_ids: Vec<String>,
    pub match_tag_ids: Vec<String>,
    pub weapon_names: Vec<WeaponName>,
    pub headshot: TriStateFilter,
    pub no_scope: TriStateFilter,
    pub wallbang: TriStateFilter,
    pub jump: TriStateFilter,
    pub through_smoke: TriStateFilter,
    pub team_kill: TriStateFilter,
    pub collateral_kill: TriStateFilter,
}

impl Default for FinderState {
    fn default() -> Self {
        initial_search_state()
    }
}

/// Initial state matching `initialState` in `ui/search/search-reducer.ts`.
pub fn initial_search_state() -> FinderState {
    FinderState {
        status: Status::Idle,
        event: SearchEvent::FiveKill,
        result: Vec::new(),
        players: Vec::new(),
        victims: Vec::new(),
        map_names: Vec::new(),
        start_date: None,
        end_date: None,
        demo_sources: Vec::new(),
        round_tag_ids: Vec::new(),
        match_tag_ids: Vec::new(),
        weapon_names: Vec::new(),
        headshot: TriStateFilter::All,
        no_scope: TriStateFilter::All,
        wallbang: TriStateFilter::All,
        jump: TriStateFilter::All,
        through_smoke: TriStateFilter::All,
        team_kill: TriStateFilter::All,
        collateral_kill: TriStateFilter::All,
    }
}

/// Pure reducer port of `searchReducer` in `ui/search/search-reducer.ts`.
pub fn search_reducer(mut state: FinderState, action: SearchAction) -> FinderState {
    match action {
        SearchAction::SearchEventChanged { event } => {
            state.event = event;
            state.status = Status::Idle;
            state.result.clear();
        }
        SearchAction::PlayerSelected { player } => {
            if !state.players.iter().any(|p| p.steam_id == player.steam_id) {
                state.players.push(player);
            }
        }
        SearchAction::PlayerRemoved { steam_id } => {
            state.players.retain(|p| p.steam_id != steam_id);
        }
        SearchAction::VictimSelected { victim } => {
            if !state.victims.iter().any(|v| v.steam_id == victim.steam_id) {
                state.victims.push(victim);
            }
        }
        SearchAction::VictimRemoved { steam_id } => {
            state.victims.retain(|v| v.steam_id != steam_id);
        }
        SearchAction::MapSelected { map_name } => {
            if !state.map_names.contains(&map_name) {
                state.map_names.push(map_name);
            }
        }
        SearchAction::MapRemoved { map_name } => {
            state.map_names.retain(|m| m != &map_name);
        }
        SearchAction::DemoSourcesChanged { demo_sources } => {
            state.demo_sources = demo_sources;
        }
        SearchAction::RoundTagIdsChanged { tag_ids } => {
            state.round_tag_ids = tag_ids;
        }
        SearchAction::MatchTagIdsChanged { tag_ids } => {
            state.match_tag_ids = tag_ids;
        }
        SearchAction::WeaponNamesChanged { weapon_names } => {
            state.weapon_names = weapon_names;
        }
        SearchAction::HeadshotChanged { headshot } => {
            state.headshot = headshot;
        }
        SearchAction::NoScopeChanged { no_scope } => {
            state.no_scope = no_scope;
        }
        SearchAction::WallbangChanged { wallbang } => {
            state.wallbang = wallbang;
        }
        SearchAction::JumpChanged { jump } => {
            state.jump = jump;
        }
        SearchAction::ThroughSmokeChanged { through_smoke } => {
            state.through_smoke = through_smoke;
        }
        SearchAction::TeamKillChanged { team_kill } => {
            state.team_kill = team_kill;
        }
        SearchAction::CollateralKillChanged { collateral_kill } => {
            state.collateral_kill = collateral_kill;
        }
        SearchAction::PeriodChanged {
            start_date,
            end_date,
        } => {
            state.start_date = start_date;
            state.end_date = end_date;
        }
        SearchAction::RoundCommentUpdated(payload) => {
            for item in &mut state.result {
                match item {
                    SearchResultItem::Round(round)
                        if round.match_checksum == payload.checksum
                            && round.number == payload.number =>
                    {
                        round.comment = payload.comment.clone();
                    }
                    SearchResultItem::Kill(kill)
                        if kill.match_checksum == payload.checksum
                            && kill.round_number == payload.number =>
                    {
                        kill.round_comment = payload.comment.clone();
                    }
                    SearchResultItem::MultiKill(mk)
                        if mk.match_checksum == payload.checksum
                            && mk.round_number == payload.number =>
                    {
                        mk.round_comment = payload.comment.clone();
                    }
                    SearchResultItem::Clutch(clutch)
                        if clutch.match_checksum == payload.checksum
                            && clutch.round_number == payload.number =>
                    {
                        clutch.round_comment = payload.comment.clone();
                    }
                    SearchResultItem::NinjaDefuse(nd)
                        if nd.match_checksum == payload.checksum
                            && nd.round_number == payload.number =>
                    {
                        nd.round_comment = payload.comment.clone();
                    }
                    _ => {}
                }
            }
        }
        SearchAction::SearchStart => {
            state.status = Status::Loading;
        }
        SearchAction::SearchSuccess { result } => {
            state.status = Status::Success;
            state.result = result;
        }
        SearchAction::SearchError { .. } => {
            state.status = Status::Error;
        }
    }

    state
}

/// Port of `useSearchState`.
pub fn use_search_state(state: &FinderState) -> &FinderState {
    state
}

// ---------------------------------------------------------------------------
// filters/*
// ---------------------------------------------------------------------------

/// Model matching `KillsFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillsFilterModel {
    pub is_visible: bool,
    pub headshot: TriStateFilter,
    pub no_scope: TriStateFilter,
    pub wallbang: TriStateFilter,
    pub jump: TriStateFilter,
    pub through_smoke: TriStateFilter,
    pub team_kill: TriStateFilter,
    pub collateral_kill: TriStateFilter,
}

pub fn build_kills_filter_model(state: &FinderState) -> KillsFilterModel {
    KillsFilterModel {
        is_visible: state.event == SearchEvent::Kills,
        headshot: state.headshot,
        no_scope: state.no_scope,
        wallbang: state.wallbang,
        jump: state.jump,
        through_smoke: state.through_smoke,
        team_kill: state.team_kill,
        collateral_kill: state.collateral_kill,
    }
}

/// Options matching `useSearchEventOptions` in `search-event-input.tsx`.
pub fn search_event_options() -> Vec<SelectOption<SearchEvent>> {
    vec![
        SelectOption {
            label: "Kills".to_string(),
            value: SearchEvent::Kills,
        },
        SelectOption {
            label: "5 kills".to_string(),
            value: SearchEvent::FiveKill,
        },
        SelectOption {
            label: "4 kills".to_string(),
            value: SearchEvent::FourKill,
        },
        SelectOption {
            label: "1 versus 5".to_string(),
            value: SearchEvent::OneVsFive,
        },
        SelectOption {
            label: "1 versus 4".to_string(),
            value: SearchEvent::OneVsFour,
        },
        SelectOption {
            label: "1 versus 3".to_string(),
            value: SearchEvent::OneVsThree,
        },
        SelectOption {
            label: "Ninja defuse".to_string(),
            value: SearchEvent::NinjaDefuse,
        },
        SelectOption {
            label: "Round start".to_string(),
            value: SearchEvent::RoundStart,
        },
    ]
}

/// Map autocomplete request matching `SearchMapsInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapNamesFilter {
    pub name: String,
    pub ignored_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchMapsRequest {
    pub message_name: &'static str,
    pub payload: MapNamesFilter,
}

pub fn build_search_maps_request(name: &str, ignored_names: &[String]) -> SearchMapsRequest {
    SearchMapsRequest {
        message_name: renderer_client_message_name::SEARCH_MAPS,
        payload: MapNamesFilter {
            name: name.to_string(),
            ignored_names: ignored_names.to_vec(),
        },
    }
}

/// Player autocomplete request matching `SearchPlayersInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayersFilter {
    pub steam_id_or_name: String,
    pub ignored_steam_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchPlayersRequest {
    pub message_name: &'static str,
    pub payload: PlayersFilter,
}

pub fn build_search_players_request(
    steam_id_or_name: &str,
    ignored_players: &[PlayerResult],
) -> SearchPlayersRequest {
    SearchPlayersRequest {
        message_name: renderer_client_message_name::SEARCH_PLAYERS,
        payload: PlayersFilter {
            steam_id_or_name: steam_id_or_name.to_string(),
            ignored_steam_ids: ignored_players.iter().map(|p| p.steam_id.clone()).collect(),
        },
    }
}

// ---------------------------------------------------------------------------
// results/result-row.tsx & results/virtual-list-results.tsx
// ---------------------------------------------------------------------------

/// Computes action duration in seconds matching `ActionDuration` in `result-row.tsx`.
pub fn action_duration_seconds(start_tick: i64, end_tick: i64, tickrate: u32) -> f64 {
    if end_tick > start_tick && tickrate > 0 {
        round_number((end_tick - start_tick) as f64 / tickrate as f64, None)
    } else {
        0.0
    }
}

/// Virtual item slice matching `@tanstack/react-virtual` layout in `virtual-list-results.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualItem {
    pub index: usize,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VirtualListLayout {
    pub total_size: usize,
    pub padding_top: usize,
    pub padding_bottom: usize,
    pub virtual_items: Vec<VirtualItem>,
}

/// Computes virtual window geometry (`estimateSize = 58`, `overscan = 10`).
pub fn compute_virtual_list_layout(
    item_count: usize,
    scroll_offset: usize,
    viewport_height: usize,
) -> VirtualListLayout {
    let total_size = item_count * VIRTUAL_LIST_ESTIMATE_SIZE;
    if item_count == 0 {
        return VirtualListLayout {
            total_size: 0,
            padding_top: 0,
            padding_bottom: 0,
            virtual_items: Vec::new(),
        };
    }

    let first_visible = scroll_offset / VIRTUAL_LIST_ESTIMATE_SIZE;
    let visible_end_px = scroll_offset.saturating_add(viewport_height);
    let last_visible = if viewport_height == 0 {
        first_visible
    } else {
        visible_end_px.saturating_sub(1) / VIRTUAL_LIST_ESTIMATE_SIZE
    };

    let start_index = first_visible.saturating_sub(VIRTUAL_LIST_OVERSCAN);
    let end_index = last_visible
        .saturating_add(VIRTUAL_LIST_OVERSCAN)
        .min(item_count - 1);

    let virtual_items: Vec<VirtualItem> = (start_index..=end_index)
        .map(|index| {
            let start = index * VIRTUAL_LIST_ESTIMATE_SIZE;
            VirtualItem {
                index,
                start,
                end: start + VIRTUAL_LIST_ESTIMATE_SIZE,
            }
        })
        .collect();

    let padding_top = virtual_items.first().map_or(0, |item| item.start);
    let padding_bottom = last_array_item(&virtual_items).map_or(0, |item| total_size - item.end);

    VirtualListLayout {
        total_size,
        padding_top,
        padding_bottom,
        virtual_items,
    }
}

// ---------------------------------------------------------------------------
// results/{clutches,kills,multi-kills,ninja-defuse,rounds}-result(s).tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClutchResultRowModel {
    pub id: String,
    pub map_name: String,
    pub side: TeamNumber,
    pub clutcher_name: String,
    pub clutcher_steam_id: String,
    pub round_number: u32,
    pub date: String,
    pub round_comment: Option<String>,
    pub demo_path: String,
    pub game: Game,
    pub watch_tick: i64,
    pub match_checksum: String,
}

pub fn build_clutches_results_models(clutches: &[ClutchResult]) -> Vec<ClutchResultRowModel> {
    clutches
        .iter()
        .map(|c| ClutchResultRowModel {
            id: c.id.clone(),
            map_name: c.map_name.clone(),
            side: c.side,
            clutcher_name: c.clutcher_name.clone(),
            clutcher_steam_id: c.clutcher_steam_id.clone(),
            round_number: c.round_number,
            date: c.date.clone(),
            round_comment: (!c.round_comment.is_empty()).then(|| c.round_comment.clone()),
            demo_path: c.demo_path.clone(),
            game: c.game,
            watch_tick: c.tick - 64 * 5,
            match_checksum: c.match_checksum.clone(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillResultRowModel {
    pub id: String,
    pub is_single_kill: bool,
    pub collapse_enabled: bool,
    pub map_name: String,
    pub side: TeamNumber,
    pub killer_name: String,
    pub killer_steam_id: String,
    pub round_number: u32,
    pub death_count: usize,
    pub single_kill_time_to_kill: Option<f64>,
    pub date: String,
    pub round_comment: Option<String>,
    pub demo_path: String,
    pub game: Game,
    pub watch_tick: i64,
    pub match_checksum: String,
    pub kills: Vec<Kill>,
}

pub fn build_kills_results_models(kills: &[KillResult]) -> Vec<KillResultRowModel> {
    kills
        .iter()
        .map(|k| {
            let death_count = k.kills.len();
            let is_single_kill = death_count == 1;
            let single_kill_time_to_kill = if is_single_kill {
                k.kills[0].time_to_kill
            } else {
                None
            };
            KillResultRowModel {
                id: k.id.clone(),
                is_single_kill,
                collapse_enabled: !is_single_kill,
                map_name: k.map_name.clone(),
                side: k.side,
                killer_name: k.killer_name.clone(),
                killer_steam_id: k.killer_steam_id.clone(),
                round_number: k.round_number,
                death_count,
                single_kill_time_to_kill,
                date: k.date.clone(),
                round_comment: (!k.round_comment.is_empty()).then(|| k.round_comment.clone()),
                demo_path: k.demo_path.clone(),
                game: k.game,
                watch_tick: k.tick - 64 * 5,
                match_checksum: k.match_checksum.clone(),
                kills: k.kills.clone(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultiKillResultRowModel {
    pub id: String,
    pub map_name: String,
    pub side: TeamNumber,
    pub killer_name: String,
    pub killer_steam_id: String,
    pub round_number: u32,
    pub date: String,
    pub action_duration_secs: f64,
    pub round_comment: Option<String>,
    pub demo_path: String,
    pub game: Game,
    pub watch_tick: i64,
    pub match_checksum: String,
    pub kills: Vec<Kill>,
}

/// Port of `MultiKillsResults`: skips entries with fewer than 2 kills.
pub fn build_multi_kills_results_models(
    multi_kills: &[MultiKillResult],
) -> Vec<MultiKillResultRowModel> {
    multi_kills
        .iter()
        .filter(|mk| mk.kills.len() >= 2)
        .map(|mk| {
            let first_tick = mk.kills[0].tick;
            let last_tick = last_array_item(&mk.kills).map_or(first_tick, |k| k.tick);
            MultiKillResultRowModel {
                id: mk.id.clone(),
                map_name: mk.map_name.clone(),
                side: mk.side,
                killer_name: mk.killer_name.clone(),
                killer_steam_id: mk.killer_steam_id.clone(),
                round_number: mk.round_number,
                date: mk.date.clone(),
                action_duration_secs: action_duration_seconds(
                    first_tick,
                    last_tick,
                    mk.match_tickrate,
                ),
                round_comment: (!mk.round_comment.is_empty()).then(|| mk.round_comment.clone()),
                demo_path: mk.demo_path.clone(),
                game: mk.game,
                watch_tick: mk.tick - (mk.match_tickrate as i64) * 5,
                match_checksum: mk.match_checksum.clone(),
                kills: mk.kills.clone(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NinjaDefuseResultRowModel {
    pub id: String,
    pub map_name: String,
    pub defuser_name: String,
    pub defuser_steam_id: String,
    pub round_number: u32,
    pub ct_alive_count: u32,
    pub t_alive_count: u32,
    pub date: String,
    pub round_comment: Option<String>,
    pub demo_path: String,
    pub game: Game,
    pub watch_tick: i64,
    pub match_checksum: String,
}

pub fn build_ninja_defuse_results_models(
    bombs_defused: &[NinjaDefuseResult],
) -> Vec<NinjaDefuseResultRowModel> {
    bombs_defused
        .iter()
        .map(|bd| NinjaDefuseResultRowModel {
            id: bd.id.clone(),
            map_name: bd.map_name.clone(),
            defuser_name: bd.defuser_name.clone(),
            defuser_steam_id: bd.defuser_steam_id.clone(),
            round_number: bd.round_number,
            ct_alive_count: bd.ct_alive_count,
            t_alive_count: bd.t_alive_count,
            date: bd.date.clone(),
            round_comment: (!bd.round_comment.is_empty()).then(|| bd.round_comment.clone()),
            demo_path: bd.demo_path.clone(),
            game: bd.game,
            watch_tick: bd.tick - 64 * 20,
            match_checksum: bd.match_checksum.clone(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundResultRowModel {
    pub id: String,
    pub map_name: String,
    pub round_number: u32,
    pub date: String,
    pub tag_ids: Vec<String>,
    pub comment: Option<String>,
    pub demo_path: String,
    pub game: Game,
    pub watch_tick: i64,
    pub match_checksum: String,
}

pub fn build_rounds_result_models(rounds: &[RoundResult]) -> Vec<RoundResultRowModel> {
    rounds
        .iter()
        .map(|r| RoundResultRowModel {
            id: r.id.clone(),
            map_name: r.map_name.clone(),
            round_number: r.number,
            date: r.date.clone(),
            tag_ids: r.tag_ids.clone(),
            comment: (!r.comment.is_empty()).then(|| r.comment.clone()),
            demo_path: r.demo_path.clone(),
            game: r.game,
            watch_tick: r.start_tick - 64 * 5,
            match_checksum: r.match_checksum.clone(),
        })
        .collect()
}

// ---------------------------------------------------------------------------
// search-results.tsx
// ---------------------------------------------------------------------------

/// Branch rendered by `SearchResults`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum SearchResultsView {
    Message(&'static str),
    MultiKills(Vec<MultiKillResultRowModel>),
    Clutches(Vec<ClutchResultRowModel>),
    Kills(Vec<KillResultRowModel>),
    NinjaDefuses(Vec<NinjaDefuseResultRowModel>),
    Rounds(Vec<RoundResultRowModel>),
}

/// Port of `SearchResults` in `ui/search/search-results.tsx`.
pub fn resolve_search_results_view(state: &FinderState, match_checksums: &[String]) -> SearchResultsView {
    if match_checksums.is_empty() {
        return SearchResultsView::Message("You have to analyze demos first to search for events.");
    }

    match state.status {
        Status::Idle => {
            return SearchResultsView::Message("Click on the search button to reveal events.");
        }
        Status::Loading => {
            return SearchResultsView::Message("Searching…");
        }
        Status::Error => {
            return SearchResultsView::Message("An error occurred.");
        }
        Status::Success if state.result.is_empty() => {
            return SearchResultsView::Message("No results found.");
        }
        Status::Success => {}
    }

    match state.event {
        SearchEvent::FiveKill | SearchEvent::FourKill => {
            let items: Vec<MultiKillResult> = state
                .result
                .iter()
                .filter_map(|item| match item {
                    SearchResultItem::MultiKill(mk) => Some(mk.clone()),
                    _ => None,
                })
                .collect();
            SearchResultsView::MultiKills(build_multi_kills_results_models(&items))
        }
        SearchEvent::OneVsFive | SearchEvent::OneVsFour | SearchEvent::OneVsThree => {
            let items: Vec<ClutchResult> = state
                .result
                .iter()
                .filter_map(|item| match item {
                    SearchResultItem::Clutch(c) => Some(c.clone()),
                    _ => None,
                })
                .collect();
            SearchResultsView::Clutches(build_clutches_results_models(&items))
        }
        SearchEvent::Kills => {
            let items: Vec<KillResult> = state
                .result
                .iter()
                .filter_map(|item| match item {
                    SearchResultItem::Kill(k) => Some(k.clone()),
                    _ => None,
                })
                .collect();
            SearchResultsView::Kills(build_kills_results_models(&items))
        }
        SearchEvent::NinjaDefuse => {
            let items: Vec<NinjaDefuseResult> = state
                .result
                .iter()
                .filter_map(|item| match item {
                    SearchResultItem::NinjaDefuse(nd) => Some(nd.clone()),
                    _ => None,
                })
                .collect();
            SearchResultsView::NinjaDefuses(build_ninja_defuse_results_models(&items))
        }
        SearchEvent::RoundStart => {
            let items: Vec<RoundResult> = state
                .result
                .iter()
                .filter_map(|item| match item {
                    SearchResultItem::Round(r) => Some(r.clone()),
                    _ => None,
                })
                .collect();
            SearchResultsView::Rounds(build_rounds_result_models(&items))
        }
    }
}

// ---------------------------------------------------------------------------
// search.tsx
// ---------------------------------------------------------------------------

/// Matches `event.toLowerCase().includes('kill')` in `search.tsx`.
pub fn is_event_with_kills(event: SearchEvent) -> bool {
    event.as_str().to_lowercase().contains("kill")
}

/// WS payload sent for `RendererClientMessageName.SearchEvent`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchEventPayload {
    pub event: SearchEvent,
    pub steam_ids: Vec<String>,
    pub map_names: Vec<String>,
    pub weapon_names: Vec<WeaponName>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub round_tag_ids: Vec<String>,
    pub match_tag_ids: Vec<String>,
    pub victim_steam_ids: Vec<String>,
    pub headshot: TriStateFilter,
    pub no_scope: TriStateFilter,
    pub wallbang: TriStateFilter,
    pub jump: TriStateFilter,
    pub through_smoke: TriStateFilter,
    pub team_kill: TriStateFilter,
    pub collateral_kill: TriStateFilter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SearchEventRequest {
    pub message_name: &'static str,
    pub payload: SearchEventPayload,
}

/// Builds the search request payload matching `search()` in `search.tsx`.
pub fn build_search_event_request(state: &FinderState) -> SearchEventRequest {
    SearchEventRequest {
        message_name: renderer_client_message_name::SEARCH_EVENT,
        payload: SearchEventPayload {
            event: state.event,
            steam_ids: state.players.iter().map(|p| p.steam_id.clone()).collect(),
            map_names: state.map_names.clone(),
            weapon_names: state.weapon_names.clone(),
            start_date: state.start_date.clone(),
            end_date: state.end_date.clone(),
            demo_sources: state.demo_sources.clone(),
            round_tag_ids: state.round_tag_ids.clone(),
            match_tag_ids: state.match_tag_ids.clone(),
            victim_steam_ids: state.victims.iter().map(|v| v.steam_id.clone()).collect(),
            headshot: state.headshot,
            no_scope: state.no_scope,
            wallbang: state.wallbang,
            jump: state.jump,
            through_smoke: state.through_smoke,
            team_kill: state.team_kill,
            collateral_kill: state.collateral_kill,
        },
    }
}

/// Converts a `DateRange` selection into `SearchAction::PeriodChanged`.
pub fn period_range_to_action(range: Option<&DateRange>) -> SearchAction {
    SearchAction::PeriodChanged {
        start_date: format_date(range.and_then(|r| r.from)),
        end_date: format_date(range.and_then(|r| r.to)),
    }
}

/// Matches the Ctrl/Cmd + Enter keyboard listener in `search.tsx`.
pub fn should_trigger_search_shortcut(
    key: &str,
    ctrl_key: bool,
    meta_key: bool,
    is_mac: bool,
) -> bool {
    key == "Enter" && is_ctrl_or_cmd_event(ctrl_key, meta_key, is_mac)
}

/// Sidebar model matching `Search` in `search.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchSidebarModel {
    pub is_loading: bool,
    pub is_event_with_kills: bool,
    pub can_filter_on_victims: bool,
    pub can_filter_on_weapons: bool,
    pub kills_filter_visible: bool,
    pub has_weapons_filter: bool,
    pub has_sources_filter: bool,
    pub has_match_tags_filter: bool,
    pub has_round_tags_filter: bool,
    pub weapon_count: usize,
}

pub fn build_search_sidebar_model(state: &FinderState) -> SearchSidebarModel {
    let with_kills = is_event_with_kills(state.event);
    SearchSidebarModel {
        is_loading: state.status == Status::Loading,
        is_event_with_kills: with_kills,
        can_filter_on_victims: with_kills,
        can_filter_on_weapons: with_kills,
        kills_filter_visible: state.event == SearchEvent::Kills,
        has_weapons_filter: !state.weapon_names.is_empty(),
        has_sources_filter: !state.demo_sources.is_empty(),
        has_match_tags_filter: !state.match_tag_ids.is_empty(),
        has_round_tags_filter: !state.round_tag_ids.is_empty(),
        weapon_count: SEARCH_WEAPONS.len(),
    }
}
