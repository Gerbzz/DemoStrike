// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/chat-messages/chat-message.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/chat-messages/chat-messages-list.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/chat-messages/chat-messages.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/chat-messages/empty-chat-messages.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/match/chat-messages/export-chat-messages-button.tsx

//! Match chat message rows, filtering state, empty notices, and export view models.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::types::{ChatMessage, DemoSource, Game, MatchData, SelectOption, TeamNumber};

pub const INTERNAL_ALL_TEAMS_VALUE: &str = "csdm-all-teams";
pub const INTERNAL_ALL_PLAYERS_VALUE: &str = "csdm-all-players";
pub const CS2_VALVE_CHAT_UPDATE_ISO_DATE: &str = "2024-05-29";

// ---------------------------------------------------------------------------
// chat-message.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessageRowView {
    pub id: String,
    pub sender_side: TeamNumber,
    pub status_prefix: String,
    pub sender_name: String,
    pub message: String,
    pub formatted_line: String,
}

pub fn build_chat_message_row(chat_message: &ChatMessage) -> ChatMessageRowView {
    let status_prefix = if chat_message.sender_is_alive {
        String::new()
    } else {
        "*DEAD*".to_string()
    };
    let formatted_line = format!(
        "{} {}: {}",
        status_prefix, chat_message.sender_name, chat_message.message
    );
    ChatMessageRowView {
        id: chat_message.id.clone(),
        sender_side: chat_message.sender_side,
        status_prefix,
        sender_name: chat_message.sender_name.clone(),
        message: chat_message.message.clone(),
        formatted_line,
    }
}

// ---------------------------------------------------------------------------
// chat-messages-list.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessagesListView {
    pub rows: Vec<ChatMessageRowView>,
    pub selectable_text: bool,
}

pub fn build_chat_messages_list_view(chat_messages: &[ChatMessage]) -> ChatMessagesListView {
    ChatMessagesListView {
        rows: chat_messages.iter().map(build_chat_message_row).collect(),
        selectable_text: true,
    }
}

/// Returns whether the Ctrl/Cmd+A handler should intercept and select chat container text.
pub fn should_handle_select_all_shortcut(
    target_is_input: bool,
    key: &str,
    ctrl_or_meta: bool,
) -> bool {
    !target_is_input && ctrl_or_meta && key.eq_ignore_ascii_case("a")
}

// ---------------------------------------------------------------------------
// empty-chat-messages.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EmptyChatNotice {
    None,
    ValveCsgoInfoFile { text: String },
    ValveCs2UpdateDate { update_date: String, text: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmptyChatMessagesView {
    pub title: String,
    pub notice: EmptyChatNotice,
}

pub fn build_empty_chat_messages_view(game: Game, source: DemoSource) -> EmptyChatMessagesView {
    let notice = if source != DemoSource::Valve {
        EmptyChatNotice::None
    } else if game == Game::CSGO {
        EmptyChatNotice::ValveCsgoInfoFile {
            text: "Chat messages are available only if the .info file of the demo is next to its .dem file during analysis.".to_string(),
        }
    } else {
        let update_date = NaiveDate::parse_from_str(CS2_VALVE_CHAT_UPDATE_ISO_DATE, "%Y-%m-%d")
            .map(|d| d.format("%B %-d, %Y").to_string())
            .unwrap_or_else(|_| CS2_VALVE_CHAT_UPDATE_ISO_DATE.to_string());
        let text = format!(
            "Chat messages are available with Valve demos only after the {update_date} CS2 update."
        );
        EmptyChatNotice::ValveCs2UpdateDate { update_date, text }
    };

    EmptyChatMessagesView {
        title: "No chat messages found.".to_string(),
        notice,
    }
}

// ---------------------------------------------------------------------------
// export-chat-messages-button.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportChatMessagesPayload {
    pub checksum: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportChatMessagesButtonView {
    pub label: String,
    pub is_disabled: bool,
    pub payload: ExportChatMessagesPayload,
}

pub fn build_export_chat_messages_button(
    checksum: &str,
    messages: Vec<ChatMessage>,
) -> ExportChatMessagesButtonView {
    ExportChatMessagesButtonView {
        label: "Export".to_string(),
        is_disabled: messages.is_empty(),
        payload: ExportChatMessagesPayload {
            checksum: checksum.to_string(),
            messages,
        },
    }
}

// ---------------------------------------------------------------------------
// chat-messages.tsx
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessagesFilterState {
    pub team_name: String,
    pub player_steam_id: String,
    pub fuzzy_search_text: String,
}

impl Default for ChatMessagesFilterState {
    fn default() -> Self {
        Self {
            team_name: INTERNAL_ALL_TEAMS_VALUE.to_string(),
            player_steam_id: INTERNAL_ALL_PLAYERS_VALUE.to_string(),
            fuzzy_search_text: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum ChatMessagesFilterAction {
    TeamChanged(String),
    PlayerChanged(String),
    SearchChanged(String),
}

pub fn chat_messages_filter_reducer(
    mut state: ChatMessagesFilterState,
    action: &ChatMessagesFilterAction,
) -> ChatMessagesFilterState {
    match action {
        ChatMessagesFilterAction::TeamChanged(team_name) => {
            state.team_name = team_name.clone();
            state.player_steam_id = INTERNAL_ALL_PLAYERS_VALUE.to_string();
        }
        ChatMessagesFilterAction::PlayerChanged(steam_id) => {
            state.player_steam_id = steam_id.clone();
        }
        ChatMessagesFilterAction::SearchChanged(text) => {
            state.fuzzy_search_text = text.clone();
        }
    }
    state
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ChatMessagesView {
    Empty(EmptyChatMessagesView),
    Populated {
        export_button: ExportChatMessagesButtonView,
        team_options: Vec<SelectOption<String>>,
        player_options: Vec<SelectOption<String>>,
        selected_team: String,
        selected_player: String,
        search_text: String,
        list: ChatMessagesListView,
    },
}

pub fn build_chat_messages_view(
    match_data: &MatchData,
    filter: &ChatMessagesFilterState,
) -> ChatMessagesView {
    if match_data.chat_messages.is_empty() {
        return ChatMessagesView::Empty(build_empty_chat_messages_view(
            match_data.game,
            match_data.source,
        ));
    }

    let mut visible: Vec<ChatMessage> = if !filter.fuzzy_search_text.is_empty() {
        let query = filter.fuzzy_search_text.to_lowercase();
        match_data
            .chat_messages
            .iter()
            .filter(|m| {
                m.message.to_lowercase().contains(&query)
                    || m.sender_name.to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    } else {
        match_data.chat_messages.clone()
    };

    if filter.team_name != INTERNAL_ALL_TEAMS_VALUE {
        let team_steam_ids: Vec<&str> = match_data
            .players
            .iter()
            .filter(|p| p.team_name == filter.team_name)
            .map(|p| p.steam_id.as_str())
            .collect();
        visible.retain(|m| team_steam_ids.contains(&m.sender_steam_id.as_str()));
    }

    if filter.player_steam_id != INTERNAL_ALL_PLAYERS_VALUE {
        visible.retain(|m| m.sender_steam_id == filter.player_steam_id);
    }

    let team_options = vec![
        SelectOption {
            value: INTERNAL_ALL_TEAMS_VALUE.to_string(),
            label: "All teams".to_string(),
        },
        SelectOption {
            value: match_data.team_a.name.clone(),
            label: match_data.team_a.name.clone(),
        },
        SelectOption {
            value: match_data.team_b.name.clone(),
            label: match_data.team_b.name.clone(),
        },
    ];

    let mut player_options = vec![SelectOption {
        value: INTERNAL_ALL_PLAYERS_VALUE.to_string(),
        label: "All players".to_string(),
    }];
    for player in &match_data.players {
        if filter.team_name == INTERNAL_ALL_TEAMS_VALUE || player.team_name == filter.team_name {
            player_options.push(SelectOption {
                value: player.steam_id.clone(),
                label: player.name.clone(),
            });
        }
    }

    let list = build_chat_messages_list_view(&visible);
    let export_button = build_export_chat_messages_button(&match_data.checksum, visible);

    ChatMessagesView::Populated {
        export_button,
        team_options,
        player_options,
        selected_team: filter.team_name.clone(),
        selected_player: filter.player_steam_id.clone(),
        search_text: filter.fuzzy_search_text.clone(),
        list,
    }
}
