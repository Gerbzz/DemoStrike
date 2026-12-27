//! Durable, single-worker import requests for the original CSDM shell.
//! The source demo remains in place; interrupted jobs retry on next startup.

use crate::import::{ImportReceipt, import_native_with_control};
use demostrike::demo_import::ImportControl;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;
use tauri::State;

const CREATE_QUEUE_TABLE: &str = "CREATE TABLE IF NOT EXISTS import_jobs (
    id INTEGER PRIMARY KEY,
    demo_path TEXT NOT NULL,
    state TEXT NOT NULL CHECK(state IN ('queued','running','completed','failed','cancelled')),
    recovered INTEGER NOT NULL DEFAULT 0,
    receipt TEXT,
    error TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
CREATE UNIQUE INDEX IF NOT EXISTS idx_import_jobs_active_path
    ON import_jobs(demo_path)
    WHERE state IN ('queued','running');";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportJob {
    id: i64,
    demo_path: String,
    state: String,
    recovered: bool,
    receipt: Option<ImportReceipt>,
    error: Option<String>,
    created_at: String,
}

pub struct ImportQueue {
    database: PathBuf,
    library: PathBuf,
    active: AtomicBool,
    current: Mutex<Option<(i64, ImportControl)>>,
}

impl ImportQueue {
    pub fn new(directory: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        let canonical_db = directory.join("demostrike.sqlite");
        let queue = Self {
            database: canonical_db.clone(),
            library: canonical_db,
            active: AtomicBool::new(false),
            current: Mutex::new(None),
        };
        let mut connection = queue.open()?;
        Self::migrate_cancelled_state(&mut connection)?;
        // The library commit and queue receipt are separate transactions. A
        // crash between them leaves a saved match behind a running queue row.
        // Reconcile that receipt before making the job cancellable again.
        let pending = {
            let mut query = connection
                .prepare(
                    "SELECT id,demo_path FROM import_jobs
                     WHERE state='running' OR (state='queued' AND recovered=1)",
                )
                .map_err(|error| error.to_string())?;
            let records = query
                .query_map([], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                })
                .map_err(|error| error.to_string())?;
            records
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())?
        };
        let transaction = connection
            .transaction()
            .map_err(|error| error.to_string())?;
        for (id, path) in pending {
            if let Some(receipt) = queue.recovered_receipt(&path)? {
                let json = serde_json::to_string(&receipt).map_err(|error| error.to_string())?;
                transaction
                    .execute(
                        "UPDATE import_jobs SET state='completed', recovered=1,
                         receipt=?2, error=NULL WHERE id=?1",
                        params![id, json],
                    )
                    .map_err(|error| error.to_string())?;
            } else {
                transaction
                    .execute(
                        "UPDATE import_jobs SET state='queued', recovered=1
                         WHERE id=?1 AND state='running'",
                        [id],
                    )
                    .map_err(|error| error.to_string())?;
            }
        }
        transaction.commit().map_err(|error| error.to_string())?;
        Ok(queue)
    }

    fn open(&self) -> Result<Connection, String> {
        let connection = Connection::open(&self.database).map_err(|error| error.to_string())?;
        let _mode: String = connection
            .query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))
            .map_err(|error| error.to_string())?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|error| error.to_string())?;
        connection
            .execute_batch(CREATE_QUEUE_TABLE)
            .map_err(|error| error.to_string())?;
        Ok(connection)
    }

    fn migrate_cancelled_state(connection: &mut Connection) -> Result<(), String> {
        let definition: String = connection
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type='table' AND name='import_jobs'",
                [],
                |row| row.get(0),
            )
            .map_err(|error| error.to_string())?;
        if definition.contains("'cancelled'") {
            return Ok(());
        }
        let transaction = connection
            .transaction()
            .map_err(|error| error.to_string())?;
        transaction
            .execute_batch(
                "ALTER TABLE import_jobs RENAME TO import_jobs_before_cancel;
                 DROP INDEX IF EXISTS idx_import_jobs_active_path;",
            )
            .map_err(|error| error.to_string())?;
        transaction
            .execute_batch(CREATE_QUEUE_TABLE)
            .map_err(|error| error.to_string())?;
        transaction
            .execute_batch(
                "INSERT INTO import_jobs(id,demo_path,state,recovered,receipt,error,created_at)
                 SELECT id,demo_path,state,recovered,receipt,error,created_at
                 FROM import_jobs_before_cancel;
                 DROP TABLE import_jobs_before_cancel;",
            )
            .map_err(|error| error.to_string())?;
        transaction.commit().map_err(|error| error.to_string())
    }

    fn read_job(connection: &Connection, id: i64) -> Result<ImportJob, String> {
        connection.query_row(
            "SELECT id, demo_path, state, recovered, receipt, error, created_at FROM import_jobs WHERE id = ?1",
            [id], |row| {
                let receipt: Option<String> = row.get(4)?;
                Ok(ImportJob {
                    id: row.get(0)?, demo_path: row.get(1)?, state: row.get(2)?,
                    recovered: row.get(3)?,
                    receipt: receipt.and_then(|text| serde_json::from_str(&text).ok()),
                    error: row.get(5)?, created_at: row.get(6)?,
                })
            },
        ).map_err(|error| error.to_string())
    }

    pub fn enqueue(self: &Arc<Self>, demo_path: String) -> Result<ImportJob, String> {
        let demo_path = demo_path.trim().to_owned();
        if demo_path.is_empty() {
            return Err("Choose a CS2 .dem file first.".into());
        }
        let mut connection = self.open()?;
        let id = {
            // Trap T-49: BEGIN IMMEDIATE + UNIQUE partial index on active demo_path
            // eliminates the check-then-insert race across concurrent callers.
            let tx = connection
                .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
                .map_err(|error| error.to_string())?;
            let existing: Option<i64> = tx
                .query_row(
                    "SELECT id FROM import_jobs WHERE demo_path = ?1 AND state IN ('queued','running') ORDER BY id LIMIT 1",
                    [&demo_path],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|error| error.to_string())?;
            let id = if let Some(id) = existing {
                id
            } else {
                match tx.execute(
                    "INSERT INTO import_jobs(demo_path,state) VALUES (?1,'queued')",
                    [&demo_path],
                ) {
                    Ok(_) => tx.last_insert_rowid(),
                    Err(rusqlite::Error::SqliteFailure(err, _))
                        if err.code == rusqlite::ErrorCode::ConstraintViolation =>
                    {
                        tx.query_row(
                            "SELECT id FROM import_jobs WHERE demo_path = ?1 AND state IN ('queued','running') ORDER BY id LIMIT 1",
                            [&demo_path],
                            |row| row.get(0),
                        )
                        .map_err(|error| error.to_string())?
                    }
                    Err(error) => return Err(error.to_string()),
                }
            };
            tx.commit().map_err(|error| error.to_string())?;
            id
        };
        let job = Self::read_job(&connection, id)?;
        self.start();
        Ok(job)
    }

    pub fn list(self: &Arc<Self>) -> Result<Vec<ImportJob>, String> {
        let connection = self.open()?;
        let mut statement = connection
            .prepare("SELECT id FROM import_jobs ORDER BY id DESC LIMIT 30")
            .map_err(|error| error.to_string())?;
        let ids = statement
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        let jobs = ids
            .into_iter()
            .map(|id| Self::read_job(&connection, id))
            .collect::<Result<Vec<_>, _>>()?;
        self.start();
        Ok(jobs)
    }

    pub fn cancel(&self, id: i64) -> Result<ImportJob, String> {
        self.cancel_with_hook(id, || {})
    }

    fn cancel_with_hook(&self, id: i64, after_signal: impl FnOnce()) -> Result<ImportJob, String> {
        // Claim and cancellation share this lock: a job cannot become
        // "running" between the state read and control registration. Finish
        // uses the same lock so an accepted cancel cannot become failed.
        let current = self.current.lock().map_err(|error| error.to_string())?;
        let connection = self.open()?;
        let job = Self::read_job(&connection, id)?;
        if job.recovered && (job.state == "queued" || job.state == "running") {
            if let Some(receipt) = self.recovered_receipt(&job.demo_path)? {
                let json = serde_json::to_string(&receipt).map_err(|error| error.to_string())?;
                let changed = connection
                    .execute(
                        "UPDATE import_jobs SET state='completed', receipt=?2, error=NULL
                         WHERE id=?1 AND state IN ('queued','running')",
                        params![id, json],
                    )
                    .map_err(|error| error.to_string())?;
                if changed != 1 {
                    return Err("Import changed state during recovery.".into());
                }
                return Self::read_job(&connection, id);
            }
        }
        match job.state.as_str() {
            "queued" => {
                let changed = connection
                    .execute(
                        "UPDATE import_jobs SET state='cancelled', error=NULL
                         WHERE id=?1 AND state='queued'",
                        [id],
                    )
                    .map_err(|error| error.to_string())?;
                if changed != 1 {
                    return Err("Import changed state; try cancelling again.".into());
                }
            }
            "running" => {
                let Some((active_id, control)) = current.as_ref() else {
                    return Err("Import is changing state; try cancelling again.".into());
                };
                if *active_id != id {
                    return Err("Import is changing state; try cancelling again.".into());
                }
                if !control.request_cancel() {
                    return Err("Import is finalizing and can no longer be cancelled.".into());
                }
                after_signal();
                let changed = connection
                    .execute(
                        "UPDATE import_jobs SET state='cancelled', error=NULL
                         WHERE id=?1 AND state='running'",
                        [id],
                    )
                    .map_err(|error| error.to_string())?;
                if changed != 1 {
                    return Err("Import changed state; try cancelling again.".into());
                }
            }
            "cancelled" => return Ok(job),
            _ => return Err("Only queued or running imports can be cancelled.".into()),
        }
        Self::read_job(&connection, id)
    }

    fn claim(&self) -> Result<Option<(i64, String, bool)>, String> {
        let mut connection = self.open()?;
        let transaction = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        let next: Option<(i64, String, bool)> = transaction
            .query_row(
                "SELECT id, demo_path, recovered FROM import_jobs WHERE state = 'queued' ORDER BY id LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(|error| error.to_string())?;
        if let Some((id, _, _)) = next {
            transaction
                .execute(
                    "UPDATE import_jobs SET state = 'running' WHERE id = ?1",
                    [id],
                )
                .map_err(|error| error.to_string())?;
        }
        transaction.commit().map_err(|error| error.to_string())?;
        Ok(next)
    }

    fn finish(&self, id: i64, result: Result<ImportReceipt, String>) -> Result<(), String> {
        // Serialize the terminal queue transition with cancel's signal and
        // persisted state change. The import transaction's separate control
        // still owns the source-library commit boundary.
        let _current = self.current.lock().map_err(|error| error.to_string())?;
        let connection = self.open()?;
        let changed = match &result {
            Ok(receipt) => {
                let json = serde_json::to_string(&receipt).map_err(|error| error.to_string())?;
                connection
                    .execute(
                        "UPDATE import_jobs SET state='completed', receipt=?2, error=NULL
                    WHERE id=?1 AND state='running'",
                        params![id, json],
                    )
                    .map_err(|error| error.to_string())?
            }
            Err(error) => connection
                .execute(
                    "UPDATE import_jobs SET state='failed', receipt=NULL, error=?2
                         WHERE id=?1 AND state='running'",
                    params![id, error],
                )
                .map_err(|error| error.to_string())?,
        };
        if changed == 0 {
            let job = Self::read_job(&connection, id)?;
            if job.state == "cancelled" && result.is_err() {
                return Ok(());
            }
            if job.state == "completed"
                && job.receipt.as_ref().zip(result.as_ref().ok()).is_some_and(
                    |(saved, incoming)| {
                        saved.path == incoming.path
                            && saved.match_id == incoming.match_id
                            && saved.map_name == incoming.map_name
                            && saved.player_count == incoming.player_count
                            && saved.round_count == incoming.round_count
                    },
                )
            {
                return Ok(());
            }
            return Err(format!(
                "Import job {id} changed state before completion: {}",
                job.state
            ));
        }
        Ok(())
    }

    fn recovered_receipt(&self, source: &str) -> Result<Option<ImportReceipt>, String> {
        if !self.library.is_file() {
            return Ok(None);
        }
        // The first import can be interrupted before the parser initializes
        // any match tables. The queue itself already created the SQLite file.
        let conn =
            Connection::open_with_flags(&self.library, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| e.to_string())?;
        let has_matches: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='matches')",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        if !has_matches {
            return Ok(None);
        }
        conn.query_row(
            "SELECT m.id, m.map_name, (SELECT COUNT(*) FROM players WHERE match_id=m.id),
                    (SELECT COUNT(*) FROM rounds WHERE match_id=m.id)
             FROM matches m WHERE file_path=?1 ORDER BY m.id DESC LIMIT 1",
            [source],
            |r| {
                Ok(ImportReceipt {
                    path: self.library.to_string_lossy().into_owned(),
                    match_id: r.get(0)?,
                    map_name: r.get(1)?,
                    player_count: r.get(2)?,
                    round_count: r.get(3)?,
                })
            },
        )
        .optional()
        .map_err(|e| format!("Cannot recover import receipt: {e}"))
    }

    pub fn start(self: &Arc<Self>) {
        if self.active.swap(true, Ordering::AcqRel) {
            return;
        }
        let queue = Arc::clone(self);
        std::thread::spawn(move || {
            loop {
                let claimed = match queue.current.lock() {
                    Ok(mut current) => match queue.claim() {
                        Ok(Some((id, path, recovered))) => {
                            let control = ImportControl::new();
                            *current = Some((id, control.clone()));
                            Ok(Some((id, path, recovered, control)))
                        }
                        Ok(None) => Ok(None),
                        Err(error) => Err(error),
                    },
                    Err(error) => Err(error.to_string()),
                };
                match claimed {
                    Ok(Some((id, path, recovered, control))) => {
                        let result =
                            import_native_with_control(Path::new(&path), &queue.library, &control);
                        let result = match result {
                            Err(error) if recovered && error.contains("already imported") => queue
                                .recovered_receipt(&path)
                                .and_then(|receipt| receipt.ok_or(error)),
                            other => other,
                        };
                        if let Err(error) = queue.finish(id, result) {
                            eprintln!("Could not persist import job {id}: {error}");
                        }
                        match queue.current.lock() {
                            Ok(mut current) => {
                                if current
                                    .as_ref()
                                    .is_some_and(|(active_id, _)| *active_id == id)
                                {
                                    *current = None;
                                }
                            }
                            Err(error) => eprintln!("Could not clear import control: {error}"),
                        }
                    }
                    Ok(None) => {
                        queue.active.store(false, Ordering::Release);
                        // Close the enqueue/empty-queue race without two workers.
                        let has_pending = queue
                            .open()
                            .and_then(|connection| {
                                connection.query_row(
                            "SELECT EXISTS(SELECT 1 FROM import_jobs WHERE state='queued')", [],
                            |row| row.get::<_, bool>(0),
                        ).map_err(|error| error.to_string())
                            })
                            .unwrap_or(false);
                        if has_pending && !queue.active.swap(true, Ordering::AcqRel) {
                            continue;
                        }
                        break;
                    }
                    Err(error) => {
                        eprintln!("Could not read import queue: {error}");
                        queue.active.store(false, Ordering::Release);
                        break;
                    }
                }
            }
        });
    }
}

#[tauri::command]
pub fn csdm_enqueue_demo(
    queue: State<'_, Arc<ImportQueue>>,
    demo_path: String,
) -> Result<ImportJob, String> {
    queue.enqueue(demo_path)
}

#[tauri::command]
pub fn csdm_list_import_jobs(queue: State<'_, Arc<ImportQueue>>) -> Result<Vec<ImportJob>, String> {
    queue.list()
}

#[tauri::command]
pub fn csdm_cancel_import(
    queue: State<'_, Arc<ImportQueue>>,
    job_id: i64,
) -> Result<ImportJob, String> {
    queue.cancel(job_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed_committed_match(queue: &ImportQueue, source: &str) {
        let connection = Connection::open(&queue.library).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE matches (
                    id INTEGER PRIMARY KEY, file_name TEXT, file_path TEXT,
                    map_name TEXT, score_ct INTEGER, score_t INTEGER,
                    imported_at TEXT, parser_capability TEXT
                );
                CREATE TABLE players (match_id INTEGER, steamid TEXT, name TEXT);
                CREATE TABLE rounds (
                    match_id INTEGER, round_number INTEGER, winner TEXT,
                    start_tick INTEGER, end_tick INTEGER
                );
                CREATE TABLE utility_events (
                    id INTEGER, match_id INTEGER, round_number INTEGER,
                    utility_type TEXT, thrower_name TEXT, thrower_team TEXT,
                    throw_tick INTEGER
                );",
            )
            .unwrap();
        connection
            .execute(
                "INSERT INTO matches VALUES (7,'committed.dem',?1,'de_mirage',8,6,
                 '2026-10-18T00:00:00Z','native-combat-full-v2')",
                [source],
            )
            .unwrap();
    }

    // Import jobs and match data now share the same WAL database. Compare
    // the complete saved match and its source, excluding the changed receipt.
    fn saved_match(queue: &ImportQueue, source: &str) -> (String, Vec<u8>) {
        let conn = queue.open().unwrap();
        let saved = conn
            .query_row(
                "SELECT json_group_array(json_array(id,file_name,file_path,map_name,score_ct,
                score_t,imported_at,parser_capability)) FROM matches",
                [],
                |r| r.get(0),
            )
            .unwrap();
        (saved, std::fs::read(source).unwrap())
    }

    #[test]
    fn interrupted_queue_job_is_recovered_without_losing_history() {
        let temporary = tempfile::tempdir().unwrap();
        let first = ImportQueue::new(temporary.path()).unwrap();
        let connection = first.open().unwrap();
        connection
            .execute(
                "INSERT INTO import_jobs(demo_path,state) VALUES ('a.dem','running')",
                [],
            )
            .unwrap();
        connection.execute("INSERT INTO import_jobs(demo_path,state,error) VALUES ('b.dem','failed','bad demo')", []).unwrap();
        drop(connection);
        let recovered = ImportQueue::new(temporary.path()).unwrap();
        let connection = recovered.open().unwrap();
        assert_eq!(
            ImportQueue::read_job(&connection, 1).unwrap().state,
            "queued"
        );
        let recovered_flag: bool = connection
            .query_row("SELECT recovered FROM import_jobs WHERE id=1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert!(recovered_flag);
        assert!(ImportQueue::read_job(&connection, 1).unwrap().recovered);
        assert!(!ImportQueue::read_job(&connection, 2).unwrap().recovered);
        assert_eq!(
            ImportQueue::read_job(&connection, 2)
                .unwrap()
                .error
                .as_deref(),
            Some("bad demo")
        );
    }

    #[test]
    fn legacy_queue_schema_migrates_without_losing_jobs() {
        let temporary = tempfile::tempdir().unwrap();
        let database = temporary.path().join("demostrike.sqlite");
        let connection = Connection::open(&database).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE import_jobs (
                id INTEGER PRIMARY KEY,
                demo_path TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('queued','running','completed','failed')),
                recovered INTEGER NOT NULL DEFAULT 0,
                receipt TEXT,
                error TEXT,
                created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
            );
            INSERT INTO import_jobs(demo_path,state,error)
            VALUES ('bad.dem','failed','invalid source');
            INSERT INTO import_jobs(demo_path,state)
            VALUES ('recover.dem','running');",
            )
            .unwrap();
        drop(connection);
        let queue = ImportQueue::new(temporary.path()).unwrap();
        let connection = queue.open().unwrap();
        assert!(connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='index' AND name='idx_import_jobs_active_path' AND tbl_name='import_jobs')",
            [], |r| r.get::<_, bool>(0)
        ).unwrap());
        assert_eq!(
            ImportQueue::read_job(&connection, 1)
                .unwrap()
                .error
                .as_deref(),
            Some("invalid source")
        );
        assert_eq!(
            ImportQueue::read_job(&connection, 2).unwrap().state,
            "queued"
        );
        assert!(ImportQueue::read_job(&connection, 2).unwrap().recovered);
        drop(connection);
        assert_eq!(queue.cancel(2).unwrap().state, "cancelled");
        let reopened = ImportQueue::new(temporary.path()).unwrap();
        assert_eq!(
            ImportQueue::read_job(&reopened.open().unwrap(), 2)
                .unwrap()
                .state,
            "cancelled"
        );
    }

    #[test]
    fn queued_cancellation_is_terminal_and_cannot_be_claimed() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = ImportQueue::new(temporary.path()).unwrap();
        let connection = queue.open().unwrap();
        connection
            .execute(
                "INSERT INTO import_jobs(demo_path,state) VALUES ('queued.dem','queued')",
                [],
            )
            .unwrap();
        drop(connection);
        assert_eq!(queue.cancel(1).unwrap().state, "cancelled");
        assert_eq!(queue.cancel(1).unwrap().state, "cancelled");
        assert!(queue.claim().unwrap().is_none());
        assert!(
            ImportQueue::read_job(&queue.open().unwrap(), 1)
                .unwrap()
                .receipt
                .is_none()
        );
    }

    #[test]
    fn running_cancellation_keeps_job_cancelled_and_skips_import() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = ImportQueue::new(temporary.path()).unwrap();
        let demo = temporary.path().join("running.dem");
        std::fs::write(&demo, b"PBDEMS2\0cancelled fixture").unwrap();
        let connection = queue.open().unwrap();
        connection
            .execute(
                "INSERT INTO import_jobs(demo_path,state) VALUES (?1,'running')",
                [demo.to_string_lossy().as_ref()],
            )
            .unwrap();
        drop(connection);
        let control = ImportControl::new();
        *queue.current.lock().unwrap() = Some((1, control.clone()));
        assert_eq!(queue.cancel(1).unwrap().state, "cancelled");
        assert!(control.is_cancelled());
        let result = import_native_with_control(&demo, &queue.library, &control);
        assert!(result.unwrap_err().contains("cancelled"));
        queue
            .finish(1, Err("demo import cancelled".into()))
            .unwrap();
        let reopened = ImportQueue::new(temporary.path()).unwrap();
        assert_eq!(
            ImportQueue::read_job(&reopened.open().unwrap(), 1)
                .unwrap()
                .state,
            "cancelled"
        );
        assert!(
            !queue.library.exists()
                || Connection::open(&queue.library)
                    .unwrap()
                    .query_row(
                        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='matches'",
                        [],
                        |r| r.get::<_, i64>(0),
                    )
                    .unwrap()
                    == 0,
            "cancelled source must not create a matches table"
        );
    }

    #[test]
    fn sixteen_concurrent_enqueues_create_single_active_job() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = Arc::new(ImportQueue::new(temporary.path()).unwrap());
        // Prevent the background worker from draining before all 16 threads finish.
        queue.active.store(true, Ordering::Release);
        let barrier = Arc::new(std::sync::Barrier::new(16));
        let handles: Vec<_> = (0..16)
            .map(|_| {
                let q = Arc::clone(&queue);
                let b = Arc::clone(&barrier);
                std::thread::spawn(move || {
                    b.wait();
                    q.enqueue("C:/demos/concurrent-race.dem".into()).unwrap().id
                })
            })
            .collect();
        let ids: std::collections::HashSet<i64> =
            handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(ids.len(), 1, "16 concurrent enqueues must return 1 job ID");
        let count: i64 = queue
            .open()
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM import_jobs WHERE demo_path = 'C:/demos/concurrent-race.dem'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 1, "exactly one import_jobs row may exist");
    }

    #[test]
    fn accepted_cancel_serializes_failure_persistence() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = Arc::new(ImportQueue::new(temporary.path()).unwrap());
        let connection = queue.open().unwrap();
        connection
            .execute(
                "INSERT INTO import_jobs(demo_path,state) VALUES ('race.dem','running')",
                [],
            )
            .unwrap();
        drop(connection);
        let control = ImportControl::new();
        *queue.current.lock().unwrap() = Some((1, control.clone()));
        let barrier = Arc::new(std::sync::Barrier::new(2));
        let (done_tx, done_rx) = std::sync::mpsc::channel();
        let worker_queue = Arc::clone(&queue);
        let worker_barrier = Arc::clone(&barrier);
        let worker = std::thread::spawn(move || {
            worker_barrier.wait();
            done_tx
                .send(worker_queue.finish(1, Err("demo import cancelled".into())))
                .unwrap();
        });

        let cancelled = queue.cancel_with_hook(1, || {
            assert!(control.is_cancelled());
            barrier.wait();
            assert!(matches!(
                done_rx.recv_timeout(Duration::from_secs(2)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ));
        });
        assert_eq!(cancelled.unwrap().state, "cancelled");
        worker.join().unwrap();
        done_rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        let reopened = ImportQueue::new(temporary.path()).unwrap();
        assert_eq!(
            ImportQueue::read_job(&reopened.open().unwrap(), 1)
                .unwrap()
                .state,
            "cancelled"
        );
    }

    #[test]
    fn crash_after_library_commit_reconciles_receipt_before_retry() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = ImportQueue::new(temporary.path()).unwrap();
        let source = temporary.path().join("committed.dem");
        std::fs::write(&source, b"PBDEMS2\0saved source").unwrap();
        let source = source.to_string_lossy().into_owned();
        queue
            .open()
            .unwrap()
            .execute(
                "INSERT INTO import_jobs(demo_path,state) VALUES (?1,'running')",
                [&source],
            )
            .unwrap();
        seed_committed_match(&queue, &source);
        let library_before = saved_match(&queue, &source);
        drop(queue); // Simulated crash before queue.finish persisted the receipt.

        let recovered = ImportQueue::new(temporary.path()).unwrap();
        let job = ImportQueue::read_job(&recovered.open().unwrap(), 1).unwrap();
        assert_eq!(job.state, "completed");
        assert!(job.recovered);
        assert_eq!(job.receipt.unwrap().match_id, 7);
        assert!(recovered.cancel(1).is_err());
        assert_eq!(saved_match(&recovered, &source), library_before);
    }

    #[test]
    fn cancel_during_recovery_returns_existing_receipt_not_cancelled() {
        let temporary = tempfile::tempdir().unwrap();
        let queue = ImportQueue::new(temporary.path()).unwrap();
        let source = temporary.path().join("committed.dem");
        std::fs::write(&source, b"PBDEMS2\0saved source").unwrap();
        let source = source.to_string_lossy().into_owned();
        let connection = queue.open().unwrap();
        connection
            .execute(
                "INSERT INTO import_jobs(demo_path,state,recovered)
                 VALUES (?1,'queued',1)",
                [&source],
            )
            .unwrap();
        seed_committed_match(&queue, &source);
        let library_before = saved_match(&queue, &source);
        let queued = queue.cancel(1).unwrap();
        assert_eq!(queued.state, "completed");
        assert_eq!(queued.receipt.as_ref().unwrap().match_id, 7);

        // Recreate the narrow window after a recovered worker claimed the
        // row but before it persisted the existing library receipt.
        connection
            .execute(
                "UPDATE import_jobs SET state='running', receipt=NULL WHERE id=1",
                [],
            )
            .unwrap();
        let control = ImportControl::new();
        *queue.current.lock().unwrap() = Some((1, control.clone()));
        let running = queue.cancel(1).unwrap();
        assert_eq!(running.state, "completed");
        assert_eq!(running.receipt.as_ref().unwrap().match_id, 7);
        assert!(control.can_cancel(), "existing match must not be cancelled");
        queue.finish(1, Ok(running.receipt.unwrap())).unwrap();
        assert_eq!(saved_match(&queue, &source), library_before);
    }
}
