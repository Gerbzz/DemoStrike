//! Pure-Rust port of `ui/player/matches/`.
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-delete-matches-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-match-context-menu.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/player-matches-table.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/player/matches/use-selected-match-checksums.ts

use serde::{Deserialize, Serialize};

use super::player_core::PlayerState;
use super::types::{MatchTable, is_counter_strike_startable};

/// Row ID selector matching `getRowId` in `player-matches-table.tsx`.
pub fn get_match_row_id(match_row: &MatchTable) -> &str {
    &match_row.checksum
}

/// Selector matching `useSelectedMatchChecksums`.
pub fn select_selected_match_checksums(state: &PlayerState) -> &[String] {
    &state.selected_match_checksums
}

/// Delete confirmation dialog descriptor matching `PlayerDeleteMatchesDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerDeleteMatchesDialogProps {
    pub checksums: Vec<String>,
    pub refetch_player_on_success: bool,
}

pub fn build_delete_matches_dialog(checksums: Vec<String>) -> PlayerDeleteMatchesDialogProps {
    PlayerDeleteMatchesDialogProps {
        checksums,
        refetch_player_on_success: true,
    }
}

/// Context menu descriptor matching `PlayerMatchContextMenu`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerMatchContextMenuModel {
    pub navigate_checksum: String,
    pub sibling_checksums: Vec<String>,
    pub reveal_demo_path: String,
    pub reveal_checksum: String,
    pub show_watch_item: bool,
    pub comment_disabled: bool,
    pub checksums: Vec<String>,
    pub share_codes: Vec<String>,
    pub filepaths: Vec<String>,
    pub selected_count: usize,
}

pub fn build_player_match_context_menu(
    selected_matches: &[MatchTable],
    match_checksums: &[String],
    is_mac: bool,
) -> Option<PlayerMatchContextMenuModel> {
    let selected_match = selected_matches.last()?;
    let checksums = selected_matches
        .iter()
        .map(|m| m.checksum.clone())
        .collect();
    let share_codes = selected_matches
        .iter()
        .map(|m| m.share_code.clone())
        .collect();
    let filepaths = selected_matches
        .iter()
        .map(|m| m.demo_file_path.clone())
        .collect();

    Some(PlayerMatchContextMenuModel {
        navigate_checksum: selected_match.checksum.clone(),
        sibling_checksums: match_checksums.to_vec(),
        reveal_demo_path: selected_match.demo_file_path.clone(),
        reveal_checksum: selected_match.checksum.clone(),
        show_watch_item: is_counter_strike_startable(selected_match.game, is_mac),
        comment_disabled: selected_matches.len() != 1,
        checksums,
        share_codes,
        filepaths,
        selected_count: selected_matches.len(),
    })
}

/// Table focus metadata matching `MatchesFocus` in `player-matches-table.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerMatchesFocus {
    pub focus_type: &'static str,
    pub steam_id: String,
}

/// Keyboard command mapped from `onKeyDown` in `player-matches-table.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerMatchesKeyAction {
    DeleteMatches(Vec<String>),
    RenameMatches,
    EditTags,
    DelegateToCommentWidget,
}

/// Resolves keyboard shortcuts matching `player-matches-table.tsx`.
pub fn resolve_player_matches_key_action(
    key: &str,
    is_mac: bool,
    selected_matches: &[MatchTable],
) -> PlayerMatchesKeyAction {
    let rename_key = if is_mac { "Enter" } else { "F2" };
    if key == "Backspace" {
        PlayerMatchesKeyAction::DeleteMatches(
            selected_matches.iter().map(|m| m.checksum.clone()).collect(),
        )
    } else if key == rename_key {
        PlayerMatchesKeyAction::RenameMatches
    } else if key == "t" {
        PlayerMatchesKeyAction::EditTags
    } else {
        PlayerMatchesKeyAction::DelegateToCommentWidget
    }
}

/// Table configuration descriptor matching `PlayerMatchesTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayerMatchesTableDescriptor {
    pub focus: PlayerMatchesFocus,
    pub persist_state_key: &'static str,
    pub multiple_row_selection: bool,
    pub selected_row_ids: Vec<String>,
    pub row_ids: Vec<String>,
    pub comment_widget_visible: bool,
}

pub fn build_player_matches_table_descriptor(
    steam_id: &str,
    matches: &[MatchTable],
    selected_checksums: &[String],
    comment_widget_visible: bool,
) -> PlayerMatchesTableDescriptor {
    PlayerMatchesTableDescriptor {
        focus: PlayerMatchesFocus {
            focus_type: "player",
            steam_id: steam_id.to_string(),
        },
        persist_state_key: "matches",
        multiple_row_selection: true,
        selected_row_ids: selected_checksums.to_vec(),
        row_ids: matches.iter().map(|m| m.checksum.clone()).collect(),
        comment_widget_visible,
    }
}
