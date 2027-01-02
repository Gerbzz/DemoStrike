// Ported from: rust-candidate/upstream/cs-demo-manager/vite.config.ts

//! Upstream CS Demo Manager Vite+ build, lint, format, and changelog sentinel configuration.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::desktop::types::DesktopError;

/// Upstream package version injected into `APP_VERSION` (`package.json`).
pub const UPSTREAM_APP_VERSION: &str = "3.21.1";

/// Upstream Chromium vendor target (`scripts/electron-vendors.mjs`: `chrome = '152'`).
pub const UPSTREAM_CHROME_TARGET: &str = "chrome152";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamViteBuildConfig {
    pub out_dir: PathBuf,
    pub target: String,
    pub sourcemap: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamViteLintConfig {
    pub plugins: Vec<String>,
    pub js_plugins: Vec<String>,
    pub globals: Vec<String>,
    pub type_aware: bool,
    pub type_check: bool,
    pub react_version: String,
    pub tailwind_entry_point: String,
    pub ignore_patterns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamViteFmtConfig {
    pub single_quote: bool,
    pub print_width: u32,
    pub ignore_patterns: Vec<String>,
}

/// Pure-Rust representation of `rust-candidate/upstream/cs-demo-manager/vite.config.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpstreamViteConfig {
    pub staged_command: String,
    pub root: PathBuf,
    pub aliases: BTreeMap<String, PathBuf>,
    pub base: String,
    pub build: UpstreamViteBuildConfig,
    pub define: BTreeMap<String, String>,
    pub plugins: Vec<String>,
    pub lint: UpstreamViteLintConfig,
    pub fmt: UpstreamViteFmtConfig,
}

impl UpstreamViteConfig {
    /// Construct the upstream Vite+ config rooted at `project_root` (mirroring `VITEST` root behavior).
    pub fn for_project(project_root: &Path, is_vitest: bool) -> Self {
        let src_dir = project_root.join("src");
        let renderer_dir = src_dir.join("ui");
        let mut aliases = BTreeMap::new();
        aliases.insert("csdm".to_string(), src_dir);

        let mut define = BTreeMap::new();
        define.insert(
            "APP_VERSION".to_string(),
            format!("\"{UPSTREAM_APP_VERSION}\""),
        );

        Self {
            staged_command: "vp check --fix".to_string(),
            root: if is_vitest {
                PathBuf::new()
            } else {
                renderer_dir
            },
            aliases,
            base: String::new(),
            build: UpstreamViteBuildConfig {
                out_dir: project_root.join("out"),
                target: UPSTREAM_CHROME_TARGET.to_string(),
                sourcemap: true,
            },
            define,
            plugins: vec![
                "react".to_string(),
                "lingui".to_string(),
                "babel(reactCompilerPreset)".to_string(),
                "tailwindcss".to_string(),
                "write-changelog-file".to_string(),
            ],
            lint: UpstreamViteLintConfig {
                plugins: vec![
                    "eslint".to_string(),
                    "typescript".to_string(),
                    "react".to_string(),
                    "unicorn".to_string(),
                    "import".to_string(),
                ],
                js_plugins: vec![
                    "@e18e/eslint-plugin".to_string(),
                    "eslint-plugin-check-file".to_string(),
                    "eslint-plugin-better-tailwindcss".to_string(),
                    "eslint-plugin-lingui".to_string(),
                    "eslint-plugin-react".to_string(),
                    "./lint-plugin.js".to_string(),
                ],
                globals: vec![
                    "logger".to_string(),
                    "IS_DEV".to_string(),
                    "IS_PRODUCTION".to_string(),
                    "APP_VERSION".to_string(),
                    "REACT_STRICT_MODE_ENABLED".to_string(),
                ],
                type_aware: true,
                type_check: true,
                react_version: "19".to_string(),
                tailwind_entry_point: "src/ui/index.css".to_string(),
                ignore_patterns: vec![
                    ".DS_Store",
                    "node_modules",
                    "LICENSE",
                    "package-lock.json",
                    "**/*.config.{ts,mjs,mts,js}",
                    "knip.ts",
                    "cs2-server-plugin",
                    "csgo-server-plugin",
                    "linter",
                    "scripts",
                    "dist",
                    "out",
                    "static",
                    "*.po",
                    "*.png",
                    "*.html",
                    "*.md",
                    "*.svg",
                    "*.jpg",
                    "*.sh",
                    "*.yml",
                    "*.dem",
                    "*.vdm",
                    "*.log",
                    "*.json",
                    "*.snap",
                    "*.info",
                    "*.icns",
                    "*.ico",
                    "*.css",
                    "*.woff2",
                    "*.cmd",
                    "*.nsh",
                    "*.data",
                    "*.dll",
                ]
                .into_iter()
                .map(str::to_string)
                .collect(),
            },
            fmt: UpstreamViteFmtConfig {
                single_quote: true,
                print_width: 120,
                ignore_patterns: vec![
                    "node_modules",
                    "pnpm-lock.yaml",
                    "build",
                    "build-assets",
                    "out",
                    "output",
                    "dist",
                    "static",
                    ".DS_Store",
                    ".*ignore",
                    ".gitattributes",
                    ".gitmodules",
                    "*.png",
                    "*.jpg",
                    ".env*",
                    "LICENSE",
                    "*.dem",
                    "*.info",
                    "*.vdm",
                    "*.log",
                    "*.sh",
                    "*.snap",
                    "*.data",
                    "*.po",
                    "*.ai",
                    "*.bat",
                    "*.woff2",
                    "*.cpp",
                    "*.gyp",
                    "cs2-server-plugin",
                    "csgo-server-plugin",
                ]
                .into_iter()
                .map(str::to_string)
                .collect(),
            },
        }
    }
}

/// Port of the `write-changelog-file` build plugin's `closeBundle()` hook (`./static/changelog`).
pub fn write_changelog_sentinel(static_dir: &Path) -> Result<PathBuf, DesktopError> {
    fs::create_dir_all(static_dir)?;
    let sentinel = static_dir.join("changelog");
    fs::write(&sentinel, "")?;
    Ok(sentinel)
}
