// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/is-timestamp-expired.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/timestamp-name.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/timestamp-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/timestamps/update-timestamp.ts

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use super::sql_builder::{BuiltQuery, SelectQueryBuilder, SqlParam};

/// Default expiration window: 24 hours in milliseconds (`is-timestamp-expired.ts`).
pub const DEFAULT_TIMESTAMP_EXPIRATION_MS: i64 = 3600 * 24 * 1000;

/// Known persisted timestamp keys (`timestamp-name.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimestampName {
    SyncWithSteam,
    FfmpegUpdate,
    HlaeUpdate,
}

impl TimestampName {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SyncWithSteam => "SyncWithSteam",
            Self::FfmpegUpdate => "FfmpegUpdate",
            Self::HlaeUpdate => "HlaeUpdate",
        }
    }
}

/// Database row DTO for `timestamps` (`timestamp-table.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimestampRow {
    pub name: TimestampName,
    pub date: DateTime<Utc>,
}

/// Builds SQL query to look up a timestamp by name (`is-timestamp-expired.ts`).
pub fn build_fetch_timestamp_query(timestamp_name: TimestampName) -> BuiltQuery {
    SelectQueryBuilder::new("timestamps")
        .where_eq("name", timestamp_name.as_str())
        .build()
}

/// Evaluates whether a fetched timestamp is expired relative to `now_ms`.
pub fn is_timestamp_expired_at(
    timestamp: Option<&TimestampRow>,
    now_ms: i64,
    expiration_time_ms: Option<i64>,
) -> bool {
    let Some(row) = timestamp else {
        return true;
    };
    let expiration = expiration_time_ms.unwrap_or(DEFAULT_TIMESTAMP_EXPIRATION_MS);
    now_ms - row.date.timestamp_millis() >= expiration
}

/// Builds SQL upsert matching `updateTimestamp` (`update-timestamp.ts`).
pub fn build_update_timestamp_query(timestamp_name: TimestampName) -> BuiltQuery {
    BuiltQuery::new(
        "INSERT INTO timestamps (name, date) VALUES ($1, now()) ON CONFLICT (name) DO UPDATE SET date = EXCLUDED.date",
        vec![SqlParam::from(timestamp_name.as_str())],
    )
}
