// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/export-match-chat-messages.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/export-matches-chat-messages.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/chat-messages/write-chat-messages-to-file.ts

use crate::node::cs_demo::types::{ChatMessage, TeamNumber};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::Path;

/// Formats a single [`ChatMessage`] into CS:DM's text export line (`write-chat-messages-to-file.ts`):
/// - Alive sender: `<senderName> : <message>`
/// - Dead sender: `*DEAD* <senderName> : <message>`
pub fn format_chat_message(chat_message: &ChatMessage) -> String {
    let player_status = if chat_message.sender_is_alive {
        ""
    } else {
        "*DEAD* "
    };
    format!(
        "{}{} : {}",
        player_status, chat_message.sender_name, chat_message.message
    )
}

/// Formats a slice of chat messages into newline-delimited text.
pub fn format_chat_messages(messages: &[ChatMessage]) -> String {
    messages
        .iter()
        .map(format_chat_message)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parsed chat message line from CS:DM export format or raw CS2/CS:GO console chat logs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedChatLine {
    pub sender_name: String,
    pub message: String,
    pub sender_is_alive: bool,
    pub is_team_chat: bool,
    pub sender_side: TeamNumber,
}

/// Parses a single formatted chat message line (supports CS:DM exported `*DEAD* Name : Msg` /
/// `Name : Msg`, as well as CS2/CS:GO console prefixes `*DEAD*`, `*SPEC*`, `[ALL]`, `[CT]`, `[T]`,
/// `(Counter-Terrorist)`, `(Terrorist)`, `(Spectator)`).
pub fn parse_chat_message_line(line: &str) -> Option<ParsedChatLine> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    if trimmed.trim().is_empty() {
        return None;
    }

    // Split on the CS:DM / Source engine delimiter ` : ` (first occurrence).
    let (raw_header, message) = trimmed.split_once(" : ")?;
    let mut header = raw_header.trim();
    let mut sender_is_alive = true;
    let mut is_team_chat = false;
    let mut sender_side = TeamNumber::Unassigned;

    // Strip zero or more known CS2/CS:GO prefix tags in order.
    loop {
        if let Some(rest) = header.strip_prefix("*DEAD*") {
            sender_is_alive = false;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("*SPEC*") {
            sender_is_alive = false;
            sender_side = TeamNumber::Spectator;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("[ALL]") {
            is_team_chat = false;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("[CT]") {
            is_team_chat = true;
            sender_side = TeamNumber::Ct;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("[T]") {
            is_team_chat = true;
            sender_side = TeamNumber::T;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("(Counter-Terrorist)") {
            is_team_chat = true;
            sender_side = TeamNumber::Ct;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("(Terrorist)") {
            is_team_chat = true;
            sender_side = TeamNumber::T;
            header = rest.trim_start();
        } else if let Some(rest) = header.strip_prefix("(Spectator)") {
            is_team_chat = true;
            sender_side = TeamNumber::Spectator;
            header = rest.trim_start();
        } else {
            break;
        }
    }

    // Strip optional CS2 location callout suffix like `Name @ Bombsite A` (Unicode/ASCII `@ `)
    let sender_name = header.trim().to_string();
    if sender_name.is_empty() {
        return None;
    }

    Some(ParsedChatLine {
        sender_name,
        message: message.to_string(),
        sender_is_alive,
        is_team_chat,
        sender_side,
    })
}

/// Parses a multi-line chat transcript into [`ParsedChatLine`] entries, skipping blank/non-chat lines.
pub fn parse_chat_messages_text(text: &str) -> Vec<ParsedChatLine> {
    text.lines().filter_map(parse_chat_message_line).collect()
}

/// Writes formatted chat messages to `file_path`. Returns `Ok(false)` without writing when
/// `messages` is empty (`write-chat-messages-to-file.ts`).
pub fn write_chat_messages_to_file(
    messages: &[ChatMessage],
    file_path: &Path,
) -> io::Result<bool> {
    if messages.is_empty() {
        return Ok(false);
    }
    if let Some(parent) = file_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let text = format_chat_messages(messages);
    fs::write(file_path, text)?;
    Ok(true)
}

/// Filters `messages` by `steam_ids` if non-empty, or fetches via `fetch_fn` when `messages` is `None`,
/// then writes to `file_path` (`export-match-chat-messages.ts`).
pub fn export_match_chat_messages<F>(
    checksum: &str,
    file_path: &Path,
    messages: Option<&[ChatMessage]>,
    steam_ids: Option<&[String]>,
    fetch_fn: F,
) -> io::Result<bool>
where
    F: FnOnce(&str, Option<&[String]>) -> Vec<ChatMessage>,
{
    let chat_messages: Vec<ChatMessage> = match messages {
        None => fetch_fn(checksum, steam_ids),
        Some(slice) => match steam_ids {
            Some(ids) if !ids.is_empty() => slice
                .iter()
                .filter(|m| ids.iter().any(|id| id == &m.sender_steam_id))
                .cloned()
                .collect(),
            _ => slice.to_vec(),
        },
    };
    write_chat_messages_to_file(&chat_messages, file_path)
}

/// Exports chat messages for multiple matches into `<output_folder>/messages-<checksum>.txt`.
/// Returns `Ok(true)` if at least one match file was written (`export-matches-chat-messages.ts`).
pub fn export_matches_chat_messages<F>(
    checksums: &[String],
    output_folder: &Path,
    steam_ids: Option<&[String]>,
    mut fetch_fn: F,
) -> io::Result<bool>
where
    F: FnMut(&str, Option<&[String]>) -> Vec<ChatMessage>,
{
    let mut exported_any = false;
    for checksum in checksums {
        let messages = fetch_fn(checksum, steam_ids);
        let file_path = output_folder.join(format!("messages-{checksum}.txt"));
        if write_chat_messages_to_file(&messages, &file_path)? {
            exported_any = true;
        }
    }
    Ok(exported_any)
}
