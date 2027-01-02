//! Dialog state machines and validation helpers (all 6 dialog files in shard part 1).

use serde::{Deserialize, Serialize};

use super::buttons::ButtonVariant;
use super::types::{
    format_plural, ComponentError, DemoSource, Status, ToastKind, ToastPayload, UiDemo,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/analyze-demos-dialog.tsx
pub const UNSUPPORTED_SOURCE_DOCS_URL: &str =
    "https://cs-demo-manager.com/docs/guides/demos-analysis#the-demo-source-is-not-supported";

/// State machine for `AnalyzeConfirmationDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeConfirmationDialogState {
    pub analyzable_demos: Vec<UiDemo>,
    pub demos_already_in_database: Vec<UiDemo>,
    pub demos_analyses_in_progress_count: usize,
    pub demos_source_not_supported_count: usize,
    pub should_reanalyze_demos: bool,
}

impl AnalyzeConfirmationDialogState {
    pub fn new(
        analyzable_demos: Vec<UiDemo>,
        demos_already_in_database: Vec<UiDemo>,
        demos_analyses_in_progress_count: usize,
        demos_source_not_supported_count: usize,
    ) -> Self {
        Self {
            analyzable_demos,
            demos_already_in_database,
            demos_analyses_in_progress_count,
            demos_source_not_supported_count,
            should_reanalyze_demos: false,
        }
    }

    pub fn set_reanalyze(&mut self, value: bool) {
        self.should_reanalyze_demos = value;
    }

    pub fn demos_to_analyze(&self) -> Vec<UiDemo> {
        let mut out = self.analyzable_demos.clone();
        if self.should_reanalyze_demos {
            out.extend(self.demos_already_in_database.iter().cloned());
        }
        out
    }

    pub fn is_confirm_button_disabled(&self) -> bool {
        self.analyzable_demos.is_empty()
            && !(self.should_reanalyze_demos && !self.demos_already_in_database.is_empty())
    }

    pub fn show_reanalyze_checkbox(&self) -> bool {
        !self.demos_already_in_database.is_empty()
    }

    pub fn warning_messages(&self) -> Vec<String> {
        let mut messages = Vec::new();
        if self.demos_source_not_supported_count > 0 {
            messages.push(format_plural(
                self.demos_source_not_supported_count,
                "The demo's source is not supported",
                "# demos source are not supported",
            ));
        }
        if self.demos_analyses_in_progress_count > 0 {
            messages.push(format_plural(
                self.demos_analyses_in_progress_count,
                "The demo is already in pending analyses",
                "# demos are already in pending analyses",
            ));
        }
        if !self.demos_already_in_database.is_empty() {
            messages.push(format_plural(
                self.demos_already_in_database.len(),
                "# demo is already in the database",
                "# demos are already in the database",
            ));
        }
        messages
    }

    pub fn summary_message(&self) -> String {
        let count = self.demos_to_analyze().len();
        format_plural(
            count,
            "# demo will be analyzed",
            "# demos will be analyzed",
        )
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/change-demos-source-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateDemosSourcePayload {
    pub checksums: Vec<String>,
    pub source: DemoSource,
}

/// State machine for `ChangeDemosSourceDialog`.
/// Note: upstream calls `setStatus(Status.Loading)` after `await client.send(...)`;
/// this model exposes explicit `begin_submit()` -> `Loading` so callers can show busy state properly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeDemosSourceDialogState {
    pub checksums: Vec<String>,
    pub initial_source: Option<DemoSource>,
    pub source: Option<DemoSource>,
    pub status: Status,
    pub is_open: bool,
}

impl ChangeDemosSourceDialogState {
    pub fn new(checksums: Vec<String>, initial_source: Option<DemoSource>) -> Self {
        Self {
            checksums,
            initial_source,
            source: initial_source,
            status: Status::Idle,
            is_open: true,
        }
    }

    pub fn select_source(&mut self, source: DemoSource) {
        self.source = Some(source);
    }

    pub fn is_busy(&self) -> bool {
        self.status == Status::Loading
    }

    /// Mirrors `isConfirmButtonDisabled={initialSource !== undefined && initialSource === source}`.
    pub fn is_confirm_button_disabled(&self) -> bool {
        self.initial_source.is_some() && self.initial_source == self.source
    }

    pub fn begin_submit(&mut self) -> Result<UpdateDemosSourcePayload, ComponentError> {
        let Some(source) = self.source else {
            return Err(ComponentError::MissingDemoSource);
        };
        self.status = Status::Loading;
        Ok(UpdateDemosSourcePayload {
            checksums: self.checksums.clone(),
            source,
        })
    }

    pub fn finish_success(&mut self) -> ToastPayload {
        self.status = Status::Success;
        self.is_open = false;
        ToastPayload {
            id: Some("update-demos".to_string()),
            content: format_plural(self.checksums.len(), "# demo updated", "# demos updated"),
            kind: ToastKind::Success,
            on_click_browse_folder: None,
        }
    }

    pub fn finish_error(&mut self) -> ToastPayload {
        self.status = Status::Error;
        self.is_open = false;
        ToastPayload {
            id: Some("update-demos".to_string()),
            content: "An error occurred".to_string(),
            kind: ToastKind::Error,
            on_click_browse_folder: None,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/counter-strike-running-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterStrikeRunningDialogProps {
    pub close_on_confirm: bool,
}

impl Default for CounterStrikeRunningDialogProps {
    fn default() -> Self {
        Self {
            close_on_confirm: true,
        }
    }
}

impl CounterStrikeRunningDialogProps {
    pub const TITLE: &'static str = "Counter-Strike is running";
    pub const LINE_1: &'static str = "Counter-Strike is running.";
    pub const LINE_2: &'static str = "Do you want to close the game and continue?";
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/delete-demos-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteDemosResult {
    pub deleted_demos: Vec<UiDemo>,
    pub not_deleted_demos: Vec<UiDemo>,
}

/// State machine for `DeleteDemosDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteDemosDialogState {
    pub demos: Vec<UiDemo>,
    pub status: Status,
    pub is_open: bool,
}

impl DeleteDemosDialogState {
    pub fn new(demos: Vec<UiDemo>) -> Self {
        Self {
            demos,
            status: Status::Idle,
            is_open: true,
        }
    }

    pub fn title(&self) -> String {
        format_plural(self.demos.len(), "Delete demo", "Delete demos")
    }

    pub fn warning_message(&self) -> String {
        format_plural(
            self.demos.len(),
            "The demo will be deleted only from your filesystem, not the database.",
            "The demos will be deleted only from your filesystem, not the database.",
        )
    }

    pub const fn confirm_button_variant() -> ButtonVariant {
        ButtonVariant::Danger
    }

    pub const fn close_on_confirm() -> bool {
        false
    }

    pub fn is_busy(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn begin_delete(&mut self) {
        self.status = Status::Loading;
    }

    pub fn finish_delete(
        &mut self,
        result: &DeleteDemosResult,
        timestamp_ms: u64,
    ) -> (Vec<String>, Vec<ToastPayload>) {
        let mut toasts = Vec::new();
        if !result.deleted_demos.is_empty() {
            toasts.push(ToastPayload {
                id: Some(format!("delete-demos-success-{timestamp_ms}")),
                content: format_plural(
                    result.deleted_demos.len(),
                    "The demo has been deleted.",
                    "# demos deleted.",
                ),
                kind: ToastKind::Success,
                on_click_browse_folder: None,
            });
        }
        if !result.not_deleted_demos.is_empty() {
            toasts.push(ToastPayload {
                id: Some(format!("delete-demos-error-{timestamp_ms}")),
                content: format_plural(
                    result.not_deleted_demos.len(),
                    "The demo has not been deleted.",
                    "# demos have not been deleted.",
                ),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            });
        }
        let deleted_paths = result
            .deleted_demos
            .iter()
            .map(|d| d.file_path.clone())
            .collect();
        self.status = Status::Success;
        self.is_open = false;
        (deleted_paths, toasts)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/delete-matches-dialog.tsx
/// State machine for `DeleteMatchesDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteMatchesDialogState {
    pub checksums: Vec<String>,
    pub status: Status,
    pub is_open: bool,
}

impl DeleteMatchesDialogState {
    pub fn new(checksums: Vec<String>) -> Self {
        Self {
            checksums,
            status: Status::Idle,
            is_open: true,
        }
    }

    pub const TITLE: &'static str = "Delete matches";

    pub const fn confirm_button_variant() -> ButtonVariant {
        ButtonVariant::Danger
    }

    pub const fn close_on_confirm() -> bool {
        false
    }

    pub fn is_busy(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn warning_message(&self) -> String {
        format_plural(
            self.checksums.len(),
            "The match will be deleted only from the database not your filesystem.",
            "These matches will be deleted only from the database not your filesystem.",
        )
    }

    pub fn error_message(&self) -> Option<&'static str> {
        (self.status == Status::Error).then_some("An error occurred")
    }

    pub fn begin_delete(&mut self) {
        self.status = Status::Loading;
    }

    pub fn finish_success(&mut self) -> Vec<String> {
        self.status = Status::Success;
        self.is_open = false;
        self.checksums.clone()
    }

    pub fn finish_error(&mut self) {
        self.status = Status::Error;
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/demo-not-found-dialog.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoNotFoundDialogProps {
    pub demo_path: String,
}

impl DemoNotFoundDialogProps {
    pub const MESSAGE: &'static str = "Demo not found.";
}
