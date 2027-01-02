// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/add-date-days.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/date-range.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/date-to-unix-timestamp.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-days-ago.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-day.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-month.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-timestamp-at-midnight.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-formatted-date-for-filename.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/subtract-date-days.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/unix-timestamp-to-date.ts

use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, TimeZone, Utc};
use serde::{Deserialize, Serialize};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/add-date-days.ts
pub fn add_date_days(date: DateTime<Utc>, days: i64) -> DateTime<Utc> {
    date + Duration::days(days)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/date-range.ts
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DateRange {
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

/// Formats a date using ISO `YYYY-MM-DD` (equivalent to `date.toLocaleDateString('fr-CA')`).
pub fn format_date(date: Option<DateTime<Utc>>) -> Option<String> {
    date.map(|d| d.format("%Y-%m-%d").to_string())
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/date-to-unix-timestamp.ts
pub fn date_to_unix_timestamp(date: DateTime<Utc>) -> i64 {
    ((date.timestamp_millis() as f64) / 1000.0).round() as i64
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-days-ago.ts
pub fn get_date_days_ago(days: i64) -> DateTime<Utc> {
    get_date_days_ago_from(Utc::now(), days)
}

pub fn get_date_days_ago_from(now: DateTime<Utc>, days: i64) -> DateTime<Utc> {
    now - Duration::days(days)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-day.ts
pub fn get_date_first_day(date: DateTime<Utc>) -> DateTime<Utc> {
    let naive = NaiveDate::from_ymd_opt(date.year(), date.month(), 1)
        .expect("day 1 of any valid month exists")
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 is always valid");
    Utc.from_utc_datetime(&naive)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-first-month.ts
pub fn get_date_first_month(date: DateTime<Utc>) -> DateTime<Utc> {
    let naive = NaiveDate::from_ymd_opt(date.year(), 1, 1)
        .expect("January 1 of any valid year exists")
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 is always valid");
    Utc.from_utc_datetime(&naive)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-date-timestamp-at-midnight.ts
pub fn get_date_timestamp_at_midnight(date: DateTime<Utc>) -> i64 {
    let naive = date
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .expect("00:00:00 is always valid");
    Utc.from_utc_datetime(&naive).timestamp()
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/get-formatted-date-for-filename.ts
pub fn get_formatted_date_for_filename(extension: &str) -> String {
    format_date_for_filename(Local::now(), extension)
}

pub fn format_date_for_filename<Tz: TimeZone>(date: DateTime<Tz>, extension: &str) -> String
where
    Tz::Offset: std::fmt::Display,
{
    format!(
        "{}.{}",
        date.format("%Y_%m_%d_%H_%M_%S"),
        extension
    )
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/subtract-date-days.ts
pub fn subtract_date_days(date: DateTime<Utc>, days: i64) -> DateTime<Utc> {
    date - Duration::days(days)
}

// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/date/unix-timestamp-to-date.ts
pub fn unix_timestamp_to_date(timestamp: i64) -> Option<DateTime<Utc>> {
    DateTime::from_timestamp(timestamp, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_date() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2025, 3, 15, 14, 30, 45).unwrap()
    }

    #[test]
    fn add_and_subtract_days() {
        let d = sample_date();
        assert_eq!(
            add_date_days(d, 5),
            Utc.with_ymd_and_hms(2025, 3, 20, 14, 30, 45).unwrap()
        );
        assert_eq!(
            subtract_date_days(d, 15),
            Utc.with_ymd_and_hms(2025, 2, 28, 14, 30, 45).unwrap()
        );
        assert_eq!(
            get_date_days_ago_from(d, 7),
            Utc.with_ymd_and_hms(2025, 3, 8, 14, 30, 45).unwrap()
        );
    }

    #[test]
    fn first_day_first_month_and_midnight() {
        let d = sample_date();
        assert_eq!(
            get_date_first_day(d),
            Utc.with_ymd_and_hms(2025, 3, 1, 0, 0, 0).unwrap()
        );
        assert_eq!(
            get_date_first_month(d),
            Utc.with_ymd_and_hms(2025, 1, 1, 0, 0, 0).unwrap()
        );

        let midnight = Utc.with_ymd_and_hms(2025, 3, 15, 0, 0, 0).unwrap();
        assert_eq!(get_date_timestamp_at_midnight(d), midnight.timestamp());
    }

    #[test]
    fn unix_timestamp_and_formatting() {
        let d = sample_date();
        let ts = date_to_unix_timestamp(d);
        assert_eq!(unix_timestamp_to_date(ts), Some(d));

        assert_eq!(format_date(Some(d)), Some("2025-03-15".to_string()));
        assert_eq!(format_date(None), None);
        assert_eq!(
            format_date_for_filename(d, "csv"),
            "2025_03_15_14_30_45.csv"
        );
    }
}
