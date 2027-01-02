//! Button components and state machines (all 32 files under `ui/components/buttons/`).

use serde::{Deserialize, Serialize};

use super::types::{Game, Platform, ToastKind, ToastPayload, UiDemo};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/button.tsx
/// Visual variant matching `ButtonVariant`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ButtonVariant {
    #[default]
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "primary")]
    Primary,
    #[serde(rename = "danger")]
    Danger,
}

impl ButtonVariant {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Primary => "primary",
            Self::Danger => "danger",
        }
    }

    pub const fn class_name(self) -> &'static str {
        match self {
            Self::Default => "bg-gray-50 border-gray-400 text-gray-800 active:bg-gray-200 hover:text-gray-900 hover:border-gray-900 focus:border-gray-800 focus-visible:outline-hidden",
            Self::Danger => "bg-red-700 border-red-700 text-white active:bg-red-500 hover:bg-red-600",
            Self::Primary => "bg-blue-600 border-blue-600 text-white active:bg-blue-800 hover:bg-blue-700",
        }
    }
}

/// HTML button `type` attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum ButtonType {
    #[default]
    #[serde(rename = "button")]
    Button,
    #[serde(rename = "submit")]
    Submit,
    #[serde(rename = "reset")]
    Reset,
}

/// Base button props model mirroring `button.tsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ButtonProps {
    pub label: String,
    pub is_disabled: bool,
    pub variant: ButtonVariant,
    pub button_type: ButtonType,
    pub form: Option<String>,
}

impl Default for ButtonProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            is_disabled: false,
            variant: ButtonVariant::Default,
            button_type: ButtonType::Button,
            form: None,
        }
    }
}

impl ButtonProps {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    pub fn with_variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn with_disabled(mut self, is_disabled: bool) -> Self {
        self.is_disabled = is_disabled;
        self
    }

    /// Mirrors `handleClick`: disabled buttons and double-clicks (`detail > 1`) are ignored.
    pub const fn should_fire_click(&self, event_detail: u32) -> bool {
        !self.is_disabled && event_detail <= 1
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/analyze-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalyzeButtonProps {
    pub demos: Vec<UiDemo>,
    pub is_disabled: bool,
    pub label: Option<String>,
}

impl AnalyzeButtonProps {
    /// Returns `None` when `demos` is empty (component renders `null`).
    pub fn to_button(&self) -> Option<ButtonProps> {
        if self.demos.is_empty() {
            return None;
        }
        Some(
            ButtonProps::new(self.label.as_deref().unwrap_or("Analyze"))
                .with_disabled(self.is_disabled),
        )
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/apply-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApplyButtonProps {
    pub is_disabled: bool,
}

impl ApplyButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Apply")
            .with_variant(ButtonVariant::Primary)
            .with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/cancel-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CancelButtonProps {
    pub is_disabled: bool,
}

impl CancelButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Cancel").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/change-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeButtonProps {
    pub is_disabled: bool,
}

impl ChangeButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Change").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/close-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseButtonProps {
    pub is_disabled: bool,
}

impl CloseButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Close").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/confirm-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfirmButtonProps {
    pub is_disabled: bool,
    pub button_type: ButtonType,
    pub form: Option<String>,
}

impl ConfirmButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps {
            label: "Confirm".to_string(),
            is_disabled: self.is_disabled,
            variant: ButtonVariant::Primary,
            button_type: self.button_type,
            form: self.form.clone(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyButtonProps {
    pub data: String,
    pub is_disabled: bool,
    pub label: Option<String>,
}

impl CopyButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new(self.label.as_deref().unwrap_or("Copy")).with_disabled(self.is_disabled)
    }

    pub fn clipboard_text(&self) -> &str {
        &self.data
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-demo-link-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyDemoLinkButtonProps {
    pub link: String,
}

impl CopyDemoLinkButtonProps {
    pub fn to_copy_button(&self) -> CopyButtonProps {
        CopyButtonProps {
            data: self.link.clone(),
            is_disabled: false,
            label: Some("Copy demo link".to_string()),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-share-code-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyShareCodeButtonProps {
    pub share_code: String,
}

impl CopyShareCodeButtonProps {
    /// Returns `None` when `share_code` is empty (component renders `null`).
    pub fn to_copy_button(&self) -> Option<CopyButtonProps> {
        if self.share_code.is_empty() {
            return None;
        }
        Some(CopyButtonProps {
            data: self.share_code.clone(),
            is_disabled: false,
            label: Some("Copy share code".to_string()),
        })
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/copy-steamid-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopySteamIdButtonProps {
    pub steam_id: String,
}

impl CopySteamIdButtonProps {
    pub fn to_copy_button(&self) -> CopyButtonProps {
        CopyButtonProps {
            data: self.steam_id.clone(),
            is_disabled: false,
            label: Some("Copy SteamID".to_string()),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/delete-button.tsx
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeleteButtonProps;

impl DeleteButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Delete").with_variant(ButtonVariant::Danger)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/details-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetailsButtonProps {
    pub is_disabled: bool,
}

impl DetailsButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Details").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/export-html-element-as-image-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportHtmlElementAsImageButtonProps {
    pub has_element: bool,
    pub file_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportElementAsImageOutcome {
    IgnoredNoElement,
    SavedAndBrowsed { file_path: String },
    Canceled,
    ErrorToast(ToastPayload),
}

impl ExportHtmlElementAsImageButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Export as PNG").with_variant(ButtonVariant::Primary)
    }

    pub fn dialog_title() -> &'static str {
        "Export as PNG"
    }

    pub fn resolve_outcome(
        &self,
        export_result: Result<Option<String>, &str>,
    ) -> ExportElementAsImageOutcome {
        if !self.has_element {
            return ExportElementAsImageOutcome::IgnoredNoElement;
        }
        match export_result {
            Ok(Some(file_path)) => ExportElementAsImageOutcome::SavedAndBrowsed { file_path },
            Ok(None) => ExportElementAsImageOutcome::Canceled,
            Err(_) => ExportElementAsImageOutcome::ErrorToast(ToastPayload {
                id: None,
                content: "An error occurred".to_string(),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            }),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/spinnable-button.tsx
pub const SPINNABLE_BUTTON_SPINNER_SIZE: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpinnableButtonProps {
    pub label: String,
    pub is_loading: bool,
    pub is_disabled: Option<bool>,
    pub variant: Option<ButtonVariant>,
    pub button_type: ButtonType,
    pub form: Option<String>,
}

impl SpinnableButtonProps {
    pub fn effective_disabled(&self) -> bool {
        self.is_disabled.unwrap_or(self.is_loading)
    }

    pub fn effective_variant(&self) -> ButtonVariant {
        self.variant.unwrap_or(ButtonVariant::Primary)
    }

    pub fn label_opacity_class(&self) -> &'static str {
        if self.is_loading {
            "opacity-0"
        } else {
            "opacity-100"
        }
    }

    pub fn to_button(&self) -> ButtonProps {
        ButtonProps {
            label: self.label.clone(),
            is_disabled: self.effective_disabled(),
            variant: self.effective_variant(),
            button_type: self.button_type,
            form: self.form.clone(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/install-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallButtonProps {
    pub is_disabled: bool,
    pub is_installing: bool,
}

impl InstallButtonProps {
    pub fn to_spinnable_button(&self) -> SpinnableButtonProps {
        SpinnableButtonProps {
            label: "Install".to_string(),
            is_loading: self.is_installing,
            is_disabled: Some(self.is_disabled),
            variant: None,
            button_type: ButtonType::Button,
            form: None,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/open-link-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenLinkButtonProps {
    pub url: String,
    pub label: String,
}

impl OpenLinkButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new(&self.label)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/refresh-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RefreshButtonProps {
    pub is_disabled: bool,
}

impl RefreshButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Refresh").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/remove-button.tsx
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveButtonProps;

impl RemoveButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Remove").with_variant(ButtonVariant::Danger)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reset-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResetButtonProps {
    pub is_disabled: bool,
}

impl ResetButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Reset").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/retry-button.tsx
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryButtonProps;

impl RetryButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Retry")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-button.tsx
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealButtonProps;

impl RevealButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Reveal")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-file-in-explorer-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealFileInExplorerButtonProps {
    pub path: String,
    pub is_disabled: bool,
    pub has_not_found_handler: bool,
    pub variant: ButtonVariant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealFileOutcome {
    BrowseToFile { path: String },
    InvokeNotFoundHandler,
    ShowErrorToast(ToastPayload),
}

impl RevealFileInExplorerButtonProps {
    pub fn to_button(&self, platform: Platform) -> ButtonProps {
        ButtonProps::new(platform.reveal_in_explorer_label())
            .with_variant(self.variant)
            .with_disabled(self.is_disabled)
    }

    pub fn resolve_click(&self, file_exists: bool) -> RevealFileOutcome {
        if file_exists {
            RevealFileOutcome::BrowseToFile {
                path: self.path.clone(),
            }
        } else if self.has_not_found_handler {
            RevealFileOutcome::InvokeNotFoundHandler
        } else {
            RevealFileOutcome::ShowErrorToast(ToastPayload {
                id: None,
                content: "File not found".to_string(),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            })
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-demo-in-explorer-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealDemoInExplorerButtonProps {
    pub demo_path: String,
    pub is_disabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealDemoOutcome {
    BrowseToFile { demo_path: String },
    ShowDemoNotFoundDialog { demo_path: String },
}

impl RevealDemoInExplorerButtonProps {
    pub fn resolve_click(&self, file_exists: bool) -> RevealDemoOutcome {
        if file_exists {
            RevealDemoOutcome::BrowseToFile {
                demo_path: self.demo_path.clone(),
            }
        } else {
            RevealDemoOutcome::ShowDemoNotFoundDialog {
                demo_path: self.demo_path.clone(),
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-folder-in-explorer-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealFolderInExplorerButtonProps {
    pub path: String,
    pub is_disabled: bool,
    pub variant: ButtonVariant,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RevealFolderOutcome {
    BrowseToFolder { path: String },
    ShowErrorToast(ToastPayload),
}

impl RevealFolderInExplorerButtonProps {
    pub fn to_button(&self, platform: Platform) -> ButtonProps {
        ButtonProps::new(platform.reveal_in_explorer_label())
            .with_variant(self.variant)
            .with_disabled(self.is_disabled)
    }

    pub fn resolve_click(&self, folder_exists: bool) -> RevealFolderOutcome {
        if folder_exists {
            RevealFolderOutcome::BrowseToFolder {
                path: self.path.clone(),
            }
        } else {
            RevealFolderOutcome::ShowErrorToast(ToastPayload {
                id: Some("folder-not-found".to_string()),
                content: "Folder not found".to_string(),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            })
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/reveal-log-file-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealLogFileButtonProps {
    pub file_path: String,
    pub label: String,
}

impl RevealLogFileButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new(&self.label)
    }

    pub fn resolve_click(&self, file_exists: bool) -> RevealFileOutcome {
        if file_exists {
            RevealFileOutcome::BrowseToFile {
                path: self.file_path.clone(),
            }
        } else {
            RevealFileOutcome::ShowErrorToast(ToastPayload {
                id: None,
                content: "The log file does not exist".to_string(),
                kind: ToastKind::Error,
                on_click_browse_folder: None,
            })
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/save-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveButtonProps {
    pub is_disabled: bool,
}

impl SaveButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("Save")
            .with_variant(ButtonVariant::Primary)
            .with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/see-demo-button.tsx
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeeDemoButtonProps {
    pub is_disabled: bool,
}

impl SeeDemoButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("See demo").with_disabled(self.is_disabled)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/see-match-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeeMatchButtonProps {
    pub checksum: String,
}

impl SeeMatchButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("See match")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/update-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateButtonProps {
    pub is_disabled: bool,
    pub variant: ButtonVariant,
    pub button_type: ButtonType,
    pub form: Option<String>,
}

impl Default for UpdateButtonProps {
    fn default() -> Self {
        Self {
            is_disabled: false,
            variant: ButtonVariant::Primary,
            button_type: ButtonType::Button,
            form: None,
        }
    }
}

impl UpdateButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps {
            label: "Update".to_string(),
            is_disabled: self.is_disabled,
            variant: self.variant,
            button_type: self.button_type,
            form: self.form.clone(),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/watch-button.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchButtonProps {
    pub demo_path: Option<String>,
    pub game: Game,
    pub is_disabled: bool,
    pub tick: Option<i64>,
    pub focus_steam_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WatchButtonAction {
    IgnoredNoDemoPath,
    ShowCounterStrikeRunningDialog {
        demo_path: String,
        start_tick: Option<i64>,
        focus_steam_id: Option<String>,
    },
    StartWatchDemo {
        demo_path: String,
        start_tick: Option<i64>,
        focus_steam_id: Option<String>,
    },
}

/// State machine tracking CS running check for `WatchButton`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchButtonState {
    pub is_checking_cs_status: bool,
}

impl WatchButtonState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_visible(&self, props: &WatchButtonProps, is_mac: bool) -> bool {
        props.game.is_counter_strike_startable(is_mac)
    }

    pub fn is_effectively_disabled(&self, props: &WatchButtonProps) -> bool {
        props.is_disabled || props.demo_path.is_none() || self.is_checking_cs_status
    }

    pub fn begin_check(&mut self) {
        self.is_checking_cs_status = true;
    }

    pub fn complete_check(&mut self, props: &WatchButtonProps, should_kill_cs: bool) -> WatchButtonAction {
        self.is_checking_cs_status = false;
        let Some(demo_path) = props.demo_path.clone() else {
            return WatchButtonAction::IgnoredNoDemoPath;
        };
        if should_kill_cs {
            WatchButtonAction::ShowCounterStrikeRunningDialog {
                demo_path,
                start_tick: props.tick,
                focus_steam_id: props.focus_steam_id.clone(),
            }
        } else {
            WatchButtonAction::StartWatchDemo {
                demo_path,
                start_tick: props.tick,
                focus_steam_id: props.focus_steam_id.clone(),
            }
        }
    }

    pub fn to_button(&self, props: &WatchButtonProps, is_mac: bool) -> Option<ButtonProps> {
        if !self.is_visible(props, is_mac) {
            return None;
        }
        Some(ButtonProps::new("Watch").with_disabled(self.is_effectively_disabled(props)))
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/buttons/xlsx-export-button.tsx
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XlsxExportButtonProps;

impl XlsxExportButtonProps {
    pub fn to_button(&self) -> ButtonProps {
        ButtonProps::new("XLSX export")
    }
}
