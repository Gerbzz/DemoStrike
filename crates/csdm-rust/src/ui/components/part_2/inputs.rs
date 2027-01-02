//! Pure-Rust models, validators, and state machines for `ui/components/inputs/*`
//! (including `inputs/radio/*` and `inputs/select/*`).

use serde::{Deserialize, Serialize};

use super::types::{
    is_ctrl_or_cmd_event, toggle_item, unique_vec, ComponentError, Direction, FileFilter, Game,
    KeyboardEventInfo, OpeningDuelResult, Perspective, Platform, RadarLevel, RoundRef,
    TeamNumber, TriStateFilter, WeaponType,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/checkbox.tsx

/// Props/state model for `Checkbox` (including indeterminate DOM visual state).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CheckboxProps {
    pub label: Option<String>,
    pub name: Option<String>,
    pub is_checked: bool,
    pub is_indeterminate: bool,
    pub is_disabled: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/color-picker.tsx

/// Props/validator for `ColorPicker` (`<input type="color">`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorPickerProps {
    pub value: String,
    pub is_disabled: bool,
}

/// Validates a `#rrggbb` hexadecimal color string.
pub fn validate_hex_color(value: &str) -> Result<(), ComponentError> {
    let bytes = value.as_bytes();
    if bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        Ok(())
    } else {
        Err(ComponentError::InvalidColor(value.to_owned()))
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/input-label.tsx

/// Props for `InputLabel` with optional help tooltip text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputLabelProps {
    pub html_for: Option<String>,
    pub text: String,
    pub help_tooltip: Option<String>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-input.tsx

/// Imperative handle interface mirroring `TextInputHandlers`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextInputState {
    pub value: String,
    pub placeholder: Option<String>,
    pub label: Option<String>,
    pub name: Option<String>,
    pub input_type: Option<String>,
    pub is_disabled: bool,
    pub is_read_only: bool,
    pub auto_focus: bool,
    pub is_focused: bool,
}

impl TextInputState {
    pub fn focus(&mut self) {
        if !self.is_disabled {
            self.is_focused = true;
        }
    }

    pub fn blur(&mut self) {
        self.is_focused = false;
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns `true` when `onEnterKeyDown` should fire.
    pub fn handle_key_down(&self, key: &str) -> bool {
        key == "Enter"
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-input-filter.tsx

/// Action produced by the global keyboard shortcut listener in `TextInputFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextInputFilterKeyAction {
    Focus,
    Blur,
    None,
}

/// Model and shortcut helper for `TextInputFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextInputFilterModel {
    pub value: String,
    pub is_disabled: bool,
    pub platform: Platform,
}

impl TextInputFilterModel {
    pub const fn placeholder(&self) -> &'static str {
        match self.platform {
            Platform::Darwin => "Filter… (⌘+F)",
            Platform::Other => "Filter… (CTRL+F)",
        }
    }

    pub fn handle_window_key_down(&self, event: &KeyboardEventInfo) -> TextInputFilterKeyAction {
        let is_mac = self.platform == Platform::Darwin;
        if event.key == "Escape" {
            TextInputFilterKeyAction::Blur
        } else if event.key == "f" && is_ctrl_or_cmd_event(event, is_mac) {
            TextInputFilterKeyAction::Focus
        } else {
            TextInputFilterKeyAction::None
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/text-area.tsx

/// Props/state model for `TextArea`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextAreaProps {
    pub value: String,
    pub placeholder: Option<String>,
    pub resizable: bool,
    pub is_disabled: bool,
}

impl Default for TextAreaProps {
    fn default() -> Self {
        Self {
            value: String::new(),
            placeholder: None,
            resizable: true,
            is_disabled: false,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/switch.tsx

/// Props/state model for `Switch`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SwitchProps {
    pub id: Option<String>,
    pub is_checked: bool,
}

impl SwitchProps {
    pub fn toggle(&mut self) -> bool {
        self.is_checked = !self.is_checked;
        self.is_checked
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/milkdown-placeholder-plugin.ts

/// Plugin key matching `new PluginKey('MILKDOWN_PLACEHOLDER')`.
pub const MILKDOWN_PLACEHOLDER_PLUGIN_KEY: &str = "MILKDOWN_PLACEHOLDER";

/// Minimal document snapshot for evaluating `milkdown-placeholder-plugin` visibility.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorDocSnapshot {
    pub editable: bool,
    pub child_count: usize,
    pub first_is_textblock: bool,
    pub first_content_size: usize,
    pub first_type_name: String,
}

/// Evaluates whether the `data-placeholder` attribute should be set on the editor DOM node.
pub fn should_show_editor_placeholder(doc: &EditorDocSnapshot) -> bool {
    doc.editable
        && doc.child_count == 1
        && doc.first_is_textblock
        && doc.first_content_size == 0
        && doc.first_type_name == "paragraph"
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/markdown-editor.tsx

/// Configuration and lifecycle snapshot for `MarkdownEditor`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownEditorConfig {
    pub default_value: String,
    pub placeholder: String,
    pub auto_focus: bool,
    pub is_resizable: bool,
    pub spellcheck: bool,
    pub mounted: bool,
    pub destroyed: bool,
}

impl MarkdownEditorConfig {
    pub fn new(default_value: impl Into<String>, placeholder: Option<&str>) -> Self {
        Self {
            default_value: default_value.into(),
            placeholder: placeholder.unwrap_or("").to_owned(),
            auto_focus: false,
            is_resizable: false,
            spellcheck: false,
            mounted: false,
            destroyed: false,
        }
    }

    pub const fn resize_class(&self) -> &'static str {
        if self.is_resizable {
            "resize-y"
        } else {
            "resize-none"
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/comment-input.tsx

/// Model for `CommentInput`, skipping `updateComment` when blurred text is unchanged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentInputModel {
    pub current_comment: String,
    pub is_resizable: bool,
    pub placeholder: &'static str,
}

impl CommentInputModel {
    pub fn new(current_comment: impl Into<String>, is_resizable: bool) -> Self {
        Self {
            current_comment: current_comment.into(),
            is_resizable,
            placeholder: "Comment (Markdown supported)",
        }
    }

    /// Returns `Some(updated)` only when `next_comment != current_comment`.
    pub fn on_blur(&mut self, next_comment: &str) -> Option<String> {
        if next_comment == self.current_comment {
            return None;
        }
        self.current_comment = next_comment.to_owned();
        Some(self.current_comment.clone())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/database-name-input.tsx

/// Props model for `DatabaseNameInput` (defaults to `is_disabled = true`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatabaseNameInputProps {
    pub database_name: String,
    pub is_disabled: bool,
    pub label: &'static str,
    pub placeholder: &'static str,
}

impl DatabaseNameInputProps {
    pub fn new(database_name: impl Into<String>) -> Self {
        Self {
            database_name: database_name.into(),
            is_disabled: true,
            label: "Name",
            placeholder: "Name",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/hostname-input.tsx

/// Props model for `HostnameInput` (defaults to `is_disabled = true`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostnameInputProps {
    pub hostname: String,
    pub is_disabled: bool,
    pub label: &'static str,
    pub placeholder: &'static str,
}

impl HostnameInputProps {
    pub fn new(hostname: impl Into<String>) -> Self {
        Self {
            hostname: hostname.into(),
            is_disabled: true,
            label: "Hostname",
            placeholder: "Hostname",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/username-input.tsx

/// Props model for `UsernameInput` (defaults to `is_disabled = true`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsernameInputProps {
    pub username: String,
    pub is_disabled: bool,
    pub label: &'static str,
    pub placeholder: &'static str,
}

impl UsernameInputProps {
    pub fn new(username: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            is_disabled: true,
            label: "Username",
            placeholder: "Username",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/password-input.tsx

/// Props model for `PasswordInput` (defaults to `is_disabled = true`, `type = "password"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PasswordInputProps {
    pub password: String,
    pub is_disabled: bool,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub input_type: &'static str,
}

impl PasswordInputProps {
    pub fn new(password: impl Into<String>) -> Self {
        Self {
            password: password.into(),
            is_disabled: true,
            label: "Password",
            placeholder: "Password",
            input_type: "password",
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/file-or-directory-input.tsx

/// Picker mode for `FileOrDirectoryInput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilePickerKind {
    File,
    Folder,
}

/// Open-dialog descriptor emitted by `FileOrDirectoryInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FilePickerDialogOptions {
    pub title: String,
    pub default_path: Option<String>,
    pub filters: Vec<FileFilter>,
    pub property: &'static str,
}

/// Props/state model for `FileOrDirectoryInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOrDirectoryInputModel {
    pub label: String,
    pub placeholder: String,
    pub path: String,
    pub dialog_title: String,
    pub default_path: Option<String>,
    pub filters: Vec<FileFilter>,
    pub kind: FilePickerKind,
    pub is_input_disabled: bool,
    pub is_select_button_disabled: bool,
    pub is_reveal_button_disabled: bool,
}

impl FileOrDirectoryInputModel {
    pub fn build_dialog_options(&self) -> FilePickerDialogOptions {
        FilePickerDialogOptions {
            title: self.dialog_title.clone(),
            default_path: self.default_path.clone(),
            filters: self.filters.clone(),
            property: match self.kind {
                FilePickerKind::File => "openFile",
                FilePickerKind::Folder => "openDirectory",
            },
        }
    }

    pub fn apply_dialog_result(&mut self, canceled: bool, file_paths: &[String]) -> Option<String> {
        if canceled || file_paths.is_empty() {
            return None;
        }
        self.path = file_paths[0].clone();
        Some(self.path.clone())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/image-drop-zone.tsx

/// Props/layout model for `ImageDropZone` (default 200x200 px, dropEffect `"copy"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImageDropZoneProps {
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub src: String,
}

impl ImageDropZoneProps {
    pub const DEFAULT_SIZE_PX: u32 = 200;
    pub const DROP_EFFECT: &'static str = "copy";

    pub fn effective_width(&self) -> u32 {
        self.width.filter(|&w| w > 0).unwrap_or(Self::DEFAULT_SIZE_PX)
    }

    pub fn effective_height(&self) -> u32 {
        self.height.filter(|&h| h > 0).unwrap_or(Self::DEFAULT_SIZE_PX)
    }

    pub fn shows_image(&self) -> bool {
        !self.src.is_empty()
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/number-input.tsx

/// Props/validator model for `InputNumber`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NumberInputConfig {
    pub allow_decimal: bool,
    pub allow_negative_number: bool,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

impl Default for NumberInputConfig {
    fn default() -> Self {
        Self {
            allow_decimal: false,
            allow_negative_number: false,
            min: None,
            max: None,
        }
    }
}

impl NumberInputConfig {
    /// Mirrors upstream `isAllowedKey` (note caller lowercases key first).
    pub fn is_allowed_key(&self, key: &str) -> bool {
        let lower = key.to_ascii_lowercase();
        if lower == "+" || lower == "e" {
            return false;
        }
        if !self.allow_negative_number && lower == "-" {
            return false;
        }
        if !self.allow_decimal && (lower == "." || lower == ",") {
            return false;
        }
        true
    }

    pub fn effective_min(&self) -> Option<f64> {
        if self.allow_negative_number {
            self.min
        } else {
            self.min.or(Some(0.0))
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/port-input.tsx

/// Maximum valid TCP/UDP port number used by `PortInput`.
pub const MAX_PORT_NUMBER: u16 = 65_535;

/// Props/validator model for `PortInput` (defaults to `is_disabled = true`, max 65535).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortInputProps {
    pub port: u16,
    pub is_disabled: bool,
    pub max: u16,
}

impl PortInputProps {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            is_disabled: true,
            max: MAX_PORT_NUMBER,
        }
    }

    pub fn validate(port: i64) -> Result<u16, ComponentError> {
        if (0..=i64::from(MAX_PORT_NUMBER)).contains(&port) {
            Ok(port as u16)
        } else {
            Err(ComponentError::OutOfRange {
                value: port.to_string(),
                min: "0".to_owned(),
                max: MAX_PORT_NUMBER.to_string(),
            })
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/seconds-input.tsx

/// Props/validator model for `SecondsInput` (`min = 0, max = 30`, placeholder `"2"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondsInputModel {
    pub value: i64,
    pub min: i64,
    pub max: i64,
    pub placeholder: &'static str,
}

impl SecondsInputModel {
    pub const MIN: i64 = 0;
    pub const MAX: i64 = 30;
    pub const PLACEHOLDER: &'static str = "2";

    pub fn new(default_value: i64) -> Self {
        Self {
            value: default_value,
            min: Self::MIN,
            max: Self::MAX,
            placeholder: Self::PLACEHOLDER,
        }
    }

    /// Updates and returns `Some(next)` only when `next` lies in `[0, 30]`.
    pub fn try_update(&mut self, next: i64) -> Option<i64> {
        if (self.min..=self.max).contains(&next) {
            self.value = next;
            Some(next)
        } else {
            None
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/range-input.tsx

/// Props model for `RangeInput`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeInputProps {
    pub label: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: Option<f64>,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/opacity-input.tsx

/// Props model for `OpacityInput` (`min = 0, max = 1, step = 0.1`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OpacityInputProps {
    pub label: &'static str,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl OpacityInputProps {
    pub fn new(value: f64) -> Self {
        Self {
            label: "Opacity",
            value,
            min: 0.0,
            max: 1.0,
            step: 0.1,
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/range-slider.tsx

/// Two-thumb slider value `[start, end]`.
pub type RangeSliderValue = [f64; 2];

/// Track mark displayed along `RangeSlider`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeSliderMark {
    pub value: f64,
    pub label: String,
}

/// Computes percentage position along a `RangeSlider` track (`((mark - min) / (max - min)) * 100`).
pub fn range_slider_mark_percent(mark_value: f64, min: f64, max: f64) -> f64 {
    let span = max - min;
    if span <= 0.0 || !span.is_finite() {
        return 0.0;
    }
    ((mark_value - min) / span) * 100.0
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/option-card.tsx

/// Props model for `OptionCard`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionCardProps {
    pub value: String,
    pub title: String,
    pub description: String,
    pub is_checked: bool,
    pub is_disabled: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio-input.tsx

/// Props model for `RadioInput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioInputProps {
    pub id: String,
    pub name: String,
    pub value: String,
    pub label: String,
    pub is_checked: bool,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio/radio-group.tsx

/// Individual option inside `RadioGroup`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioOption<T> {
    pub value: T,
    pub label: String,
}

/// Group model for `RadioGroup`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioGroupModel<T> {
    pub id: String,
    pub label: Option<String>,
    pub aria_labelled_by: Option<String>,
    pub value: T,
    pub is_disabled: bool,
}

impl<T> RadioGroupModel<T> {
    pub fn effective_aria_labelled_by(&self) -> Option<&str> {
        if self.label.is_some() {
            Some(&self.id)
        } else {
            self.aria_labelled_by.as_deref()
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/radio/radio-group-tri-state.tsx

/// Returns the three options of `RadioGroupTriState`: `All`, `Yes`, `No`.
pub fn tri_state_radio_options() -> Vec<RadioOption<TriStateFilter>> {
    vec![
        RadioOption {
            value: TriStateFilter::All,
            label: "All".to_owned(),
        },
        RadioOption {
            value: TriStateFilter::Yes,
            label: "Yes".to_owned(),
        },
        RadioOption {
            value: TriStateFilter::No,
            label: "No".to_owned(),
        },
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/search-input.tsx

/// State machine mirroring `SearchInput` (debounce 500ms, min length 2, keyboard wrap navigation).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchInputState<V> {
    pub placeholder: String,
    pub no_result_message: String,
    pub is_disabled: bool,
    pub query: String,
    pub selected_values: Vec<V>,
    pub results: Vec<V>,
    pub is_list_visible: bool,
    pub focused_index: usize,
}

impl<V: Clone + PartialEq> SearchInputState<V> {
    pub const DEBOUNCE_MS: u64 = 500;
    pub const MIN_QUERY_LEN: usize = 2;
    pub const ROW_HEIGHT_PX: usize = 35;

    pub fn new(placeholder: impl Into<String>, no_result_message: impl Into<String>) -> Self {
        Self {
            placeholder: placeholder.into(),
            no_result_message: no_result_message.into(),
            is_disabled: false,
            query: String::new(),
            selected_values: Vec::new(),
            results: Vec::new(),
            is_list_visible: false,
            focused_index: 0,
        }
    }

    pub fn on_query_debounce_elapsed(&mut self, query: impl Into<String>, search_results: Vec<V>) -> bool {
        let q = query.into();
        self.query = q;
        if self.query.len() < Self::MIN_QUERY_LEN {
            self.focused_index = 0;
            self.is_list_visible = false;
            self.results.clear();
            return false;
        }
        self.focused_index = 0;
        self.is_list_visible = true;
        self.results = search_results;
        true
    }

    pub fn on_focus(&mut self) {
        self.is_list_visible = true;
    }

    pub fn on_blur(&mut self) {
        self.is_list_visible = false;
    }

    pub fn select_value(&mut self, value: V) {
        self.results.clear();
        self.selected_values.push(value);
        self.query.clear();
        self.focused_index = 0;
    }

    pub fn remove_value(&mut self, value: &V) {
        self.selected_values.retain(|existing| existing != value);
    }

    /// Handles `Escape`, `ArrowDown`, `ArrowUp`, and `Enter`.
    /// Returns optional scroll offset in pixels when focus moves.
    pub fn on_key_down(&mut self, key: &str) -> (Option<V>, Option<usize>) {
        if key == "Escape" {
            self.is_list_visible = false;
            return (None, None);
        }
        if self.results.is_empty() {
            return (None, None);
        }
        match key {
            "ArrowDown" => {
                let next = if self.focused_index == self.results.len() - 1 {
                    0
                } else {
                    self.focused_index + 1
                };
                self.focused_index = next;
                (None, Some(next * Self::ROW_HEIGHT_PX))
            }
            "ArrowUp" => {
                let prev = if self.focused_index == 0 {
                    self.results.len() - 1
                } else {
                    self.focused_index - 1
                };
                self.focused_index = prev;
                (None, Some(prev * Self::ROW_HEIGHT_PX))
            }
            "Enter" => {
                let picked = self.results.get(self.focused_index).cloned();
                if let Some(val) = picked.clone() {
                    self.select_value(val);
                }
                (picked, None)
            }
            _ => (None, None),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select.tsx

/// Option entry for `Select`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption<T> {
    pub value: T,
    pub label: String,
}

/// Interactive state for `Select`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectState<T> {
    pub id: Option<String>,
    pub label: Option<String>,
    pub is_disabled: bool,
    pub is_open: bool,
    pub options: Vec<SelectOption<T>>,
    pub value: Option<T>,
}

impl<T: Clone + PartialEq> SelectState<T> {
    pub fn selected_option(&self) -> Option<&SelectOption<T>> {
        let current = self.value.as_ref()?;
        self.options.iter().find(|opt| &opt.value == current)
    }

    pub fn select(&mut self, value: T) -> bool {
        if self.is_disabled || !self.options.iter().any(|opt| opt.value == value) {
            return false;
        }
        self.value = Some(value);
        self.is_open = false;
        true
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/opening-duel-result-select.tsx

/// Options for `OpeningDuelResultSelect`.
pub fn opening_duel_result_options() -> Vec<SelectOption<OpeningDuelResult>> {
    vec![
        SelectOption {
            value: OpeningDuelResult::Won,
            label: "Won".to_owned(),
        },
        SelectOption {
            value: OpeningDuelResult::Lost,
            label: "Lost".to_owned(),
        },
    ]
}

/// Toggles an opening duel result selection (clicking the active option clears it).
pub fn toggle_opening_duel_result(
    current: Option<OpeningDuelResult>,
    clicked: OpeningDuelResult,
) -> Option<OpeningDuelResult> {
    if current == Some(clicked) {
        None
    } else {
        Some(clicked)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/perspective-select.tsx

/// Options for `PerspectiveSelect`.
pub fn perspective_select_options() -> Vec<SelectOption<Perspective>> {
    vec![
        SelectOption {
            value: Perspective::Player,
            label: "Player".to_owned(),
        },
        SelectOption {
            value: Perspective::Enemy,
            label: "Enemy".to_owned(),
        },
    ]
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/players-select.tsx

/// Player item used by `PlayersSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectablePlayer {
    pub steam_id: String,
    pub name: String,
    pub team_name: Option<String>,
}

/// Team grouping produced by `group_players_by_team`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerTeamGroup {
    pub name: String,
    pub players: Vec<SelectablePlayer>,
}

/// Groups players by team name, preserving first-seen order. Players without a team name
/// are placed under `""`, which renders without a toggle checkbox.
pub fn group_players_by_team(players: &[SelectablePlayer]) -> Vec<PlayerTeamGroup> {
    let mut teams: Vec<PlayerTeamGroup> = Vec::new();
    for player in players {
        let team_name = player.team_name.as_deref().unwrap_or("");
        if let Some(group) = teams.iter_mut().find(|g| g.name == team_name) {
            group.players.push(player.clone());
        } else {
            teams.push(PlayerTeamGroup {
                name: team_name.to_owned(),
                players: vec![player.clone()],
            });
        }
    }
    teams
}

/// Mirrors upstream `teams.filter(team => team.name !== '').length > 1`.
pub fn should_group_players_by_team(teams: &[PlayerTeamGroup]) -> bool {
    teams.iter().filter(|t| !t.name.is_empty()).count() > 1
}

/// Checkbox visual state for a team toggle in `PlayersSelect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamToggleState {
    pub is_checked: bool,
    pub is_indeterminate: bool,
}

/// Computes team toggle checkbox state (`checked` / `indeterminate`).
pub fn compute_team_toggle_state(team: &PlayerTeamGroup, selected_steam_ids: &[String]) -> TeamToggleState {
    let selected_count = team
        .players
        .iter()
        .filter(|p| selected_steam_ids.iter().any(|id| id == &p.steam_id))
        .count();
    let all_selected = selected_count == team.players.len();
    TeamToggleState {
        is_checked: all_selected,
        is_indeterminate: selected_count > 0 && !all_selected,
    }
}

/// Toggles all members of `team` in `selected_steam_ids`.
pub fn toggle_team_players(team: &PlayerTeamGroup, selected_steam_ids: &[String]) -> Vec<String> {
    let team_ids: Vec<&str> = team.players.iter().map(|p| p.steam_id.as_str()).collect();
    let state = compute_team_toggle_state(team, selected_steam_ids);
    if state.is_checked {
        selected_steam_ids
            .iter()
            .filter(|id| !team_ids.contains(&id.as_str()))
            .cloned()
            .collect()
    } else {
        let mut combined = selected_steam_ids.to_vec();
        for p in &team.players {
            combined.push(p.steam_id.clone());
        }
        unique_vec(&combined)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/radar-level-select.tsx

/// Props model for `RadarLevelSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadarLevelSelectProps {
    pub selected_radar_level: RadarLevel,
    pub map_name: String,
    pub game: Game,
}

/// Returns `Some(options)` only when a lower radar image exists for the map.
pub fn radar_level_select_options(lower_radar_src: Option<&str>) -> Option<Vec<SelectOption<RadarLevel>>> {
    lower_radar_src?;
    Some(vec![
        SelectOption {
            value: RadarLevel::Upper,
            label: "Upper".to_owned(),
        },
        SelectOption {
            value: RadarLevel::Lower,
            label: "Lower".to_owned(),
        },
    ])
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/rounds-select.tsx

/// State/model for `RoundsSelect`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RoundsSelectModel {
    pub rounds: Vec<RoundRef>,
    pub selected_round_numbers: Vec<u32>,
}

impl RoundsSelectModel {
    pub fn select_all(&mut self) {
        self.selected_round_numbers = self.rounds.iter().map(|r| r.number).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_round_numbers.clear();
    }

    pub fn toggle(&mut self, round_number: u32) {
        self.selected_round_numbers = toggle_item(&self.selected_round_numbers, round_number);
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/side-select.tsx

/// Options for `SideSelect` (`CT`, `T`).
pub fn side_select_options() -> Vec<SelectOption<TeamNumber>> {
    vec![
        SelectOption {
            value: TeamNumber::CT,
            label: "CT".to_owned(),
        },
        SelectOption {
            value: TeamNumber::T,
            label: "T".to_owned(),
        },
    ]
}

/// Single-select toggle helper matching `SideSelect`.
pub fn toggle_side_selection(selected_sides: &[TeamNumber], clicked: TeamNumber) -> Option<TeamNumber> {
    if selected_sides.contains(&clicked) {
        None
    } else {
        Some(clicked)
    }
}

/// Layout configuration for `SideSelect`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SideSelectLayout {
    pub direction: Direction,
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/teams-select.tsx

/// Deduplicated options for `TeamsSelect`.
pub fn teams_select_options(team_name_a: &str, team_name_b: &str) -> Vec<SelectOption<String>> {
    let raw = [team_name_a.to_owned(), team_name_b.to_owned()];
    unique_vec(&raw)
        .into_iter()
        .map(|name| SelectOption {
            label: name.clone(),
            value: name,
        })
        .collect()
}

/// Single-select toggle helper matching `TeamsSelect`.
pub fn toggle_team_selection(selected_team_names: &[String], clicked: &str) -> Option<String> {
    if selected_team_names.iter().any(|name| name == clicked) {
        None
    } else {
        Some(clicked.to_owned())
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/inputs/select/weapon-types-filter.tsx

/// Returns all 8 weapon type options in upstream `WeaponTypesFilter` order.
pub fn weapon_type_filter_options() -> Vec<SelectOption<WeaponType>> {
    vec![
        SelectOption {
            value: WeaponType::Pistol,
            label: "Pistol".to_owned(),
        },
        SelectOption {
            value: WeaponType::Smg,
            label: "SMG".to_owned(),
        },
        SelectOption {
            value: WeaponType::Rifle,
            label: "Rifle".to_owned(),
        },
        SelectOption {
            value: WeaponType::Sniper,
            label: "Sniper".to_owned(),
        },
        SelectOption {
            value: WeaponType::Shotgun,
            label: "Shotgun".to_owned(),
        },
        SelectOption {
            value: WeaponType::MachineGun,
            label: "Machine gun".to_owned(),
        },
        SelectOption {
            value: WeaponType::Grenade,
            label: "Grenade".to_owned(),
        },
        SelectOption {
            value: WeaponType::Melee,
            label: "Melee".to_owned(),
        },
    ]
}

/// State/model for `WeaponTypesFilter`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WeaponTypesFilterModel {
    pub selected_weapon_types: Vec<WeaponType>,
}

impl WeaponTypesFilterModel {
    pub fn select_all(&mut self) {
        self.selected_weapon_types = weapon_type_filter_options().into_iter().map(|o| o.value).collect();
    }

    pub fn deselect_all(&mut self) {
        self.selected_weapon_types.clear();
    }

    pub fn toggle(&mut self, weapon_type: WeaponType) {
        self.selected_weapon_types = toggle_item(&self.selected_weapon_types, weapon_type);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number_port_seconds_and_color_validation() {
        let int_cfg = NumberInputConfig::default();
        assert!(!int_cfg.is_allowed_key("+"));
        assert!(!int_cfg.is_allowed_key("E"));
        assert!(!int_cfg.is_allowed_key("-"));
        assert!(!int_cfg.is_allowed_key("."));
        assert!(int_cfg.is_allowed_key("5"));
        assert_eq!(int_cfg.effective_min(), Some(0.0));

        let dec_cfg = NumberInputConfig {
            allow_decimal: true,
            allow_negative_number: true,
            min: None,
            max: None,
        };
        assert!(dec_cfg.is_allowed_key("-"));
        assert!(dec_cfg.is_allowed_key("."));
        assert!(dec_cfg.is_allowed_key(","));
        assert_eq!(dec_cfg.effective_min(), None);

        assert_eq!(PortInputProps::validate(5432), Ok(5432));
        assert!(PortInputProps::validate(70_000).is_err());

        let mut secs = SecondsInputModel::new(2);
        assert_eq!(secs.try_update(31), None);
        assert_eq!(secs.try_update(-1), None);
        assert_eq!(secs.try_update(15), Some(15));
        assert_eq!(secs.value, 15);

        assert!(validate_hex_color("#1a2B3c").is_ok());
        assert!(validate_hex_color("red").is_err());
    }

    #[test]
    fn search_input_state_machine() {
        let mut search = SearchInputState::new("Search…", "No results");
        assert!(!search.on_query_debounce_elapsed("a", vec!["alpha".to_owned()]));
        assert!(!search.is_list_visible);
        assert!(search.on_query_debounce_elapsed(
            "al",
            vec!["alpha".to_owned(), "alpine".to_owned(), "alt".to_owned()]
        ));
        assert!(search.is_list_visible);
        assert_eq!(search.on_key_down("ArrowDown"), (None, Some(35)));
        assert_eq!(search.on_key_down("ArrowDown"), (None, Some(70)));
        assert_eq!(search.on_key_down("ArrowDown"), (None, Some(0)));
        assert_eq!(search.on_key_down("ArrowUp"), (None, Some(70)));
        let (picked, _) = search.on_key_down("Enter");
        assert_eq!(picked.as_deref(), Some("alt"));
        assert_eq!(search.selected_values, vec!["alt"]);
        assert!(search.query.is_empty());
        search.on_key_down("Escape");
        assert!(!search.is_list_visible);
    }

    #[test]
    fn players_teams_rounds_and_placeholder_rules() {
        let players = vec![
            SelectablePlayer {
                steam_id: "1".to_owned(),
                name: "s1mple".to_owned(),
                team_name: Some("NAVI".to_owned()),
            },
            SelectablePlayer {
                steam_id: "2".to_owned(),
                name: "b1t".to_owned(),
                team_name: Some("NAVI".to_owned()),
            },
            SelectablePlayer {
                steam_id: "3".to_owned(),
                name: "ZywOo".to_owned(),
                team_name: Some("Vitality".to_owned()),
            },
        ];
        let groups = group_players_by_team(&players);
        assert!(should_group_players_by_team(&groups));
        let partial = compute_team_toggle_state(&groups[0], &["1".to_owned()]);
        assert!(!partial.is_checked);
        assert!(partial.is_indeterminate);
        let full = toggle_team_players(&groups[0], &["1".to_owned()]);
        assert_eq!(full, vec!["1", "2"]);
        let cleared = toggle_team_players(&groups[0], &full);
        assert!(cleared.is_empty());

        assert_eq!(teams_select_options("NAVI", "NAVI").len(), 1);
        assert!(radar_level_select_options(None).is_none());
        assert_eq!(radar_level_select_options(Some("/lower.png")).unwrap().len(), 2);
        assert_eq!(weapon_type_filter_options().len(), 8);

        let empty_doc = EditorDocSnapshot {
            editable: true,
            child_count: 1,
            first_is_textblock: true,
            first_content_size: 0,
            first_type_name: "paragraph".to_owned(),
        };
        assert!(should_show_editor_placeholder(&empty_doc));
        let non_empty = EditorDocSnapshot {
            first_content_size: 3,
            ..empty_doc
        };
        assert!(!should_show_editor_placeholder(&non_empty));
    }

    #[test]
    fn comment_filter_and_slider_helpers() {
        let mut comment = CommentInputModel::new("old", true);
        assert_eq!(comment.on_blur("old"), None);
        assert_eq!(comment.on_blur("new").as_deref(), Some("new"));

        let filter = TextInputFilterModel {
            value: String::new(),
            is_disabled: false,
            platform: Platform::Darwin,
        };
        assert_eq!(filter.placeholder(), "Filter… (⌘+F)");
        assert_eq!(
            filter.handle_window_key_down(&KeyboardEventInfo {
                key: "f".to_owned(),
                meta_key: true,
                ..KeyboardEventInfo::default()
            }),
            TextInputFilterKeyAction::Focus
        );
        assert!((range_slider_mark_percent(50.0, 0.0, 200.0) - 25.0).abs() < 1e-9);
        assert_eq!(range_slider_mark_percent(50.0, 10.0, 10.0), 0.0);
    }
}
