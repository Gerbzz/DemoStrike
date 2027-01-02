//! Pure-Rust port of `src/ui/routes-paths.ts` and `src/ui/router.tsx`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/routes-paths.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/router.tsx

use serde::{Deserialize, Serialize};

/// Route path constants mirroring upstream `RoutePath`.
pub mod route_path {
    pub const DEMOS: &str = "/demos";
    pub const MATCHES: &str = "/matches";
    pub const MATCH_HEATMAP: &str = "heatmap";
    pub const MATCH_ROUNDS: &str = "rounds";
    pub const MATCH_PLAYERS: &str = "players";
    pub const MATCH_WEAPONS: &str = "weapons";
    pub const MATCH_DUELS: &str = "duels";
    pub const MATCH_OPENING_DUELS_STATS: &str = "opening-duels-stats";
    pub const MATCH_OPENING_DUELS_MAP: &str = "opening-duels-map";
    pub const MATCH_GRENADES: &str = "grenades";
    pub const MATCH_GRENADES_FINDER: &str = "finder";
    pub const MATCH_2D_VIEWER: &str = "viewer-2d";
    pub const MATCH_VIDEO: &str = "video";
    pub const MATCH_CHAT: &str = "chat";
    pub const MATCH_ECONOMY: &str = "economy";
    pub const ANALYSES: &str = "/analyses";
    pub const PLAYERS: &str = "/players";
    pub const PLAYER_CHARTS: &str = "charts";
    pub const PLAYER_RANK: &str = "rank";
    pub const PLAYER_MATCHES: &str = "matches";
    pub const PLAYER_MAPS: &str = "maps";
    pub const PLAYER_HEATMAP: &str = "heatmap";
    pub const PLAYER_AIM: &str = "aim";
    /// Preserves upstream key spelling `PinnerPlayer: '/pinned-player'`.
    pub const PINNER_PLAYER: &str = "/pinned-player";
    pub const SEARCH: &str = "/search";
    pub const DOWNLOADS: &str = "/downloads";
    pub const DOWNLOADS_FACEIT: &str = "faceit";
    pub const DOWNLOADS_RENOWN: &str = "renown";
    pub const DOWNLOADS_5EPLAY: &str = "5eplay";
    pub const DOWNLOADS_PENDING: &str = "pending";
    pub const BAN: &str = "/ban";
    pub const TEAMS: &str = "/teams";
    pub const TEAM_HEATMAP: &str = "heatmap";
    pub const TEAM_MATCHES: &str = "matches";
    pub const TEAM_PERFORMANCE: &str = "performance";
    pub const TEAM_MAPS: &str = "maps";
    pub const VIDEOS: &str = "/videos";
}

/// Typed representation of upstream `RoutePath` union.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RoutePath {
    Demos,
    Matches,
    MatchHeatmap,
    MatchRounds,
    MatchPlayers,
    MatchWeapons,
    MatchDuels,
    MatchOpeningDuelsStats,
    MatchOpeningDuelsMap,
    MatchGrenades,
    MatchGrenadesFinder,
    Match2dViewer,
    MatchVideo,
    MatchChat,
    MatchEconomy,
    Analyses,
    Players,
    PlayerCharts,
    PlayerRank,
    PlayerMatches,
    PlayerMaps,
    PlayerHeatmap,
    PlayerAim,
    PinnerPlayer,
    Search,
    Downloads,
    DownloadsFaceit,
    DownloadsRenown,
    Downloads5EPlay,
    DownloadsPending,
    Ban,
    Teams,
    TeamHeatmap,
    TeamMatches,
    TeamPerformance,
    TeamMaps,
    Videos,
}

impl RoutePath {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Demos => route_path::DEMOS,
            Self::Matches => route_path::MATCHES,
            Self::MatchHeatmap => route_path::MATCH_HEATMAP,
            Self::MatchRounds => route_path::MATCH_ROUNDS,
            Self::MatchPlayers => route_path::MATCH_PLAYERS,
            Self::MatchWeapons => route_path::MATCH_WEAPONS,
            Self::MatchDuels => route_path::MATCH_DUELS,
            Self::MatchOpeningDuelsStats => route_path::MATCH_OPENING_DUELS_STATS,
            Self::MatchOpeningDuelsMap => route_path::MATCH_OPENING_DUELS_MAP,
            Self::MatchGrenades => route_path::MATCH_GRENADES,
            Self::MatchGrenadesFinder => route_path::MATCH_GRENADES_FINDER,
            Self::Match2dViewer => route_path::MATCH_2D_VIEWER,
            Self::MatchVideo => route_path::MATCH_VIDEO,
            Self::MatchChat => route_path::MATCH_CHAT,
            Self::MatchEconomy => route_path::MATCH_ECONOMY,
            Self::Analyses => route_path::ANALYSES,
            Self::Players => route_path::PLAYERS,
            Self::PlayerCharts => route_path::PLAYER_CHARTS,
            Self::PlayerRank => route_path::PLAYER_RANK,
            Self::PlayerMatches => route_path::PLAYER_MATCHES,
            Self::PlayerMaps => route_path::PLAYER_MAPS,
            Self::PlayerHeatmap => route_path::PLAYER_HEATMAP,
            Self::PlayerAim => route_path::PLAYER_AIM,
            Self::PinnerPlayer => route_path::PINNER_PLAYER,
            Self::Search => route_path::SEARCH,
            Self::Downloads => route_path::DOWNLOADS,
            Self::DownloadsFaceit => route_path::DOWNLOADS_FACEIT,
            Self::DownloadsRenown => route_path::DOWNLOADS_RENOWN,
            Self::Downloads5EPlay => route_path::DOWNLOADS_5EPLAY,
            Self::DownloadsPending => route_path::DOWNLOADS_PENDING,
            Self::Ban => route_path::BAN,
            Self::Teams => route_path::TEAMS,
            Self::TeamHeatmap => route_path::TEAM_HEATMAP,
            Self::TeamMatches => route_path::TEAM_MATCHES,
            Self::TeamPerformance => route_path::TEAM_PERFORMANCE,
            Self::TeamMaps => route_path::TEAM_MAPS,
            Self::Videos => route_path::VIDEOS,
        }
    }
}

/// Pure-Rust equivalent of JS `encodeURIComponent`.
pub fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unescaped = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unescaped {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(nibble_to_hex(byte >> 4));
            out.push(nibble_to_hex(byte & 0x0F));
        }
    }
    out
}

const fn nibble_to_hex(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        10..=15 => (b'A' + (n - 10)) as char,
        _ => '0',
    }
}

/// Pure-Rust equivalent of JS `decodeURIComponent` for UTF-8 strings.
pub fn decode_uri_component(input: &str) -> Result<String, String> {
    let bytes = input.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(format!("truncated percent-encoding in '{input}'"));
            }
            let hi = hex_to_nibble(bytes[i + 1])
                .ok_or_else(|| format!("invalid hex digit in '{input}'"))?;
            let lo = hex_to_nibble(bytes[i + 2])
                .ok_or_else(|| format!("invalid hex digit in '{input}'"))?;
            decoded.push((hi << 4) | lo);
            i += 3;
        } else {
            decoded.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(decoded).map_err(|err| err.to_string())
}

const fn hex_to_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn build_demo_path(demo_path: &str) -> String {
    let sanitized_path = encode_uri_component(demo_path);
    format!("{}/{sanitized_path}", route_path::DEMOS)
}

pub fn build_match_path(checksum: &str) -> String {
    format!("{}/{checksum}", route_path::MATCHES)
}

pub fn build_match_rounds_path(checksum: &str) -> String {
    format!(
        "{}/{checksum}/{}",
        route_path::MATCHES,
        route_path::MATCH_ROUNDS
    )
}

pub fn build_match_player_path(checksum: &str, steam_id: &str) -> String {
    format!(
        "{}/{checksum}/{}/{steam_id}",
        route_path::MATCHES,
        route_path::MATCH_PLAYERS
    )
}

pub fn build_match_round_path(checksum: &str, round_number: u32) -> String {
    format!("{}/{round_number}", build_match_rounds_path(checksum))
}

pub fn build_match_2d_viewer_round_path(checksum: &str, round_number: u32) -> String {
    format!(
        "{}/{}/{round_number}",
        build_match_path(checksum),
        route_path::MATCH_2D_VIEWER
    )
}

pub fn build_match_video_path(checksum: &str) -> String {
    format!("{}/{}", build_match_path(checksum), route_path::MATCH_VIDEO)
}

pub fn build_player_path(player_steam_id: &str) -> String {
    format!("{}/{player_steam_id}", route_path::PLAYERS)
}

pub fn build_player_matches_path(player_steam_id: &str) -> String {
    format!(
        "{}/{}",
        build_player_path(player_steam_id),
        route_path::PLAYER_MATCHES
    )
}

pub fn build_pending_download_path() -> String {
    format!(
        "{}/{}",
        route_path::DOWNLOADS,
        route_path::DOWNLOADS_PENDING
    )
}

pub fn build_team_path(name: &str) -> String {
    format!("{}/{name}", route_path::TEAMS)
}

/// Component identifier rendered at a route in `router.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RouteElement {
    Root,
    ErrorBoundary,
    PinnedPlayer,
    Matches,
    MatchLoader,
    MatchOverview,
    Rounds,
    Round,
    MatchPlayersLoader,
    MatchPlayers,
    MatchHeatmap,
    MatchDuels,
    PlayersDuelsMatrix,
    OpeningDuelsStats,
    OpeningDuelsMapLoader,
    Weapons,
    MatchGrenades,
    GrenadesStats,
    GrenadesFinderLoader,
    Viewer2DLoader,
    VideoLoader,
    ChatMessages,
    Economy,
    Demos,
    DemoLoader,
    Players,
    Player,
    PlayerOverview,
    PlayerCharts,
    PlayerMaps,
    PlayerHeatmap,
    PlayerAim,
    PlayerRank,
    PlayerMatchesTable,
    Teams,
    Team,
    TeamOverview,
    TeamMaps,
    TeamHeatmap,
    TeamPerformance,
    TeamMatchesTable,
    Search,
    BanStats,
    Analyses,
    Downloads,
    ValveLastMatchesLoader,
    FaceitLastMatches,
    RenownLastMatches,
    FiveEPlayLastMatches,
    PendingDownloads,
    Videos,
    InitialRouteRedirector,
}

/// Declarative route tree node mirroring React Router `createHashRouter(createRoutesFromElements(...))`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteNode {
    pub path: Option<String>,
    pub index: bool,
    pub element: Option<RouteElement>,
    pub error_element: Option<RouteElement>,
    pub children: Vec<RouteNode>,
}

impl RouteNode {
    fn route(path: impl Into<String>, element: RouteElement, children: Vec<RouteNode>) -> Self {
        Self {
            path: Some(path.into()),
            index: false,
            element: Some(element),
            error_element: None,
            children,
        }
    }

    fn group(path: impl Into<String>, children: Vec<RouteNode>) -> Self {
        Self {
            path: Some(path.into()),
            index: false,
            element: None,
            error_element: None,
            children,
        }
    }

    fn index_route(element: RouteElement) -> Self {
        Self {
            path: None,
            index: true,
            element: Some(element),
            error_element: None,
            children: Vec::new(),
        }
    }
}

/// Complete declarative router definition mirroring `src/ui/router.tsx`.
pub fn build_app_router() -> RouteNode {
    let mut root = RouteNode::route(
        "/",
        RouteElement::Root,
        vec![
            RouteNode::route(route_path::PINNER_PLAYER, RouteElement::PinnedPlayer, vec![]),
            RouteNode::route(route_path::MATCHES, RouteElement::Matches, vec![]),
            RouteNode::route(
                format!("{}/:checksum", route_path::MATCHES),
                RouteElement::MatchLoader,
                vec![
                    RouteNode::index_route(RouteElement::MatchOverview),
                    RouteNode::group(
                        route_path::MATCH_ROUNDS,
                        vec![
                            RouteNode::index_route(RouteElement::Rounds),
                            RouteNode::route(":number", RouteElement::Round, vec![]),
                        ],
                    ),
                    RouteNode::group(
                        route_path::MATCH_PLAYERS,
                        vec![
                            RouteNode::index_route(RouteElement::MatchPlayersLoader),
                            RouteNode::route(":steamId", RouteElement::MatchPlayers, vec![]),
                        ],
                    ),
                    RouteNode::route(route_path::MATCH_HEATMAP, RouteElement::MatchHeatmap, vec![]),
                    RouteNode::route(
                        route_path::MATCH_DUELS,
                        RouteElement::MatchDuels,
                        vec![
                            RouteNode::index_route(RouteElement::PlayersDuelsMatrix),
                            RouteNode::route(
                                route_path::MATCH_OPENING_DUELS_STATS,
                                RouteElement::OpeningDuelsStats,
                                vec![],
                            ),
                            RouteNode::route(
                                route_path::MATCH_OPENING_DUELS_MAP,
                                RouteElement::OpeningDuelsMapLoader,
                                vec![],
                            ),
                        ],
                    ),
                    RouteNode::route(route_path::MATCH_WEAPONS, RouteElement::Weapons, vec![]),
                    RouteNode::route(
                        route_path::MATCH_GRENADES,
                        RouteElement::MatchGrenades,
                        vec![
                            RouteNode::index_route(RouteElement::GrenadesStats),
                            RouteNode::route(
                                route_path::MATCH_GRENADES_FINDER,
                                RouteElement::GrenadesFinderLoader,
                                vec![],
                            ),
                        ],
                    ),
                    RouteNode::group(
                        route_path::MATCH_2D_VIEWER,
                        vec![
                            RouteNode::index_route(RouteElement::Viewer2DLoader),
                            RouteNode::route(":number", RouteElement::Viewer2DLoader, vec![]),
                        ],
                    ),
                    RouteNode::route(route_path::MATCH_VIDEO, RouteElement::VideoLoader, vec![]),
                    RouteNode::route(route_path::MATCH_CHAT, RouteElement::ChatMessages, vec![]),
                    RouteNode::route(route_path::MATCH_ECONOMY, RouteElement::Economy, vec![]),
                ],
            ),
            RouteNode::route(route_path::DEMOS, RouteElement::Demos, vec![]),
            RouteNode::route(
                format!("{}/:path", route_path::DEMOS),
                RouteElement::DemoLoader,
                vec![],
            ),
            RouteNode::route(route_path::PLAYERS, RouteElement::Players, vec![]),
            RouteNode::route(
                format!("{}/:steamId", route_path::PLAYERS),
                RouteElement::Player,
                vec![
                    RouteNode::index_route(RouteElement::PlayerOverview),
                    RouteNode::route(route_path::PLAYER_CHARTS, RouteElement::PlayerCharts, vec![]),
                    RouteNode::route(route_path::PLAYER_MAPS, RouteElement::PlayerMaps, vec![]),
                    RouteNode::route(
                        route_path::PLAYER_HEATMAP,
                        RouteElement::PlayerHeatmap,
                        vec![],
                    ),
                    RouteNode::route(route_path::PLAYER_AIM, RouteElement::PlayerAim, vec![]),
                    RouteNode::route(route_path::PLAYER_RANK, RouteElement::PlayerRank, vec![]),
                    RouteNode::route(
                        route_path::PLAYER_MATCHES,
                        RouteElement::PlayerMatchesTable,
                        vec![],
                    ),
                ],
            ),
            RouteNode::route(route_path::TEAMS, RouteElement::Teams, vec![]),
            RouteNode::route(
                format!("{}/:name", route_path::TEAMS),
                RouteElement::Team,
                vec![
                    RouteNode::index_route(RouteElement::TeamOverview),
                    RouteNode::route(route_path::TEAM_MAPS, RouteElement::TeamMaps, vec![]),
                    RouteNode::route(route_path::TEAM_HEATMAP, RouteElement::TeamHeatmap, vec![]),
                    RouteNode::route(
                        route_path::TEAM_PERFORMANCE,
                        RouteElement::TeamPerformance,
                        vec![],
                    ),
                    RouteNode::route(
                        route_path::TEAM_MATCHES,
                        RouteElement::TeamMatchesTable,
                        vec![],
                    ),
                ],
            ),
            RouteNode::route(route_path::SEARCH, RouteElement::Search, vec![]),
            RouteNode::route(route_path::BAN, RouteElement::BanStats, vec![]),
            RouteNode::route(route_path::ANALYSES, RouteElement::Analyses, vec![]),
            RouteNode::route(
                route_path::DOWNLOADS,
                RouteElement::Downloads,
                vec![
                    RouteNode::index_route(RouteElement::ValveLastMatchesLoader),
                    RouteNode::route(
                        route_path::DOWNLOADS_FACEIT,
                        RouteElement::FaceitLastMatches,
                        vec![],
                    ),
                    RouteNode::route(
                        route_path::DOWNLOADS_RENOWN,
                        RouteElement::RenownLastMatches,
                        vec![],
                    ),
                    RouteNode::route(
                        route_path::DOWNLOADS_5EPLAY,
                        RouteElement::FiveEPlayLastMatches,
                        vec![],
                    ),
                    RouteNode::route(
                        route_path::DOWNLOADS_PENDING,
                        RouteElement::PendingDownloads,
                        vec![],
                    ),
                ],
            ),
            RouteNode::route(route_path::VIDEOS, RouteElement::Videos, vec![]),
            RouteNode::index_route(RouteElement::InitialRouteRedirector),
        ],
    );
    root.error_element = Some(RouteElement::ErrorBoundary);
    root
}

/// Flattened route entry for inspection and lookup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlattenedRoute {
    pub full_path: String,
    pub element: RouteElement,
}

/// Flattens a `RouteNode` tree into concrete `(full_path, element)` pairs.
pub fn flatten_routes(root: &RouteNode) -> Vec<FlattenedRoute> {
    let mut out = Vec::new();
    flatten_recursive(root, "", &mut out);
    out
}

fn join_paths(prefix: &str, seg: &str) -> String {
    if seg.starts_with('/') {
        seg.to_string()
    } else if prefix.is_empty() || prefix == "/" {
        format!("/{seg}")
    } else {
        format!("{prefix}/{seg}")
    }
}

fn flatten_recursive(node: &RouteNode, prefix: &str, out: &mut Vec<FlattenedRoute>) {
    let current = match (&node.path, node.index) {
        (Some(p), false) => join_paths(prefix, p),
        _ => {
            if prefix.is_empty() {
                "/".to_string()
            } else {
                prefix.to_string()
            }
        }
    };

    if let Some(element) = node.element {
        out.push(FlattenedRoute {
            full_path: current.clone(),
            element,
        });
    }

    for child in &node.children {
        flatten_recursive(child, &current, out);
    }
}
