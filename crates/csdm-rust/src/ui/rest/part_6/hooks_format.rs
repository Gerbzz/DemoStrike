//! Pure-Rust ports of formatting, CSS subscription, and translation hooks (13 upstream files):
//! - `src/ui/hooks/use-boolean-to-human.ts`
//! - `src/ui/hooks/use-css-variable-value.ts`
//! - `src/ui/hooks/use-format-date.ts`
//! - `src/ui/hooks/use-format-money.ts`
//! - `src/ui/hooks/use-format-time-to-damage.ts`
//! - `src/ui/hooks/use-game-options.ts`
//! - `src/ui/hooks/use-get-game-mode-translation.ts`
//! - `src/ui/hooks/use-get-rank-name.ts`
//! - `src/ui/hooks/use-get-rank-tier-name.ts`
//! - `src/ui/hooks/use-seconds-to-formatted-minutes.ts`
//! - `src/ui/hooks/use-translate-economy-ban.ts`
//! - `src/ui/hooks/use-translate-team-number.ts`
//! - `src/ui/hooks/use-unix-timestamp-to-humanized-date.ts`

use super::shared::{get_css_variable_value, get_game_name};
use super::types::{
    CompetitiveRank, CssVariableStore, EconomyBan, Game, GameMode, LocaleKind, Part6Error,
    SelectOption, TeamNumber, UiDateSettings, unix_timestamp_to_date,
};
use chrono::{DateTime, FixedOffset, Timelike, Utc};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-boolean-to-human.ts
pub const fn format_boolean_human(value: bool, locale: LocaleKind) -> &'static str {
    match (value, locale) {
        (true, LocaleKind::French) => "Oui",
        (false, LocaleKind::French) => "Non",
        (true, LocaleKind::English) => "Yes",
        (false, LocaleKind::English) => "No",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-css-variable-value.ts
/// Reactive CSS variable snapshot mirroring `useSyncExternalStore` + `MutationObserver`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CssVariableSubscription {
    pub variable_name: String,
    pub observed_revision: u64,
    pub snapshot: String,
}

impl CssVariableSubscription {
    pub fn subscribe(store: &CssVariableStore, variable_name: impl Into<String>) -> Self {
        let name = variable_name.into();
        let snapshot = get_css_variable_value(store, &name);
        Self {
            variable_name: name,
            observed_revision: store.revision,
            snapshot,
        }
    }

    /// Refreshes the cached snapshot if the root element's theme revision changed.
    /// Returns `true` if subscribers should re-render.
    pub fn sync(&mut self, store: &CssVariableStore) -> bool {
        if store.revision == self.observed_revision {
            return false;
        }
        self.observed_revision = store.revision;
        let next = get_css_variable_value(store, &self.variable_name);
        let changed = next != self.snapshot;
        self.snapshot = next;
        changed
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-date.ts
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormattedDateResult {
    pub formatted: String,
    pub used_fallback: bool,
    pub warning: Option<String>,
}

/// Formats a UTC timestamp using `UiDateSettings` (supporting custom `date-fns`-style tokens
/// with fallback to a default numeric format on invalid patterns).
pub fn format_date_with_settings(
    datetime: DateTime<Utc>,
    settings: &UiDateSettings,
) -> FormattedDateResult {
    let adjusted = apply_optional_timezone(datetime, settings.date_timezone.as_deref());
    if let Some(custom_format) = settings.date_format.as_deref() {
        match format_date_fns_pattern(&adjusted, custom_format) {
            Ok(formatted) => {
                return FormattedDateResult {
                    formatted,
                    used_fallback: false,
                    warning: None,
                };
            }
            Err(err) => {
                let fallback = default_intl_datetime(&adjusted, &settings.locale);
                return FormattedDateResult {
                    formatted: fallback,
                    used_fallback: true,
                    warning: Some(err.to_string()),
                };
            }
        }
    }

    FormattedDateResult {
        formatted: default_intl_datetime(&adjusted, &settings.locale),
        used_fallback: false,
        warning: None,
    }
}

/// Parses an RFC 3339 date string or returns `Part6Error::InvalidDate`.
pub fn format_date_str_with_settings(
    date_str: &str,
    settings: &UiDateSettings,
) -> Result<FormattedDateResult, Part6Error> {
    let dt = DateTime::parse_from_rfc3339(date_str)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|_| Part6Error::InvalidDate(date_str.to_string()))?;
    Ok(format_date_with_settings(dt, settings))
}

fn apply_optional_timezone(datetime: DateTime<Utc>, timezone: Option<&str>) -> DateTime<FixedOffset> {
    let offset = match timezone.map(str::trim) {
        None | Some("") | Some("UTC") | Some("Etc/UTC") | Some("Z") => {
            FixedOffset::east_opt(0).expect("UTC offset valid")
        }
        Some(tz) => parse_fixed_offset(tz).unwrap_or_else(|| FixedOffset::east_opt(0).expect("UTC offset valid")),
    };
    datetime.with_timezone(&offset)
}

fn parse_fixed_offset(tz: &str) -> Option<FixedOffset> {
    // Accepts "+HH:MM", "-HH:MM", "+HHMM", "-HHMM", "UTC+2", "UTC-05:30"
    let stripped = tz
        .strip_prefix("UTC")
        .or_else(|| tz.strip_prefix("GMT"))
        .unwrap_or(tz);
    let (sign, rest) = if let Some(r) = stripped.strip_prefix('+') {
        (1i32, r)
    } else if let Some(r) = stripped.strip_prefix('-') {
        (-1i32, r)
    } else {
        return None;
    };

    let (hours_str, mins_str) = if let Some((h, m)) = rest.split_once(':') {
        (h, m)
    } else if rest.len() == 4 {
        rest.split_at(2)
    } else {
        (rest, "0")
    };

    let hours: i32 = hours_str.parse().ok()?;
    let mins: i32 = mins_str.parse().ok()?;
    if !(0..=23).contains(&hours) || !(0..=59).contains(&mins) {
        return None;
    }
    FixedOffset::east_opt(sign * (hours * 3600 + mins * 60))
}

fn default_intl_datetime(dt: &DateTime<FixedOffset>, locale: &str) -> String {
    match LocaleKind::from_locale_tag(locale) {
        LocaleKind::French => dt.format("%d/%m/%Y %H:%M:%S").to_string(),
        LocaleKind::English => {
            let (is_pm, hour12) = dt.hour12();
            let suffix = if is_pm { "PM" } else { "AM" };
            format!(
                "{}, {}:{:02}:{:02} {}",
                dt.format("%-m/%-d/%Y"),
                hour12,
                dt.minute(),
                dt.second(),
                suffix
            )
        }
    }
}

fn format_date_fns_pattern(dt: &DateTime<FixedOffset>, pattern: &str) -> Result<String, Part6Error> {
    if pattern.is_empty() {
        return Err(Part6Error::InvalidDateFormat(pattern.to_string()));
    }
    let chars: Vec<char> = pattern.chars().collect();
    let mut out = String::new();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch == '\'' {
            i += 1;
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\'' {
                    if i + 1 < chars.len() && chars[i + 1] == '\'' {
                        out.push('\'');
                        i += 2;
                    } else {
                        i += 1;
                        closed = true;
                        break;
                    }
                } else {
                    out.push(chars[i]);
                    i += 1;
                }
            }
            if !closed {
                return Err(Part6Error::InvalidDateFormat(pattern.to_string()));
            }
            continue;
        }

        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i] == ch {
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            match token.as_str() {
                "yyyy" => out.push_str(&dt.format("%Y").to_string()),
                "yy" => out.push_str(&dt.format("%y").to_string()),
                "MM" => out.push_str(&dt.format("%m").to_string()),
                "M" => out.push_str(&dt.format("%-m").to_string()),
                "dd" => out.push_str(&dt.format("%d").to_string()),
                "d" => out.push_str(&dt.format("%-d").to_string()),
                "HH" => out.push_str(&dt.format("%H").to_string()),
                "H" => out.push_str(&dt.format("%-H").to_string()),
                "mm" => out.push_str(&dt.format("%M").to_string()),
                "m" => out.push_str(&dt.format("%-M").to_string()),
                "ss" => out.push_str(&dt.format("%S").to_string()),
                "s" => out.push_str(&dt.format("%-S").to_string()),
                "a" => out.push_str(if dt.hour() < 12 { "AM" } else { "PM" }),
                _ => return Err(Part6Error::InvalidDateFormat(pattern.to_string())),
            }
        } else {
            out.push(ch);
            i += 1;
        }
    }

    Ok(out)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-money.ts
/// Formats an integer/float dollar amount with 0 decimal digits and narrow `$` symbol.
pub fn format_money(amount: f64, locale: &str) -> String {
    let rounded = amount.round() as i64;
    let abs = rounded.unsigned_abs();
    let grouped = format_grouped_uint(abs, LocaleKind::from_locale_tag(locale));
    let sign = if rounded < 0 { "-" } else { "" };
    match LocaleKind::from_locale_tag(locale) {
        LocaleKind::French => format!("{sign}{grouped}\u{00a0}$"),
        LocaleKind::English => format!("{sign}${grouped}"),
    }
}

fn format_grouped_uint(value: u64, locale: LocaleKind) -> String {
    let sep = match locale {
        LocaleKind::French => "\u{202f}",
        LocaleKind::English => ",",
    };
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(sep);
        }
        out.push(ch);
    }
    out
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-format-time-to-damage.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatTimeToDamageOptions {
    pub show_unit: bool,
}

impl Default for FormatTimeToDamageOptions {
    fn default() -> Self {
        Self { show_unit: true }
    }
}

/// Formats time-to-damage in milliseconds, returning `"-"` for `None`.
pub fn format_time_to_damage(
    milliseconds: Option<f64>,
    locale: &str,
    options: FormatTimeToDamageOptions,
) -> String {
    let Some(ms) = milliseconds else {
        return "-".to_string();
    };
    let rounded = ms.round() as i64;
    let sign = if rounded < 0 { "-" } else { "" };
    let grouped = format_grouped_uint(rounded.unsigned_abs(), LocaleKind::from_locale_tag(locale));
    if options.show_unit {
        format!("{sign}{grouped} ms")
    } else {
        format!("{sign}{grouped}")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-game-options.ts
pub fn use_game_options(include_cs2_limited_test: bool) -> Vec<SelectOption<Game>> {
    let mut options = vec![
        SelectOption {
            value: Game::Cs2,
            label: get_game_name(Game::Cs2).to_string(),
        },
        SelectOption {
            value: Game::Csgo,
            label: get_game_name(Game::Csgo).to_string(),
        },
    ];
    if include_cs2_limited_test {
        options.push(SelectOption {
            value: Game::Cs2Lt,
            label: get_game_name(Game::Cs2Lt).to_string(),
        });
    }
    options
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-game-mode-translation.ts
pub const fn get_game_mode_translation(game_mode: GameMode) -> &'static str {
    match game_mode {
        GameMode::Premier => "Premier",
        GameMode::Competitive => "Competitive 5v5",
        GameMode::Scrimmage5V5 => "Scrimmage 5v5",
        GameMode::Scrimmage2V2 => "Scrimmage 2v2",
        GameMode::Casual => "Casual",
        GameMode::CoOperative => "Co-Operative",
        GameMode::CoOperativeMission => "Co-Operative Mission",
        GameMode::Custom => "Custom",
        GameMode::Deathmatch => "Deathmatch",
        GameMode::GunGameBomb => "Arms Race Bomb",
        GameMode::GunGameProgressive => "Arms Race",
        GameMode::Skirmish => "Skirmish",
        GameMode::Survival => "Survival",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-rank-name.ts
pub const fn get_rank_name(rank: CompetitiveRank) -> &'static str {
    match rank {
        CompetitiveRank::SilverI => "Silver I",
        CompetitiveRank::SilverII => "Silver II",
        CompetitiveRank::SilverIII => "Silver III",
        CompetitiveRank::SilverIV => "Silver IV",
        CompetitiveRank::SilverElite => "Silver Elite",
        CompetitiveRank::SilverEliteMaster => "Silver Elite Master",
        CompetitiveRank::GoldNovaI => "Gold Nova I",
        CompetitiveRank::GoldNovaII => "Gold Nova II",
        CompetitiveRank::GoldNovaIII => "Gold Nova III",
        CompetitiveRank::GoldNovaMaster => "Gold Nova Master",
        CompetitiveRank::MasterGuardianI => "Master Guardian I",
        CompetitiveRank::MasterGuardianII => "Master Guardian II",
        CompetitiveRank::MasterGuardianElite => "Master Guardian Elite",
        CompetitiveRank::DistinguishedMasterGuardian => "Distinguished Master Guardian",
        CompetitiveRank::LegendaryEagle => "Legendary Eagle",
        CompetitiveRank::LegendaryEagleMaster => "Legendary Eagle Master",
        CompetitiveRank::SupremeMasterFirstClass => "Supreme Master First Class",
        CompetitiveRank::GlobalElite => "The Global Elite",
        CompetitiveRank::Unknown => "Not ranked",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-get-rank-tier-name.ts
pub fn get_rank_tier_name(tier: i32) -> String {
    if tier == CompetitiveRank::Unknown as i32 {
        "Not ranked".to_string()
    } else {
        format!("Tier {tier}")
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-seconds-to-formatted-minutes.ts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MinuteUnitDisplay {
    Short,
    Long,
    Narrow,
}

pub fn seconds_to_formatted_minutes(seconds: f64, display: MinuteUnitDisplay) -> String {
    let minutes = (seconds / 60.0).round() as i64;
    match display {
        MinuteUnitDisplay::Short => format!("{minutes} min"),
        MinuteUnitDisplay::Narrow => format!("{minutes}m"),
        MinuteUnitDisplay::Long => {
            if minutes.abs() == 1 {
                format!("{minutes} minute")
            } else {
                format!("{minutes} minutes")
            }
        }
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-translate-economy-ban.ts
pub const fn translate_economy_ban(ban: EconomyBan) -> &'static str {
    match ban {
        EconomyBan::None => "None",
        EconomyBan::Probation => "Probation",
        EconomyBan::Banned => "Banned",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-translate-team-number.ts
pub const fn translate_team_number(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::Ct => "CT",
        TeamNumber::T => "T",
        TeamNumber::Spectator => "SPEC",
        TeamNumber::Unassigned => "Unassigned",
    }
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/hooks/use-unix-timestamp-to-humanized-date.ts
/// Converts a Unix timestamp (seconds) to a compact localized date/time string
/// (`year: '2-digit', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric'`).
pub fn unix_timestamp_to_humanized_date(unix_timestamp_secs: i64, locale: &str) -> Option<String> {
    let dt = unix_timestamp_to_date(unix_timestamp_secs)?;
    let formatted = match LocaleKind::from_locale_tag(locale) {
        LocaleKind::French => dt.format("%d/%m/%y %H:%M").to_string(),
        LocaleKind::English => {
            let (is_pm, hour12) = dt.hour12();
            let suffix = if is_pm { "PM" } else { "AM" };
            format!(
                "{}, {}:{:02} {}",
                dt.format("%-m/%-d/%y"),
                hour12,
                dt.minute(),
                suffix
            )
        }
    };
    Some(formatted)
}
