//! Pure-Rust port of `src/ui/error-boundary.tsx` and `src/ui/renderer.tsx`.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/error-boundary.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/renderer.tsx

use serde::{Deserialize, Serialize};

use super::keyboard::{KeyboardEventData, is_editable_target, is_select_all_keyboard_event};
use super::routes::encode_uri_component;
use super::types::ThemeName;

pub const DOCUMENT_TITLE: &str = "CS Demo Manager";
pub const APP_ELEMENT_ID: &str = "app";
pub const ROOT_ELEMENT_ID: &str = "root";
pub const GITHUB_NEW_ISSUE_URL: &str = "https://github.com/akiver/cs-demo-manager/issues/new";

/// Runtime application metadata used by `ErrorBoundary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInformation {
    pub app_version: String,
    pub platform: String,
    pub arch: String,
    pub os_version: String,
    pub electron_version: String,
    pub chrome_version: String,
}

/// Actions exposed in `ErrorBoundary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ErrorBoundaryAction {
    OpenGithubIssue { url: String },
    CopyError { text: String },
    RevealLogFile,
    ResetSettings,
    RestartApplication,
}

/// Button descriptor in `ErrorBoundary`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorBoundaryButton {
    pub label: String,
    pub is_primary: bool,
    pub action: ErrorBoundaryAction,
}

/// View model for `src/ui/error-boundary.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorBoundaryViewModel {
    pub title: String,
    pub instructions: Vec<String>,
    pub error_heading: String,
    pub error_data: String,
    pub issue_url: String,
    pub reset_inert_element_id: String,
    pub buttons: Vec<ErrorBoundaryButton>,
}

/// Mirrors `buildIssueUrl()` inside `ErrorBoundary`.
pub fn build_github_issue_url(info: &AppInformation, error_data: &str) -> String {
    let environment = [
        format!("Version: {}", info.app_version),
        format!("OS: {} {} {}", info.platform, info.arch, info.os_version),
        format!("Electron: {}", info.electron_version),
        format!("Chrome: {}", info.chrome_version),
    ]
    .join("\n");
    let stacktrace = format!("```\n{error_data}\n```");

    format!(
        "{GITHUB_NEW_ISSUE_URL}?template=bug_report.yml&title={}&environment={}&additional={}",
        encode_uri_component("Runtime error"),
        encode_uri_component(&environment),
        encode_uri_component(&stacktrace),
    )
}

/// Mirrors `error instanceof Error ? (error.stack ?? error.message) : JSON.stringify(error)`.
pub fn format_error_data(stack: Option<&str>, message: Option<&str>, raw_json: &serde_json::Value) -> String {
    if let Some(s) = stack {
        return s.to_string();
    }
    if let Some(m) = message {
        return m.to_string();
    }
    raw_json.to_string()
}

pub fn build_error_boundary_view_model(
    info: &AppInformation,
    error_data: impl Into<String>,
) -> ErrorBoundaryViewModel {
    let error_data = error_data.into();
    let issue_url = build_github_issue_url(info, &error_data);

    ErrorBoundaryViewModel {
        title: "A runtime error occurred".to_string(),
        instructions: vec![
            "Oops! Something went wrong.".to_string(),
            "Please click the button below and follow the instructions on GitHub to report the problem.".to_string(),
            "This will help us to fix the issue.".to_string(),
        ],
        error_heading: "Error".to_string(),
        error_data: error_data.clone(),
        issue_url: issue_url.clone(),
        reset_inert_element_id: APP_ELEMENT_ID.to_string(),
        buttons: vec![
            ErrorBoundaryButton {
                label: "Start submitting an issue on GitHub".to_string(),
                is_primary: true,
                action: ErrorBoundaryAction::OpenGithubIssue { url: issue_url },
            },
            ErrorBoundaryButton {
                label: "Copy error".to_string(),
                is_primary: false,
                action: ErrorBoundaryAction::CopyError { text: error_data },
            },
            ErrorBoundaryButton {
                label: "Reveal log file".to_string(),
                is_primary: false,
                action: ErrorBoundaryAction::RevealLogFile,
            },
            ErrorBoundaryButton {
                label: "Reset settings".to_string(),
                is_primary: false,
                action: ErrorBoundaryAction::ResetSettings,
            },
            ErrorBoundaryButton {
                label: "Restart the application".to_string(),
                is_primary: false,
                action: ErrorBoundaryAction::RestartApplication,
            },
        ],
    }
}

/// Captured React/window error report produced by `onError` in `renderer.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturedErrorReport {
    pub error_message: String,
    pub stack: Option<String>,
    pub component_stack: String,
    pub is_caught: bool,
}

pub fn create_error_report(
    error_message: impl Into<String>,
    stack: Option<String>,
    component_stack: impl Into<String>,
    is_caught: bool,
) -> CapturedErrorReport {
    CapturedErrorReport {
        error_message: error_message.into(),
        stack,
        component_stack: component_stack.into(),
        is_caught,
    }
}

/// Mirrors renderer global keydown guard: prevents browser select-all outside editable controls.
pub fn should_prevent_default_keydown(event: &KeyboardEventData, is_mac: bool) -> bool {
    is_select_all_keyboard_event(event, is_mac) && !is_editable_target(event.target)
}

/// Mirrors `updateThemeClassName()` in `renderer.tsx`.
pub const fn should_remove_dark_class(theme: ThemeName) -> bool {
    matches!(theme, ThemeName::Light)
}

/// Bootstrap descriptor for `src/ui/renderer.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RendererShellState {
    pub document_title: String,
    pub root_element_id: String,
    pub dark_class_enabled: bool,
    pub error_logs: Vec<CapturedErrorReport>,
}

impl RendererShellState {
    pub fn bootstrap(theme: ThemeName) -> Self {
        Self {
            document_title: DOCUMENT_TITLE.to_string(),
            root_element_id: ROOT_ELEMENT_ID.to_string(),
            dark_class_enabled: !should_remove_dark_class(theme),
            error_logs: Vec::new(),
        }
    }

    pub fn record_error(&mut self, report: CapturedErrorReport) {
        self.error_logs.push(report);
    }
}
