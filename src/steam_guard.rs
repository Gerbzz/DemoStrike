//! Active Steam account detection and fail-closed allowlist/denylist guard (Trap T-05).
//!
//! Adapted from `Gerbzz/csthrowback` (`src-tauri/src/steam.rs`, see `ATTRIBUTION.md`)
//! and upgraded per ADR-3 / Trap T-05 to fail closed:
//! - Requires an explicit pinned capture account (`required_steam_id64`).
//! - Enforces an explicit main-account denylist (`blocked_main_steam_id64`) first.
//! - Refuses launch whenever the active Steam user is unknown/logged-out, mismatched,
//!   or matches the blocked main SteamID64.
//!
//! DemoStrike never handles Steam credentials or switches accounts; switching is
//! always performed by the user inside the Steam client.

use crate::error::{AppError, AppResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Offset between a 32-bit Steam account ID and its SteamID64 (universe 1, individual).
pub const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAccount {
    pub account_id: u32,
    pub steam_id64: String,
    pub persona_name: Option<String>,
    pub steam_path: Option<PathBuf>,
}

impl SteamAccount {
    /// Returns `<SteamPath>/userdata/<account_id>/730/local/cfg` when `steam_path` is known.
    pub fn userdata_cs2_cfg_dir(&self) -> Option<PathBuf> {
        self.steam_path.as_ref().map(|root| {
            root.join("userdata")
                .join(self.account_id.to_string())
                .join("730")
                .join("local")
                .join("cfg")
        })
    }

    pub fn display_label(&self) -> String {
        match &self.persona_name {
            Some(name) if !name.trim().is_empty() => format!("{name} ({})", self.steam_id64),
            _ => self.steam_id64.clone(),
        }
    }
}

/// Fail-closed Steam capture account policy (ADR-3 / Trap T-05).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamAccountPolicy {
    /// Mandatory pinned capture account SteamID64. Launch is refused when unset or mismatched.
    pub required_steam_id64: Option<String>,
    /// Explicit main-account denylist SteamID64. Launch is unconditionally refused on match,
    /// even if `required_steam_id64` was misconfigured to the same ID.
    pub blocked_main_steam_id64: Option<String>,
}

impl SteamAccountPolicy {
    pub fn new(
        required_steam_id64: Option<String>,
        blocked_main_steam_id64: Option<String>,
    ) -> Self {
        Self {
            required_steam_id64,
            blocked_main_steam_id64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SteamStatus {
    /// The signed-in account, when Steam is running and logged in.
    pub account: Option<SteamAccount>,
    pub required_steam_id64: Option<String>,
    pub blocked_main_steam_id64: Option<String>,
    /// True if the active Steam account matches `blocked_main_steam_id64`.
    pub is_blocked_main: bool,
    /// True only when the fail-closed policy permits capture with the active account.
    pub matches: bool,
    /// Explanation when `matches` is false.
    pub rejection_reason: Option<String>,
}

/// Converts a non-zero 32-bit Steam `AccountID` into an individual universe-1 `SteamID64`.
pub fn steam_id64(account_id: u32) -> String {
    (STEAM_ID64_BASE + u64::from(account_id)).to_string()
}

/// Validates that `value` is a canonical 17-digit individual universe-1 `SteamID64`
/// with a non-zero 32-bit account ID (`76561197960265729..=76561202255233023`).
pub fn is_valid_individual_steam_id64(value: &str) -> bool {
    let trimmed = value.trim();
    if trimmed.len() != 17 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let Ok(parsed) = trimmed.parse::<u64>() else {
        return false;
    };
    parsed > STEAM_ID64_BASE && parsed <= STEAM_ID64_BASE + u64::from(u32::MAX)
}

/// Extracts a `REG_DWORD` value from `reg.exe query` output, e.g.
/// `    ActiveUser    REG_DWORD    0x1b2f9c3`.
pub fn parse_reg_dword(output: &str, value_name: &str) -> Option<u32> {
    output.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        (fields.next() == Some(value_name) && fields.next() == Some("REG_DWORD"))
            .then(|| fields.next())
            .flatten()
            .and_then(|raw| {
                if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
                    u32::from_str_radix(hex, 16).ok()
                } else {
                    raw.parse::<u32>().ok()
                }
            })
    })
}

/// Extracts a `REG_SZ` value from `reg.exe query` output.
pub fn parse_reg_sz(output: &str, value_name: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let trimmed = line.trim_start();
        let rest = trimmed.strip_prefix(value_name)?.trim_start();
        let rest = rest.strip_prefix("REG_SZ")?.trim();
        (!rest.is_empty()).then(|| rest.to_string())
    })
}

/// Finds the `PersonaName` for a `SteamID64` in Steam's `config/loginusers.vdf`.
pub fn persona_name_from_loginusers(loginusers: &str, id64: &str) -> Option<String> {
    let mut in_target = false;
    let mut depth = 0_i32;
    for line in loginusers.lines() {
        let trimmed = line.trim();
        if trimmed == "{" {
            depth += 1;
            continue;
        }
        if trimmed == "}" {
            depth -= 1;
            if in_target && depth <= 1 {
                in_target = false;
            }
            continue;
        }
        let mut tokens = trimmed.split('"').filter(|token| !token.trim().is_empty());
        let Some(key) = tokens.next().map(str::trim) else {
            continue;
        };
        match tokens.next() {
            None if depth == 1 => {
                in_target = key == id64;
            }
            Some(value) if in_target && depth == 2 && key.eq_ignore_ascii_case("PersonaName") => {
                return Some(value.to_string());
            }
            _ => {}
        }
    }
    None
}

#[cfg(windows)]
fn reg_query(key: &str, value: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let output = std::process::Command::new("reg.exe")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["query", key, "/v", value])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Reads the account the running Steam client is currently signed in with, if any.
#[cfg(windows)]
pub fn active_account() -> Option<SteamAccount> {
    let output = reg_query(r"HKCU\Software\Valve\Steam\ActiveProcess", "ActiveUser")?;
    let account_id = parse_reg_dword(&output, "ActiveUser").filter(|id| *id != 0)?;
    let id64 = steam_id64(account_id);
    let steam_path = reg_query(r"HKCU\Software\Valve\Steam", "SteamPath")
        .and_then(|out| parse_reg_sz(&out, "SteamPath"))
        .map(PathBuf::from);
    let persona_name = steam_path
        .as_deref()
        .and_then(|root| read_persona_from_steam_root(root, &id64));
    Some(SteamAccount {
        account_id,
        steam_id64: id64,
        persona_name,
        steam_path,
    })
}

pub fn read_persona_from_steam_root(steam_root: &Path, id64: &str) -> Option<String> {
    let contents =
        std::fs::read_to_string(steam_root.join("config").join("loginusers.vdf")).ok()?;
    persona_name_from_loginusers(&contents, id64)
}

#[cfg(not(windows))]
pub fn active_account() -> Option<SteamAccount> {
    None
}

/// Pure, deterministic fail-closed verification of an observed Steam account against `policy`.
///
/// Order of checks (Trap T-05):
/// 1. Validate `blocked_main_steam_id64` format if non-empty (malformed denylist fails closed).
/// 2. Require a valid, non-empty `required_steam_id64` allowlist (missing allowlist fails closed).
/// 3. Reject policy self-contradiction (`required_steam_id64 == blocked_main_steam_id64`).
/// 4. Require a known signed-in `active` Steam account (`None` / unknown fails closed).
/// 5. Reject immediately if `active.steam_id64` matches `blocked_main_steam_id64`.
/// 6. Reject if `active.steam_id64` does not match `required_steam_id64`.
pub fn verify_capture_account(
    policy: &SteamAccountPolicy,
    active: Option<&SteamAccount>,
) -> AppResult<SteamAccount> {
    let blocked = match policy.blocked_main_steam_id64.as_deref().map(str::trim) {
        None | Some("") => None,
        Some(candidate) => {
            if !is_valid_individual_steam_id64(candidate) {
                return Err(AppError::Render(format!(
                    "blocked_main_steam_id64 ({candidate:?}) is not a valid 17-digit SteamID64; refusing capture launch fail-closed."
                )));
            }
            Some(candidate)
        }
    };

    // Even before validating allowlist configuration, if the active account is known
    // and matches the blocked main account, report the main-account block explicitly.
    if let (Some(blocked_id), Some(account)) = (blocked, active) {
        if account.steam_id64.trim() == blocked_id {
            return Err(AppError::Render(format!(
                "Refusing capture launch: Steam is signed in with blocked main account {} (T-05). Switch Steam to your dedicated capture account before launching HLAE.",
                account.display_label()
            )));
        }
    }

    let required = match policy.required_steam_id64.as_deref().map(str::trim) {
        None | Some("") => {
            return Err(AppError::Render(
                "Capture account allowlist (required_steam_id64) is not configured; DemoStrike fails closed unless a dedicated capture SteamID64 is pinned (T-05)."
                    .into(),
            ));
        }
        Some(candidate) => {
            if !is_valid_individual_steam_id64(candidate) {
                return Err(AppError::Render(format!(
                    "required_steam_id64 ({candidate:?}) is not a valid 17-digit SteamID64; refusing capture launch fail-closed."
                )));
            }
            candidate
        }
    };

    if blocked == Some(required) {
        return Err(AppError::Render(format!(
            "Invalid Steam guard policy: required_steam_id64 ({required}) matches blocked_main_steam_id64; main account can never be used for HLAE capture (T-05)."
        )));
    }

    let account = active.ok_or_else(|| {
        AppError::Render(
            "Steam is not running or no active Steam account could be verified. Start Steam and sign in with your dedicated capture account before launching capture (T-05)."
                .into(),
        )
    })?;

    if !is_valid_individual_steam_id64(&account.steam_id64) || account.account_id == 0 {
        return Err(AppError::Render(
            "Active Steam session reported an invalid or logged-out SteamID64; refusing capture launch fail-closed (T-05)."
                .into(),
        ));
    }

    if account.steam_id64.trim() != required {
        return Err(AppError::Render(format!(
            "Steam is signed in as {}, but DemoStrike is pinned to capture account {required} (T-05). Switch accounts in Steam (Steam menu -> Change Account) before launching capture.",
            account.display_label()
        )));
    }

    Ok(account.clone())
}

/// Inspects the live Windows Steam client and enforces `policy` fail-closed.
pub fn ensure_capture_account(policy: &SteamAccountPolicy) -> AppResult<SteamAccount> {
    let active = active_account();
    verify_capture_account(policy, active.as_ref())
}

/// Computes non-throwing status details for UI preflight display from a known `account` snapshot.
pub fn status_for_account(
    policy: &SteamAccountPolicy,
    account: Option<SteamAccount>,
) -> SteamStatus {
    let blocked_norm = policy
        .blocked_main_steam_id64
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);
    let required_norm = policy
        .required_steam_id64
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned);

    let is_blocked_main = match (&blocked_norm, &account) {
        (Some(blocked), Some(acc)) => acc.steam_id64.trim() == blocked,
        _ => false,
    };

    match verify_capture_account(policy, account.as_ref()) {
        Ok(_) => SteamStatus {
            account,
            required_steam_id64: required_norm,
            blocked_main_steam_id64: blocked_norm,
            is_blocked_main: false,
            matches: true,
            rejection_reason: None,
        },
        Err(err) => SteamStatus {
            account,
            required_steam_id64: required_norm,
            blocked_main_steam_id64: blocked_norm,
            is_blocked_main,
            matches: false,
            rejection_reason: Some(err.to_string()),
        },
    }
}

/// Inspects the live Windows Steam client and returns a `SteamStatus` snapshot.
pub fn status(policy: &SteamAccountPolicy) -> SteamStatus {
    status_for_account(policy, active_account())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNTHETIC_MAIN_ACCOUNT_ID: u32 = 10_000_001;
    const SYNTHETIC_MAIN_ID64: &str = "76561197970265729";
    const SYNTHETIC_CAPTURE_ACCOUNT_ID: u32 = 123_456_789;
    const SYNTHETIC_CAPTURE_ID64: &str = "76561198083722517";
    const SYNTHETIC_OTHER_ACCOUNT_ID: u32 = 222_333_444;
    const SYNTHETIC_OTHER_ID64: &str = "76561198182599172";

    fn sample_account(account_id: u32, persona: Option<&str>) -> SteamAccount {
        SteamAccount {
            account_id,
            steam_id64: steam_id64(account_id),
            persona_name: persona.map(ToOwned::to_owned),
            steam_path: Some(PathBuf::from(r"C:\SyntheticSteam")),
        }
    }

    #[test]
    fn account_id_converts_to_steam_id64_and_validates_bounds() {
        assert_eq!(steam_id64(1), "76561197960265729");
        assert_eq!(steam_id64(SYNTHETIC_MAIN_ACCOUNT_ID), SYNTHETIC_MAIN_ID64);
        assert_eq!(
            steam_id64(SYNTHETIC_CAPTURE_ACCOUNT_ID),
            SYNTHETIC_CAPTURE_ID64
        );
        assert_eq!(steam_id64(SYNTHETIC_OTHER_ACCOUNT_ID), SYNTHETIC_OTHER_ID64);

        assert!(is_valid_individual_steam_id64(SYNTHETIC_CAPTURE_ID64));
        // Base itself (AccountID == 0) is logged-out / invalid.
        assert!(!is_valid_individual_steam_id64("76561197960265728"));
        assert!(!is_valid_individual_steam_id64("12345"));
        assert!(!is_valid_individual_steam_id64("not-a-steam-id64!"));
    }

    #[test]
    fn parses_registry_active_user_and_steam_path() {
        let output = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\\ActiveProcess\r\n    ActiveUser    REG_DWORD    0x75bcd15\r\n\r\n";
        assert_eq!(
            parse_reg_dword(output, "ActiveUser"),
            Some(SYNTHETIC_CAPTURE_ACCOUNT_ID)
        );

        let logged_out = "    ActiveUser    REG_DWORD    0x0\r\n";
        assert_eq!(parse_reg_dword(logged_out, "ActiveUser"), Some(0));

        let path_out = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    c:/program files (x86)/steam\r\n";
        assert_eq!(
            parse_reg_sz(path_out, "SteamPath"),
            Some("c:/program files (x86)/steam".into())
        );
    }

    #[test]
    fn extracts_persona_name_from_loginusers_vdf_even_with_nested_blocks() {
        let vdf = format!(
            r#"
"users"
{{
    "{SYNTHETIC_MAIN_ID64}"
    {{
        "AccountName"        "mainlogin"
        "NestedMetadata"
        {{
            "PersonaName"    "WrongNestedName"
        }}
        "PersonaName"        "Protected Main"
        "MostRecent"         "0"
    }}
    "{SYNTHETIC_CAPTURE_ID64}"
    {{
        "AccountName"        "capturelogin"
        "PersonaName"        "Dedicated Capture"
        "MostRecent"         "1"
    }}
}}
"#
        );

        assert_eq!(
            persona_name_from_loginusers(&vdf, SYNTHETIC_MAIN_ID64),
            Some("Protected Main".into())
        );
        assert_eq!(
            persona_name_from_loginusers(&vdf, SYNTHETIC_CAPTURE_ID64),
            Some("Dedicated Capture".into())
        );
        assert_eq!(
            persona_name_from_loginusers(&vdf, SYNTHETIC_OTHER_ID64),
            None
        );
    }

    #[test]
    fn unconfigured_allowlist_fails_closed() {
        let policy = SteamAccountPolicy::default();
        let active = sample_account(SYNTHETIC_CAPTURE_ACCOUNT_ID, Some("Capture"));
        let err = verify_capture_account(&policy, Some(&active)).unwrap_err();
        assert!(
            err.to_string().contains("required_steam_id64")
                && err.to_string().contains("fails closed"),
            "unexpected error: {err}"
        );

        let st = status_for_account(&policy, Some(active));
        assert!(!st.matches);
        assert!(st.rejection_reason.is_some());
    }

    #[test]
    fn unknown_or_logged_out_steam_account_fails_closed() {
        let policy = SteamAccountPolicy::new(
            Some(SYNTHETIC_CAPTURE_ID64.into()),
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        let err = verify_capture_account(&policy, None).unwrap_err();
        assert!(
            err.to_string().contains("Steam is not running"),
            "unexpected error: {err}"
        );
        let st = status_for_account(&policy, None);
        assert!(!st.matches);
    }

    #[test]
    fn blocked_main_account_is_unconditionally_refused_even_if_allowlist_misconfigured() {
        let main_acc = sample_account(SYNTHETIC_MAIN_ACCOUNT_ID, Some("Protected Main"));

        // Standard configuration: capture account required, main account blocked.
        let policy = SteamAccountPolicy::new(
            Some(SYNTHETIC_CAPTURE_ID64.into()),
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        let err = verify_capture_account(&policy, Some(&main_acc)).unwrap_err();
        assert!(
            err.to_string().contains("blocked main account"),
            "unexpected error: {err}"
        );
        let st = status_for_account(&policy, Some(main_acc.clone()));
        assert!(!st.matches);
        assert!(st.is_blocked_main);

        // Misconfiguration: someone accidentally pasted main ID into required_steam_id64 too.
        let contradictory = SteamAccountPolicy::new(
            Some(SYNTHETIC_MAIN_ID64.into()),
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        let err2 = verify_capture_account(&contradictory, Some(&main_acc)).unwrap_err();
        assert!(
            err2.to_string().contains("blocked main account"),
            "denylist must win over allowlist: {err2}"
        );

        // Even if another account is signed in, a contradictory policy is rejected.
        let capture_acc = sample_account(SYNTHETIC_CAPTURE_ACCOUNT_ID, Some("Dedicated Capture"));
        let err3 = verify_capture_account(&contradictory, Some(&capture_acc)).unwrap_err();
        assert!(
            err3.to_string().contains("matches blocked_main_steam_id64"),
            "unexpected error: {err3}"
        );
    }

    #[test]
    fn malformed_blocked_or_required_steam_id_fails_closed() {
        let capture_acc = sample_account(SYNTHETIC_CAPTURE_ACCOUNT_ID, Some("Dedicated Capture"));
        let bad_blocked = SteamAccountPolicy::new(
            Some(SYNTHETIC_CAPTURE_ID64.into()),
            Some("7656-corrupted".into()),
        );
        assert!(verify_capture_account(&bad_blocked, Some(&capture_acc)).is_err());

        let bad_required = SteamAccountPolicy::new(
            Some("76561197960265728".into()), // AccountID 0
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        assert!(verify_capture_account(&bad_required, Some(&capture_acc)).is_err());
    }

    #[test]
    fn mismatched_unblocked_account_is_refused_with_switch_guidance() {
        let policy = SteamAccountPolicy::new(
            Some(SYNTHETIC_CAPTURE_ID64.into()),
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        let other = sample_account(SYNTHETIC_OTHER_ACCOUNT_ID, Some("Alt Account"));
        let err = verify_capture_account(&policy, Some(&other)).unwrap_err();
        assert!(
            err.to_string().contains("Alt Account")
                && err.to_string().contains(SYNTHETIC_CAPTURE_ID64)
                && err.to_string().contains("Switch accounts in Steam"),
            "unexpected error: {err}"
        );
        let st = status_for_account(&policy, Some(other));
        assert!(!st.matches);
        assert!(!st.is_blocked_main);
    }

    #[test]
    fn matching_pinned_capture_account_succeeds_and_resolves_userdata_cfg_dir() {
        let policy = SteamAccountPolicy::new(
            Some(SYNTHETIC_CAPTURE_ID64.into()),
            Some(SYNTHETIC_MAIN_ID64.into()),
        );
        let capture_acc = sample_account(SYNTHETIC_CAPTURE_ACCOUNT_ID, Some("Dedicated Capture"));
        let verified = verify_capture_account(&policy, Some(&capture_acc)).unwrap();
        assert_eq!(verified.steam_id64, SYNTHETIC_CAPTURE_ID64);
        assert_eq!(
            verified.userdata_cs2_cfg_dir(),
            Some(
                PathBuf::from(r"C:\SyntheticSteam")
                    .join("userdata")
                    .join(SYNTHETIC_CAPTURE_ACCOUNT_ID.to_string())
                    .join("730")
                    .join("local")
                    .join("cfg")
            )
        );
        let st = status_for_account(&policy, Some(capture_acc));
        assert!(st.matches);
        assert!(!st.is_blocked_main);
        assert!(st.rejection_reason.is_none());
    }
}
