// Ported from: rust-candidate/vite.config.ts

//! DemoStrike Tauri frontend Vite development server configuration (`127.0.0.1:1420`).

use serde::{Deserialize, Serialize};

pub const DEMOSTRIKE_DEV_HOST: &str = "127.0.0.1";
pub const DEMOSTRIKE_DEV_PORT: u16 = 1420;

/// Vite dev server binding options matching `rust-candidate/vite.config.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ViteServerConfig {
    pub host: String,
    pub port: u16,
    pub strict_port: bool,
}

/// Pure-Rust representation of `rust-candidate/vite.config.ts`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoStrikeViteConfig {
    pub plugins: Vec<String>,
    pub clear_screen: bool,
    pub server: ViteServerConfig,
}

impl Default for DemoStrikeViteConfig {
    fn default() -> Self {
        Self {
            plugins: vec!["react".to_string()],
            clear_screen: false,
            server: ViteServerConfig {
                host: DEMOSTRIKE_DEV_HOST.to_string(),
                port: DEMOSTRIKE_DEV_PORT,
                strict_port: true,
            },
        }
    }
}

impl DemoStrikeViteConfig {
    /// Return the local development server URL (`http://127.0.0.1:1420`).
    pub fn dev_server_url(&self) -> String {
        format!("http://{}:{}", self.server.host, self.server.port)
    }
}

pub fn demostrike_vite_config() -> DemoStrikeViteConfig {
    DemoStrikeViteConfig::default()
}
