// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/bans-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-opponent-score-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-result-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/focus-team-score-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/match-comment-widget.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/matches-focus-context.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/matches-focus.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/team-a-score-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/team-b-score-cell.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/matches/use-matches-columns.tsx
//! Matches table focus logic, cell view models, comment widget update check,
//! and complete 29-column definition builder.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::helpers::{get_team_score_class_name, is_blank_string};
use super::table_cells::{BanBadge, build_bans_cell};
use super::table_core::{BuiltinSortKind, ColumnDef, compare_nullable_i32};
use super::types::{MatchTable, SortDirection, TextAlign, UiComponentError};

// --- matches/matches-focus.ts ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum MatchesFocus {
    PinnedPlayer {
        #[serde(rename = "steamId")]
        steam_id: String,
    },
    Player {
        #[serde(rename = "steamId")]
        steam_id: String,
    },
    Team {
        #[serde(rename = "teamName")]
        team_name: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusScores {
    pub score: i32,
    pub opponent_score: i32,
}

/// Returns `None` when both teams share the same name or the focus is not in the match.
pub fn get_focus_scores(match_row: &MatchTable, focus: &MatchesFocus) -> Option<FocusScores> {
    if match_row.team_a_name == match_row.team_b_name {
        return None;
    }

    let team_name = match focus {
        MatchesFocus::Team { team_name } => Some(team_name.as_str()),
        MatchesFocus::PinnedPlayer { steam_id } | MatchesFocus::Player { steam_id } => match_row
            .players
            .iter()
            .find(|p| p.steam_id == *steam_id)
            .map(|p| p.team_name.as_str()),
    }?;

    if team_name == match_row.team_a_name {
        Some(FocusScores {
            score: match_row.team_a_score,
            opponent_score: match_row.team_b_score,
        })
    } else if team_name == match_row.team_b_name {
        Some(FocusScores {
            score: match_row.team_b_score,
            opponent_score: match_row.team_a_score,
        })
    } else {
        None
    }
}

/// Returns `Some(1)` for win, `Some(0)` for tie, `Some(-1)` for loss, `None` if unavailable.
pub fn get_focus_result(match_row: &MatchTable, focus: &MatchesFocus) -> Option<i32> {
    let scores = get_focus_scores(match_row, focus)?;
    Some((scores.score - scores.opponent_score).signum())
}

/// Matches without a value (`None`) always sort to the bottom regardless of direction.
pub fn compare_focus_values<F>(
    match_a: &MatchTable,
    match_b: &MatchTable,
    direction: Option<SortDirection>,
    get_value: F,
) -> Ordering
where
    F: Fn(&MatchTable) -> Option<i32>,
{
    compare_nullable_i32(get_value(match_a), get_value(match_b), direction)
}

// --- matches/matches-focus-context.ts ---

pub fn require_matches_focus(context: Option<&MatchesFocus>) -> Result<&MatchesFocus, UiComponentError> {
    context.ok_or(UiComponentError::MissingMatchesFocusContext)
}

// --- matches/bans-cell.tsx ---

pub fn build_match_bans_cell(match_row: &MatchTable) -> Vec<BanBadge> {
    build_bans_cell(match_row.banned_player_count > 0, false, false)
}

// --- matches/team-a-score-cell.tsx & team-b-score-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreCellModel {
    pub score: i32,
    pub class_name: String,
}

pub fn build_team_a_score_cell(match_row: &MatchTable) -> ScoreCellModel {
    ScoreCellModel {
        score: match_row.team_a_score,
        class_name: get_team_score_class_name(match_row.team_a_score, match_row.team_b_score)
            .to_string(),
    }
}

pub fn build_team_b_score_cell(match_row: &MatchTable) -> ScoreCellModel {
    ScoreCellModel {
        score: match_row.team_b_score,
        class_name: get_team_score_class_name(match_row.team_b_score, match_row.team_a_score)
            .to_string(),
    }
}

// --- matches/focus-team-score-cell.tsx ---

pub fn build_focus_team_score_cell(
    match_row: &MatchTable,
    focus: &MatchesFocus,
) -> Option<ScoreCellModel> {
    let scores = get_focus_scores(match_row, focus)?;
    Some(ScoreCellModel {
        score: scores.score,
        class_name: get_team_score_class_name(scores.score, scores.opponent_score).to_string(),
    })
}

// --- matches/focus-opponent-score-cell.tsx ---

pub fn build_focus_opponent_score_cell(
    match_row: &MatchTable,
    focus: &MatchesFocus,
) -> Option<ScoreCellModel> {
    let scores = get_focus_scores(match_row, focus)?;
    Some(ScoreCellModel {
        score: scores.opponent_score,
        class_name: get_team_score_class_name(scores.opponent_score, scores.score).to_string(),
    })
}

// --- matches/focus-result-cell.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusResultCellModel {
    pub result_code: i32,
    pub label: String,
    pub class_name: String,
}

pub fn build_focus_result_cell(
    match_row: &MatchTable,
    focus: &MatchesFocus,
) -> Option<FocusResultCellModel> {
    let scores = get_focus_scores(match_row, focus)?;
    let (result_code, label) = match scores.score.cmp(&scores.opponent_score) {
        Ordering::Equal => (0, "T"),
        Ordering::Greater => (1, "W"),
        Ordering::Less => (-1, "L"),
    };
    Some(FocusResultCellModel {
        result_code,
        label: label.to_string(),
        class_name: get_team_score_class_name(scores.score, scores.opponent_score).to_string(),
    })
}

// --- matches/match-comment-widget.tsx ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingMatchCommentUpdate {
    pub checksum: String,
    pub comment: String,
}

/// Returns `Some(update)` when `matches` is non-empty and `new_comment` differs from `matches[0].comment`.
pub fn plan_match_comment_update(
    matches: &[MatchTable],
    new_comment: &str,
) -> Option<PendingMatchCommentUpdate> {
    let selected = matches.first()?;
    if selected.comment == new_comment {
        return None;
    }
    Some(PendingMatchCommentUpdate {
        checksum: selected.checksum.clone(),
        comment: new_comment.to_string(),
    })
}

// --- matches/use-matches-columns.tsx ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FocusTooltips {
    pub result: &'static str,
    pub score: &'static str,
    pub opponent_score: &'static str,
}

pub fn get_focus_tooltips(focus: &MatchesFocus) -> FocusTooltips {
    match focus {
        MatchesFocus::PinnedPlayer { .. } => FocusTooltips {
            result: "Match result of the pinned player",
            score: "Score of the pinned player's team",
            opponent_score: "Score of the pinned player's opponent team",
        },
        MatchesFocus::Player { .. } => FocusTooltips {
            result: "Match result of the player",
            score: "Score of the player's team",
            opponent_score: "Score of the player's opponent team",
        },
        MatchesFocus::Team { .. } => FocusTooltips {
            result: "Match result of the team",
            score: "Score of the team",
            opponent_score: "Score of the opponent team",
        },
    }
}

pub fn are_focus_columns_visible(focus: &MatchesFocus) -> bool {
    match focus {
        MatchesFocus::PinnedPlayer { steam_id } => !is_blank_string(steam_id),
        MatchesFocus::Player { .. } | MatchesFocus::Team { .. } => true,
    }
}

pub fn build_matches_columns(focus: &MatchesFocus) -> Vec<ColumnDef> {
    let tooltips = get_focus_tooltips(focus);
    let focus_visible = are_focus_columns_visible(focus);

    let mut comment = ColumnDef::new("comment", "comment", 20, "", "Comment");
    comment.visibility_text = Some("Comment".to_string());
    comment.allow_resize = false;
    comment.allow_move = false;
    comment.cell_kind = Some("CommentCell".to_string());

    let mut tags = ColumnDef::new("tags", "tagIds", 20, "", "Tags");
    tags.visibility_text = Some("Tags".to_string());
    tags.allow_resize = false;
    tags.allow_move = false;
    tags.allow_sort = false;
    tags.cell_kind = Some("TagsCell".to_string());

    let mut bans = ColumnDef::new("bans", "bannedPlayerCount", 20, "", "Bans");
    bans.visibility_text = Some("Bans".to_string());
    bans.allow_resize = false;
    bans.allow_move = false;
    bans.allow_sort = false;
    bans.cell_kind = Some("BansCell".to_string());

    let mut game = ColumnDef::new("game", "game", 50, "Game", "Game");
    game.max_width = Some(100);

    let mut source = ColumnDef::new("source", "source", 75, "Source", "Source");
    source.allow_resize = false;
    source.cell_kind = Some("SourceCell".to_string());

    let mut demo_type = ColumnDef::new("type", "type", 60, "Type", "Type");
    demo_type.max_width = Some(120);

    let mut map_name = ColumnDef::new("mapName", "mapName", 120, "Map", "Map");
    map_name.max_width = Some(200);

    let mut team_a = ColumnDef::new("teamNameA", "teamAName", 90, "Team A", "Team A");
    team_a.max_width = Some(200);

    let mut team_b = ColumnDef::new("teamNameB", "teamBName", 90, "Team B", "Team B");
    team_b.max_width = Some(200);

    let mut score_a = ColumnDef::new("scoreTeamA", "teamAScore", 50, "STA", "Score Team A");
    score_a.visibility_text = Some("Score Team A".to_string());
    score_a.max_width = Some(100);
    score_a.text_align = TextAlign::Right;
    score_a.cell_kind = Some("TeamAScoreCell".to_string());

    let mut score_b = ColumnDef::new("scoreTeamB", "teamBScore", 50, "STB", "Score Team B");
    score_b.visibility_text = Some("Score Team B".to_string());
    score_b.max_width = Some(100);
    score_b.text_align = TextAlign::Right;
    score_b.cell_kind = Some("TeamBScoreCell".to_string());

    let mut focus_result = ColumnDef::new("focusResult", "focusResult", 50, "Result", tooltips.result);
    focus_result.visibility_text = Some("Result".to_string());
    focus_result.max_width = Some(100);
    focus_result.visible = focus_visible;
    focus_result.cell_kind = Some("FocusResultCell".to_string());
    focus_result.sort_kind = BuiltinSortKind::OptionalNumberNullsLast;

    let mut focus_team_score =
        ColumnDef::new("focusTeamScore", "focusTeamScore", 50, "ST", tooltips.score);
    focus_team_score.visibility_text = Some("Team score".to_string());
    focus_team_score.max_width = Some(100);
    focus_team_score.text_align = TextAlign::Right;
    focus_team_score.visible = focus_visible;
    focus_team_score.cell_kind = Some("FocusTeamScoreCell".to_string());
    focus_team_score.sort_kind = BuiltinSortKind::OptionalNumberNullsLast;

    let mut focus_opp_score = ColumnDef::new(
        "focusOpponentScore",
        "focusOpponentScore",
        50,
        "SO",
        tooltips.opponent_score,
    );
    focus_opp_score.visibility_text = Some("Opponent score".to_string());
    focus_opp_score.max_width = Some(100);
    focus_opp_score.text_align = TextAlign::Right;
    focus_opp_score.visible = focus_visible;
    focus_opp_score.cell_kind = Some("FocusOpponentScoreCell".to_string());
    focus_opp_score.sort_kind = BuiltinSortKind::OptionalNumberNullsLast;

    let mut kills = ColumnDef::new("killCount", "killCount", 40, "K", "Kills");
    kills.visibility_text = Some("Kills".to_string());
    kills.max_width = Some(100);
    kills.text_align = TextAlign::Right;

    let mut assists = ColumnDef::new("assistCount", "assistCount", 40, "A", "Assists");
    assists.visibility_text = Some("Assists".to_string());
    assists.max_width = Some(100);
    assists.text_align = TextAlign::Right;

    let mut deaths = ColumnDef::new("deathCount", "deathCount", 40, "D", "Deaths");
    deaths.visibility_text = Some("Deaths".to_string());
    deaths.max_width = Some(100);
    deaths.text_align = TextAlign::Right;

    let mut five_k = ColumnDef::new("fiveKillCount", "fiveKillCount", 40, "5K", "5-kill rounds");
    five_k.max_width = Some(100);
    five_k.text_align = TextAlign::Right;

    let mut four_k = ColumnDef::new("fourKillCount", "fourKillCount", 40, "4K", "4-kill rounds");
    four_k.max_width = Some(100);
    four_k.text_align = TextAlign::Right;

    let mut three_k = ColumnDef::new("threeKillCount", "threeKillCount", 40, "3K", "3-kill rounds");
    three_k.max_width = Some(100);
    three_k.text_align = TextAlign::Right;

    let mut hltv2 = ColumnDef::new(
        "hltv-rating-2",
        "hltvRating2",
        60,
        "HLTV 2.0",
        "Estimated HLTV 2.0 rating",
    );
    hltv2.max_width = Some(100);
    hltv2.text_align = TextAlign::Right;

    let mut date = ColumnDef::new("date", "date", 150, "Date", "Date");
    date.max_width = Some(200);
    date.sort_kind = BuiltinSortKind::Date;

    let mut game_mode = ColumnDef::new("gameMode", "gameMode", 70, "Mode", "Game mode");
    game_mode.max_width = Some(160);

    let mut duration = ColumnDef::new("duration", "duration", 70, "Duration", "Duration");
    duration.max_width = Some(120);

    let mut ck = ColumnDef::new(
        "collateralKillCount",
        "collateralKillCount",
        40,
        "CK",
        "Collateral Kill (two or more enemies killed with a single bullet)",
    );
    ck.visibility_text = Some("Collateral kill".to_string());
    ck.max_width = Some(100);
    ck.text_align = TextAlign::Right;

    let mut ticks = ColumnDef::new("tickCount", "tickCount", 80, "Ticks", "Ticks");
    ticks.max_width = Some(120);
    ticks.text_align = TextAlign::Right;

    let mut tickrate = ColumnDef::new("tickrate", "tickrate", 40, "Tickrate", "Tickrate");
    tickrate.max_width = Some(100);
    tickrate.text_align = TextAlign::Right;

    let mut name = ColumnDef::new("name", "name", 350, "Name", "Name");
    name.max_width = Some(500);

    let mut path = ColumnDef::new("path", "demoFilePath", 200, "Path", "Path");
    path.max_width = Some(1200);
    path.show_tooltip = true;

    let server_name = ColumnDef::new("serverName", "serverName", 250, "Server name", "Server name");
    let client_name = ColumnDef::new("clientName", "clientName", 140, "Client name", "Client name");

    let mut analyze_date =
        ColumnDef::new("analyzeDate", "analyzeDate", 180, "Analyze date", "Analyze date");
    analyze_date.max_width = Some(250);
    analyze_date.sort_kind = BuiltinSortKind::Date;

    vec![
        comment,
        tags,
        bans,
        game,
        source,
        demo_type,
        map_name,
        team_a,
        team_b,
        score_a,
        score_b,
        focus_result,
        focus_team_score,
        focus_opp_score,
        kills,
        assists,
        deaths,
        five_k,
        four_k,
        three_k,
        hltv2,
        date,
        game_mode,
        duration,
        ck,
        ticks,
        tickrate,
        name,
        path,
        server_name,
        client_name,
        analyze_date,
    ]
}
