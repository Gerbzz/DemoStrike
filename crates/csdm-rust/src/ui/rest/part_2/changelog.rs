// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/changelog/changelog-dialog.tsx

//! Changelog dialog state, directive styling metadata, and pure-Rust markdown preprocessing.

use serde::{Deserialize, Serialize};

use super::types::{Part2Error, Status};

/// Upstream changelog MDX URL fetched by `ChangelogDialog`.
pub const CHANGELOG_URL: &str =
    "https://raw.githubusercontent.com/akiver/cs-demo-manager.com/refs/heads/main/src/pages/changelog.mdx";
/// Upstream User-Agent header.
pub const CHANGELOG_USER_AGENT: &str = "CS:DM";
/// Upstream website URL linked in the dialog footer.
pub const CHANGELOG_WEBSITE_URL: &str = "https://cs-demo-manager.com";

/// Container directive styling kinds handled by `directiveStylingPlugin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DirectiveKind {
    Warning,
    Info,
    Danger,
}

/// Mirrors `directiveStylingPlugin` class assignment (`['directive', kind]`).
pub const fn directive_class_names(kind: DirectiveKind) -> &'static [&'static str] {
    match kind {
        DirectiveKind::Warning => &["directive", "warning"],
        DirectiveKind::Info => &["directive", "info"],
        DirectiveKind::Danger => &["directive", "danger"],
    }
}

/// Maps a directive name string to its `DirectiveKind`.
pub fn parse_directive_kind(name: &str) -> Option<DirectiveKind> {
    match name {
        "warning" => Some(DirectiveKind::Warning),
        "info" => Some(DirectiveKind::Info),
        "danger" => Some(DirectiveKind::Danger),
        _ => None,
    }
}

/// Removes `d.d.d` semver occurrences matching `/\d+\.\d+\.\d+/g`.
fn strip_semver_triples(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            let mut cursor = i;
            let mut matched = true;
            for part in 0..3 {
                let d_start = cursor;
                while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
                    cursor += 1;
                }
                if cursor == d_start {
                    matched = false;
                    break;
                }
                if part < 2 {
                    if cursor < bytes.len() && bytes[cursor] == b'.' {
                        cursor += 1;
                    } else {
                        matched = false;
                        break;
                    }
                }
            }
            if matched {
                i = cursor;
                continue;
            }
            out.push_str(&input[start..start + 1]);
            i = start + 1;
        } else {
            let ch = input[i..].chars().next().expect("valid UTF-8 char");
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    out
}

/// Removes directive blocks matching `/:::[\w-]+\n([\s\S]*?):::/g`.
fn strip_directive_blocks(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(open_idx) = rest.find(":::") {
        let after_open = &rest[open_idx + 3..];
        if let Some(nl_idx) = after_open.find('\n') {
            let name = &after_open[..nl_idx];
            let valid_name = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
            if valid_name {
                let body = &after_open[nl_idx + 1..];
                if let Some(close_idx) = body.find(":::") {
                    out.push_str(&rest[..open_idx]);
                    rest = &body[close_idx + 3..];
                    continue;
                }
            }
        }
        out.push_str(&rest[..open_idx + 3]);
        rest = after_open;
    }

    out.push_str(rest);
    out
}

/// Rewrites relative markdown links `](/path)` to `](https://cs-demo-manager.com/path)`.
fn absolutize_relative_links(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(idx) = rest.find("](/") {
        out.push_str(&rest[..idx + 2]);
        let after = &rest[idx + 2..];
        if let Some(close_idx) = after.find(')') {
            let path = &after[..close_idx];
            out.push_str(CHANGELOG_WEBSITE_URL);
            out.push_str(path);
            out.push(')');
            rest = &after[close_idx + 1..];
        } else {
            rest = after;
        }
    }

    out.push_str(rest);
    out
}

/// Extracts and preprocesses the latest v3 changelog section mirroring `ChangelogDialog`.
pub fn extract_latest_v3_changelog_markdown(raw_mdx: &str) -> Result<String, Part2Error> {
    let latest = raw_mdx
        .split("## v")
        .find(|version| {
            let trimmed = version.trim();
            !trimmed.is_empty() && trimmed.starts_with('3')
        })
        .ok_or(Part2Error::ChangelogNoVersionsFound)?;

    let no_versions = strip_semver_triples(latest);
    let no_directives = strip_directive_blocks(&no_versions);
    Ok(absolutize_relative_links(&no_directives))
}

/// State model for `ChangelogDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangelogDialogState {
    pub status: Status,
    pub html: String,
    pub error_message: Option<String>,
}

impl Default for ChangelogDialogState {
    fn default() -> Self {
        Self::loading()
    }
}

impl ChangelogDialogState {
    pub fn loading() -> Self {
        Self {
            status: Status::Loading,
            html: String::new(),
            error_message: None,
        }
    }

    pub fn loaded(html: impl Into<String>) -> Self {
        Self {
            status: Status::Success,
            html: html.into(),
            error_message: None,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            status: Status::Error,
            html: String::new(),
            error_message: Some(message.into()),
        }
    }
}

/// Render branch for the changelog dialog body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ChangelogBodyView {
    Loading { spinner_size_px: u32 },
    Error { message: &'static str },
    Html { html: String },
}

/// Full view model descriptor for `ChangelogDialog`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangelogDialogViewModel {
    pub title: String,
    pub max_width_px: u32,
    pub body: ChangelogBodyView,
    pub show_donate: bool,
    pub website_url: &'static str,
    pub website_label: &'static str,
}

/// Builds `ChangelogDialog` view model from current state and app version.
pub fn build_changelog_dialog_view(
    app_version: &str,
    state: &ChangelogDialogState,
) -> ChangelogDialogViewModel {
    let body = match state.status {
        Status::Idle | Status::Loading => ChangelogBodyView::Loading {
            spinner_size_px: 48,
        },
        Status::Error => ChangelogBodyView::Error {
            message: "Failed to load changelog.",
        },
        Status::Success => ChangelogBodyView::Html {
            html: state.html.clone(),
        },
    };

    ChangelogDialogViewModel {
        title: format!("Changelog version {app_version}"),
        max_width_px: 700,
        body,
        show_donate: true,
        website_url: CHANGELOG_WEBSITE_URL,
        website_label: "Visit website",
    }
}
