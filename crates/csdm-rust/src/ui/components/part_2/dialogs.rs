//! Pure-Rust models and state machines for `ui/components/dialogs/*`.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::types::{
    is_blank_string, ButtonVariant, ComponentError, ErrorCode, FileFilter, Perspective,
    SheetName, Status, ToastType, WatchType, XlsxOutput, XlsxOutputKind, XlsxOutputType,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/dialog-provider.tsx

/// Props for `DialogProvider`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogProviderProps {
    pub inert_element_id: String,
}

/// Overlay animation configuration used by `DialogProvider`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DialogFadeTransition {
    pub initial_opacity: f32,
    pub animate_opacity: f32,
    pub duration_seconds: f32,
}

impl Default for DialogFadeTransition {
    fn default() -> Self {
        Self {
            initial_opacity: 0.0,
            animate_opacity: 1.0,
            duration_seconds: 0.3,
        }
    }
}

/// Active dialog handle stored inside `DialogProviderState`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveDialog {
    pub id: String,
    pub kind: String,
}

/// State machine mirroring `DialogProvider` (portal visibility, inert ownership, focus restore).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogProviderState {
    pub inert_element_id: String,
    pub inert_owner_id: String,
    pub active_dialog: Option<ActiveDialog>,
    pub inert_owners: BTreeSet<String>,
    pub last_active_element_id: Option<String>,
    pub focus_restored_count: u64,
    pub is_implemented: bool,
}

impl DialogProviderState {
    pub fn new(inert_element_id: impl Into<String>, inert_owner_id: impl Into<String>) -> Self {
        Self {
            inert_element_id: inert_element_id.into(),
            inert_owner_id: inert_owner_id.into(),
            active_dialog: None,
            inert_owners: BTreeSet::new(),
            last_active_element_id: None,
            focus_restored_count: 0,
            is_implemented: true,
        }
    }

    /// Unimplemented default context mirroring React `createContext` fallback.
    pub fn unimplemented() -> Self {
        Self {
            inert_element_id: String::new(),
            inert_owner_id: String::new(),
            active_dialog: None,
            inert_owners: BTreeSet::new(),
            last_active_element_id: None,
            focus_restored_count: 0,
            is_implemented: false,
        }
    }

    pub fn is_open(&self) -> bool {
        self.active_dialog.is_some()
    }

    pub fn is_background_inert(&self) -> bool {
        !self.inert_owners.is_empty()
    }

    pub fn show_dialog(
        &mut self,
        dialog: ActiveDialog,
        focused_element_id: Option<String>,
    ) -> Result<(), ComponentError> {
        if !self.is_implemented {
            return Err(ComponentError::ShowDialogNotImplemented);
        }
        self.active_dialog = Some(dialog);
        self.last_active_element_id = focused_element_id;
        self.inert_owners.insert(self.inert_owner_id.clone());
        Ok(())
    }

    pub fn hide_dialog(&mut self) -> Result<Option<String>, ComponentError> {
        if !self.is_implemented {
            return Err(ComponentError::HideDialogNotImplemented);
        }
        self.active_dialog = None;
        self.inert_owners.remove(&self.inert_owner_id);
        self.focus_restored_count += 1;
        Ok(self.last_active_element_id.clone())
    }
}

/// Dialog context interface exposed by `DialogProvider`.
pub type DialogContextState = DialogProviderState;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/use-dialog.ts

/// Accesses the current `DialogContextState`, returning an error if no provider is mounted.
pub fn use_dialog(context: Option<&DialogContextState>) -> Result<&DialogContextState, ComponentError> {
    match context {
        Some(ctx) if ctx.is_implemented => Ok(ctx),
        _ => Err(ComponentError::ShowDialogNotImplemented),
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-matches-to-json-dialog.tsx

/// Props for `ExportMatchesToJsonDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesToJsonDialogProps {
    pub checksums: Vec<String>,
}

/// Wire payload emitted by `ExportMatchesToJsonDialog` on submit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesToJsonPayload {
    pub checksums: Vec<String>,
    pub output_folder_path: String,
    pub minify: bool,
}

/// Toast notification emitted when JSON export finishes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportDoneToast {
    pub toast_type: ToastType,
    pub title: String,
    pub description: String,
    pub reveal_folder_path: String,
}

/// State machine for `ExportMatchesToJsonDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesToJsonState {
    pub checksums: Vec<String>,
    pub status: Status,
    pub output_folder_path: String,
    pub minify: bool,
    pub should_hide_dialog: bool,
    pub toast: Option<ExportDoneToast>,
}

impl ExportMatchesToJsonState {
    pub const DIALOG_TITLE: &'static str = "JSON export";
    pub const SELECT_BUTTON_LABEL: &'static str = "Select";
    pub const SELECT_FOLDER_BUTTON_LABEL: &'static str = "Select folder";

    pub fn new(checksums: Vec<String>) -> Self {
        Self {
            checksums,
            status: Status::Idle,
            output_folder_path: String::new(),
            minify: false,
            should_hide_dialog: false,
            toast: None,
        }
    }

    pub fn is_loading(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn is_output_path_selected(&self) -> bool {
        !self.output_folder_path.is_empty()
    }

    /// Mirrors upstream `isExportPossible = isLoading || !isOutputPathSelected` (used as `isDisabled`).
    pub fn is_export_disabled(&self) -> bool {
        self.is_loading() || !self.is_output_path_selected()
    }

    pub fn apply_folder_selection(&mut self, canceled: bool, file_paths: &[String]) {
        if canceled || file_paths.is_empty() {
            return;
        }
        self.output_folder_path = file_paths[0].clone();
    }

    pub fn begin_submit(&mut self) -> Option<ExportMatchesToJsonPayload> {
        if self.is_export_disabled() {
            return None;
        }
        self.status = Status::Loading;
        Some(ExportMatchesToJsonPayload {
            checksums: self.checksums.clone(),
            output_folder_path: self.output_folder_path.clone(),
            minify: self.minify,
        })
    }

    pub fn complete_success(&mut self) {
        self.status = Status::Success;
        self.should_hide_dialog = true;
        self.toast = Some(ExportDoneToast {
            toast_type: ToastType::Success,
            title: "Export done".to_owned(),
            description: "Click here to reveal the output folder".to_owned(),
            reveal_folder_path: self.output_folder_path.clone(),
        });
    }

    pub fn complete_error(&mut self) {
        self.status = Status::Error;
        self.should_hide_dialog = false;
        self.toast = None;
    }

    pub fn error_message(&self) -> Option<&'static str> {
        if self.status == Status::Error {
            Some("An error occurred.")
        } else {
            None
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-xlsx-options-dialog.tsx

/// Native open/save dialog specification produced by `ExportXlsxOptionsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum XlsxDialogRequest {
    SaveFile {
        button_label: String,
        default_path: String,
        filters: Vec<FileFilter>,
    },
    OpenFolder {
        button_label: String,
        properties: Vec<String>,
    },
}

/// Output selected by the user in `ExportXlsxOptionsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XlsxOptionsSelection {
    pub output_kind: XlsxOutputKind,
    pub output_path: String,
    pub selected_fields: BTreeSet<String>,
}

/// State machine for `ExportXlsxOptionsDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportXlsxOptionsState {
    pub ids: Vec<String>,
    pub output_type: XlsxOutputType,
    pub selected_fields: BTreeSet<String>,
    pub at_least_one_sheet_selected: bool,
}

impl ExportXlsxOptionsState {
    pub const DIALOG_TITLE: &'static str = "Excel export";

    pub fn new(ids: Vec<String>, initial_fields: BTreeSet<String>) -> Self {
        let at_least_one = is_at_least_one_sheet_selected(&initial_fields);
        Self {
            ids,
            output_type: XlsxOutputType::SingleFile,
            selected_fields: initial_fields,
            at_least_one_sheet_selected: at_least_one,
        }
    }

    pub fn is_single_selection(&self) -> bool {
        self.ids.len() == 1
    }

    pub fn is_export_button_disabled(&self) -> bool {
        !self.at_least_one_sheet_selected
    }

    pub fn is_export_into_single_file_per_match(&self) -> bool {
        self.is_single_selection() || self.output_type == XlsxOutputType::MultipleFiles
    }

    pub fn set_output_type(&mut self, output_type: XlsxOutputType) {
        self.output_type = output_type;
    }

    pub fn update_form_fields(&mut self, selected_fields: BTreeSet<String>) {
        self.at_least_one_sheet_selected = is_at_least_one_sheet_selected(&selected_fields);
        self.selected_fields = selected_fields;
    }

    /// Computes which OS dialog (`SaveFile` vs `OpenFolder`) must be opened on submit.
    pub fn build_dialog_request(&self, now: DateTime<Utc>) -> Option<XlsxDialogRequest> {
        if self.is_export_button_disabled() {
            return None;
        }
        if self.output_type == XlsxOutputType::SingleFile && !self.is_single_selection() {
            let name = super::types::get_formatted_date_for_filename(now, "xlsx");
            Some(XlsxDialogRequest::SaveFile {
                button_label: "Export".to_owned(),
                default_path: name.clone(),
                filters: vec![FileFilter {
                    name,
                    extensions: vec!["xlsx".to_owned()],
                }],
            })
        } else {
            Some(XlsxDialogRequest::OpenFolder {
                button_label: "Export".to_owned(),
                properties: vec!["openDirectory".to_owned()],
            })
        }
    }

    pub fn finalize_selection(
        &self,
        canceled: bool,
        file_paths: &[String],
    ) -> Option<XlsxOptionsSelection> {
        if self.is_export_button_disabled() || canceled || file_paths.is_empty() {
            return None;
        }
        let output_kind = if self.output_type == XlsxOutputType::SingleFile && !self.is_single_selection() {
            XlsxOutputKind::File
        } else {
            XlsxOutputKind::Folder
        };
        Some(XlsxOptionsSelection {
            output_kind,
            output_path: file_paths[0].clone(),
            selected_fields: self.selected_fields.clone(),
        })
    }
}

/// Returns `true` if any form field name begins with `"sheets."`.
pub fn is_at_least_one_sheet_selected(fields: &BTreeSet<String>) -> bool {
    fields.iter().any(|field| field.starts_with("sheets."))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/export-matches-xlsx-dialog.tsx

/// Minimal match record consumed by `ExportMatchesAsXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchSummary {
    pub checksum: String,
    pub name: String,
}

/// Checkbox descriptor returned by `ExportMatchesAsXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetCheckboxOption {
    pub sheet: SheetName,
    pub name: String,
    pub label: String,
    pub default_checked: bool,
}

/// Discriminated payload sent for `ExportMatchesToXlsx`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExportMatchesToXlsxPayload {
    CombinedFile {
        sheets: BTreeMap<SheetName, bool>,
        output_file_path: String,
        checksums: Vec<String>,
    },
    SingleFilePerMatch {
        sheets: BTreeMap<SheetName, bool>,
        output_folder_path: String,
        matches: Vec<ExportMatchSummary>,
    },
}

/// State machine for `ExportMatchesAsXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportMatchesAsXlsxState {
    pub matches: Vec<ExportMatchSummary>,
    pub export_payload: Option<ExportMatchesToXlsxPayload>,
}

/// Mirrors `csdm/ui/xlsx/xlsx-sheet-translations` label lookup (preserving exact upstream wording).
/// Note: upstream `xlsx-sheet-translations.ts` swaps labels for `Kills` ("Rounds") and `Rounds` ("Kills").
pub fn sheet_translation_message(sheet_name: &str) -> Option<&'static str> {
    match sheet_name {
        "general" => Some("General"),
        "maps" => Some("Maps"),
        "clutch" => Some("Clutch"),
        "economy" => Some("Economy"),
        "players" => Some("Players"),
        "kills" => Some("Rounds"),
        "rounds" => Some("Kills"),
        "weapons" => Some("Weapons"),
        "clutches" => Some("Clutches"),
        "utility" => Some("Utility"),
        "players-flashbang-matrix" => Some("Players Flashbang matrix"),
        _ => None,
    }
}

impl ExportMatchesAsXlsxState {
    pub fn new(matches: Vec<ExportMatchSummary>) -> Self {
        Self {
            matches,
            export_payload: None,
        }
    }

    pub fn checksums(&self) -> Vec<String> {
        self.matches.iter().map(|m| m.checksum.clone()).collect()
    }

    pub fn is_exporting(&self) -> bool {
        self.export_payload.is_some()
    }

    pub fn sheet_checkboxes(is_export_into_single_file: bool) -> Vec<SheetCheckboxOption> {
        let mut options = vec![
            SheetName::General,
            SheetName::Rounds,
            SheetName::Players,
            SheetName::Kills,
            SheetName::Weapons,
            SheetName::Clutches,
        ]
        .into_iter()
        .map(|sheet| SheetCheckboxOption {
            sheet,
            name: sheet.form_field_name().to_owned(),
            label: sheet_translation_message(sheet.as_str()).unwrap_or(sheet.as_str()).to_owned(),
            default_checked: true,
        })
        .collect::<Vec<_>>();

        if is_export_into_single_file {
            options.push(SheetCheckboxOption {
                sheet: SheetName::PlayersFlashbangMatrix,
                name: SheetName::PlayersFlashbangMatrix.form_field_name().to_owned(),
                label: sheet_translation_message(SheetName::PlayersFlashbangMatrix.as_str())
                    .unwrap_or("Players Flashbang matrix")
                    .to_owned(),
                default_checked: true,
            });
        }

        options
    }

    pub fn build_payload(&self, selection: &XlsxOptionsSelection) -> ExportMatchesToXlsxPayload {
        let mut sheets = BTreeMap::new();
        for sheet in [
            SheetName::General,
            SheetName::Players,
            SheetName::Kills,
            SheetName::Rounds,
            SheetName::Weapons,
            SheetName::Clutches,
            SheetName::PlayersFlashbangMatrix,
        ] {
            sheets.insert(
                sheet,
                selection.selected_fields.contains(sheet.form_field_name()),
            );
        }

        match selection.output_kind {
            XlsxOutputKind::File => ExportMatchesToXlsxPayload::CombinedFile {
                sheets,
                output_file_path: selection.output_path.clone(),
                checksums: self.checksums(),
            },
            XlsxOutputKind::Folder => ExportMatchesToXlsxPayload::SingleFilePerMatch {
                sheets,
                output_folder_path: selection.output_path.clone(),
                matches: self.matches.clone(),
            },
        }
    }

    pub fn commit_selection(&mut self, selection: &XlsxOptionsSelection) {
        self.export_payload = Some(self.build_payload(selection));
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/exporting-to-xlsx-dialog.tsx

/// Progress event payload pushed from the server during XLSX export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportToXlsxProgressPayload {
    pub count: u32,
    pub total_count: u32,
}

/// Success event payload pushed from the server when XLSX export completes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportToXlsxSuccessPayload {
    pub output_path: String,
    pub output_type: XlsxOutputKind,
}

/// Reveal button descriptor rendered in `ExportingToXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevealOutputButton {
    pub output: XlsxOutput,
    pub is_disabled: bool,
    pub variant: ButtonVariant,
}

/// State machine for `ExportingToXlsxDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportingToXlsxState {
    pub status: Status,
    pub message: String,
    pub output: Option<XlsxOutput>,
}

impl Default for ExportingToXlsxState {
    fn default() -> Self {
        Self::new()
    }
}

impl ExportingToXlsxState {
    pub const DIALOG_TITLE: &'static str = "Excel export";

    pub fn new() -> Self {
        Self {
            status: Status::Loading,
            message: "Export in progress…".to_owned(),
            output: None,
        }
    }

    pub fn is_exporting(&self) -> bool {
        self.status == Status::Loading
    }

    pub fn close_on_background_clicked(&self) -> bool {
        !self.is_exporting()
    }

    pub fn close_on_esc_pressed(&self) -> bool {
        !self.is_exporting()
    }

    pub fn on_progress(&mut self, payload: &ExportToXlsxProgressPayload) {
        self.message = format!(
            "Exporting player {} of {}…",
            payload.count, payload.total_count
        );
    }

    pub fn on_sheet_progress(&mut self, sheet_name: &str) {
        if let Some(translated) = sheet_translation_message(sheet_name) {
            self.message = format!("Generating sheet {translated}…");
        }
    }

    pub fn on_success(&mut self, payload: &ExportToXlsxSuccessPayload) {
        self.status = Status::Success;
        self.message = "Export done.".to_owned();
        self.output = Some(XlsxOutput {
            output_type: payload.output_type,
            path: payload.output_path.clone(),
        });
    }

    pub fn on_error(&mut self) {
        self.status = Status::Error;
    }

    pub fn error_message(&self) -> Option<&'static str> {
        if self.status == Status::Error {
            Some("An error occurred.")
        } else {
            None
        }
    }

    pub fn reveal_button(&self) -> Option<RevealOutputButton> {
        self.output.as_ref().map(|output| RevealOutputButton {
            output: output.clone(),
            is_disabled: self.status != Status::Success,
            variant: ButtonVariant::Primary,
        })
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/rename-dialog.tsx

/// Props for `RenameDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameDialogProps {
    pub checksum: String,
    pub current_name: String,
}

/// Payload emitted by `RenameDialog` when renaming a demo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameDemoPayload {
    pub checksum: String,
    pub name: String,
}

/// Outcome of calling `RenameDialogState::begin_submit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenameSubmitAction {
    CloseUnchanged,
    SendRename(RenameDemoPayload),
}

/// State machine for `RenameDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameDialogState {
    pub checksum: String,
    pub current_name: String,
    pub name: String,
    pub status: Status,
    pub error_message: String,
    pub should_hide_dialog: bool,
}

impl RenameDialogState {
    pub const UNKNOWN_ERROR: &'static str = "An error occurred.";
    pub const INVALID_NAME_ERROR: &'static str = "Invalid name.";
    pub const DESCRIPTION: &'static str = "Only the name visible from the application will change, it will not change the filename on your operating system.";

    pub fn new(checksum: impl Into<String>, current_name: impl Into<String>) -> Self {
        let current = current_name.into();
        Self {
            checksum: checksum.into(),
            current_name: current.clone(),
            name: current,
            status: Status::Idle,
            error_message: Self::UNKNOWN_ERROR.to_owned(),
            should_hide_dialog: false,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.status == Status::Loading
    }

    /// Mirrors upstream `isConfirmButtonDisabled={isBlankString(name)}`.
    pub fn is_confirm_disabled(&self) -> bool {
        is_blank_string(&self.name)
    }

    pub fn on_change(&mut self, value: impl Into<String>) {
        self.name = value.into();
    }

    pub fn begin_submit(&mut self) -> RenameSubmitAction {
        if self.name == self.current_name {
            self.should_hide_dialog = true;
            return RenameSubmitAction::CloseUnchanged;
        }
        self.status = Status::Loading;
        RenameSubmitAction::SendRename(RenameDemoPayload {
            checksum: self.checksum.clone(),
            name: self.name.clone(),
        })
    }

    pub fn complete_success(&mut self) -> RenameDemoPayload {
        self.status = Status::Success;
        self.should_hide_dialog = true;
        RenameDemoPayload {
            checksum: self.checksum.clone(),
            name: self.name.clone(),
        }
    }

    pub fn complete_error(&mut self, error_code: Option<ErrorCode>) {
        self.error_message = match error_code {
            Some(ErrorCode::InvalidDemoName) => Self::INVALID_NAME_ERROR.to_owned(),
            _ => Self::UNKNOWN_ERROR.to_owned(),
        };
        self.status = Status::Error;
        self.should_hide_dialog = false;
    }

    pub fn visible_error(&self) -> Option<&str> {
        if self.status == Status::Error {
            Some(&self.error_message)
        } else {
            None
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/select-pov-dialog.tsx

/// Props descriptor for `SelectPovDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectPovDialogModel {
    pub title: String,
    pub prompt: String,
    pub player_button_label: String,
    pub enemy_button_label: String,
}

impl Default for SelectPovDialogModel {
    fn default() -> Self {
        Self {
            title: "Point of view".to_owned(),
            prompt: "Do you want to watch it from the player's POV or the enemy's POV?".to_owned(),
            player_button_label: "Player".to_owned(),
            enemy_button_label: "Enemy".to_owned(),
        }
    }
}

/// Resulting action when a button in `SelectPovDialog` is activated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SelectPovDialogAction {
    WatchPlayerPov,
    WatchEnemyPov,
    Cancel,
}

impl SelectPovDialogAction {
    /// Returns the chosen perspective, or `None` when canceled.
    pub const fn perspective(self) -> Option<Perspective> {
        match self {
            Self::WatchPlayerPov => Some(Perspective::Player),
            Self::WatchEnemyPov => Some(Perspective::Enemy),
            Self::Cancel => None,
        }
    }

    /// Upstream always hides the dialog before invoking the selected callback.
    pub const fn hides_dialog_first(self) -> bool {
        true
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/dialogs/select-actions-pov-dialog.tsx

/// Props for `SelectActionsPovDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectActionsPovDialogProps {
    pub watch_type: WatchType,
    pub player_steam_id: String,
    pub demo_path: String,
}

/// Command emitted to Counter-Strike playback controller by `SelectActionsPovDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionsPovCommand {
    WatchHighlights {
        demo_path: String,
        steam_id: String,
        perspective: Perspective,
    },
    WatchLowlights {
        demo_path: String,
        steam_id: String,
        perspective: Perspective,
    },
}

impl SelectActionsPovDialogProps {
    pub fn build_command(&self, perspective: Perspective) -> ActionsPovCommand {
        match self.watch_type {
            WatchType::Highlights => ActionsPovCommand::WatchHighlights {
                demo_path: self.demo_path.clone(),
                steam_id: self.player_steam_id.clone(),
                perspective,
            },
            WatchType::Lowlights => ActionsPovCommand::WatchLowlights {
                demo_path: self.demo_path.clone(),
                steam_id: self.player_steam_id.clone(),
                perspective,
            },
        }
    }

    pub fn on_player_pov_click(&self) -> ActionsPovCommand {
        self.build_command(Perspective::Player)
    }

    pub fn on_enemy_pov_click(&self) -> ActionsPovCommand {
        self.build_command(Perspective::Enemy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_provider_tracks_inert_and_focus_restore() {
        let unimpl = DialogProviderState::unimplemented();
        assert_eq!(use_dialog(Some(&unimpl)), Err(ComponentError::ShowDialogNotImplemented));

        let mut provider = DialogProviderState::new("app-root", "owner-1");
        provider
            .show_dialog(
                ActiveDialog {
                    id: "d1".to_owned(),
                    kind: "rename".to_owned(),
                },
                Some("btn-rename".to_owned()),
            )
            .unwrap();
        assert!(provider.is_open());
        assert!(provider.is_background_inert());
        assert_eq!(use_dialog(Some(&provider)).unwrap().active_dialog.as_ref().unwrap().id, "d1");

        let restored = provider.hide_dialog().unwrap();
        assert_eq!(restored.as_deref(), Some("btn-rename"));
        assert!(!provider.is_open());
        assert!(!provider.is_background_inert());
        assert_eq!(provider.focus_restored_count, 1);
    }

    #[test]
    fn export_json_dialog_state_machine() {
        let mut state = ExportMatchesToJsonState::new(vec!["abc".to_owned()]);
        assert!(state.is_export_disabled());
        assert!(state.begin_submit().is_none());

        state.apply_folder_selection(true, &["/ignored".to_owned()]);
        assert!(state.is_export_disabled());

        state.apply_folder_selection(false, &["C:/exports".to_owned()]);
        state.minify = true;
        assert!(!state.is_export_disabled());

        let payload = state.begin_submit().unwrap();
        assert_eq!(payload.output_folder_path, "C:/exports");
        assert!(payload.minify);
        assert!(state.is_loading());
        assert!(state.is_export_disabled());

        state.complete_error();
        assert_eq!(state.error_message(), Some("An error occurred."));
        assert!(!state.should_hide_dialog);

        state.complete_success();
        assert!(state.should_hide_dialog);
        assert_eq!(state.toast.as_ref().unwrap().reveal_folder_path, "C:/exports");
    }

    #[test]
    fn export_xlsx_options_and_progress_flow() {
        let mut fields = BTreeSet::new();
        fields.insert("sheets.general".to_owned());
        let mut opts = ExportXlsxOptionsState::new(vec!["1".to_owned(), "2".to_owned()], fields);
        assert!(!opts.is_single_selection());
        assert!(!opts.is_export_button_disabled());

        let ts = DateTime::parse_from_rfc3339("2026-05-01T12:30:45Z")
            .unwrap()
            .with_timezone(&Utc);
        match opts.build_dialog_request(ts).unwrap() {
            XlsxDialogRequest::SaveFile { default_path, .. } => {
                assert_eq!(default_path, "2026_05_01_12_30_45.xlsx");
            }
            _ => panic!("expected SaveFile dialog"),
        }

        opts.set_output_type(XlsxOutputType::MultipleFiles);
        assert!(opts.is_export_into_single_file_per_match());
        assert_eq!(ExportMatchesAsXlsxState::sheet_checkboxes(false).len(), 6);
        assert_eq!(ExportMatchesAsXlsxState::sheet_checkboxes(true).len(), 7);

        opts.update_form_fields(BTreeSet::new());
        assert!(opts.is_export_button_disabled());
        assert!(opts.build_dialog_request(ts).is_none());

        let mut progress = ExportingToXlsxState::new();
        assert!(!progress.close_on_esc_pressed());
        assert!(!progress.close_on_background_clicked());
        progress.on_progress(&ExportToXlsxProgressPayload {
            count: 3,
            total_count: 10,
        });
        assert_eq!(progress.message, "Exporting player 3 of 10…");
        progress.on_sheet_progress("players");
        assert_eq!(progress.message, "Generating sheet Players…");
        progress.on_success(&ExportToXlsxSuccessPayload {
            output_path: "/out.xlsx".to_owned(),
            output_type: XlsxOutputKind::File,
        });
        assert!(progress.close_on_esc_pressed());
        assert!(!progress.reveal_button().unwrap().is_disabled);
    }

    #[test]
    fn rename_and_pov_dialogs() {
        let mut rename = RenameDialogState::new("chk", "Match A");
        assert_eq!(rename.begin_submit(), RenameSubmitAction::CloseUnchanged);
        assert!(rename.should_hide_dialog);

        rename.should_hide_dialog = false;
        rename.on_change("   ");
        assert!(rename.is_confirm_disabled());

        rename.on_change("Match B");
        assert!(!rename.is_confirm_disabled());
        assert!(matches!(rename.begin_submit(), RenameSubmitAction::SendRename(_)));
        rename.complete_error(Some(ErrorCode::InvalidDemoName));
        assert_eq!(rename.visible_error(), Some("Invalid name."));

        let actions = SelectActionsPovDialogProps {
            watch_type: WatchType::Highlights,
            player_steam_id: "76561198".to_owned(),
            demo_path: "/demo.dem".to_owned(),
        };
        assert_eq!(
            actions.on_enemy_pov_click(),
            ActionsPovCommand::WatchHighlights {
                demo_path: "/demo.dem".to_owned(),
                steam_id: "76561198".to_owned(),
                perspective: Perspective::Enemy,
            }
        );
        assert_eq!(SelectPovDialogAction::Cancel.perspective(), None);
        assert!(SelectPovDialogAction::WatchPlayerPov.hides_dialog_first());
    }
}
