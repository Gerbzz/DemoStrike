// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/argument/argument-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/argument/start-path.ts

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/argument/argument-name.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArgumentName {
    #[serde(rename = "start-path")]
    StartPath,
    #[serde(rename = "demo-path")]
    DemoPath,
    /// Used to know when the app was opened automatically by the system at login.
    #[serde(rename = "app-opened-at-login")]
    AppOpenedAtLogin,
}

impl ArgumentName {
    pub const ALL: [Self; 3] = [Self::StartPath, Self::DemoPath, Self::AppOpenedAtLogin];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StartPath => "start-path",
            Self::DemoPath => "demo-path",
            Self::AppOpenedAtLogin => "app-opened-at-login",
        }
    }
}

impl fmt::Display for ArgumentName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown argument name: {0}")]
pub struct ParseArgumentNameError(pub String);

impl FromStr for ArgumentName {
    type Err = ParseArgumentNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "start-path" => Ok(Self::StartPath),
            "demo-path" => Ok(Self::DemoPath),
            "app-opened-at-login" => Ok(Self::AppOpenedAtLogin),
            _ => Err(ParseArgumentNameError(s.to_string())),
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/argument/start-path.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StartPath {
    #[serde(rename = "bans")]
    Bans,
    #[serde(rename = "demos")]
    Demos,
    #[serde(rename = "downloads")]
    Downloads,
    #[serde(rename = "matches")]
    Matches,
    #[serde(rename = "players")]
    Players,
    #[serde(rename = "search")]
    Search,
    #[serde(rename = "settings")]
    Settings,
    #[serde(rename = "teams")]
    Teams,
}

impl StartPath {
    pub const ALL: [Self; 8] = [
        Self::Bans,
        Self::Demos,
        Self::Downloads,
        Self::Matches,
        Self::Players,
        Self::Search,
        Self::Settings,
        Self::Teams,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bans => "bans",
            Self::Demos => "demos",
            Self::Downloads => "downloads",
            Self::Matches => "matches",
            Self::Players => "players",
            Self::Search => "search",
            Self::Settings => "settings",
            Self::Teams => "teams",
        }
    }
}

impl fmt::Display for StartPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown start path: {0}")]
pub struct ParseStartPathError(pub String);

impl FromStr for StartPath {
    type Err = ParseStartPathError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "bans" => Ok(Self::Bans),
            "demos" => Ok(Self::Demos),
            "downloads" => Ok(Self::Downloads),
            "matches" => Ok(Self::Matches),
            "players" => Ok(Self::Players),
            "search" => Ok(Self::Search),
            "settings" => Ok(Self::Settings),
            "teams" => Ok(Self::Teams),
            _ => Err(ParseStartPathError(s.to_string())),
        }
    }
}

/// Parses `--<argument>=<value>` or `--<argument> <value>` from CLI arguments.
pub fn find_argument_value<S: AsRef<str>>(args: &[S], name: ArgumentName) -> Option<String> {
    let flag = format!("--{}", name.as_str());
    let prefix = format!("{flag}=");
    for (idx, arg) in args.iter().enumerate() {
        let arg = arg.as_ref();
        if let Some(value) = arg.strip_prefix(&prefix) {
            return Some(value.to_string());
        }
        if arg == flag {
            return args.get(idx + 1).map(|next| next.as_ref().to_string());
        }
    }
    None
}

/// Returns true if `--<argument>` or `--<argument>=...` is present in CLI arguments.
pub fn has_argument_flag<S: AsRef<str>>(args: &[S], name: ArgumentName) -> bool {
    let flag = format!("--{}", name.as_str());
    let prefix = format!("{flag}=");
    args.iter().any(|arg| {
        let a = arg.as_ref();
        a == flag || a.starts_with(&prefix)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argument_name_and_start_path_roundtrip() {
        for arg in ArgumentName::ALL {
            assert_eq!(ArgumentName::from_str(arg.as_str()).unwrap(), arg);
            let json = serde_json::to_string(&arg).unwrap();
            assert_eq!(serde_json::from_str::<ArgumentName>(&json).unwrap(), arg);
        }

        for path in StartPath::ALL {
            assert_eq!(StartPath::from_str(path.as_str()).unwrap(), path);
            let json = serde_json::to_string(&path).unwrap();
            assert_eq!(serde_json::from_str::<StartPath>(&json).unwrap(), path);
        }
    }

    #[test]
    fn parses_cli_arguments() {
        let args = [
            "csdm",
            "--start-path=matches",
            "--demo-path",
            "C:/demos/a.dem",
            "--app-opened-at-login",
        ];
        assert_eq!(
            find_argument_value(&args, ArgumentName::StartPath).as_deref(),
            Some("matches")
        );
        assert_eq!(
            find_argument_value(&args, ArgumentName::DemoPath).as_deref(),
            Some("C:/demos/a.dem")
        );
        assert!(has_argument_flag(&args, ArgumentName::AppOpenedAtLogin));
    }
}
