// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/database/errors/invalid-backup-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/database/database/import-data-from-v2-backup.ts

use super::types::DatabaseError;
use serde::{Deserialize, Serialize};
use std::fs;

/// Minimal representation of a v2 backup demo entry (`DemoBackup`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DemoBackup {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Comment")]
    pub comment: String,
    pub status: String,
}

/// Options for importing CS Demo Manager v2 backup JSON files (`ImportV2BackupOptions`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportV2BackupOptions {
    pub backup_file_path: String,
    pub import_comments: bool,
    pub import_statuses: bool,
}

/// Summary returned by `importDataFromV2Backup` (`ImportV2BackupResult`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportV2BackupResult {
    pub demo_to_import_count: usize,
    pub demo_found_count: usize,
    pub updated_demo_paths: Vec<String>,
}

/// Source 1 demo header subset required to compute legacy v2 demo IDs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DemoHeaderSource1 {
    pub filestamp: String,
    pub map_name: String,
    pub signon_length: i64,
    pub playback_ticks: i64,
    pub playback_frames: i64,
}

/// Port of `InvalidBackupFile`.
pub fn invalid_backup_file_error() -> DatabaseError {
    DatabaseError::InvalidBackupFile
}

/// Port of `getDemoIdV2` from `import-data-from-v2-backup.ts`.
///
/// `mtime_epoch_ms` is the file modification timestamp in milliseconds since Unix epoch,
/// and `timezone_offset_minutes` matches JS `Date.prototype.getTimezoneOffset()`.
pub fn get_demo_id_v2(
    header: &DemoHeaderSource1,
    mtime_epoch_ms: i64,
    timezone_offset_minutes: i64,
    file_size: u64,
) -> String {
    let adjusted_ms = mtime_epoch_ms - timezone_offset_minutes * 60_000;
    let seconds = adjusted_ms / 1000;
    let map_name = header.map_name.replacen('/', "", 1);
    format!(
        "{map_name}_{}{}{}{}{}",
        header.signon_length,
        header.playback_ticks,
        header.playback_frames,
        seconds,
        file_size
    )
}

/// Validates and filters v2 backup JSON content (`getDemosToImportFromBackupFile`).
pub fn parse_v2_backup_json(
    content: &str,
    import_comments: bool,
    import_statuses: bool,
) -> Result<Vec<DemoBackup>, DatabaseError> {
    let value: serde_json::Value =
        serde_json::from_str(content).map_err(|_| DatabaseError::InvalidBackupFile)?;
    let demos_value = value
        .get("Demos")
        .and_then(serde_json::Value::as_array)
        .ok_or(DatabaseError::InvalidBackupFile)?;

    let mut demos = Vec::new();
    for entry in demos_value {
        let obj = entry.as_object().ok_or(DatabaseError::InvalidBackupFile)?;
        let id = obj
            .get("Id")
            .and_then(serde_json::Value::as_str)
            .ok_or(DatabaseError::InvalidBackupFile)?;
        let comment = obj
            .get("Comment")
            .and_then(serde_json::Value::as_str)
            .ok_or(DatabaseError::InvalidBackupFile)?;
        let status = obj
            .get("status")
            .and_then(serde_json::Value::as_str)
            .ok_or(DatabaseError::InvalidBackupFile)?;

        let include_comment = import_comments && !comment.is_empty();
        let include_status = import_statuses && status != "None";
        if include_comment || include_status {
            demos.push(DemoBackup {
                id: id.to_owned(),
                comment: comment.to_owned(),
                status: status.to_owned(),
            });
        }
    }

    Ok(demos)
}

/// Reads and parses a v2 backup JSON file from disk.
pub fn get_demos_to_import_from_backup_file(
    options: &ImportV2BackupOptions,
) -> Result<Vec<DemoBackup>, DatabaseError> {
    let content = fs::read_to_string(&options.backup_file_path)
        .map_err(|err| DatabaseError::Io(err.to_string()))?;
    parse_v2_backup_json(&content, options.import_comments, options.import_statuses)
}

/// Resolves the target tag name for a v2 backup status (`watched` -> `"Watched"`, otherwise `"To watch"`).
pub fn resolve_v2_backup_tag_name(status: &str) -> &'static str {
    if status == "watched" {
        "Watched"
    } else {
        "To watch"
    }
}
