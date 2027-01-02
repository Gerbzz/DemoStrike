//! Pure-Rust ports of IPC, clipboard, Counter-Strike launch, export, path, and analysis hooks
//! (9 upstream files):
//! - `src/ui/hooks/use-add-demos-to-analyses.ts`
//! - `src/ui/hooks/use-clipboard.tsx`
//! - `src/ui/hooks/use-counter-strike.tsx`
//! - `src/ui/hooks/use-export-match-chat-messages.tsx`
//! - `src/ui/hooks/use-is-cs-running.ts`
//! - `src/ui/hooks/use-path-exists.ts`
//! - `src/ui/hooks/use-process-demos-to-analyze.tsx`
//! - `src/ui/hooks/use-update-demo-location.ts`
//! - `src/ui/hooks/use-web-socket-client.ts`

use super::types::{
    AnalyzeConfirmationDialogProps, AnalyzeSelectionOutcome, ChatMessage, DemoSummary, DemoType,
    DialogFilter, ExportChatMessagesPayload, Game, OpenDialogOptions, OpenDialogReturnValue,
    Part6Error, PlatformInfo, RendererClientMessageName, SaveDialogOptions, SaveDialogReturnValue,
    StartCounterStrikePayload, ToastKind, ToastMessage, UpdateMatchDemoLocationPayload,
    UpdateMatchDemoLocationSuccessAction, WatchDemoPayload, WatchPlayerAsSuspectPayload,
    WatchPlayerHighlightsPayload, WatchPlayerLowlightsPayload, WatchPlayerRoundsPayload,
    WebSocketClient, WebSocketMessage, supported_demo_sources_for_game,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-web-socket-client.ts
/// Returns a mutable reference to an initialized `WebSocketClient`, or errors matching
/// upstream `"WebSocket client not initialized"`.
pub fn require_web_socket_client<C: WebSocketClient>(
    client: Option<&mut C>,
) -> Result<&mut C, Part6Error> {
    client.ok_or(Part6Error::WebSocketClientNotInitialized)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-add-demos-to-analyses.ts
pub fn add_demos_to_analyses<C: WebSocketClient>(
    client: &mut C,
    demos: &[DemoSummary],
) -> Result<(), Part6Error> {
    let payload = serde_json::to_value(demos)
        .map_err(|err| Part6Error::IpcError(err.to_string()))?;
    client.send(WebSocketMessage {
        name: RendererClientMessageName::AddDemosToAnalyses,
        payload,
    })?;
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-clipboard.tsx
/// Copies `value` using the caller-provided clipboard writer and returns the success toast.
pub fn copy_to_clipboard<F>(value: &str, write_text: F) -> Result<ToastMessage, Part6Error>
where
    F: FnOnce(&str) -> Result<(), Part6Error>,
{
    write_text(value)?;
    Ok(ToastMessage {
        id: Some("copied-to-clipboard".to_string()),
        content: "Copied to clipboard".to_string(),
        kind: ToastKind::Success,
        reveal_file_path: None,
    })
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-is-cs-running.ts
pub fn is_cs_running<C: WebSocketClient>(client: &mut C) -> Result<bool, Part6Error> {
    let resp = client.send(WebSocketMessage {
        name: RendererClientMessageName::IsCsRunning,
        payload: serde_json::Value::Null,
    })?;
    Ok(resp.as_bool().unwrap_or(false))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-counter-strike.tsx
pub const fn is_counter_strike_startable(game: Game, platform: PlatformInfo) -> bool {
    if platform.is_mac {
        matches!(game, Game::Csgo)
    } else {
        true
    }
}

pub const fn is_video_generation_available(game: Game, platform: PlatformInfo) -> bool {
    if matches!(game, Game::Csgo) {
        true
    } else {
        !platform.is_mac
    }
}

/// Checks whether Counter-Strike must be killed before starting playback:
/// returns `true` only when CS is running AND CS2 is NOT connected to the server.
pub fn is_kill_cs_required<C: WebSocketClient>(client: &mut C) -> Result<bool, Part6Error> {
    if !is_cs_running(client)? {
        return Ok(false);
    }
    let resp = client.send(WebSocketMessage {
        name: RendererClientMessageName::IsCs2ConnectedToServer,
        payload: serde_json::Value::Null,
    })?;
    let is_cs2_connected = resp.as_bool().unwrap_or(false);
    Ok(!is_cs2_connected)
}

pub fn start_counter_strike<C: WebSocketClient>(
    client: &mut C,
    options: &StartCounterStrikePayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::StartCounterStrike, options)
}

pub fn watch_demo<C: WebSocketClient>(
    client: &mut C,
    options: &WatchDemoPayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::WatchDemo, options)
}

pub fn watch_player_lowlights<C: WebSocketClient>(
    client: &mut C,
    options: &WatchPlayerLowlightsPayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::WatchPlayerLowlights, options)
}

pub fn watch_player_highlights<C: WebSocketClient>(
    client: &mut C,
    options: &WatchPlayerHighlightsPayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::WatchPlayerHighlights, options)
}

pub fn watch_player_as_suspect<C: WebSocketClient>(
    client: &mut C,
    options: &WatchPlayerAsSuspectPayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::WatchPlayerAsSuspect, options)
}

pub fn watch_player_rounds<C: WebSocketClient>(
    client: &mut C,
    options: &WatchPlayerRoundsPayload,
) -> Result<(), Part6Error> {
    send_cs_payload(client, RendererClientMessageName::WatchPlayerRounds, options)
}

fn send_cs_payload<C: WebSocketClient, P: Serialize>(
    client: &mut C,
    name: RendererClientMessageName,
    payload: &P,
) -> Result<(), Part6Error> {
    let value = serde_json::to_value(payload)
        .map_err(|err| Part6Error::IpcError(err.to_string()))?;
    client.send(WebSocketMessage {
        name,
        payload: value,
    })?;
    Ok(())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-export-match-chat-messages.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportChatMessagesRequest {
    pub checksum: String,
    pub messages: Option<Vec<ChatMessage>>,
    pub steam_ids: Option<Vec<String>>,
}

/// Builds the OS save dialog options for exporting match chat messages.
pub fn build_export_chat_save_dialog_options(checksum: &str) -> SaveDialogOptions {
    SaveDialogOptions {
        default_path: format!("messages-{checksum}.txt"),
        title: "Export".to_string(),
        filters: vec![DialogFilter {
            name: "TXT".to_string(),
            extensions: vec!["txt".to_string()],
        }],
    }
}

/// Executes the export flow and returns `Ok(None)` if the user canceled the dialog,
/// or `Ok(Some(toast))` reflecting success, empty chat messages, or error.
pub fn export_match_chat_messages<C, S>(
    client: &mut C,
    request: ExportChatMessagesRequest,
    show_save_dialog: S,
) -> Option<ToastMessage>
where
    C: WebSocketClient,
    S: FnOnce(&SaveDialogOptions) -> SaveDialogReturnValue,
{
    let dialog_options = build_export_chat_save_dialog_options(&request.checksum);
    let dialog_result = show_save_dialog(&dialog_options);
    if dialog_result.canceled {
        return None;
    }
    let file_path = dialog_result.file_path?;

    let payload = ExportChatMessagesPayload {
        checksum: request.checksum,
        file_path: file_path.clone(),
        messages: request.messages,
        steam_ids: request.steam_ids,
    };

    let Ok(payload_value) = serde_json::to_value(payload) else {
        return Some(ToastMessage {
            id: None,
            content: "An error occurred".to_string(),
            kind: ToastKind::Error,
            reveal_file_path: None,
        });
    };

    match client.send(WebSocketMessage {
        name: RendererClientMessageName::ExportMatchChatMessages,
        payload: payload_value,
    }) {
        Ok(resp) => {
            let has_messages = resp.as_bool().unwrap_or(false);
            if has_messages {
                Some(ToastMessage {
                    id: None,
                    content: "Chat messages exported, click here to reveal the file".to_string(),
                    kind: ToastKind::Success,
                    reveal_file_path: Some(file_path),
                })
            } else {
                Some(ToastMessage {
                    id: None,
                    content: "No chat messages to export".to_string(),
                    kind: ToastKind::Warning,
                    reveal_file_path: None,
                })
            }
        }
        Err(_) => Some(ToastMessage {
            id: None,
            content: "An error occurred".to_string(),
            kind: ToastKind::Error,
            reveal_file_path: None,
        }),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-path-exists.ts
/// Stateful hook model tracking whether a file path exists via a checker callback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathExistsState {
    pub file_path: String,
    pub exists: bool,
}

impl PathExistsState {
    pub fn new(file_path: impl Into<String>) -> Self {
        Self {
            file_path: file_path.into(),
            exists: false,
        }
    }

    pub fn refresh<F>(&mut self, check_exists: F)
    where
        F: FnOnce(&str) -> bool,
    {
        self.exists = check_exists(&self.file_path);
    }

    pub fn set_path<F>(&mut self, file_path: impl Into<String>, check_exists: F)
    where
        F: FnOnce(&str) -> bool,
    {
        self.file_path = file_path.into();
        self.refresh(check_exists);
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-process-demos-to-analyze.tsx
/// Classifies demos into analyzable, unsupported, in-progress, and already-in-database
/// buckets, submitting directly if clean or returning `ConfirmationRequired`.
pub fn process_demos_to_analyze<C, F>(
    client: &mut C,
    demos: &[DemoSummary],
    match_checksums: &[String],
    mut is_analysis_in_progress: F,
) -> Result<AnalyzeSelectionOutcome, Part6Error>
where
    C: WebSocketClient,
    F: FnMut(&str) -> bool,
{
    let mut analyzable_demos = Vec::new();
    let mut demos_source_not_supported_count = 0usize;
    let mut demos_analyses_in_progress_count = 0usize;
    let mut demos_already_in_database = Vec::new();

    for demo in demos {
        if !supported_demo_sources_for_game(demo.game).contains(&demo.source) {
            demos_source_not_supported_count += 1;
            continue;
        }
        if demo.demo_type == DemoType::Pov && demo.game != Game::Csgo {
            demos_source_not_supported_count += 1;
            continue;
        }
        if is_analysis_in_progress(&demo.checksum) {
            demos_analyses_in_progress_count += 1;
            continue;
        }
        if match_checksums.iter().any(|c| c == &demo.checksum) {
            demos_already_in_database.push(demo.clone());
            continue;
        }
        analyzable_demos.push(demo.clone());
    }

    let is_selection_analyzable = demos_already_in_database.is_empty()
        && demos_analyses_in_progress_count == 0
        && demos_source_not_supported_count == 0;

    if is_selection_analyzable {
        add_demos_to_analyses(client, &analyzable_demos)?;
        Ok(AnalyzeSelectionOutcome::Submitted { analyzable_demos })
    } else {
        Ok(AnalyzeSelectionOutcome::ConfirmationRequired(
            AnalyzeConfirmationDialogProps {
                analyzable_demos,
                demos_already_in_database,
                demos_analyses_in_progress_count,
                demos_source_not_supported_count,
            },
        ))
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-update-demo-location.ts
pub fn build_update_demo_location_open_dialog_options() -> OpenDialogOptions {
    OpenDialogOptions {
        title: "Select demo's path".to_string(),
        filters: vec![DialogFilter {
            name: "*".to_string(),
            extensions: vec!["dem".to_string()],
        }],
        properties: vec!["openFile".to_string()],
    }
}

/// Prompts for a `.dem` file, notifies the server via WebSocket, and returns the store action
/// to dispatch (`Ok(None)` if canceled or no path selected).
pub fn update_demo_location<C, O>(
    client: &mut C,
    checksum: &str,
    show_open_dialog: O,
) -> Result<Option<(String, UpdateMatchDemoLocationSuccessAction)>, Part6Error>
where
    C: WebSocketClient,
    O: FnOnce(&OpenDialogOptions) -> OpenDialogReturnValue,
{
    let options = build_update_demo_location_open_dialog_options();
    let result = show_open_dialog(&options);
    if result.canceled || result.file_paths.is_empty() {
        return Ok(None);
    }

    let file_path = result.file_paths[0].clone();
    let payload = UpdateMatchDemoLocationPayload {
        checksum: checksum.to_string(),
        demo_file_path: file_path.clone(),
    };
    let payload_value = serde_json::to_value(payload)
        .unwrap_or_else(|_| json!({ "checksum": checksum, "demo_file_path": file_path }));

    client.send(WebSocketMessage {
        name: RendererClientMessageName::UpdateMatchDemoLocation,
        payload: payload_value,
    })?;

    let action = UpdateMatchDemoLocationSuccessAction {
        checksum: checksum.to_string(),
        demo_file_path: file_path.clone(),
    };
    Ok(Some((file_path, action)))
}
