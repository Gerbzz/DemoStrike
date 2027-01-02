// Ported from: rust-candidate/ported/preload-bridge.ts
// Ported from: rust-candidate/ported/web-socket-client.ts

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;

use super::theme::AppInformation;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BridgeError {
    #[error("The Tauri host is unavailable.")]
    HostUnavailable,
    #[error("{0} is not available in offline DemoStrike.")]
    UnsupportedFeature(String),
    #[error("External CS Demo Manager database settings are not supported in DemoStrike.")]
    ExternalDatabaseUnsupported,
    #[error("DemoStrike preload method '{0}' is not available.")]
    UnknownPreloadMethod(String),
}

// ---------------------------------------------------------------------------
// Preload SVG placeholders (`preload-bridge.ts`)
// ---------------------------------------------------------------------------

pub const DEFAULT_AVATAR_SVG: &str = concat!(
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">"##,
    r##"<rect width="64" height="64" rx="10" fill="#242424"/>"##,
    r##"<circle cx="32" cy="24" r="11" fill="#8a8a8a"/>"##,
    r##"<path d="M14 54c2-11 10-17 18-17s16 6 18 17" fill="#8a8a8a"/>"##,
    r##"</svg>"##,
);

pub const UNKNOWN_IMAGE_SVG: &str = concat!(
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 100">"##,
    r##"<rect width="160" height="100" fill="#181818"/>"##,
    r##"<rect x="1" y="1" width="158" height="98" fill="none" stroke="#2a2a2a"/>"##,
    r##"<text x="80" y="54" text-anchor="middle" fill="#b3b3b3" font-family="sans-serif" font-size="12">No preview</text>"##,
    r##"</svg>"##,
);

pub fn rank_badge_svg(rank: Option<i32>) -> String {
    let label = match rank {
        Some(n) if n > 0 => format!("R{n}"),
        _ => "—".to_string(),
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 26"><rect width="64" height="26" rx="4" fill="#242424" stroke="#333333"/><text x="32" y="17" text-anchor="middle" fill="#e5e5e5" font-family="sans-serif" font-size="11" font-weight="600">{label}</text></svg>"##
    )
}

pub fn get_path_basename(file_path: &str) -> &str {
    file_path
        .rsplit(['/', '\\'])
        .find(|segment| !segment.is_empty())
        .unwrap_or(file_path)
}

pub fn get_path_directory_name(file_path: &str) -> &str {
    let slash = file_path.rfind('/');
    let backslash = file_path.rfind('\\');
    let idx = match (slash, backslash) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    match idx {
        Some(pos) if pos > 0 => &file_path[..pos],
        _ => file_path,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DialogFilter {
    pub name: Option<String>,
    pub extensions: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenDialogOptions {
    pub title: Option<String>,
    pub properties: Vec<String>,
    pub filters: Vec<DialogFilter>,
}

impl OpenDialogOptions {
    pub fn wants_directory(&self) -> bool {
        self.properties.iter().any(|p| p == "openDirectory")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct OpenDialogResult {
    pub canceled: bool,
    pub file_paths: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveDialogOptions {
    pub default_path: Option<String>,
    pub title: Option<String>,
    pub filters: Vec<DialogFilter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SaveDialogResult {
    pub canceled: bool,
    pub file_path: Option<String>,
}

/// SPA navigation stack tracker matching `preload-bridge.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NavigationStack {
    pub index: usize,
    pub max_index: usize,
}

impl NavigationStack {
    pub fn push(&mut self) {
        self.index += 1;
        self.max_index = self.index;
    }

    pub fn sync(&mut self, idx: usize) {
        self.index = idx;
        if idx > self.max_index {
            self.max_index = idx;
        }
    }

    pub fn can_go_back(&self) -> bool {
        self.index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.index < self.max_index
    }

    pub fn go_back(&mut self) -> bool {
        if self.can_go_back() {
            self.index -= 1;
            true
        } else {
            false
        }
    }

    pub fn go_forward(&mut self) -> bool {
        if self.can_go_forward() {
            self.index += 1;
            true
        } else {
            false
        }
    }
}

/// In-memory mirror of DemoStrike's `window.csdm` preload bridge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PreloadBridgeState {
    pub app_info: AppInformation,
    pub navigation: NavigationStack,
    pub is_maximized: bool,
    pub settings: Value,
    pub table_states: BTreeMap<String, Value>,
    pub settings_overlay_open: bool,
}

impl Default for PreloadBridgeState {
    fn default() -> Self {
        Self {
            app_info: AppInformation::default(),
            navigation: NavigationStack::default(),
            is_maximized: false,
            settings: json!({
                "ui": { "theme": "dark", "initialPage": "matches" },
                "folders": []
            }),
            table_states: BTreeMap::new(),
            settings_overlay_open: false,
        }
    }
}

impl PreloadBridgeState {
    /// Rejects external CSDM Postgres database settings edits and deep-merges allowed keys.
    pub fn update_settings(
        &mut self,
        partial: &Value,
        preserve_source_array: bool,
    ) -> Result<&Value, BridgeError> {
        if partial
            .as_object()
            .is_some_and(|map| map.contains_key("database"))
        {
            return Err(BridgeError::ExternalDatabaseUnsupported);
        }
        deep_merge_json(&mut self.settings, partial, preserve_source_array);
        Ok(&self.settings)
    }

    pub fn write_table_state(&mut self, name: &str, state: Value) {
        self.table_states.insert(format!("table:{name}"), state);
    }

    pub fn read_table_state(&self, name: &str) -> Value {
        self.table_states
            .get(&format!("table:{name}"))
            .cloned()
            .unwrap_or_else(|| json!([]))
    }

    pub fn reset_table_states(&mut self) -> usize {
        let keys: Vec<String> = self
            .table_states
            .keys()
            .filter(|k| is_table_state_storage_key(k))
            .cloned()
            .collect();
        let count = keys.len();
        for key in keys {
            self.table_states.remove(&key);
        }
        count
    }

    pub fn toggle_settings(&mut self) {
        self.settings_overlay_open = !self.settings_overlay_open;
    }
}

pub fn deep_merge_json(target: &mut Value, patch: &Value, preserve_source_array: bool) {
    match (target, patch) {
        (Value::Object(dst), Value::Object(src)) => {
            for (k, v) in src {
                if let Some(existing) = dst.get_mut(k) {
                    deep_merge_json(existing, v, preserve_source_array);
                } else {
                    dst.insert(k.clone(), v.clone());
                }
            }
        }
        (dst @ Value::Array(_), Value::Array(src)) if !preserve_source_array => {
            *dst = Value::Array(src.clone());
        }
        (dst, src) => {
            *dst = src.clone();
        }
    }
}

pub fn is_table_state_storage_key(key: &str) -> bool {
    key.starts_with("table:") || key.starts_with("table-") || key.contains("table-state")
}

// ---------------------------------------------------------------------------
// WebSocket -> Typed Tauri Command Router (`web-socket-client.ts`)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WsMessage {
    pub name: String,
    pub payload: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DispatchedCommand {
    Invoke {
        command: String,
        args: Value,
    },
    Immediate(Value),
    ResetTablesState,
}

pub fn extract_checksum(payload: Option<&Value>) -> String {
    match payload {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Object(obj)) => obj
            .get("checksum")
            .and_then(|v| match v {
                Value::String(s) => Some(s.clone()),
                Value::Number(n) => Some(n.to_string()),
                _ => None,
            })
            .unwrap_or_default(),
        _ => String::new(),
    }
}

#[derive(Debug, Clone, Default)]
pub struct WebSocketClientRouter {
    pub active_library_path: Option<String>,
    pub is_page_unloading: bool,
    pub pending_requests: usize,
    pub last_saved_player_comment: HashMap<String, String>,
    pub registered_topics: BTreeMap<String, usize>,
}

impl WebSocketClientRouter {
    pub fn set_library_path(&mut self, path: Option<String>) {
        self.active_library_path = path.and_then(|s| {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        });
    }

    pub fn subscribe(&mut self, topic: &str) {
        *self.registered_topics.entry(topic.to_string()).or_insert(0) += 1;
    }

    pub fn unsubscribe(&mut self, topic: &str) {
        if let Some(count) = self.registered_topics.get_mut(topic) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.registered_topics.remove(topic);
            }
        }
    }

    pub fn remove_all_listeners(&mut self, topic: &str) {
        self.registered_topics.remove(topic);
    }

    /// Mirrors `WebSocketClient.send()` in `web-socket-client.ts`.
    pub fn route(&mut self, message: &WsMessage) -> DispatchedCommand {
        if self.is_page_unloading {
            return DispatchedCommand::Immediate(Value::Null);
        }
        let lib = self.active_library_path.clone();
        let payload = message.payload.clone().unwrap_or(Value::Null);

        match message.name.as_str() {
            "init-application" => DispatchedCommand::Invoke {
                command: "csdm_init_application".to_string(),
                args: json!({ "libraryPath": lib }),
            },
            "fetch-matches-table" => DispatchedCommand::Invoke {
                command: "csdm_fetch_matches_table".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-match-by-checksum" => DispatchedCommand::Invoke {
                command: "csdm_fetch_match_by_checksum".to_string(),
                args: json!({
                    "checksum": extract_checksum(message.payload.as_ref()),
                    "libraryPath": lib
                }),
            },
            "fetch-2d-viewer-data" => DispatchedCommand::Invoke {
                command: "csdm_fetch_2d_viewer_data".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-match-heatmap-points" => DispatchedCommand::Invoke {
                command: "csdm_fetch_match_heatmap_points".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-player-heatmap-points" => DispatchedCommand::Invoke {
                command: "csdm_fetch_player_heatmap_points".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-team-heatmap-points" => DispatchedCommand::Invoke {
                command: "csdm_fetch_team_heatmap_points".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-match-grenades-throw" => DispatchedCommand::Invoke {
                command: "csdm_fetch_match_grenades_throw".to_string(),
                args: json!({
                    "checksum": extract_checksum(message.payload.as_ref()),
                    "libraryPath": lib
                }),
            },
            "fetch-players-table" => DispatchedCommand::Invoke {
                command: "csdm_fetch_players_table".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-player-stats" => DispatchedCommand::Invoke {
                command: "csdm_fetch_player_stats".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-teams-table" => DispatchedCommand::Invoke {
                command: "csdm_fetch_teams_table".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "fetch-team" => DispatchedCommand::Invoke {
                command: "csdm_fetch_team".to_string(),
                args: json!({ "payload": payload, "libraryPath": lib }),
            },
            "search-players" => DispatchedCommand::Invoke {
                command: "csdm_request".to_string(),
                args: json!({
                    "name": "search-players",
                    "payload": if payload.is_null() { json!({}) } else { payload },
                    "libraryPath": lib
                }),
            },
            "write-base64-file" => DispatchedCommand::Invoke {
                command: "csdm_request".to_string(),
                args: json!({
                    "name": "write-base64-file",
                    "payload": if payload.is_null() { json!({}) } else { payload },
                    "libraryPath": lib
                }),
            },
            "fetch-player-sprays" => DispatchedCommand::Immediate(json!([])),
            "update-player-comment" => {
                let steam_id = payload
                    .get("steamId")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let comment = payload
                    .get("comment")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                if !steam_id.is_empty()
                    && self
                        .last_saved_player_comment
                        .get(&steam_id)
                        .is_some_and(|prev| prev == &comment)
                {
                    return DispatchedCommand::Immediate(json!({}));
                }
                if !steam_id.is_empty() {
                    self.last_saved_player_comment.insert(steam_id, comment);
                }
                DispatchedCommand::Invoke {
                    command: "csdm_request".to_string(),
                    args: json!({
                        "name": "update-player-comment",
                        "payload": payload,
                        "libraryPath": lib
                    }),
                }
            }
            "reset-tables-state" => DispatchedCommand::ResetTablesState,
            other => DispatchedCommand::Invoke {
                command: "csdm_request".to_string(),
                args: json!({
                    "name": other,
                    "payload": payload,
                    "libraryPath": lib
                }),
            },
        }
    }
}
