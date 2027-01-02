// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/maps-stats.tsx
//! Pure-Rust formatting, math, color, route, and validation helpers matching
//! upstream CS Demo Manager utilities referenced by `ui/components/part_3`.

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};

use super::types::{PlayerColor, TeamNumber, UiComponentError};

/// Mirrors `csdm/common/math/round-number.ts`.
pub fn round_number(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }

    match places {
        None => js_math_round(number),
        Some(p) if p <= 0 => js_math_round(number),
        Some(p) => {
            let precision = 10_f64.powi(p);
            js_math_round((number + f64::EPSILON) * precision) / precision
        }
    }
}

/// JavaScript `Math.round` semantics (ties toward +infinity).
fn js_math_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Mirrors `csdm/common/math/round-number-percentage.ts`.
pub fn round_number_percentage(number: f64, places: Option<i32>) -> f64 {
    if number.is_nan() {
        return 0.0;
    }
    round_number(number * 100.0, places)
}

/// Computes a safe percentage `round_number((num / den) * 100.0, places)`,
/// returning `0.0` when `den == 0` or the ratio is NaN.
pub fn safe_percent(numerator: u32, denominator: u32, places: i32) -> f64 {
    if denominator == 0 {
        return 0.0;
    }
    round_number((f64::from(numerator) / f64::from(denominator)) * 100.0, Some(places))
}

/// Mirrors `csdm/common/math/sum-by.ts`.
pub fn sum_by<T, F>(items: &[T], mut get_value: F) -> f64
where
    F: FnMut(&T) -> f64,
{
    items.iter().fold(0.0, |acc, item| acc + get_value(item))
}

/// Integer sum variant avoiding floating-point conversion for counts.
pub fn sum_by_u32<T, F>(items: &[T], mut get_value: F) -> u32
where
    F: FnMut(&T) -> u32,
{
    items.iter().fold(0_u32, |acc, item| acc.saturating_add(get_value(item)))
}

/// Mirrors `csdm/common/string/is-empty-string.ts` (`isBlankString`).
pub fn is_blank_string(value: &str) -> bool {
    !value.chars().any(|ch| !ch.is_whitespace())
}

/// Mirrors `csdm/ui/shared/get-premier-rank-tier.ts`.
pub fn get_premier_rank_tier(rank: i32) -> u8 {
    let remapped = (f64::from(rank) / 1000.0 / 5.0).floor() as i32;
    remapped.clamp(0, 6) as u8
}

/// Mirrors `csdm/ui/shared/colors.ts` (`hexToRgb`).
pub fn hex_to_rgb(hex: &str) -> Result<(u8, u8, u8), UiComponentError> {
    if hex.len() != 7 || !hex.starts_with('#') {
        return Err(UiComponentError::InvalidHexColor(hex.to_string()));
    }
    let parse_channel = |slice: &str| {
        u8::from_str_radix(slice, 16)
            .map_err(|_| UiComponentError::InvalidHexColor(hex.to_string()))
    };
    let r = parse_channel(&hex[1..3])?;
    let g = parse_channel(&hex[3..5])?;
    let b = parse_channel(&hex[5..7])?;
    Ok((r, g, b))
}

/// Mirrors `csdm/ui/shared/colors.ts` (`hexToRgba`).
pub fn hex_to_rgba(hex: &str, alpha: f64) -> Result<String, UiComponentError> {
    let (r, g, b) = hex_to_rgb(hex)?;
    Ok(format!("rgba({r}, {g}, {b}, {alpha})"))
}

/// Mirrors `csdm/ui/shared/colors.ts` (`getColorAtPercentage`).
pub fn get_color_at_percentage(
    start_color: (u8, u8, u8),
    end_color: (u8, u8, u8),
    percentage: f64,
) -> String {
    let lerp = |a: u8, b: u8| {
        let val = f64::from(a) + (f64::from(b) - f64::from(a)) * (percentage / 100.0);
        val.floor() as i32
    };
    format!(
        "rgb({},{},{})",
        lerp(start_color.0, end_color.0),
        lerp(start_color.1, end_color.1),
        lerp(start_color.2, end_color.2)
    )
}

/// Mirrors `csdm/ui/styles/get-team-color.ts`.
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::CT => "#378ef0",
        _ => "#f29423",
    }
}

/// Mirrors `csdm/ui/styles/get-team-score-class-name.ts`.
pub const fn get_team_score_class_name(score: i32, opposite_score: i32) -> &'static str {
    if score == opposite_score {
        "text-blue-400"
    } else if score > opposite_score {
        "text-green-400"
    } else {
        "text-red-400"
    }
}

/// Mirrors `csdm/ui/styles/get-player-color-border-class-name.ts`.
pub const fn get_player_color_border_class_name(color: Option<PlayerColor>) -> Option<&'static str> {
    match color {
        None => None,
        Some(PlayerColor::Grey) => Some("border border-cs-gray"),
        Some(PlayerColor::Yellow) => Some("border border-cs-yellow"),
        Some(PlayerColor::Purple) => Some("border border-cs-purple"),
        Some(PlayerColor::Green) => Some("border border-cs-green"),
        Some(PlayerColor::Blue) => Some("border border-cs-blue"),
        Some(PlayerColor::Orange) => Some("border border-cs-orange"),
    }
}

/// Mirrors `csdm/ui/routes-paths.ts` (`buildMatchRoundPath`).
pub fn build_match_round_path(checksum: &str, round_number: u32) -> String {
    format!("/matches/{checksum}/rounds/{round_number}")
}

/// Formats an integer with US comma thousands separators (`12345` -> `"12,345"`).
pub fn format_int_en_us(value: i64) -> String {
    let negative = value < 0;
    let digits = value.unsigned_abs().to_string();
    let len = digits.len();
    let mut out = String::with_capacity(len + len / 3 + usize::from(negative));
    if negative {
        out.push('-');
    }
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Mirrors `csdm/ui/hooks/use-format-time-to-damage.ts`.
pub fn format_time_to_damage(milliseconds: Option<f64>, show_unit: bool) -> String {
    match milliseconds {
        None => "-".to_string(),
        Some(ms) => {
            let rounded = format_int_en_us(js_math_round(ms) as i64);
            if show_unit {
                format!("{rounded} ms")
            } else {
                rounded
            }
        }
    }
}

/// Mirrors `useSecondsToFormattedMinutes(seconds, 'short')`.
pub fn format_seconds_to_minutes_short(seconds: f64) -> String {
    let total = seconds.max(0.0).floor() as u64;
    let minutes = total / 60;
    let secs = total % 60;
    if minutes >= 60 {
        let hours = minutes / 60;
        let rem_min = minutes % 60;
        format!("{hours}h {rem_min:02}m {secs:02}s")
    } else {
        format!("{minutes}m {secs:02}s")
    }
}

/// Parses an ISO/RFC3339 or naive date string to UTC epoch milliseconds.
pub fn parse_date_epoch_ms(raw: &str) -> Result<i64, UiComponentError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(UiComponentError::InvalidDate(raw.to_string()));
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(trimmed) {
        return Ok(dt.timestamp_millis());
    }
    for fmt in [
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
    ] {
        if let Ok(ndt) = NaiveDateTime::parse_from_str(trimmed, fmt) {
            return Ok(ndt.and_utc().timestamp_millis());
        }
    }
    if let Ok(nd) = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d")
        && let Some(ndt) = nd.and_hms_opt(0, 0, 0)
    {
        return Ok(ndt.and_utc().timestamp_millis());
    }
    Err(UiComponentError::InvalidDate(raw.to_string()))
}

/// Formats an ISO/RFC3339 date string in UTC (`YYYY-MM-DD HH:MM:SS UTC`).
pub fn format_date_utc(raw: &str) -> String {
    match parse_date_epoch_ms(raw) {
        Ok(ms) => match DateTime::<Utc>::from_timestamp_millis(ms) {
            Some(dt) => dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
            None => raw.to_string(),
        },
        Err(_) => raw.to_string(),
    }
}

/// Escapes HTML special characters for safe Markdown rendering.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Formats inline Markdown (`**bold**`, `*italic*`, `` `code` ``, `[text](url)`).
pub fn render_inline_markdown(input: &str, allow_raw_html: bool) -> String {
    let src = if allow_raw_html {
        input.to_string()
    } else {
        escape_html(input)
    };
    let chars: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;

    while i < chars.len() {
        // Inline code
        if chars[i] == '`'
            && let Some(end) = chars[i + 1..].iter().position(|&c| c == '`')
        {
            out.push_str("<code>");
            for &ch in &chars[i + 1..i + 1 + end] {
                out.push(ch);
            }
            out.push_str("</code>");
            i += end + 2;
            continue;
        }
        // Bold **text**
        if i + 1 < chars.len()
            && chars[i] == '*'
            && chars[i + 1] == '*'
            && let Some(end) = find_pair(&chars, i + 2, '*', '*')
        {
            out.push_str("<strong>");
            for &ch in &chars[i + 2..end] {
                out.push(ch);
            }
            out.push_str("</strong>");
            i = end + 2;
            continue;
        }
        // Italic *text*
        if chars[i] == '*'
            && let Some(end) = chars[i + 1..].iter().position(|&c| c == '*')
            && end > 0
        {
            out.push_str("<em>");
            for &ch in &chars[i + 1..i + 1 + end] {
                out.push(ch);
            }
            out.push_str("</em>");
            i += end + 2;
            continue;
        }
        // Link [label](url)
        if chars[i] == '['
            && let Some(close_bracket) = chars[i + 1..].iter().position(|&c| c == ']')
        {
            let label_end = i + 1 + close_bracket;
            if label_end + 1 < chars.len()
                && chars[label_end + 1] == '('
                && let Some(close_paren) = chars[label_end + 2..].iter().position(|&c| c == ')')
            {
                let url_end = label_end + 2 + close_paren;
                let label: String = chars[i + 1..label_end].iter().collect();
                let url: String = chars[label_end + 2..url_end].iter().collect();
                let lower = url.trim().to_ascii_lowercase();
                if lower.starts_with("http://")
                    || lower.starts_with("https://")
                    || lower.starts_with('/')
                    || lower.starts_with('#')
                {
                    out.push_str(&format!("<a href=\"{url}\">{label}</a>"));
                    i = url_end + 1;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }

    out
}

fn find_pair(chars: &[char], start: usize, a: char, b: char) -> Option<usize> {
    let mut j = start;
    while j + 1 < chars.len() {
        if chars[j] == a && chars[j + 1] == b {
            return Some(j);
        }
        j += 1;
    }
    None
}
