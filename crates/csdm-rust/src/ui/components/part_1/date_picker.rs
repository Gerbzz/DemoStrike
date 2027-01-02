//! Date range picker locale mapping, bounds, and validation.

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/components/date-picker.tsx

use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use super::types::ComponentError;

/// CS:GO private beta release date (`new Date(2011, 10, 30)` in JS = November 30, 2011).
pub const CSGO_RELEASE_YEAR: i32 = 2011;
pub const CSGO_RELEASE_MONTH: u32 = 11;
pub const CSGO_RELEASE_DAY: u32 = 30;

pub fn csgo_release_date() -> NaiveDate {
    NaiveDate::from_ymd_opt(CSGO_RELEASE_YEAR, CSGO_RELEASE_MONTH, CSGO_RELEASE_DAY)
        .expect("CS:GO release date is valid")
}

/// Supported calendar locales mirroring `getLocaleObject(locale)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum DatePickerLocale {
    #[default]
    EnUs,
    Fr,
    PtBr,
    ZhCn,
    De,
    Ru,
    Sl,
}

impl DatePickerLocale {
    pub fn from_locale_str(locale: &str) -> Self {
        match locale {
            "fr" => Self::Fr,
            "pt-BR" => Self::PtBr,
            "zh-CN" => Self::ZhCn,
            "de" => Self::De,
            "ru" => Self::Ru,
            "sl" => Self::Sl,
            _ => Self::EnUs,
        }
    }

    pub const fn as_code(self) -> &'static str {
        match self {
            Self::EnUs => "en-US",
            Self::Fr => "fr",
            Self::PtBr => "pt-BR",
            Self::ZhCn => "zh-CN",
            Self::De => "de",
            Self::Ru => "ru",
            Self::Sl => "sl",
        }
    }
}

/// Selected date range for `DatePicker`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DateRange {
    pub from: Option<NaiveDate>,
    pub to: Option<NaiveDate>,
}

/// Visible month bounds and earliest selectable date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatePickerBounds {
    pub start_month: NaiveDate,
    pub end_month: NaiveDate,
    pub hidden_before: NaiveDate,
}

impl DatePickerBounds {
    pub fn for_today(today: NaiveDate) -> Self {
        let min_date = csgo_release_date();
        Self {
            start_month: NaiveDate::from_ymd_opt(min_date.year(), 1, 1)
                .expect("start month is valid"),
            end_month: NaiveDate::from_ymd_opt(today.year(), 12, 1).expect("end month is valid"),
            hidden_before: min_date,
        }
    }

    pub fn is_date_hidden(&self, date: NaiveDate) -> bool {
        date < self.hidden_before
    }
}

/// Props model for `DatePicker`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatePickerProps {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub is_disabled: bool,
    pub locale: DatePickerLocale,
    pub reduced_motion: bool,
    pub footer: Option<String>,
}

impl DatePickerProps {
    pub fn parse_range(&self) -> Result<DateRange, ComponentError> {
        let from = parse_optional_iso_date(self.start_date.as_deref())?;
        let to = parse_optional_iso_date(self.end_date.as_deref())?;
        let range = DateRange { from, to };
        validate_date_range(range)?;
        Ok(range)
    }

    pub fn animate(&self) -> bool {
        !self.reduced_motion
    }
}

/// Parses an optional `YYYY-MM-DD` string into a `NaiveDate`.
pub fn parse_optional_iso_date(value: Option<&str>) -> Result<Option<NaiveDate>, ComponentError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let date_part = raw.split('T').next().unwrap_or(raw);
    NaiveDate::parse_from_str(date_part, "%Y-%m-%d")
        .map(Some)
        .map_err(|_| ComponentError::InvalidDateString(raw.to_string()))
}

/// Validates that dates are not before the CS:GO release date and `from <= to`.
pub fn validate_date_range(range: DateRange) -> Result<(), ComponentError> {
    let min_date = csgo_release_date();
    if let Some(from) = range.from {
        if from < min_date {
            return Err(ComponentError::DateBeforeMinimum {
                date: from,
                min_date,
            });
        }
    }
    if let Some(to) = range.to {
        if to < min_date {
            return Err(ComponentError::DateBeforeMinimum { date: to, min_date });
        }
    }
    if let (Some(from), Some(to)) = (range.from, range.to) {
        if from > to {
            return Err(ComponentError::InvertedDateRange { from, to });
        }
    }
    Ok(())
}
