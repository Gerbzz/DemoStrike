// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/avatar-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/performance-timeline-bar.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/performance-timeline.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/player-performance/round-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/use-valve-scoreboard-columns.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-match-overview.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-match-scoreboard.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/valve-match/valve-scoreboard-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/weapons-icons.ts
//! Valve match overview, scoreboard columns/table, performance timeline bar,
//! context menu command builders, and exhaustive `WeaponName` icon registry.

use serde::{Deserialize, Serialize};

use super::helpers::{get_team_color, hex_to_rgba};
use super::table_cells::AvatarCellState;
use super::table_core::{
    BuiltinSortKind, CellValue, ColumnDef, SortedColumn, TableRowData, TableState,
};
use super::types::{
    Game, RowSelection, SortDirection, TeamNumber, TextAlign, ValveMatch, ValvePlayer,
    ValvePlayerRound, WeaponName,
};

// --- valve-match/avatar-cell.tsx ---

pub fn build_valve_avatar_cell(player: &ValvePlayer, default_avatar: &str) -> AvatarCellState {
    AvatarCellState::new(player.avatar.as_deref(), default_avatar, &player.name, None)
}

// --- valve-match/player-performance/round-context-menu.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchRoundCommand {
    pub label: String,
    pub demo_path: String,
    pub additional_arguments: Vec<String>,
}

pub fn build_round_context_menu(demo_path: &str, round: &ValvePlayerRound) -> WatchRoundCommand {
    WatchRoundCommand {
        label: "Watch round".to_string(),
        demo_path: demo_path.to_string(),
        additional_arguments: vec![format!("startround:{}", round.number)],
    }
}

// --- valve-match/player-performance/performance-timeline-bar.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerformanceTimelineBarModel {
    pub round_number: u32,
    pub regular_kill_count: u32,
    pub headshot_kill_count: u32,
    pub hidden_slot_count: u32,
    pub show_mvp_star: bool,
    pub show_death_indicator: bool,
    pub color: String,
    pub win_background_gradient: Option<String>,
    pub can_open_context_menu: bool,
}

pub fn build_performance_timeline_bar(
    round: &ValvePlayerRound,
    demo_path: Option<&str>,
    game: Game,
) -> PerformanceTimelineBarModel {
    let regular_kill_count = round.kill_count.saturating_sub(round.headshot_count);
    let headshot_kill_count = round.headshot_count;
    let total_shown = regular_kill_count.saturating_add(headshot_kill_count);
    let hidden_slot_count = 5_u32.saturating_sub(total_shown);
    let color = get_team_color(round.team_number);
    let win_background_gradient = if round.has_won {
        let stop0 = hex_to_rgba(color, 0.8).unwrap_or_default();
        let stop2 = hex_to_rgba(color, 0.2).unwrap_or_default();
        let stop60 = hex_to_rgba(color, 0.03).unwrap_or_default();
        let stop100 = hex_to_rgba(color, 0.0).unwrap_or_default();
        Some(format!(
            "linear-gradient(to top, {stop0} 0%, {stop2} 2%, {stop60} 60%, {stop100} 100%)"
        ))
    } else {
        None
    };

    PerformanceTimelineBarModel {
        round_number: round.number,
        regular_kill_count,
        headshot_kill_count,
        hidden_slot_count,
        show_mvp_star: round.mvp_count > 0,
        show_death_indicator: round.death_count > 0,
        color: color.to_string(),
        win_background_gradient,
        can_open_context_menu: demo_path.is_some() && game == Game::CSGO,
    }
}

// --- valve-match/player-performance/performance-timeline.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PerformanceTimelineModel {
    pub title: String,
    pub bars: Vec<PerformanceTimelineBarModel>,
}

pub fn build_performance_timeline(
    player: &ValvePlayer,
    demo_path: Option<&str>,
    game: Game,
) -> PerformanceTimelineModel {
    let bars = player
        .rounds
        .iter()
        .map(|round| build_performance_timeline_bar(round, demo_path, game))
        .collect();
    PerformanceTimelineModel {
        title: format!("{} Round performance", player.name),
        bars,
    }
}

// --- valve-match/use-valve-scoreboard-columns.ts ---

pub fn build_valve_scoreboard_columns(row_height_px: u32) -> Vec<ColumnDef> {
    let mut avatar = ColumnDef::new("avatar", "avatar", row_height_px, "", "Avatar");
    avatar.cell_kind = Some("ValveAvatarCell".to_string());
    avatar.no_padding = true;
    avatar.allow_move = false;
    avatar.allow_resize = false;
    avatar.allow_sort = false;

    let name = ColumnDef::new("name", "name", 300, "Name", "Name");

    let mut kills = ColumnDef::new("kill-count", "killCount", 50, "K", "Kills");
    kills.max_width = Some(100);
    kills.text_align = TextAlign::Right;

    let mut assists = ColumnDef::new("assist-count", "assistCount", 50, "A", "Assists");
    assists.max_width = Some(100);
    assists.text_align = TextAlign::Right;

    let mut deaths = ColumnDef::new("death-count", "deathCount", 50, "D", "Deaths");
    deaths.max_width = Some(100);
    deaths.text_align = TextAlign::Right;

    let mut kd_diff = ColumnDef::new(
        "kill-death-diff",
        "killCount",
        50,
        "K/D diff",
        "Kill/Death difference",
    );
    kd_diff.max_width = Some(100);
    kd_diff.text_align = TextAlign::Right;
    kd_diff.cell_kind = Some("KillDeathDiffCell".to_string());
    kd_diff.sort_kind = BuiltinSortKind::KillDeathDiff;

    let mut mvp = ColumnDef::new("mvp", "mvp", 50, "MVP", "Most Valuable Player");
    mvp.max_width = Some(100);
    mvp.text_align = TextAlign::Right;

    let mut score = ColumnDef::new("score", "score", 50, "S", "Score");
    score.max_width = Some(100);
    score.text_align = TextAlign::Right;

    vec![avatar, name, kills, assists, deaths, kd_diff, mvp, score]
}

// --- valve-match/valve-match-scoreboard.tsx ---

impl TableRowData for ValvePlayer {
    fn row_id(&self) -> &str {
        &self.steam_id
    }

    fn field_value(&self, key: &str) -> CellValue {
        match key {
            "avatar" => self
                .avatar
                .as_deref()
                .map_or(CellValue::Null, |s| CellValue::Text(s.to_string())),
            "name" => CellValue::Text(self.name.clone()),
            "killCount" => CellValue::Int(i64::from(self.kill_count)),
            "assistCount" => CellValue::Int(i64::from(self.assist_count)),
            "deathCount" => CellValue::Int(i64::from(self.death_count)),
            "mvp" => CellValue::Int(i64::from(self.mvp)),
            "score" => CellValue::Int(i64::from(self.score)),
            _ => CellValue::Null,
        }
    }

    fn kill_death_diff(&self) -> Option<i32> {
        Some(self.kill_count - self.death_count)
    }
}

pub fn create_valve_scoreboard_table(
    players: Vec<ValvePlayer>,
    row_height_px: u32,
) -> TableState<ValvePlayer> {
    let columns = build_valve_scoreboard_columns(row_height_px);
    TableState::new(
        players,
        columns,
        RowSelection::Single,
        Some(SortedColumn {
            id: "kill-count".to_string(),
            direction: Some(SortDirection::Desc),
        }),
        None,
        true,
        false,
    )
}

// --- valve-match/valve-scoreboard-context-menu.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ValveScoreboardMenuItem {
    SeePlayerProfile,
    WatchPlayer,
    CopySteamId,
    ShowPlayerMatches,
    OpenSteamProfile,
    PinPlayer,
}

pub fn is_counter_strike_startable(game: Game) -> bool {
    matches!(game, Game::CSGO | Game::CS2 | Game::CS2LT)
}

pub fn build_valve_scoreboard_context_menu(
    demo_path: Option<&str>,
    game: Game,
) -> Vec<ValveScoreboardMenuItem> {
    let can_watch_player =
        demo_path.is_some() && is_counter_strike_startable(game) && game == Game::CSGO;
    let mut items = vec![ValveScoreboardMenuItem::SeePlayerProfile];
    if can_watch_player {
        items.push(ValveScoreboardMenuItem::WatchPlayer);
    }
    items.push(ValveScoreboardMenuItem::CopySteamId);
    items.push(ValveScoreboardMenuItem::ShowPlayerMatches);
    items.push(ValveScoreboardMenuItem::OpenSteamProfile);
    items.push(ValveScoreboardMenuItem::PinPlayer);
    items
}

// --- valve-match/valve-match-overview.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValveMatchTeamSection {
    pub team_name: String,
    pub team_score: i32,
    pub side: TeamNumber,
    pub color: String,
    pub players: Vec<ValvePlayer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValveMatchOverviewModel {
    pub show_analysis_in_progress: bool,
    pub ct_section: ValveMatchTeamSection,
    pub t_section: ValveMatchTeamSection,
    pub timeline: PerformanceTimelineModel,
}

pub fn build_valve_match_overview(
    valve_match: &ValveMatch,
    demo_path: Option<&str>,
    selected_player: &ValvePlayer,
    analyzing_checksums: &[String],
) -> ValveMatchOverviewModel {
    let cts = valve_match
        .players
        .iter()
        .filter(|p| p.start_match_team_number == TeamNumber::CT)
        .cloned()
        .collect();
    let terrorists = valve_match
        .players
        .iter()
        .filter(|p| p.start_match_team_number == TeamNumber::T)
        .cloned()
        .collect();
    let show_analysis_in_progress = valve_match
        .demo_checksum
        .as_deref()
        .is_some_and(|checksum| analyzing_checksums.iter().any(|c| c == checksum));

    ValveMatchOverviewModel {
        show_analysis_in_progress,
        ct_section: ValveMatchTeamSection {
            team_name: valve_match.team_name_started_ct.clone(),
            team_score: valve_match.score_team_started_ct,
            side: TeamNumber::CT,
            color: get_team_color(TeamNumber::CT).to_string(),
            players: cts,
        },
        t_section: ValveMatchTeamSection {
            team_name: valve_match.team_name_started_t.clone(),
            team_score: valve_match.score_team_started_t,
            side: TeamNumber::T,
            color: get_team_color(TeamNumber::T).to_string(),
            players: terrorists,
        },
        timeline: build_performance_timeline(selected_player, demo_path, valve_match.game),
    }
}

// --- weapons-icons.ts ---

/// Exhaustive icon component name registry mirroring `WEAPONS_ICONS`.
pub const fn get_weapon_icon_name(weapon: WeaponName) -> &'static str {
    match weapon {
        WeaponName::AK47 => "AK47Icon",
        WeaponName::AUG => "AUGIcon",
        WeaponName::AWP => "AWPIcon",
        WeaponName::Bomb => "BombIcon",
        WeaponName::CZ75 => "CZ75AIcon",
        WeaponName::Decoy => "DecoyIcon",
        WeaponName::DefuseKit => "DefuserIcon",
        WeaponName::Deagle => "DeagleIcon",
        WeaponName::DualBerettas => "DualEliteIcon",
        WeaponName::Famas => "FamasIcon",
        WeaponName::FiveSeven => "FiveSevenIcon",
        WeaponName::Flashbang => "FlashbangIcon",
        WeaponName::G3SG1 => "G3SG1Icon",
        WeaponName::GalilAR => "GalilarIcon",
        WeaponName::Glock => "GlockIcon",
        WeaponName::HEGrenade => "HeGrenadeIcon",
        WeaponName::Incendiary => "IncendiaryGrenadeIcon",
        WeaponName::Kevlar => "KevlarIcon",
        WeaponName::Helmet => "HelmetIcon",
        WeaponName::Knife => "KnifeIcon",
        WeaponName::M249 => "M249Icon",
        WeaponName::M4A1 => "M4A1Icon",
        WeaponName::M4A4 => "M4A4Icon",
        WeaponName::Mac10 => "Mac10Icon",
        WeaponName::MAG7 => "Mag7Icon",
        WeaponName::MP5 => "MP5SDIcon",
        WeaponName::MP7 => "MP7Icon",
        WeaponName::MP9 => "MP9Icon",
        WeaponName::Molotov => "MolotovIcon",
        WeaponName::Negev => "NegevIcon",
        WeaponName::Nova => "NovaIcon",
        WeaponName::P2000 => "P2000Icon",
        WeaponName::P250 => "P250Icon",
        WeaponName::P90 => "P90Icon",
        WeaponName::PPBizon => "BizonIcon",
        WeaponName::Revolver => "RevolverIcon",
        WeaponName::SawedOff => "SawedOffIcon",
        WeaponName::Scar20 => "Scar20Icon",
        WeaponName::SG553 => "SG553Icon",
        WeaponName::Smoke => "SmokeGrenadeIcon",
        WeaponName::Scout => "SSG08Icon",
        WeaponName::Tec9 => "Tec9Icon",
        WeaponName::UMP45 => "UMP45Icon",
        WeaponName::Unknown => "QuestionIcon",
        WeaponName::USP => "USPSIcon",
        WeaponName::World => "WorldIcon",
        WeaponName::XM1014 => "XM1014Icon",
        WeaponName::Zeus => "ZeusIcon",
    }
}

pub fn build_weapons_icons_map() -> Vec<(WeaponName, &'static str)> {
    WeaponName::ALL
        .iter()
        .copied()
        .map(|w| (w, get_weapon_icon_name(w)))
        .collect()
}
