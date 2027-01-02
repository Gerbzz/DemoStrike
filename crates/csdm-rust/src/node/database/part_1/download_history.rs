// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/download-history-table.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/delete-old-download-histories.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/fetch-download-histories.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/download-history/insert-download-history.ts

use super::types::{SqlQuery, SqlValue};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const TABLE_NAME: &str = "download_history";

/// Row schema matching `DownloadHistoryTable`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadHistoryRow {
    pub match_id: String,
    pub downloaded_at: DateTime<Utc>,
}

/// SQL builder for `deleteOldDownloadHistories`.
pub fn build_delete_old_download_histories_query() -> SqlQuery {
    SqlQuery::simple(
        "DELETE FROM \"download_history\" WHERE \"downloaded_at\" < now() - interval '1 month'",
    )
}

/// SQL builder for `fetchDownloadHistories`.
pub fn build_fetch_download_histories_query() -> SqlQuery {
    SqlQuery::simple("SELECT * FROM \"download_history\"")
}

/// SQL builder for `insertDownloadHistory`.
pub fn build_insert_download_history_query(match_id: &str) -> SqlQuery {
    SqlQuery::new(
        "INSERT INTO \"download_history\" (\"match_id\") VALUES ($1) ON CONFLICT (\"match_id\") DO UPDATE SET \"downloaded_at\" = now()",
        vec![SqlValue::from(match_id)],
    )
}
