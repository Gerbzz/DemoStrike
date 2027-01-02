// Ported from: rust-candidate/upstream/cs-demo-manager/src/server/update-settings-and-notify-renderer-process.ts

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::messages::{Message, ServerPushMessageName};
use super::server::WebSocketServer;
use super::types::ServerError;

/// Options matching `UpdateSettingsOptions` from `node/settings/update-settings.ts`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsOptions {
    /// When `true`, arrays in `partial_settings` replace destination arrays instead of concatenating.
    pub preserve_source_array: bool,
}

/// Deep-merges `source` into `target` following `deepmerge` semantics with optional `preserve_source_array`.
pub fn deep_merge_settings(
    target: &Value,
    source: &Value,
    options: UpdateSettingsOptions,
) -> Value {
    match (target, source) {
        (Value::Object(t_map), Value::Object(s_map)) => {
            let mut merged = t_map.clone();
            for (k, v) in s_map {
                let next_val = match merged.get(k) {
                    Some(existing) => deep_merge_settings(existing, v, options),
                    None => v.clone(),
                };
                merged.insert(k.clone(), next_val);
            }
            Value::Object(merged)
        }
        (Value::Array(t_arr), Value::Array(s_arr)) => {
            if options.preserve_source_array {
                Value::Array(s_arr.clone())
            } else {
                let mut combined = t_arr.clone();
                combined.extend(s_arr.iter().cloned());
                Value::Array(combined)
            }
        }
        (_, other) => other.clone(),
    }
}

/// Persistence adapter for reading and writing application settings.
pub trait SettingsStore: Send + Sync {
    fn read_settings(&self) -> Result<Value, ServerError>;
    fn write_settings(&self, settings: &Value) -> Result<(), ServerError>;
}

/// Merges `partial_settings` into the settings store, persists the result, and pushes
/// `ServerPushMessageName::SettingsUpdated` to connected renderer/CLI clients.
pub fn update_settings_and_notify_renderer_process(
    partial_settings: &Value,
    options: Option<UpdateSettingsOptions>,
    store: &dyn SettingsStore,
    server: &WebSocketServer,
) -> Result<Value, ServerError> {
    let current = store.read_settings()?;
    let merged = deep_merge_settings(&current, partial_settings, options.unwrap_or_default());
    store.write_settings(&merged)?;

    server.send_push_message(&Message::new(
        ServerPushMessageName::SettingsUpdated,
        merged.clone(),
    ));

    Ok(merged)
}
