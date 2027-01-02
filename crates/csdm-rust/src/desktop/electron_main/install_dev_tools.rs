// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/install-dev-tools.ts

//! Developer Tools browser extensions descriptor installed in development builds.

use serde::{Deserialize, Serialize};

/// Known Chromium DevTools extensions installed when `IS_DEV` is enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DevToolsExtension {
    ReactDeveloperTools,
    ReduxDevtools,
}

impl DevToolsExtension {
    /// Chrome Web Store extension ID corresponding to `electron-devtools-installer`.
    pub const fn extension_id(self) -> &'static str {
        match self {
            Self::ReactDeveloperTools => "fmkadmapgofadopljbjfkapdkoienihi",
            Self::ReduxDevtools => "lmhkpmbekcpmknklioeibfkpmmfibljd",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::ReactDeveloperTools => "React Developer Tools",
            Self::ReduxDevtools => "Redux DevTools",
        }
    }
}

/// Plan describing which DevTools extensions should be installed in development mode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DevToolsInstallPlan {
    pub enabled: bool,
    pub extensions: Vec<DevToolsExtension>,
    pub requires_reload_note: String,
}

/// Default list of DevTools extensions installed in development mode.
pub fn default_dev_tools_extensions() -> Vec<DevToolsExtension> {
    vec![
        DevToolsExtension::ReactDeveloperTools,
        DevToolsExtension::ReduxDevtools,
    ]
}

/// Build the DevTools installation plan for the current build mode (`is_dev`).
pub fn install_dev_tools_plan(is_dev: bool) -> DevToolsInstallPlan {
    DevToolsInstallPlan {
        enabled: is_dev,
        extensions: if is_dev {
            default_dev_tools_extensions()
        } else {
            Vec::new()
        },
        requires_reload_note:
            "Need to do a CTRL/CMD+R to actually see the React DevTools (electron#41613)."
                .to_string(),
    }
}
