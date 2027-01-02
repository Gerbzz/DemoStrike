//! Port of `src/ui/settings/ui/` (13 source files).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::core::{use_update_settings, SettingsAction};
use super::types::{
    Page, SelectOption, Settings, SettingsError, SettingsToast, StartupBehavior, ThemeName,
    UiSettings,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-ui-settings.ts
pub fn use_ui_settings(settings: &Settings) -> &UiSettings {
    &settings.ui
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-locale.ts
pub fn use_locale(settings: &Settings) -> &str {
    &use_ui_settings(settings).locale
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/use-theme-name.ts
pub fn use_theme_name(settings: &Settings) -> ThemeName {
    use_ui_settings(settings).theme
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/language-select.tsx
pub const SUPPORTED_LOCALES: &'static [(&'static str, &'static str)] = &[
    ("en", "English"),
    ("fr", "Français"),
    ("pt-BR", "Português (Brasil)"),
    ("zh-CN", "简体中文"),
    ("zh-TW", "繁體中文"),
    ("de", "Deutsch"),
    ("ru", "Русский"),
];

pub fn language_options() -> Vec<SelectOption<String>> {
    SUPPORTED_LOCALES
        .iter()
        .map(|&(code, label)| SelectOption {
            value: code.to_string(),
            label: label.to_string(),
        })
        .collect()
}

pub fn update_locale(
    settings: &Settings,
    locale: &str,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "ui": { "locale": locale } }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/theme-select.tsx
pub fn theme_options() -> Vec<SelectOption<ThemeName>> {
    ThemeName::ALL
        .iter()
        .map(|&theme| SelectOption {
            value: theme,
            label: theme.label().to_string(),
        })
        .collect()
}

pub fn update_theme(
    settings: &Settings,
    theme: ThemeName,
) -> Result<(Settings, SettingsAction, &'static str), SettingsError> {
    let class_name = theme.document_class();
    let (updated, action) = use_update_settings(settings, &json!({ "ui": { "theme": theme } }), None)?;
    Ok((updated, action, class_name))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/initial-page-select.tsx
pub fn initial_page_options() -> Vec<SelectOption<Page>> {
    Page::ALL
        .iter()
        .map(|&page| SelectOption {
            value: page,
            label: page.label().to_string(),
        })
        .collect()
}

pub fn update_initial_page(
    settings: &Settings,
    page: Page,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(settings, &json!({ "ui": { "initialPage": page } }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/redirect-demo-to-match.tsx
pub fn toggle_redirect_demo_to_match(
    settings: &Settings,
    is_checked: bool,
) -> Result<(Settings, SettingsAction), SettingsError> {
    use_update_settings(
        settings,
        &json!({ "ui": { "redirectDemoToMatch": is_checked } }),
        None,
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/enable-hardware-acceleration.tsx
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareAccelerationConfirmState {
    pub pending_value: bool,
    pub restart_requested: bool,
}

impl HardwareAccelerationConfirmState {
    pub const fn new(pending_value: bool) -> Self {
        Self {
            pending_value,
            restart_requested: false,
        }
    }

    pub fn confirm(
        &mut self,
        settings: &Settings,
    ) -> Result<(Settings, SettingsAction), SettingsError> {
        let pair = use_update_settings(
            settings,
            &json!({ "ui": { "enableHardwareAcceleration": self.pending_value } }),
            None,
        )?;
        self.restart_requested = true;
        Ok(pair)
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/system-startup-behavior.tsx
pub fn system_startup_behavior_options() -> Vec<SelectOption<StartupBehavior>> {
    StartupBehavior::ALL
        .iter()
        .map(|&behavior| SelectOption {
            value: behavior,
            label: behavior.label().to_string(),
        })
        .collect()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/reset-tables-state.tsx
pub fn reset_tables_state_toast(result: Result<(), ()>) -> Option<SettingsToast> {
    result.err().map(|_| SettingsToast::error(Some("reset-tables-state-error"), "An error occurred"))
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/date-format-input.tsx
/// Validates a `date-fns`-style date format string and previews `sample` using `chrono`.
pub fn validate_date_format(fmt: &str, sample: DateTime<Utc>) -> Result<String, SettingsError> {
    let trimmed = fmt.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let chrono_fmt = translate_date_fns_format(trimmed)?;
    Ok(sample.format(&chrono_fmt).to_string())
}

fn translate_date_fns_format(input: &str) -> Result<String, SettingsError> {
    let mut out = String::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut saw_token = false;
    while i < chars.len() {
        let ch = chars[i];
        if ch == '\'' {
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        out.push('\'');
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    if chars[i] == '%' {
                        out.push_str("%%");
                    } else {
                        out.push(chars[i]);
                    }
                    i += 1;
                }
            }
            if !closed {
                return Err(SettingsError::InvalidDateFormat);
            }
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i] == ch {
                i += 1;
            }
            let token = &input[start..i];
            let mapped = match token {
                "yyyy" | "YYYY" => "%Y",
                "yy" => "%y",
                "MMMM" => "%B",
                "MMM" => "%b",
                "MM" => "%m",
                "M" => "%-m",
                "dd" => "%d",
                "d" => "%-d",
                "HH" => "%H",
                "H" => "%-H",
                "hh" => "%I",
                "h" => "%-I",
                "mm" => "%M",
                "m" => "%-M",
                "ss" => "%S",
                "s" => "%-S",
                "SSS" => "%3f",
                "a" => "%p",
                "EEEE" => "%A",
                "EEE" => "%a",
                _ => return Err(SettingsError::InvalidDateFormat),
            };
            saw_token = true;
            out.push_str(mapped);
        } else {
            if ch == '%' {
                out.push_str("%%");
            } else {
                out.push(ch);
            }
            i += 1;
        }
    }
    if !saw_token {
        return Err(SettingsError::InvalidDateFormat);
    }
    Ok(out)
}

pub fn update_date_format(
    settings: &Settings,
    raw_value: &str,
    sample: DateTime<Utc>,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let trimmed = raw_value.trim();
    let patch_val = if trimmed.is_empty() {
        serde_json::Value::Null
    } else {
        validate_date_format(trimmed, sample)?;
        json!(trimmed)
    };
    use_update_settings(settings, &json!({ "ui": { "dateFormat": patch_val } }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/date-timezone-input.tsx
/// Common IANA timezones checked offline without external tzdb crates.
const KNOWN_IANA_TIMEZONES: &[&str] = &[
    "UTC",
    "GMT",
    "Etc/UTC",
    "Etc/GMT",
    "Europe/London",
    "Europe/Paris",
    "Europe/Berlin",
    "Europe/Madrid",
    "Europe/Rome",
    "Europe/Amsterdam",
    "Europe/Brussels",
    "Europe/Stockholm",
    "Europe/Helsinki",
    "Europe/Warsaw",
    "Europe/Moscow",
    "Europe/Istanbul",
    "America/New_York",
    "America/Chicago",
    "America/Denver",
    "America/Los_Angeles",
    "America/Toronto",
    "America/Sao_Paulo",
    "America/Argentina/Buenos_Aires",
    "America/Mexico_City",
    "Asia/Tokyo",
    "Asia/Seoul",
    "Asia/Shanghai",
    "Asia/Hong_Kong",
    "Asia/Taipei",
    "Asia/Singapore",
    "Asia/Bangkok",
    "Asia/Dubai",
    "Asia/Kolkata",
    "Australia/Sydney",
    "Australia/Melbourne",
    "Pacific/Auckland",
];

/// Validates an IANA timezone name (or `UTC±HH[:MM]` / `Etc/GMT±N` offset notation).
pub fn validate_date_timezone(tz: &str) -> Result<(), SettingsError> {
    let trimmed = tz.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    if KNOWN_IANA_TIMEZONES.iter().any(|&known| known.eq_ignore_ascii_case(trimmed)) {
        return Ok(());
    }
    if let Some(rest) = trimmed.strip_prefix("Etc/GMT") {
        if let Some(offset_str) = rest.strip_prefix('+').or_else(|| rest.strip_prefix('-'))
            && let Ok(hours) = offset_str.parse::<u8>()
            && hours <= 14
        {
            return Ok(());
        }
    }
    if let Some(rest) = trimmed.strip_prefix("UTC").or_else(|| trimmed.strip_prefix("GMT")) {
        if let Some(offset_str) = rest.strip_prefix('+').or_else(|| rest.strip_prefix('-')) {
            let mut parts = offset_str.split(':');
            if let (Some(hh), mm_opt, None) = (parts.next(), parts.next(), parts.next())
                && let Ok(h) = hh.parse::<u8>()
                && h <= 14
                && mm_opt.is_none_or(|m| m.parse::<u8>().is_ok_and(|mv| mv < 60))
            {
                return Ok(());
            }
        }
    }
    Err(SettingsError::InvalidTimezone)
}

pub fn update_date_timezone(
    settings: &Settings,
    raw_value: &str,
) -> Result<(Settings, SettingsAction), SettingsError> {
    let trimmed = raw_value.trim();
    let patch_val = if trimmed.is_empty() {
        serde_json::Value::Null
    } else {
        validate_date_timezone(trimmed)?;
        json!(trimmed)
    };
    use_update_settings(settings, &json!({ "ui": { "dateTimezone": patch_val } }), None)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/settings/ui/ui-settings.tsx
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSettingsViewModel {
    pub theme: ThemeName,
    pub locale: String,
    pub date_format: Option<String>,
    pub date_timezone: Option<String>,
    pub initial_page: Page,
    pub redirect_demo_to_match: bool,
    pub enable_hardware_acceleration: bool,
}

impl UiSettingsViewModel {
    pub fn from_settings(settings: &Settings) -> Self {
        let ui = use_ui_settings(settings);
        Self {
            theme: ui.theme,
            locale: ui.locale.clone(),
            date_format: ui.date_format.clone(),
            date_timezone: ui.date_timezone.clone(),
            initial_page: ui.initial_page,
            redirect_demo_to_match: ui.redirect_demo_to_match,
            enable_hardware_acceleration: ui.enable_hardware_acceleration,
        }
    }
}
