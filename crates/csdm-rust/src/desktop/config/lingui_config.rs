// Ported from: rust-candidate/upstream/cs-demo-manager/lingui.config.ts

//! Root Lingui i18n PO catalog extraction configuration for the renderer UI (`src/ui`).

use serde::{Deserialize, Serialize};

/// Supported renderer UI locales matching `lingui.config.ts`.
pub const UI_LOCALES: &[&str] = &[
    "en", "fr", "es", "pt-BR", "zh-CN", "zh-TW", "de", "ru", "sl",
];

/// Formatter descriptor matching `@lingui/format-po` with `{ lineNumbers: false }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinguiPoFormatOptions {
    pub formatter: String,
    pub line_numbers: bool,
}

/// Catalog entry for UI translation extraction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiLinguiCatalog {
    pub path: String,
    pub include: Vec<String>,
}

/// Pure-Rust representation of `rust-candidate/upstream/cs-demo-manager/lingui.config.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiLinguiConfig {
    pub locales: Vec<String>,
    pub source_locale: String,
    pub order_by: String,
    pub format: LinguiPoFormatOptions,
    pub catalogs: Vec<UiLinguiCatalog>,
}

impl Default for UiLinguiConfig {
    fn default() -> Self {
        Self {
            locales: UI_LOCALES.iter().map(|s| (*s).to_string()).collect(),
            source_locale: "en".to_string(),
            order_by: "origin".to_string(),
            format: LinguiPoFormatOptions {
                formatter: "@lingui/format-po".to_string(),
                line_numbers: false,
            },
            catalogs: vec![UiLinguiCatalog {
                path: "<rootDir>/src/ui/translations/{locale}/messages".to_string(),
                include: vec!["src/ui".to_string()],
            }],
        }
    }
}

pub fn ui_lingui_config() -> UiLinguiConfig {
    UiLinguiConfig::default()
}
