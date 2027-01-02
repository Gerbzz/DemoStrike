//! Pure-Rust port of `src/ui/comment/` (comment update action, editor model, and hook executor).
//!
//! Covers:
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/comment/comment-actions.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/comment/use-update-comment.tsx

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::types::{renderer_client_messages, RestPart4Error, ToastDescriptor, ToastType};

/// Payload matching `csdm/server/handlers/renderer-process/match/update-comment-handler#UpdateCommentPayload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCommentPayload {
    pub checksum: String,
    pub comment: String,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/comment/comment-actions.ts
/// Redux actions for the comment slice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum CommentAction {
    #[serde(rename = "comment/commentUpdated")]
    CommentUpdated { checksum: String, comment: String },
}

impl CommentAction {
    pub const fn action_type(&self) -> &'static str {
        match self {
            Self::CommentUpdated { .. } => "comment/commentUpdated",
        }
    }

    pub fn updated(payload: UpdateCommentPayload) -> Self {
        Self::CommentUpdated {
            checksum: payload.checksum,
            comment: payload.comment,
        }
    }
}

/// WebSocket envelope sent when updating a match or demo comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateCommentRequest {
    pub name: String,
    pub payload: UpdateCommentPayload,
}

impl UpdateCommentRequest {
    pub fn new(payload: UpdateCommentPayload) -> Self {
        Self {
            name: renderer_client_messages::UPDATE_COMMENT.to_string(),
            payload,
        }
    }
}

/// Canonical error toast emitted when comment persistence fails.
pub fn comment_update_error_toast() -> ToastDescriptor {
    ToastDescriptor {
        id: "comment-update-error".to_string(),
        content: "An error occurred".to_string(),
        toast_type: ToastType::Error,
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/comment/use-update-comment.tsx
/// Result returned by executing the `useUpdateComment` workflow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCommentOutcome {
    pub request: UpdateCommentRequest,
    pub dispatched_action: Option<CommentAction>,
    pub toast: Option<ToastDescriptor>,
    pub error: Option<String>,
}

/// Executes the `useUpdateComment` flow against a transport closure.
pub fn use_update_comment<F>(payload: UpdateCommentPayload, send: F) -> UpdateCommentOutcome
where
    F: FnOnce(&UpdateCommentRequest) -> Result<(), String>,
{
    let request = UpdateCommentRequest::new(payload.clone());
    match send(&request) {
        Ok(()) => UpdateCommentOutcome {
            request,
            dispatched_action: Some(CommentAction::updated(payload)),
            toast: None,
            error: None,
        },
        Err(err) => UpdateCommentOutcome {
            request,
            dispatched_action: None,
            toast: Some(comment_update_error_toast()),
            error: Some(err),
        },
    }
}

/// Stateful comment editor lifecycle model supporting edit, dirty tracking, save, error, and discard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentEditorState {
    pub checksum: String,
    pub saved_comment: String,
    pub draft_comment: String,
    pub is_saving: bool,
    pub last_error: Option<String>,
    pub last_updated_at: Option<DateTime<Utc>>,
    pub emitted_toasts: Vec<ToastDescriptor>,
}

impl CommentEditorState {
    /// Opens the comment editor for a match checksum with its persisted comment text.
    pub fn open(checksum: impl Into<String>, initial_comment: impl Into<String>) -> Self {
        let initial = initial_comment.into();
        Self {
            checksum: checksum.into(),
            saved_comment: initial.clone(),
            draft_comment: initial,
            is_saving: false,
            last_error: None,
            last_updated_at: None,
            emitted_toasts: Vec::new(),
        }
    }

    /// Returns true if the current draft differs from the last persisted comment.
    pub fn is_dirty(&self) -> bool {
        self.draft_comment != self.saved_comment
    }

    /// Updates the draft buffer and clears any previous save error.
    pub fn edit(&mut self, new_draft: impl Into<String>) {
        self.draft_comment = new_draft.into();
        self.last_error = None;
    }

    /// Reverts the draft buffer back to the last persisted comment.
    pub fn discard(&mut self) {
        self.draft_comment = self.saved_comment.clone();
        self.is_saving = false;
        self.last_error = None;
    }

    /// Marks the editor as saving and produces the outbound payload.
    pub fn begin_save(&mut self) -> Result<UpdateCommentPayload, RestPart4Error> {
        if self.checksum.trim().is_empty() {
            return Err(RestPart4Error::CommentUpdate(
                "missing match checksum".to_string(),
            ));
        }
        self.is_saving = true;
        self.last_error = None;
        Ok(UpdateCommentPayload {
            checksum: self.checksum.clone(),
            comment: self.draft_comment.clone(),
        })
    }

    /// Commits a successful save and returns the dispatched [`CommentAction`].
    pub fn save_success(&mut self, at: DateTime<Utc>) -> CommentAction {
        self.saved_comment = self.draft_comment.clone();
        self.is_saving = false;
        self.last_error = None;
        self.last_updated_at = Some(at);
        CommentAction::CommentUpdated {
            checksum: self.checksum.clone(),
            comment: self.saved_comment.clone(),
        }
    }

    /// Records a failed save, keeps the draft intact for retry, and emits the error toast.
    pub fn save_error(&mut self, message: impl Into<String>) -> ToastDescriptor {
        let toast = comment_update_error_toast();
        self.is_saving = false;
        self.last_error = Some(message.into());
        self.emitted_toasts.push(toast.clone());
        toast
    }

    /// Runs the full save transition via `use_update_comment`.
    pub fn submit<F>(&mut self, send: F, at: DateTime<Utc>) -> Result<UpdateCommentOutcome, RestPart4Error>
    where
        F: FnOnce(&UpdateCommentRequest) -> Result<(), String>,
    {
        let payload = self.begin_save()?;
        let outcome = use_update_comment(payload, send);
        if outcome.dispatched_action.is_some() {
            self.save_success(at);
        } else if let Some(err) = &outcome.error {
            self.save_error(err.clone());
        }
        Ok(outcome)
    }

    /// Applies an external [`CommentAction`] targeting this match checksum.
    pub fn apply_action(&mut self, action: &CommentAction) {
        match action {
            CommentAction::CommentUpdated { checksum, comment } if checksum == &self.checksum => {
                self.saved_comment = comment.clone();
                self.draft_comment = comment.clone();
                self.is_saving = false;
                self.last_error = None;
            }
            CommentAction::CommentUpdated { .. } => {}
        }
    }
}
