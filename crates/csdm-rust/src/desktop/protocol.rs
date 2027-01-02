//! Custom desktop URL protocol registration and deep-link parsing for `csdm://` and `demostrike://`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::desktop::types::{DesktopError, Platform, StartPath};

/// Supported custom desktop URI schemes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolScheme {
    /// Upstream CS Demo Manager protocol (`csdm://`).
    Csdm,
    /// DemoStrike native desktop protocol (`demostrike://`).
    DemoStrike,
}

impl ProtocolScheme {
    pub const ALL: &'static [ProtocolScheme] = &[Self::Csdm, Self::DemoStrike];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Csdm => "csdm",
            Self::DemoStrike => "demostrike",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Csdm => "CS Demo Manager URL Protocol",
            Self::DemoStrike => "DemoStrike URL Protocol",
        }
    }

    pub fn from_scheme_str(scheme: &str) -> Result<Self, DesktopError> {
        match scheme.to_ascii_lowercase().as_str() {
            "csdm" => Ok(Self::Csdm),
            "demostrike" => Ok(Self::DemoStrike),
            other => Err(DesktopError::UnsupportedProtocolScheme(other.to_string())),
        }
    }
}

/// Semantic deep-link target resolved from a `csdm://` or `demostrike://` URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum ProtocolRoute {
    /// `csdm://open-demo?path=...` or `demostrike://demo?path=...&tick=12000&round=5`
    OpenDemo {
        path: String,
        start_tick: Option<u64>,
        round: Option<u32>,
    },
    /// `demostrike://import?path=...`
    ImportDemo { path: String },
    /// `csdm://matches/<checksum>?round=5&tab=overview`
    OpenMatch {
        checksum: String,
        round: Option<u32>,
        tab: Option<String>,
    },
    /// `csdm://players/<steamId>`
    OpenPlayer { steam_id: String },
    /// `csdm://teams/<teamName>`
    OpenTeam { name: String },
    /// `demostrike://utility/<eventId>?matchId=42`
    OpenUtility {
        event_id: u64,
        match_id: Option<u64>,
    },
    /// `csdm://settings[/<section>]`
    OpenSettings { section: Option<String> },
    /// `csdm://downloads`
    OpenDownloads,
    /// `csdm://bans`
    OpenBans,
    /// Direct top-level route matching [`StartPath`].
    OpenStartPath { path: StartPath },
    /// Unrecognized host/path preserved losslessly for forward compatibility.
    Unknown { host: String, path: String },
}

/// Parsed representation of a `csdm://` or `demostrike://` protocol URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedProtocolUrl {
    pub scheme: ProtocolScheme,
    pub raw_url: String,
    pub host: String,
    pub path_segments: Vec<String>,
    pub query: BTreeMap<String, String>,
    pub route: ProtocolRoute,
}

/// Check whether a CLI argument or URI string begins with `csdm://` or `demostrike://`.
pub fn is_protocol_url(input: &str) -> bool {
    let trimmed = input.trim();
    if let Some((scheme, _)) = trimmed.split_once("://") {
        ProtocolScheme::from_scheme_str(scheme).is_ok()
    } else {
        false
    }
}

/// Extract the first `csdm://` or `demostrike://` argument from an OS argv slice.
pub fn extract_protocol_url_from_args(args: &[String]) -> Option<String> {
    args.iter().find(|arg| is_protocol_url(arg)).cloned()
}

/// Percent-decode a UTF-8 URI component (treats `+` as literal `+` for RFC 3986 path/query safety,
/// with optional `plus_as_space` for form-style query parameters).
pub fn percent_decode(input: &str, plus_as_space: bool) -> Result<String, DesktopError> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err(DesktopError::InvalidProtocolUrl(format!(
                        "truncated percent-encoding in '{input}'"
                    )));
                }
                let hi = hex_val(bytes[i + 1]).ok_or_else(|| {
                    DesktopError::InvalidProtocolUrl(format!("invalid hex escape in '{input}'"))
                })?;
                let lo = hex_val(bytes[i + 2]).ok_or_else(|| {
                    DesktopError::InvalidProtocolUrl(format!("invalid hex escape in '{input}'"))
                })?;
                out.push((hi << 4) | lo);
                i += 3;
            }
            b'+' if plus_as_space => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|err| {
        DesktopError::InvalidProtocolUrl(format!("invalid UTF-8 after percent-decoding: {err}"))
    })
}

fn hex_val(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Parse and validate a `csdm://` or `demostrike://` protocol URL into a structured [`ParsedProtocolUrl`].
pub fn parse_protocol_url(raw: &str) -> Result<ParsedProtocolUrl, DesktopError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(DesktopError::InvalidProtocolUrl("empty URL".to_string()));
    }

    let (scheme_raw, rest) = trimmed.split_once("://").ok_or_else(|| {
        DesktopError::InvalidProtocolUrl(format!("missing '://' delimiter in '{trimmed}'"))
    })?;
    let scheme = ProtocolScheme::from_scheme_str(scheme_raw)?;

    // Strip any fragment (#...)
    let before_fragment = rest.split_once('#').map_or(rest, |(head, _)| head);
    let (authority_and_path, query_raw) = before_fragment
        .split_once('?')
        .map_or((before_fragment, None), |(ap, q)| (ap, Some(q)));

    let (host_raw, path_raw) = authority_and_path
        .split_once('/')
        .map_or((authority_and_path, ""), |(h, p)| (h, p));

    let host = percent_decode(host_raw, false)?.to_ascii_lowercase();
    if host.is_empty() {
        return Err(DesktopError::InvalidProtocolUrl(format!(
            "missing host/action segment in '{trimmed}'"
        )));
    }

    let mut path_segments = Vec::new();
    for seg in path_raw.split('/') {
        if !seg.is_empty() {
            path_segments.push(percent_decode(seg, false)?);
        }
    }

    let mut query = BTreeMap::new();
    if let Some(q) = query_raw {
        for pair in q.split('&') {
            if pair.is_empty() {
                continue;
            }
            let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
            let key = percent_decode(k, true)?;
            let val = percent_decode(v, true)?;
            query.insert(key, val);
        }
    }

    let route = resolve_protocol_route(&host, &path_segments, &query)?;

    Ok(ParsedProtocolUrl {
        scheme,
        raw_url: trimmed.to_string(),
        host,
        path_segments,
        query,
        route,
    })
}

fn resolve_protocol_route(
    host: &str,
    path_segments: &[String],
    query: &BTreeMap<String, String>,
) -> Result<ProtocolRoute, DesktopError> {
    match host {
        "open-demo" | "demo" => {
            let demo_path = query
                .get("path")
                .cloned()
                .or_else(|| {
                    if path_segments.is_empty() {
                        None
                    } else {
                        Some(path_segments.join("/"))
                    }
                })
                .filter(|p| !p.trim().is_empty())
                .ok_or_else(|| {
                    DesktopError::InvalidProtocolUrl(
                        "demo protocol URL requires a 'path' query parameter or path segment"
                            .to_string(),
                    )
                })?;

            let start_tick = match query.get("tick").or_else(|| query.get("startTick")) {
                Some(raw) => Some(raw.parse::<u64>().map_err(|_| {
                    DesktopError::InvalidProtocolUrl(format!("invalid tick value '{raw}'"))
                })?),
                None => None,
            };
            let round = match query.get("round") {
                Some(raw) => Some(raw.parse::<u32>().map_err(|_| {
                    DesktopError::InvalidProtocolUrl(format!("invalid round value '{raw}'"))
                })?),
                None => None,
            };

            Ok(ProtocolRoute::OpenDemo {
                path: demo_path,
                start_tick,
                round,
            })
        }
        "import" | "import-demo" => {
            let demo_path = query
                .get("path")
                .cloned()
                .or_else(|| {
                    if path_segments.is_empty() {
                        None
                    } else {
                        Some(path_segments.join("/"))
                    }
                })
                .filter(|p| !p.trim().is_empty())
                .ok_or_else(|| {
                    DesktopError::InvalidProtocolUrl(
                        "import protocol URL requires a 'path' parameter".to_string(),
                    )
                })?;
            Ok(ProtocolRoute::ImportDemo { path: demo_path })
        }
        "match" | "matches" => {
            if let Some(checksum) = path_segments.first().cloned().or_else(|| query.get("checksum").cloned()) {
                let round = match query.get("round") {
                    Some(raw) => Some(raw.parse::<u32>().map_err(|_| {
                        DesktopError::InvalidProtocolUrl(format!("invalid round value '{raw}'"))
                    })?),
                    None => None,
                };
                let tab = path_segments
                    .get(1)
                    .cloned()
                    .or_else(|| query.get("tab").cloned());
                Ok(ProtocolRoute::OpenMatch {
                    checksum,
                    round,
                    tab,
                })
            } else {
                Ok(ProtocolRoute::OpenStartPath {
                    path: StartPath::Matches,
                })
            }
        }
        "player" | "players" => {
            if let Some(steam_id) = path_segments.first().cloned().or_else(|| query.get("steamId").cloned()) {
                Ok(ProtocolRoute::OpenPlayer { steam_id })
            } else {
                Ok(ProtocolRoute::OpenStartPath {
                    path: StartPath::Players,
                })
            }
        }
        "team" | "teams" => {
            if let Some(name) = path_segments.first().cloned().or_else(|| query.get("name").cloned()) {
                Ok(ProtocolRoute::OpenTeam { name })
            } else {
                Ok(ProtocolRoute::OpenStartPath {
                    path: StartPath::Teams,
                })
            }
        }
        "utility" | "utilities" => {
            let id_str = path_segments
                .first()
                .map(String::as_str)
                .or_else(|| query.get("eventId").map(String::as_str))
                .ok_or_else(|| {
                    DesktopError::InvalidProtocolUrl(
                        "utility protocol URL requires an eventId".to_string(),
                    )
                })?;
            let event_id = id_str.parse::<u64>().map_err(|_| {
                DesktopError::InvalidProtocolUrl(format!("invalid utility eventId '{id_str}'"))
            })?;
            let match_id = match query.get("matchId") {
                Some(raw) => Some(raw.parse::<u64>().map_err(|_| {
                    DesktopError::InvalidProtocolUrl(format!("invalid matchId '{raw}'"))
                })?),
                None => None,
            };
            Ok(ProtocolRoute::OpenUtility { event_id, match_id })
        }
        "settings" => Ok(ProtocolRoute::OpenSettings {
            section: path_segments.first().cloned().or_else(|| query.get("section").cloned()),
        }),
        "downloads" => Ok(ProtocolRoute::OpenDownloads),
        "bans" => Ok(ProtocolRoute::OpenBans),
        other => {
            if let Some(start_path) = StartPath::from_str_slug(other) {
                Ok(ProtocolRoute::OpenStartPath { path: start_path })
            } else {
                Ok(ProtocolRoute::Unknown {
                    host: other.to_string(),
                    path: path_segments.join("/"),
                })
            }
        }
    }
}

/// Platform-specific OS registration descriptor for a custom URL protocol handler.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRegistrationDescriptor {
    pub scheme: ProtocolScheme,
    pub app_id: String,
    pub executable_path: String,
    pub description: String,
    pub windows_registry_root: String,
    pub windows_command_value: String,
    pub macos_url_scheme_entry: String,
    pub linux_mime_type: String,
    pub linux_desktop_exec: String,
}

impl ProtocolRegistrationDescriptor {
    /// Build a cross-platform protocol registration spec for `scheme`.
    pub fn new(scheme: ProtocolScheme, app_id: impl Into<String>, executable_path: impl Into<String>) -> Self {
        let app_id = app_id.into();
        let executable_path = executable_path.into();
        let scheme_str = scheme.as_str();
        Self {
            scheme,
            app_id,
            windows_registry_root: format!(r"Software\Classes\{scheme_str}"),
            windows_command_value: format!(r#""{executable_path}" "%1""#),
            macos_url_scheme_entry: scheme_str.to_string(),
            linux_mime_type: format!("x-scheme-handler/{scheme_str}"),
            linux_desktop_exec: format!("{executable_path} %u"),
            executable_path,
            description: format!("URL:{}", scheme.display_name()),
        }
    }

    /// Return the platform-native registration summary string.
    pub fn platform_registration_target(&self, platform: Platform) -> String {
        match platform {
            Platform::Windows => format!(
                r"HKCU\{}\shell\open\command = {}",
                self.windows_registry_root, self.windows_command_value
            ),
            Platform::MacOs => format!("CFBundleURLSchemes: [{}]", self.macos_url_scheme_entry),
            Platform::Linux => format!("MimeType={}; Exec={}", self.linux_mime_type, self.linux_desktop_exec),
        }
    }
}

/// Build registration descriptors for both `csdm://` and `demostrike://`.
pub fn build_protocol_registrations(
    app_id: &str,
    executable_path: &str,
) -> Vec<ProtocolRegistrationDescriptor> {
    ProtocolScheme::ALL
        .iter()
        .map(|&scheme| ProtocolRegistrationDescriptor::new(scheme, app_id, executable_path))
        .collect()
}
