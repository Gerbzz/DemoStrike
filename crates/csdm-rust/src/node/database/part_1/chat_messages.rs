// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/chat-message-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/chat-message-row-to-chat-message.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/chat-messages/fetch-chat-messages.ts

use super::types::{ColumnId, SqlQuery, SqlValue, TeamNumber};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "chat_messages";

/// Row schema matching `ChatMessageTable` / `ChatMessageRow`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatMessageRow {
    pub id: ColumnId,
    pub match_checksum: String,
    pub round_number: i32,
    pub tick: i32,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_name: String,
    pub sender_steam_id: String,
    pub sender_side: TeamNumber,
}

/// Domain DTO matching `ChatMessage`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: ColumnId,
    pub match_checksum: String,
    pub tick: i32,
    pub round_number: i32,
    pub message: String,
    pub sender_is_alive: bool,
    pub sender_name: String,
    pub sender_side: TeamNumber,
    pub sender_steam_id: String,
}

/// Port of `chatMessageRowToChatMessage`.
pub fn chat_message_row_to_chat_message(row: &ChatMessageRow) -> ChatMessage {
    ChatMessage {
        id: row.id.clone(),
        match_checksum: row.match_checksum.clone(),
        tick: row.tick,
        round_number: row.round_number,
        message: row.message.clone(),
        sender_is_alive: row.sender_is_alive,
        sender_name: row.sender_name.clone(),
        sender_side: row.sender_side,
        sender_steam_id: row.sender_steam_id.clone(),
    }
}

/// SQL builder for `fetchChatMessages`.
pub fn build_fetch_chat_messages_query(checksum: &str, steam_ids: Option<&[String]>) -> SqlQuery {
    let mut sql = String::from(
        "SELECT \"chat_messages\".*, COALESCE(\"steam_account_overrides\".\"name\", \"chat_messages\".\"sender_name\") AS \"sender_name\" FROM \"chat_messages\" LEFT JOIN \"steam_account_overrides\" ON \"chat_messages\".\"sender_steam_id\" = \"steam_account_overrides\".\"steam_id\" WHERE \"match_checksum\" = $1",
    );
    let mut params = vec![SqlValue::from(checksum)];

    if let Some(ids) = steam_ids
        && !ids.is_empty()
    {
        let placeholders = SqlQuery::push_placeholders(2, ids.len());
        sql.push_str(&format!(
            " AND \"chat_messages\".\"sender_steam_id\" IN ({placeholders})"
        ));
        for id in ids {
            params.push(SqlValue::from(id.as_str()));
        }
    }

    SqlQuery::new(sql, params)
}
