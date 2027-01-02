// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/format.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/format.test.ts

use chrono::{DateTime, Local, NaiveDateTime};

pub fn format_bytes(bytes: f64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut value = bytes;
    let mut unit_index = 0;

    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        if value.fract() == 0.0 {
            format!("{} {}", value as i64, UNITS[0])
        } else {
            format!("{} {}", value, UNITS[0])
        }
    } else {
        format!("{value:.1} {}", UNITS[unit_index])
    }
}

pub fn format_duration(milliseconds: u64) -> String {
    let total_seconds = milliseconds / 1000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    if hours > 0 {
        format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
        format!("{minutes}m {seconds:02}s")
    } else {
        format!("{seconds}s")
    }
}

pub fn truncate(text: &str, max_length: usize) -> String {
    if text.chars().count() <= max_length {
        return text.to_string();
    }

    let prefix: String = text.chars().take(max_length.saturating_sub(1)).collect();
    format!("{prefix}…")
}

pub fn format_naive_date(date: &NaiveDateTime) -> String {
    date.format("%Y-%m-%d %H:%M").to_string()
}

pub fn format_date(date: &DateTime<Local>) -> String {
    date.format("%Y-%m-%d %H:%M").to_string()
}

pub fn format_iso_date(iso_date: &str) -> String {
    if let Ok(dt) = DateTime::parse_from_rfc3339(iso_date) {
        let local = dt.with_timezone(&Local);
        return format_date(&local);
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(iso_date, "%Y-%m-%d %H:%M:%S") {
        return format_naive_date(&naive);
    }
    iso_date.to_string()
}

/// Pads the cells so that the columns are aligned once the cells of a row are joined;
/// the last column is not padded to avoid trailing spaces, and is truncated so that the rows
/// fit in `max_width`. It is not truncated when the space left is too small (< 20 chars),
/// allowing rows to wrap instead.
pub fn align_columns(rows: &[Vec<String>], max_width: Option<usize>) -> Vec<Vec<String>> {
    const GAP: usize = 2;
    const MIN_LAST_COLUMN_WIDTH: usize = 20;

    let column_count = rows.first().map_or(0, Vec::len);
    let widths: Vec<usize> = (0..column_count.saturating_sub(1))
        .map(|index| {
            let max_cell = rows
                .iter()
                .map(|row| row.get(index).map_or(0, |cell| cell.chars().count()))
                .max()
                .unwrap_or(0);
            max_cell + GAP
        })
        .collect();

    let last_column_start: usize = widths.iter().sum();

    rows.iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(index, cell)| {
                    if index < widths.len() {
                        let target_width = widths[index];
                        let char_len = cell.chars().count();
                        if char_len < target_width {
                            format!("{cell}{}", " ".repeat(target_width - char_len))
                        } else {
                            cell.clone()
                        }
                    } else if let Some(max_w) = max_width {
                        if max_w >= last_column_start
                            && (max_w - last_column_start) >= MIN_LAST_COLUMN_WIDTH
                        {
                            truncate(cell, max_w - last_column_start)
                        } else {
                            cell.clone()
                        }
                    } else {
                        cell.clone()
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn str_rows(rows: &[&[&str]]) -> Vec<Vec<String>> {
        rows.iter()
            .map(|row| row.iter().map(|s| (*s).to_string()).collect())
            .collect()
    }

    #[test]
    fn format_bytes_uses_largest_unit() {
        assert_eq!(format_bytes(0.0), "0 B");
        assert_eq!(format_bytes(1023.0), "1023 B");
        assert_eq!(format_bytes(1024.0), "1.0 KB");
        assert_eq!(format_bytes(1024.0 * 1024.0 * 120.34), "120.3 MB");
        assert_eq!(format_bytes(1024_f64.powi(3) * 2.0), "2.0 GB");
    }

    #[test]
    fn format_duration_uses_two_largest_units() {
        assert_eq!(format_duration(999), "0s");
        assert_eq!(format_duration(42_000), "42s");
        assert_eq!(format_duration(125_000), "2m 05s");
        assert_eq!(format_duration(3_725_000), "1h 02m");
    }

    #[test]
    fn truncate_adds_ellipsis_when_longer_than_max_length() {
        assert_eq!(truncate("demo.dem", 8), "demo.dem");
        assert_eq!(truncate("demo.dem", 5), "demo…");
    }

    #[test]
    fn format_date_formats_in_local_pattern() {
        let dt = NaiveDate::from_ymd_opt(2026, 1, 5)
            .unwrap()
            .and_hms_opt(9, 3, 0)
            .unwrap();
        assert_eq!(format_naive_date(&dt), "2026-01-05 09:03");
    }

    #[test]
    fn align_columns_pads_except_last_column() {
        let rows = str_rows(&[&["STATUS", "DEMO"], &["Recording", "a.dem"]]);
        assert_eq!(
            align_columns(&rows, None),
            str_rows(&[&["STATUS     ", "DEMO"], &["Recording  ", "a.dem"]])
        );
    }

    #[test]
    fn align_columns_truncates_last_column_to_fit_max_width() {
        let rows = str_rows(&[&["Done", "a-very-long-demo-name.dem"]]);
        assert_eq!(
            align_columns(&rows, Some(26)),
            str_rows(&[&["Done  ", "a-very-long-demo-na…"]])
        );
    }

    #[test]
    fn align_columns_handles_rows_with_fewer_cells_than_header() {
        let rows = str_rows(&[&["STATUS", "ADDED", "DEMO"], &["Done"]]);
        assert_eq!(
            align_columns(&rows, None),
            str_rows(&[&["STATUS  ", "ADDED  ", "DEMO"], &["Done    "]])
        );
    }

    #[test]
    fn align_columns_skips_truncation_when_space_left_is_too_small() {
        let rows = str_rows(&[&["Done", "a-very-long-demo-name.dem"]]);
        assert_eq!(
            align_columns(&rows, Some(25)),
            str_rows(&[&["Done  ", "a-very-long-demo-name.dem"]])
        );
    }
}
