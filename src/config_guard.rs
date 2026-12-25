//! Transactional CS2 configuration backup/restore journal (Trap T-06) and
//! RAII Windows keep-awake execution-state guard (Trap T-60).
//!
//! `USRLOCALCSGO` redirects most user-local writes during offline capture, but
//! Source 2 can still mutate `game/csgo/cfg/{ServerConfig.vdf,boot.vcfg}` and
//! `Steam/userdata/<id>/730/local/cfg/*`. Before any Mode 1 live-CS2 capture
//! launch, `ConfigJournal::open` snapshots and SHA-256 hashes those targets into
//! a persisted journal directory (`active-journal.json` + `backup-blobs/`).
//!
//! Drifted, deleted, or newly created files under those targets are restored
//! byte-for-byte on normal exit, cancellation, error (`Drop`), AND on next
//! application startup via `recover_unclosed_journal` if a process crashed or
//! was hard-killed mid-capture.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::Write;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

pub const CONFIG_JOURNAL_VERSION: u32 = 1;
pub const ACTIVE_JOURNAL_FILENAME: &str = "active-journal.json";
pub const BACKUP_BLOBS_DIRNAME: &str = "backup-blobs";

/// Win32 `SetThreadExecutionState` flags (Trap T-60).
pub const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
pub const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
pub const ES_CONTINUOUS: u32 = 0x8000_0000;
pub const KEEP_AWAKE_ACQUIRE_FLAGS: u32 = ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED;
pub const KEEP_AWAKE_RELEASE_FLAGS: u32 = ES_CONTINUOUS;

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

static NEXT_OPEN_JOURNAL_ID: AtomicU64 = AtomicU64::new(1);
static ACTIVE_KEEP_AWAKE_COUNT: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug, Clone)]
struct OpenJournalRecord {
    open_id: u64,
    journal_dir: PathBuf,
    cs2_key: PathBuf,
    cs2_install_root: PathBuf,
}

fn open_journals() -> &'static Mutex<Vec<OpenJournalRecord>> {
    static REGISTRY: OnceLock<Mutex<Vec<OpenJournalRecord>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(Vec::new()))
}

fn strip_verbatim_prefix(raw: &str) -> &str {
    raw.strip_prefix(r"\\?\").unwrap_or(raw)
}

fn normalize_path_key(path: &Path) -> PathBuf {
    let resolved = match path.canonicalize() {
        Ok(canon) => canon,
        Err(_) => match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => parent
                .canonicalize()
                .map(|p| p.join(name))
                .unwrap_or_else(|_| path.to_path_buf()),
            _ => path.to_path_buf(),
        },
    };
    #[cfg(windows)]
    {
        let text = resolved.to_string_lossy();
        PathBuf::from(strip_verbatim_prefix(&text).to_ascii_lowercase())
    }
    #[cfg(not(windows))]
    {
        resolved
    }
}

fn sha256_bytes(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn write_atomic_synced(destination: &Path, bytes: &[u8]) -> Result<(), String> {
    let parent = destination.parent().ok_or_else(|| {
        format!(
            "target path has no parent directory: {}",
            destination.display()
        )
    })?;
    fs::create_dir_all(parent)
        .map_err(|e| format!("cannot create parent directory {}: {e}", parent.display()))?;
    let unique = NEXT_OPEN_JOURNAL_ID.fetch_add(1, Ordering::Relaxed);
    let file_name = destination
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("target");
    let temp_path = parent.join(format!(".{file_name}.ds-tmp-{unique}"));
    {
        let mut temp = File::create(&temp_path).map_err(|e| {
            format!(
                "cannot create temporary restore file {}: {e}",
                temp_path.display()
            )
        })?;
        temp.write_all(bytes)
            .and_then(|_| temp.sync_all())
            .map_err(|e| {
                let _ = fs::remove_file(&temp_path);
                format!(
                    "cannot flush temporary restore file {}: {e}",
                    temp_path.display()
                )
            })?;
    }
    fs::rename(&temp_path, destination).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        format!(
            "cannot atomically replace {} from {}: {e}",
            destination.display(),
            temp_path.display()
        )
    })
}

/// Resolves `<cs2_root>/game/csgo/cfg` and `<cs2_root>` from `<cs2_root>/game/bin/win64/cs2.exe`.
pub fn resolve_cs2_game_cfg_dir(cs2_exe: &Path) -> Result<(PathBuf, PathBuf), String> {
    let game_dir = cs2_exe
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .ok_or_else(|| {
            format!(
                "CS2 executable path does not match <root>/game/bin/win64/cs2.exe: {}",
                cs2_exe.display()
            )
        })?;
    let install_root = game_dir.parent().unwrap_or(game_dir).to_path_buf();
    let csgo_dir = game_dir.join("csgo");
    if !csgo_dir.is_dir() {
        return Err(format!(
            "CS2 game/csgo directory does not exist beside executable: {}",
            csgo_dir.display()
        ));
    }
    Ok((install_root, csgo_dir.join("cfg")))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub target_path: PathBuf,
    pub existed_before: bool,
    pub sha256: Option<String>,
    pub byte_len: u64,
    pub blob_filename: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackedDirectory {
    pub dir_path: PathBuf,
    pub existed_before: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedConfigJournal {
    pub version: u32,
    pub cs2_exe: PathBuf,
    pub cs2_install_root: PathBuf,
    pub entries: Vec<JournalEntry>,
    pub tracked_userdata_dirs: Vec<TrackedDirectory>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSummary {
    pub checked_files: usize,
    pub restored_drifted_files: usize,
    pub removed_created_files: usize,
    pub unchanged_files: usize,
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut children: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("cannot read config directory {}: {e}", dir.display()))?
        .map(|entry| {
            entry
                .map(|e| e.path())
                .map_err(|e| format!("cannot inspect entry in {}: {e}", dir.display()))
        })
        .collect::<Result<_, _>>()?;
    children.sort();
    for path in children {
        let meta = fs::symlink_metadata(&path)
            .map_err(|e| format!("cannot stat {}: {e}", path.display()))?;
        if meta.is_dir() {
            collect_files_recursive(&path, out)?;
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn remove_empty_subdirectories(root: &Path, keep_root: bool) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            remove_empty_subdirectories(&path, false);
        }
    }
    if !keep_root {
        let _ = fs::remove_dir(root);
    }
}

fn snapshot_single_target(
    target_path: PathBuf,
    index: usize,
    blobs_dir: &Path,
) -> Result<JournalEntry, String> {
    if !target_path.exists() {
        return Ok(JournalEntry {
            target_path,
            existed_before: false,
            sha256: None,
            byte_len: 0,
            blob_filename: None,
        });
    }
    let bytes = fs::read(&target_path).map_err(|e| {
        format!(
            "cannot snapshot CS2 config file {}: {e}",
            target_path.display()
        )
    })?;
    let digest = sha256_bytes(&bytes);
    let blob_name = format!("{index:04}_{digest}.blob");
    let blob_path = blobs_dir.join(&blob_name);
    write_atomic_synced(&blob_path, &bytes)?;
    Ok(JournalEntry {
        target_path,
        existed_before: true,
        sha256: Some(digest),
        byte_len: bytes.len() as u64,
        blob_filename: Some(blob_name),
    })
}

fn execute_journal_restore(
    journal_dir: &Path,
    persisted: &PersistedConfigJournal,
) -> Result<RestoreSummary, String> {
    if persisted.version != CONFIG_JOURNAL_VERSION {
        return Err(format!(
            "unsupported config journal version {}",
            persisted.version
        ));
    }
    let blobs_dir = journal_dir.join(BACKUP_BLOBS_DIRNAME);

    // Phase 1: Validate every backup blob hash BEFORE modifying any user config file.
    let mut verified_blobs: Vec<Option<Vec<u8>>> = Vec::with_capacity(persisted.entries.len());
    for entry in &persisted.entries {
        if entry.existed_before {
            let expected_hash = entry
                .sha256
                .as_deref()
                .ok_or("corrupt config journal: existed_before entry missing sha256")?;
            let blob_name = entry
                .blob_filename
                .as_deref()
                .ok_or("corrupt config journal: existed_before entry missing blob_filename")?;
            let blob_path = blobs_dir.join(blob_name);
            let blob_bytes = fs::read(&blob_path).map_err(|e| {
                format!(
                    "cannot read config backup blob {}: {e}",
                    blob_path.display()
                )
            })?;
            let actual_blob_hash = sha256_bytes(&blob_bytes);
            if actual_blob_hash != expected_hash || blob_bytes.len() as u64 != entry.byte_len {
                return Err(format!(
                    "config backup blob integrity check failed for {} (expected {}, got {})",
                    blob_path.display(),
                    expected_hash,
                    actual_blob_hash
                ));
            }
            verified_blobs.push(Some(blob_bytes));
        } else {
            verified_blobs.push(None);
        }
    }

    // Phase 2: Restore drifted or deleted pre-existing files and delete newly created files.
    let mut summary = RestoreSummary::default();
    let mut known_targets: BTreeSet<PathBuf> = BTreeSet::new();

    for (entry, maybe_blob) in persisted.entries.iter().zip(verified_blobs.into_iter()) {
        summary.checked_files += 1;

        if entry.existed_before {
            let expected_hash = entry.sha256.as_deref().unwrap();
            let blob_bytes = maybe_blob.unwrap();
            let needs_restore = match fs::read(&entry.target_path) {
                Ok(current_bytes) => {
                    current_bytes.len() as u64 != entry.byte_len
                        || sha256_bytes(&current_bytes) != expected_hash
                }
                Err(_) => true,
            };

            if needs_restore {
                write_atomic_synced(&entry.target_path, &blob_bytes)?;
                let verify_bytes = fs::read(&entry.target_path).map_err(|e| {
                    format!(
                        "cannot re-verify restored config file {}: {e}",
                        entry.target_path.display()
                    )
                })?;
                if sha256_bytes(&verify_bytes) != expected_hash {
                    return Err(format!(
                        "post-restore SHA-256 mismatch on {}",
                        entry.target_path.display()
                    ));
                }
                summary.restored_drifted_files += 1;
            } else {
                summary.unchanged_files += 1;
            }
        } else if entry.target_path.exists() {
            fs::remove_file(&entry.target_path).map_err(|e| {
                format!(
                    "cannot remove capture-created config file {}: {e}",
                    entry.target_path.display()
                )
            })?;
            summary.removed_created_files += 1;
        } else {
            summary.unchanged_files += 1;
        }

        known_targets.insert(normalize_path_key(&entry.target_path));
    }

    // Phase 3: Remove any brand-new files created inside tracked userdata `730/local/cfg/*` dirs.
    for tracked_dir in &persisted.tracked_userdata_dirs {
        if !tracked_dir.dir_path.is_dir() {
            continue;
        }
        let mut current_files = Vec::new();
        collect_files_recursive(&tracked_dir.dir_path, &mut current_files)?;
        for file_path in current_files {
            if !known_targets.contains(&normalize_path_key(&file_path)) {
                fs::remove_file(&file_path).map_err(|e| {
                    format!(
                        "cannot remove unexpected capture-created userdata config {}: {e}",
                        file_path.display()
                    )
                })?;
                summary.removed_created_files += 1;
            }
        }
        remove_empty_subdirectories(&tracked_dir.dir_path, tracked_dir.existed_before);
    }

    // Phase 4: Mark journal closed by removing `active-journal.json` and `backup-blobs/`.
    let active_path = journal_dir.join(ACTIVE_JOURNAL_FILENAME);
    if active_path.exists() {
        fs::remove_file(&active_path).map_err(|e| {
            format!(
                "restored configs, but could not remove {}: {e}",
                active_path.display()
            )
        })?;
    }
    if blobs_dir.exists() {
        let _ = fs::remove_dir_all(&blobs_dir);
    }

    Ok(summary)
}

/// Checks whether an unclosed `active-journal.json` exists on disk in `journal_dir`.
pub fn has_unclosed_journal_on_disk(journal_dir: &Path) -> bool {
    journal_dir.join(ACTIVE_JOURNAL_FILENAME).is_file()
}

/// Returns true if an in-process `ConfigJournalGuard` is currently open and protecting `cs2_exe`.
pub fn has_open_journal_for_cs2(cs2_exe: &Path) -> bool {
    let key = normalize_path_key(cs2_exe);
    let guard = open_journals()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.iter().any(|rec| rec.cs2_key == key)
}

/// Returns the install root of an active open journal covering `cs2_exe`, if one is held.
pub fn open_journal_install_root_for_cs2(cs2_exe: &Path) -> Option<PathBuf> {
    let key = normalize_path_key(cs2_exe);
    let guard = open_journals()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard
        .iter()
        .find(|rec| rec.cs2_key == key)
        .map(|rec| rec.cs2_install_root.clone())
}

/// Startup crash recovery (Trap T-06): inspects `journal_dir` for an unclosed
/// `active-journal.json` left behind by a killed/crashed session, restores any
/// drifted CS2 / Steam userdata configs byte-for-byte, and closes the journal.
///
/// Refuses to clobber an active in-process `ConfigJournalGuard` in the same process.
pub fn recover_unclosed_journal(journal_dir: &Path) -> Result<Option<RestoreSummary>, String> {
    let active_path = journal_dir.join(ACTIVE_JOURNAL_FILENAME);
    if !active_path.is_file() {
        return Ok(None);
    }
    let dir_key = normalize_path_key(journal_dir);
    {
        let guard = open_journals()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.iter().any(|rec| rec.journal_dir == dir_key) {
            return Err(format!(
                "config journal in {} is actively held by an open in-process guard; cannot run crash recovery while capture is active",
                journal_dir.display()
            ));
        }
    }

    let raw = fs::read(&active_path).map_err(|e| {
        format!(
            "cannot read unclosed config journal {}: {e}",
            active_path.display()
        )
    })?;
    let persisted: PersistedConfigJournal = serde_json::from_slice(&raw).map_err(|e| {
        format!(
            "invalid unclosed config journal {}: {e}",
            active_path.display()
        )
    })?;
    let summary = execute_journal_restore(journal_dir, &persisted)?;
    Ok(Some(summary))
}

pub struct ConfigJournal;

impl ConfigJournal {
    /// Opens a transactional config backup journal before launching live Steam CS2 (Mode 1).
    ///
    /// Snapshots and SHA-256 hashes:
    /// - `<cs2>/game/csgo/cfg/ServerConfig.vdf`
    /// - `<cs2>/game/csgo/cfg/boot.vcfg`
    /// - `<Steam>/userdata/<id>/730/local/cfg/*` (when `userdata_cfg_dir` is supplied)
    ///
    /// If an unclosed `active-journal.json` from an earlier crash is sitting on disk,
    /// `open` recovers it first so pre-crash user settings are never overwritten by
    /// post-crash state!
    pub fn open(
        journal_dir: &Path,
        cs2_exe: &Path,
        userdata_cfg_dir: Option<&Path>,
    ) -> Result<ConfigJournalGuard, String> {
        if !cs2_exe.is_file() {
            return Err(format!(
                "cannot open CS2 config journal: CS2 executable is missing at {}",
                cs2_exe.display()
            ));
        }
        let (cs2_install_root, game_cfg_dir) = resolve_cs2_game_cfg_dir(cs2_exe)?;
        fs::create_dir_all(journal_dir).map_err(|e| {
            format!(
                "cannot create config journal directory {}: {e}",
                journal_dir.display()
            )
        })?;

        let dir_key = normalize_path_key(journal_dir);
        let cs2_key = normalize_path_key(cs2_exe);

        {
            let guard = open_journals()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if guard
                .iter()
                .any(|rec| rec.journal_dir == dir_key || rec.cs2_key == cs2_key)
            {
                return Err(
                    "a CS2 config journal guard is already open for this runtime or journal directory"
                        .into(),
                );
            }
        }

        // If a previous session crashed leaving `active-journal.json` behind, restore it FIRST
        // so we never snapshot post-crash mutated configs as the user's baseline.
        if journal_dir.join(ACTIVE_JOURNAL_FILENAME).is_file() {
            recover_unclosed_journal(journal_dir)?;
        }

        let blobs_dir = journal_dir.join(BACKUP_BLOBS_DIRNAME);
        if blobs_dir.exists() {
            fs::remove_dir_all(&blobs_dir).map_err(|e| {
                format!(
                    "cannot clean stale backup-blobs directory {}: {e}",
                    blobs_dir.display()
                )
            })?;
        }
        fs::create_dir_all(&blobs_dir).map_err(|e| {
            format!(
                "cannot create backup-blobs directory {}: {e}",
                blobs_dir.display()
            )
        })?;

        let mut target_paths = vec![
            game_cfg_dir.join("ServerConfig.vdf"),
            game_cfg_dir.join("boot.vcfg"),
        ];

        let mut tracked_userdata_dirs = Vec::new();
        if let Some(ud_dir) = userdata_cfg_dir {
            let existed_before = ud_dir.is_dir();
            if existed_before {
                collect_files_recursive(ud_dir, &mut target_paths)?;
            }
            tracked_userdata_dirs.push(TrackedDirectory {
                dir_path: ud_dir.to_path_buf(),
                existed_before,
            });
        }

        let mut entries = Vec::with_capacity(target_paths.len());
        for (index, target) in target_paths.into_iter().enumerate() {
            entries.push(snapshot_single_target(target, index, &blobs_dir)?);
        }

        let persisted = PersistedConfigJournal {
            version: CONFIG_JOURNAL_VERSION,
            cs2_exe: cs2_exe.to_path_buf(),
            cs2_install_root: cs2_install_root.clone(),
            entries,
            tracked_userdata_dirs,
        };
        let encoded = serde_json::to_vec_pretty(&persisted)
            .map_err(|e| format!("cannot serialize config journal: {e}"))?;
        let active_path = journal_dir.join(ACTIVE_JOURNAL_FILENAME);
        write_atomic_synced(&active_path, &encoded)?;

        let open_id = NEXT_OPEN_JOURNAL_ID.fetch_add(1, Ordering::Relaxed);
        {
            let mut guard = open_journals()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            guard.push(OpenJournalRecord {
                open_id,
                journal_dir: dir_key,
                cs2_key: cs2_key.clone(),
                cs2_install_root: normalize_path_key(&cs2_install_root),
            });
        }

        Ok(ConfigJournalGuard {
            open_id,
            journal_dir: journal_dir.to_path_buf(),
            active_journal_path: active_path,
            cs2_key,
            cs2_install_root_key: normalize_path_key(&cs2_install_root),
            persisted,
            closed: false,
        })
    }
}

/// RAII transactional guard holding an open CS2 config snapshot journal.
///
/// Restores any drifted config files byte-for-byte on `.restore_and_close()` or `Drop`.
pub struct ConfigJournalGuard {
    open_id: u64,
    journal_dir: PathBuf,
    active_journal_path: PathBuf,
    cs2_key: PathBuf,
    cs2_install_root_key: PathBuf,
    persisted: PersistedConfigJournal,
    closed: bool,
}

impl ConfigJournalGuard {
    pub fn is_open(&self) -> bool {
        if self.closed {
            return false;
        }
        let guard = open_journals()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.iter().any(|rec| rec.open_id == self.open_id)
    }

    pub fn covers_cs2_exe(&self, cs2_exe: &Path) -> bool {
        self.is_open() && self.cs2_key == normalize_path_key(cs2_exe)
    }

    pub fn cs2_install_root_key(&self) -> &Path {
        &self.cs2_install_root_key
    }

    pub fn active_journal_path(&self) -> &Path {
        &self.active_journal_path
    }

    pub fn snapshot(&self) -> &PersistedConfigJournal {
        &self.persisted
    }

    fn unregister(&self) {
        let mut guard = open_journals()
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        guard.retain(|rec| rec.open_id != self.open_id);
    }

    /// Explicitly restores all drifted files byte-for-byte and closes the journal.
    pub fn restore_and_close(mut self) -> Result<RestoreSummary, String> {
        self.closed = true;
        self.unregister();
        execute_journal_restore(&self.journal_dir, &self.persisted)
    }

    /// Test-only helper that simulates an abrupt OS process kill (`SIGKILL` / `TerminateProcess` / power loss):
    /// drops the in-memory registration WITHOUT running `Drop` restore, leaving `active-journal.json`
    /// and `backup-blobs/` intact on disk for next-startup `recover_unclosed_journal` verification.
    #[cfg(test)]
    pub(crate) fn simulate_hard_kill_without_drop(mut self) {
        self.closed = true;
        self.unregister();
        std::mem::forget(self);
    }
}

impl Drop for ConfigJournalGuard {
    fn drop(&mut self) {
        if !self.closed {
            self.closed = true;
            self.unregister();
            if let Err(err) = execute_journal_restore(&self.journal_dir, &self.persisted) {
                log::error!(
                    "CS2 config journal restore in Drop failed (journal left on disk for startup recovery): {err}"
                );
            }
        }
    }
}

/// Returns the current number of active in-process `KeepAwakeGuard` instances.
pub fn active_keep_awake_count() -> usize {
    ACTIVE_KEEP_AWAKE_COUNT.load(Ordering::SeqCst)
}

#[cfg(windows)]
fn default_set_execution_state(flags: u32) -> Result<u32, String> {
    // SAFETY: `SetThreadExecutionState` takes a bitmask of `ES_*` constants and has no pointer preconditions.
    let previous = unsafe { SetThreadExecutionState(flags) };
    if previous == 0 {
        Err(format!("SetThreadExecutionState(0x{flags:08x}) returned 0"))
    } else {
        Ok(previous)
    }
}

#[cfg(not(windows))]
fn default_set_execution_state(flags: u32) -> Result<u32, String> {
    Ok(flags)
}

/// RAII Windows keep-awake guard (Trap T-60).
///
/// Requests `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED)`
/// on acquisition and releases it with `SetThreadExecutionState(ES_CONTINUOUS)` in `Drop`
/// on the same thread across success, cancellation, error, or panic unwind.
pub struct KeepAwakeGuard {
    releaser: Box<dyn FnMut(u32) -> Result<u32, String>>,
    released: bool,
    /// `SetThreadExecutionState` is per-thread on Windows; keep `!Send` + `!Sync`
    /// so `Drop` always runs on the thread that acquired the execution state.
    _thread_bound: PhantomData<*const ()>,
}

impl KeepAwakeGuard {
    /// Acquires the Windows system + display keep-awake state on the current thread.
    pub fn acquire() -> Result<Self, String> {
        Self::acquire_with(default_set_execution_state)
    }

    /// Acquires keep-awake state using a custom execution-state backend (used for deterministic flag tests).
    pub fn acquire_with<F>(mut backend: F) -> Result<Self, String>
    where
        F: FnMut(u32) -> Result<u32, String> + 'static,
    {
        backend(KEEP_AWAKE_ACQUIRE_FLAGS)?;
        ACTIVE_KEEP_AWAKE_COUNT.fetch_add(1, Ordering::SeqCst);
        Ok(Self {
            releaser: Box::new(backend),
            released: false,
            _thread_bound: PhantomData,
        })
    }

    pub fn release(mut self) -> Result<(), String> {
        self.released = true;
        ACTIVE_KEEP_AWAKE_COUNT.fetch_sub(1, Ordering::SeqCst);
        (self.releaser)(KEEP_AWAKE_RELEASE_FLAGS).map(|_| ())
    }
}

impl Drop for KeepAwakeGuard {
    fn drop(&mut self) {
        if !self.released {
            self.released = true;
            ACTIVE_KEEP_AWAKE_COUNT.fetch_sub(1, Ordering::SeqCst);
            if let Err(err) = (self.releaser)(KEEP_AWAKE_RELEASE_FLAGS) {
                log::warn!("failed to release thread execution state in Drop: {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    struct DummyCs2Layout {
        _temp: tempfile::TempDir,
        cs2_exe: PathBuf,
        server_config: PathBuf,
        boot_vcfg: PathBuf,
        userdata_cfg_dir: PathBuf,
        video_txt: PathBuf,
        user_keys_vcfg: PathBuf,
        journal_dir: PathBuf,
    }

    impl DummyCs2Layout {
        fn new() -> Self {
            let temp = tempfile::TempDir::new().unwrap();
            let root = temp.path();
            let bin_dir = root.join("cs2_install/game/bin/win64");
            let game_cfg = root.join("cs2_install/game/csgo/cfg");
            let userdata_cfg_dir = root.join("steam/userdata/123456789/730/local/cfg");
            let journal_dir = root.join("journal");

            fs::create_dir_all(&bin_dir).unwrap();
            fs::create_dir_all(&game_cfg).unwrap();
            fs::create_dir_all(&userdata_cfg_dir).unwrap();

            let cs2_exe = bin_dir.join("cs2.exe");
            let server_config = game_cfg.join("ServerConfig.vdf");
            let boot_vcfg = game_cfg.join("boot.vcfg");
            let video_txt = userdata_cfg_dir.join("cs2_video.txt");
            let user_keys_vcfg = userdata_cfg_dir.join("cs2_user_keys_0_slot0.vcfg");

            fs::write(&cs2_exe, b"synthetic-cs2-binary").unwrap();
            fs::write(
                &server_config,
                b"\"ServerConfig\"\n{\n\t\"map\"\t\"de_inferno\"\n}\n",
            )
            .unwrap();
            // Intentionally leave `boot.vcfg` absent initially in one path or write bytes:
            fs::write(&boot_vcfg, b"\"boot\"\n{\n\t\"safe\"\t\"1\"\n}\n").unwrap();
            fs::write(
                &video_txt,
                b"\"video.cfg\"\n{\n\t\"setting.defaultres\"\t\"1920\"\n\t\"setting.defaultresheight\"\t\"1080\"\n}\n",
            )
            .unwrap();
            fs::write(
                &user_keys_vcfg,
                b"bind \"v\" \"+voicerecord\"\r\n\x00\xffbinary-tail",
            )
            .unwrap();

            Self {
                _temp: temp,
                cs2_exe,
                server_config,
                boot_vcfg,
                userdata_cfg_dir,
                video_txt,
                user_keys_vcfg,
                journal_dir,
            }
        }
    }

    #[test]
    fn normal_exit_and_drop_restore_drifted_deleted_and_created_configs_byte_for_byte() {
        let layout = DummyCs2Layout::new();
        let orig_server = fs::read(&layout.server_config).unwrap();
        let orig_boot = fs::read(&layout.boot_vcfg).unwrap();
        let orig_video = fs::read(&layout.video_txt).unwrap();
        let orig_keys = fs::read(&layout.user_keys_vcfg).unwrap();

        assert!(!has_open_journal_for_cs2(&layout.cs2_exe));
        let guard = ConfigJournal::open(
            &layout.journal_dir,
            &layout.cs2_exe,
            Some(&layout.userdata_cfg_dir),
        )
        .unwrap();
        assert!(guard.is_open());
        assert!(has_open_journal_for_cs2(&layout.cs2_exe));
        assert!(has_unclosed_journal_on_disk(&layout.journal_dir));

        // Mutate ServerConfig.vdf & cs2_video.txt, delete user_keys, and inject a stray userdata file.
        fs::write(&layout.server_config, b"MUTATED_BY_CS2").unwrap();
        fs::write(
            &layout.video_txt,
            b"\"video.cfg\" { \"setting.defaultres\" \"1280\" }",
        )
        .unwrap();
        fs::remove_file(&layout.user_keys_vcfg).unwrap();
        let stray_file = layout.userdata_cfg_dir.join("cs2_machine_convars.vcfg");
        fs::write(&stray_file, b"stray-capture-write").unwrap();

        let summary = guard.restore_and_close().unwrap();
        assert!(!has_open_journal_for_cs2(&layout.cs2_exe));
        assert!(!has_unclosed_journal_on_disk(&layout.journal_dir));
        assert_eq!(summary.restored_drifted_files, 3);
        assert_eq!(summary.removed_created_files, 1);
        assert_eq!(summary.unchanged_files, 1); // boot.vcfg untouched

        assert_eq!(fs::read(&layout.server_config).unwrap(), orig_server);
        assert_eq!(fs::read(&layout.boot_vcfg).unwrap(), orig_boot);
        assert_eq!(fs::read(&layout.video_txt).unwrap(), orig_video);
        assert_eq!(fs::read(&layout.user_keys_vcfg).unwrap(), orig_keys);
        assert!(!stray_file.exists());
    }

    #[test]
    fn simulated_crash_or_kill_restores_configs_byte_for_byte_on_next_startup() {
        let layout = DummyCs2Layout::new();
        // Test absent-before-capture `boot.vcfg` too: if CS2 creates it before crashing,
        // startup recovery must remove it while restoring pre-existing files byte-for-byte.
        fs::remove_file(&layout.boot_vcfg).unwrap();

        let orig_server = fs::read(&layout.server_config).unwrap();
        let orig_video = fs::read(&layout.video_txt).unwrap();
        let orig_keys = fs::read(&layout.user_keys_vcfg).unwrap();

        let guard = ConfigJournal::open(
            &layout.journal_dir,
            &layout.cs2_exe,
            Some(&layout.userdata_cfg_dir),
        )
        .unwrap();

        // Simulate CS2 overwriting configs and creating boot.vcfg + stray file, then hard-crashing.
        fs::write(&layout.server_config, b"corrupted-after-crash").unwrap();
        fs::write(&layout.boot_vcfg, b"newly-created-boot-vcfg").unwrap();
        fs::write(&layout.video_txt, b"low-res-mutated").unwrap();
        fs::write(&layout.user_keys_vcfg, b"overwritten-binds").unwrap();
        let stray = layout.userdata_cfg_dir.join("nested/stray.cfg");
        fs::create_dir_all(stray.parent().unwrap()).unwrap();
        fs::write(&stray, b"unexpected").unwrap();

        guard.simulate_hard_kill_without_drop();
        assert!(
            !has_open_journal_for_cs2(&layout.cs2_exe),
            "dead crashed session must not satisfy live open-journal guard"
        );
        assert!(has_unclosed_journal_on_disk(&layout.journal_dir));

        // Next app startup detects and recovers the unclosed journal.
        let recovered = recover_unclosed_journal(&layout.journal_dir)
            .unwrap()
            .expect("expected unclosed journal to be recovered");
        assert_eq!(recovered.restored_drifted_files, 3);
        assert_eq!(recovered.removed_created_files, 2); // boot.vcfg + nested/stray.cfg
        assert!(!has_unclosed_journal_on_disk(&layout.journal_dir));

        assert_eq!(fs::read(&layout.server_config).unwrap(), orig_server);
        assert!(!layout.boot_vcfg.exists());
        assert_eq!(fs::read(&layout.video_txt).unwrap(), orig_video);
        assert_eq!(fs::read(&layout.user_keys_vcfg).unwrap(), orig_keys);
        assert!(!stray.exists());

        // Subsequent startup check is a clean no-op.
        assert_eq!(recover_unclosed_journal(&layout.journal_dir).unwrap(), None);
    }

    #[test]
    fn cancel_or_error_drop_restores_configs_automatically() {
        let layout = DummyCs2Layout::new();
        let orig_video = fs::read(&layout.video_txt).unwrap();

        let run_failing_capture = || -> Result<(), &'static str> {
            let _guard = ConfigJournal::open(
                &layout.journal_dir,
                &layout.cs2_exe,
                Some(&layout.userdata_cfg_dir),
            )
            .unwrap();
            fs::write(&layout.video_txt, b"drifted-before-cancel").unwrap();
            Err("capture canceled by user")
        };

        assert_eq!(run_failing_capture(), Err("capture canceled by user"));
        assert!(!has_open_journal_for_cs2(&layout.cs2_exe));
        assert!(!has_unclosed_journal_on_disk(&layout.journal_dir));
        assert_eq!(fs::read(&layout.video_txt).unwrap(), orig_video);
    }

    #[test]
    fn keep_awake_raii_guard_releases_on_success_cancel_and_failure() {
        let baseline = active_keep_awake_count();
        let calls: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));

        let make_backend = || {
            let log = Rc::clone(&calls);
            move |flags: u32| -> Result<u32, String> {
                log.borrow_mut().push(flags);
                Ok(0x8000_0000)
            }
        };

        // 1. Normal success scope
        {
            let guard = KeepAwakeGuard::acquire_with(make_backend()).unwrap();
            assert_eq!(active_keep_awake_count(), baseline + 1);
            guard.release().unwrap();
        }
        assert_eq!(active_keep_awake_count(), baseline);

        // 2. Canceled scope (dropped via early Err return)
        let canceled: Result<(), &str> = (|| {
            let _guard = KeepAwakeGuard::acquire_with(make_backend()).unwrap();
            assert_eq!(active_keep_awake_count(), baseline + 1);
            Err("canceled")
        })();
        assert!(canceled.is_err());
        assert_eq!(active_keep_awake_count(), baseline);

        // 3. Failure / panic unwind scope
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = KeepAwakeGuard::acquire_with(make_backend()).unwrap();
            assert_eq!(active_keep_awake_count(), baseline + 1);
            panic!("simulated capture failure");
        }));
        assert!(panicked.is_err());
        assert_eq!(active_keep_awake_count(), baseline);

        assert_eq!(
            *calls.borrow(),
            vec![
                KEEP_AWAKE_ACQUIRE_FLAGS,
                KEEP_AWAKE_RELEASE_FLAGS,
                KEEP_AWAKE_ACQUIRE_FLAGS,
                KEEP_AWAKE_RELEASE_FLAGS,
                KEEP_AWAKE_ACQUIRE_FLAGS,
                KEEP_AWAKE_RELEASE_FLAGS,
            ]
        );

        // 4. Real Win32 SetThreadExecutionState smoke test on Windows.
        {
            let real_guard = KeepAwakeGuard::acquire().unwrap();
            assert_eq!(active_keep_awake_count(), baseline + 1);
            drop(real_guard);
        }
        assert_eq!(active_keep_awake_count(), baseline);
    }
}
