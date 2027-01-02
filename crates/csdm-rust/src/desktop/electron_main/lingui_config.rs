// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/lingui.config.ts

//! Lingui i18n extraction configuration for the desktop main process (`src/electron-main`).

use serde::{Deserialize, Serialize};

/// Supported locales for CS Demo Manager / DemoStrike main-process translations.
pub const ELECTRON_MAIN_LOCALES: &[&str] = &[
    "en", "fr", "es", "pt-BR", "zh-CN", "zh-TW", "de", "ru", "sl",
];

/// Formatter descriptor matching `@lingui/format-json` with `{ style: 'minimal', lineNumbers: false }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinguiJsonFormatOptions {
    pub formatter: String,
    pub style: String,
    pub line_numbers: bool,
}

/// Catalog entry mapping source globs to compiled/extracted translation catalog paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinguiCatalogEntry {
    pub path: String,
    pub include: Vec<String>,
}

/// Pure-Rust representation of `src/electron-main/lingui.config.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElectronMainLinguiConfig {
    pub locales: Vec<String>,
    pub source_locale: String,
    pub root_dir: String,
    pub format: LinguiJsonFormatOptions,
    pub order_by: String,
    pub catalogs: Vec<LinguiCatalogEntry>,
}

impl Default for ElectronMainLinguiConfig {
    fn default() -> Self {
        Self {
            locales: ELECTRON_MAIN_LOCALES.iter().map(|s| (*s).to_string()).collect(),
            source_locale: "en".to_string(),
            root_dir: ".".to_string(),
            format: LinguiJsonFormatOptions {
                formatter: "@lingui/format-json".to_string(),
                style: "minimal".to_string(),
                line_numbers: false,
            },
            order_by: "origin".to_string(),
            catalogs: vec![LinguiCatalogEntry {
                path: "src/electron-main/translations/{locale}/messages".to_string(),
                include: vec!["src/electron-main".to_string()],
            }],
        }
    }
}

/// Return the canonical `electron-main` Lingui configuration.
pub fn electron_main_lingui_config() -> ElectronMainLinguiConfig {
    ElectronMainLinguiConfig::default()
}
