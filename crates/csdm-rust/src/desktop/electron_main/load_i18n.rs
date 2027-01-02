// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/load-i18n.ts

//! Loads main-process Lingui JSON message catalogs from disk with automatic `"en"` fallback.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::desktop::types::{DesktopError, I18nCatalog, get_locale_folder_name};

/// Build the expected `<translations_root>/<folderName>/messages.json` path for a locale.
pub fn locale_messages_path(translations_root: &Path, locale: &str) -> PathBuf {
    let folder_name = get_locale_folder_name(locale);
    translations_root.join(folder_name).join("messages.json")
}

/// Load a specific locale catalog from `<translations_root>/<folderName>/messages.json`.
pub fn load_locale(translations_root: &Path, locale: &str) -> Result<I18nCatalog, DesktopError> {
    let json_path = locale_messages_path(translations_root, locale);
    let content = fs::read_to_string(&json_path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            DesktopError::LocaleNotFound(json_path.display().to_string())
        } else {
            DesktopError::Io(err)
        }
    })?;
    let messages: BTreeMap<String, String> = serde_json::from_str(&content)?;
    Ok(I18nCatalog::from_map(locale, messages))
}

/// Load translations for `locale`, falling back to `"en"` on disk and finally to the compiled-in
/// English defaults if no translations directory is present.
pub fn load_i18n(translations_root: &Path, locale: &str) -> I18nCatalog {
    match load_locale(translations_root, locale) {
        Ok(catalog) => catalog,
        Err(_) => load_locale(translations_root, "en").unwrap_or_else(|_| I18nCatalog::english_defaults()),
    }
}
