//! Ports of `ui/dialogs/*`.
//!
//! Covers:
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/confirm-dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/full-screen-dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/tags-dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/checksums-tags-dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-demo-location-dialog.tsx`
//! - `rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-player-name-dialog.tsx`

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/confirm-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/full-screen-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/tags-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/checksums-tags-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-demo-location-dialog.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/dialogs/update-player-name-dialog.tsx

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::tags::TagsAction;
use super::types::{
    are_arrays_values_the_same, renderer_client_message_name, ButtonVariant, ErrorCode,
    SteamAccountNameUpdatedPayload, Status, Tag, ToastMessage,
};

/// Element ID made inert while a full-screen dialog is mounted (`APP_ELEMENT_ID`).
pub const APP_ELEMENT_ID: &str = "app";
/// Default backdrop opacity animation duration in seconds (`motion.div`).
pub const FULL_SCREEN_FADE_DURATION_SECS: f64 = 0.3;
/// Toast id emitted on failed checksum tag updates.
pub const CHECKSUMS_TAGS_UPDATE_ERROR_TOAST_ID: &str = "checksums-tags-update-error";

// ---------------------------------------------------------------------------
// dialog.tsx
// ---------------------------------------------------------------------------

/// Props model matching `Dialog` in `dialog.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogProps {
    pub id: Option<String>,
    pub close_on_background_clicked: bool,
    pub close_on_esc_pressed: bool,
    pub block_navigation: bool,
    pub has_on_close: bool,
    pub has_on_enter_pressed: bool,
}

impl Default for DialogProps {
    fn default() -> Self {
        Self {
            id: None,
            close_on_background_clicked: true,
            close_on_esc_pressed: true,
            block_navigation: true,
            has_on_close: false,
            has_on_enter_pressed: false,
        }
    }
}

/// Slot props matching `DialogHeader`, `DialogTitle`, `DialogContent`, `DialogFooter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DialogHeaderModel {
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DialogContentModel {
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DialogFooterModel {
    pub actions: Vec<String>,
}

/// Supported keys intercepted by `Dialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DialogKey {
    Escape,
    Enter,
    Other,
}

/// Outcome of handling a key or backdrop event on `Dialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialogEventOutcome {
    Ignored,
    Closed { invoke_on_close: bool },
    EnterPressed,
}

/// Handles `onKeyDown` on `Dialog` (`event.stopPropagation()` always applies).
pub fn handle_dialog_key_down(props: &DialogProps, key: DialogKey) -> DialogEventOutcome {
    match key {
        DialogKey::Escape if props.close_on_esc_pressed => DialogEventOutcome::Closed {
            invoke_on_close: props.has_on_close,
        },
        DialogKey::Enter if props.has_on_enter_pressed => DialogEventOutcome::EnterPressed,
        _ => DialogEventOutcome::Ignored,
    }
}

/// Handles `onMouseDown` on the backdrop layer (`event.button === 0`).
pub fn handle_background_layer_click(props: &DialogProps, mouse_button: u8) -> DialogEventOutcome {
    let is_mouse_left_click = mouse_button == 0;
    if is_mouse_left_click && props.close_on_background_clicked {
        DialogEventOutcome::Closed {
            invoke_on_close: props.has_on_close,
        }
    } else {
        DialogEventOutcome::Ignored
    }
}

// ---------------------------------------------------------------------------
// confirm-dialog.tsx
// ---------------------------------------------------------------------------

/// Props model matching `ConfirmDialog` in `confirm-dialog.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmDialogProps {
    pub title: String,
    pub is_busy: bool,
    pub is_confirm_button_disabled: bool,
    pub confirm_button_variant: Option<ButtonVariant>,
    pub block_navigation: bool,
    pub close_on_confirm: bool,
    pub confirm_label: String,
}

impl Default for ConfirmDialogProps {
    fn default() -> Self {
        Self {
            title: String::new(),
            is_busy: false,
            is_confirm_button_disabled: false,
            confirm_button_variant: None,
            block_navigation: true,
            close_on_confirm: true,
            confirm_label: "Confirm".to_string(),
        }
    }
}

/// Derived inner `DialogProps` produced by `ConfirmDialog`.
pub fn confirm_dialog_base_props(props: &ConfirmDialogProps) -> DialogProps {
    DialogProps {
        id: None,
        close_on_background_clicked: !props.is_busy,
        close_on_esc_pressed: !props.is_busy,
        block_navigation: props.block_navigation,
        has_on_close: true,
        has_on_enter_pressed: true,
    }
}

/// Effect returned when confirming or pressing Enter on `ConfirmDialog`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfirmDialogOutcome {
    NoOp,
    Confirmed { hide_dialog: bool },
}

/// Handles `handleConfirm` in `confirm-dialog.tsx`.
pub fn confirm_dialog_handle_confirm(props: &ConfirmDialogProps) -> ConfirmDialogOutcome {
    ConfirmDialogOutcome::Confirmed {
        hide_dialog: props.close_on_confirm,
    }
}

/// Handles `onEnterKeyPressed` in `confirm-dialog.tsx`.
pub fn confirm_dialog_handle_enter(props: &ConfirmDialogProps) -> ConfirmDialogOutcome {
    if !props.is_busy && !props.is_confirm_button_disabled {
        confirm_dialog_handle_confirm(props)
    } else {
        ConfirmDialogOutcome::NoOp
    }
}

// ---------------------------------------------------------------------------
// full-screen-dialog.tsx
// ---------------------------------------------------------------------------

/// Props model matching `FullScreenDialog` in `full-screen-dialog.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FullScreenDialogProps {
    pub is_visible: bool,
}

/// Tracks active inert owners on `APP_ELEMENT_ID` and last focused element ID.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FullScreenDialogState {
    pub is_visible: bool,
    pub block_navigation: bool,
    pub inert_owners: BTreeSet<String>,
    pub last_active_element_id: Option<String>,
    pub container_focused: bool,
    pub opacity_transition_secs: u32,
}

impl FullScreenDialogState {
    pub fn is_app_inert(&self) -> bool {
        !self.inert_owners.is_empty()
    }
}

/// Mounts a `FullScreenDialog`, recording focus and making `APP_ELEMENT_ID` inert.
pub fn mount_full_screen_dialog(
    state: &mut FullScreenDialogState,
    owner_id: impl Into<String>,
    previous_active_element_id: Option<String>,
) {
    state.is_visible = true;
    state.block_navigation = true;
    state.last_active_element_id = previous_active_element_id;
    state.inert_owners.insert(owner_id.into());
    state.container_focused = true;
}

/// Unmounts a `FullScreenDialog`, removing its inert owner and returning focus target.
pub fn unmount_full_screen_dialog(
    state: &mut FullScreenDialogState,
    owner_id: &str,
) -> Option<String> {
    state.inert_owners.remove(owner_id);
    state.container_focused = false;
    if state.inert_owners.is_empty() {
        state.is_visible = false;
        state.block_navigation = false;
    }
    state.last_active_element_id.take()
}

// ---------------------------------------------------------------------------
// tags-dialog.tsx
// ---------------------------------------------------------------------------

/// Chip view model rendered inside `TagsDialog`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagChipModel {
    pub id: String,
    pub name: String,
    pub color: String,
    pub is_selected: bool,
    pub color_bar_opacity: f64,
}

/// Stateful model matching `TagsDialog` in `tags-dialog.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagsDialogState {
    pub default_tag_ids: Vec<String>,
    pub selected_tag_ids: Vec<String>,
}

impl TagsDialogState {
    pub fn new(default_tag_ids: Vec<String>) -> Self {
        Self {
            selected_tag_ids: default_tag_ids.clone(),
            default_tag_ids,
        }
    }

    /// Toggles selection state of a tag ID matching the button `onClick` handler.
    pub fn toggle_tag(&mut self, tag_id: &str) {
        if self.selected_tag_ids.iter().any(|id| id == tag_id) {
            self.selected_tag_ids.retain(|id| id != tag_id);
        } else {
            self.selected_tag_ids.push(tag_id.to_string());
        }
    }

    /// Builds chip view models for every tag in the store.
    pub fn chip_models(&self, tags: &[Tag]) -> Vec<TagChipModel> {
        tags.iter()
            .map(|tag| {
                let is_selected = self.selected_tag_ids.iter().any(|id| id == &tag.id);
                TagChipModel {
                    id: tag.id.clone(),
                    name: tag.name.clone(),
                    color: tag.color.clone(),
                    is_selected,
                    color_bar_opacity: if is_selected { 1.0 } else { 0.5 },
                }
            })
            .collect()
    }

    /// Submits `TagsDialog`: only emits `Some(new_ids)` when the set differs from defaults.
    pub fn submit(&self) -> TagsDialogSubmitOutcome {
        let changed = !are_arrays_values_the_same(&self.selected_tag_ids, &self.default_tag_ids);
        TagsDialogSubmitOutcome {
            updated_tag_ids: if changed {
                Some(self.selected_tag_ids.clone())
            } else {
                None
            },
            hide_dialog: true,
        }
    }
}

/// Outcome of submitting `TagsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagsDialogSubmitOutcome {
    pub updated_tag_ids: Option<Vec<String>>,
    pub hide_dialog: bool,
}

// ---------------------------------------------------------------------------
// checksums-tags-dialog.tsx
// ---------------------------------------------------------------------------

/// Props matching `ChecksumsTagsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecksumsTagsDialogProps {
    pub checksums: Vec<String>,
    pub default_tag_ids: Vec<String>,
}

/// Payload sent with `RendererClientMessageName.UpdateChecksumTags`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateChecksumsTagsPayload {
    pub checksums: Vec<String>,
    pub tag_ids: Vec<String>,
}

/// Request envelope built by `ChecksumsTagsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateChecksumsTagsRequest {
    pub message_name: &'static str,
    pub payload: UpdateChecksumsTagsPayload,
}

/// Builds the WS request payload for updating tags across match checksums.
pub fn build_update_checksums_tags_request(
    checksums: &[String],
    tag_ids: &[String],
) -> UpdateChecksumsTagsRequest {
    UpdateChecksumsTagsRequest {
        message_name: renderer_client_message_name::UPDATE_CHECKSUM_TAGS,
        payload: UpdateChecksumsTagsPayload {
            checksums: checksums.to_vec(),
            tag_ids: tag_ids.to_vec(),
        },
    }
}

/// Outcome of `onTagIdsUpdated` in `ChecksumsTagsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChecksumsTagsUpdateOutcome {
    Dispatched(TagsAction),
    ErrorToast(ToastMessage),
}

/// Converts the backend result of `UpdateChecksumTags` into the Redux action or error toast.
pub fn finalize_checksums_tags_update(
    checksums: Vec<String>,
    tag_ids: Vec<String>,
    succeeded: bool,
) -> ChecksumsTagsUpdateOutcome {
    if succeeded {
        ChecksumsTagsUpdateOutcome::Dispatched(TagsAction::checksums_tags_updated(
            checksums, tag_ids,
        ))
    } else {
        ChecksumsTagsUpdateOutcome::ErrorToast(ToastMessage {
            id: Some(CHECKSUMS_TAGS_UPDATE_ERROR_TOAST_ID.to_string()),
            kind: "error".to_string(),
            content: "An error occurred".to_string(),
        })
    }
}

// ---------------------------------------------------------------------------
// update-demo-location-dialog.tsx
// ---------------------------------------------------------------------------

/// Props matching `UpdateDemoLocationDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDemoLocationDialogProps {
    pub checksum: String,
    pub demo_file_path: String,
}

/// State matching `UpdateDemoLocationDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdateDemoLocationDialogState {
    pub error: Option<String>,
    pub dialog_hidden: bool,
}

/// Maps `updateDemoLocation` errors matching `update-demo-location-dialog.tsx`.
pub fn resolve_update_demo_location_error(error_code: ErrorCode) -> &'static str {
    if error_code == ErrorCode::ChecksumsMismatch {
        "This demo checksum doesn't match the one associated with the match."
    } else {
        "An error occurred while updating demo location."
    }
}

/// Applies the result of attempting to update a demo's file location.
pub fn apply_update_demo_location_result(
    state: &mut UpdateDemoLocationDialogState,
    result: Result<(), ErrorCode>,
) {
    match result {
        Ok(()) => {
            state.error = None;
            state.dialog_hidden = true;
        }
        Err(code) => {
            state.error = Some(resolve_update_demo_location_error(code).to_string());
            state.dialog_hidden = false;
        }
    }
}

// ---------------------------------------------------------------------------
// update-player-name-dialog.tsx
// ---------------------------------------------------------------------------

/// Props matching `UpdatePlayerNameDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePlayerNameDialogProps {
    pub steam_id: String,
    pub name: String,
}

/// WS payload for `RendererClientMessageName.UpdateSteamAccountName`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateSteamAccountNamePayload {
    pub steam_id: String,
    pub name: String,
}

/// WS request built by `UpdatePlayerNameDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateSteamAccountNameRequest {
    pub message_name: &'static str,
    pub payload: UpdateSteamAccountNamePayload,
}

/// State matching `UpdatePlayerNameDialog`.
///
/// Note: upstream JSX has `form id="player-form"` while `<UpdateButton form="player-name">`;
/// submission logic itself reads the `name` field via `FormData` and validates transitions here.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct UpdatePlayerNameDialogState {
    pub status: Status,
    pub error: String,
    pub dialog_hidden: bool,
}

impl UpdatePlayerNameDialogState {
    pub fn is_updating(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn dialog_props(&self) -> DialogProps {
        let is_updating = self.is_updating();
        DialogProps {
            id: None,
            close_on_background_clicked: !is_updating,
            close_on_esc_pressed: !is_updating,
            block_navigation: is_updating,
            has_on_close: false,
            has_on_enter_pressed: true,
        }
    }
}

/// Action returned when initiating `onSubmit` in `UpdatePlayerNameDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum SubmitPlayerNameStart {
    IgnoredAlreadyUpdating,
    UnchangedClosed,
    SendRequest(UpdateSteamAccountNameRequest),
}

/// Begins player name update submission matching `update-player-name-dialog.tsx`.
pub fn begin_update_player_name(
    state: &mut UpdatePlayerNameDialogState,
    props: &UpdatePlayerNameDialogProps,
    wanted_name: &str,
) -> SubmitPlayerNameStart {
    if state.is_updating() {
        return SubmitPlayerNameStart::IgnoredAlreadyUpdating;
    }

    if wanted_name == props.name {
        state.dialog_hidden = true;
        return SubmitPlayerNameStart::UnchangedClosed;
    }

    state.status = Status::Loading;
    SubmitPlayerNameStart::SendRequest(UpdateSteamAccountNameRequest {
        message_name: renderer_client_message_name::UPDATE_STEAM_ACCOUNT_NAME,
        payload: UpdateSteamAccountNamePayload {
            steam_id: props.steam_id.clone(),
            name: wanted_name.to_string(),
        },
    })
}

/// Maps `UpdateSteamAccountName` failure codes to localized messages.
pub fn resolve_update_player_name_error(error_code: ErrorCode) -> &'static str {
    match error_code {
        ErrorCode::SteamAccountNameTooLong => "The name is too long",
        _ => "An error occurred.",
    }
}

/// Completes player name update submission with either the saved name or an `ErrorCode`.
pub fn finish_update_player_name(
    state: &mut UpdatePlayerNameDialogState,
    steam_id: &str,
    result: Result<String, ErrorCode>,
) -> Option<SteamAccountNameUpdatedPayload> {
    match result {
        Ok(new_name) => {
            state.dialog_hidden = true;
            state.status = Status::Success;
            state.error.clear();
            Some(SteamAccountNameUpdatedPayload {
                steam_id: steam_id.to_string(),
                name: new_name,
            })
        }
        Err(code) => {
            state.error = resolve_update_player_name_error(code).to_string();
            state.status = Status::Error;
            state.dialog_hidden = false;
            None
        }
    }
}
