//! A bounded Windows process group for a user-started offline capture.
//!
//! - Uses a named mutex (`Local\DemoStrikeOfflineCapture_v1`), `CREATE_SUSPENDED`,
//!   and a Windows Job Object configured with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`
//!   so every child (`cs2.exe`, `ffmpeg.exe`) is owned and cleaned up without `taskkill`.
//! - Computes dynamic capture time budgets scaled from planned take counts (Trap T-28)
//!   paired with `StalledLogWatchdog` early termination when console output stalls.
//! - Holds an RAII `KeepAwakeGuard` (Trap T-60) for the lifetime of the capture job,
//!   releasing system/display keep-awake on normal exit, cancellation, or error.

use crate::capture_request::PlannedTake;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

/// Minimum capture time budget for single-take / single-throw pilots (15 minutes).
pub const MIN_CAPTURE_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// Hard upper ceiling for multi-hour batch capture jobs (12 hours), replacing
/// the old 30-minute cap that truncated 16..=71 throw guides (Trap T-28).
pub const MAX_CAPTURE_TIMEOUT: Duration = Duration::from_secs(12 * 60 * 60);

/// Base CS2 + HLAE boot and demo load allowance (5 minutes).
pub const BASE_CAPTURE_BOOT_SECS: u64 = 5 * 60;

/// Per-planned-take time budget (90 seconds per take covering seek, lead-in, and 60fps encode).
pub const PER_PLANNED_TAKE_BUDGET_SECS: u64 = 90;

/// Default startup grace period before `runtime-console.log` must appear.
pub const DEFAULT_LOG_STARTUP_GRACE: Duration = Duration::from_secs(3 * 60);

/// Default maximum time without `runtime-console.log` growth before declaring a stall.
pub const DEFAULT_LOG_STALL_TIMEOUT: Duration = Duration::from_secs(3 * 60);

pub struct OwnedLaunch {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub current_dir: PathBuf,
    pub environment: Vec<(OsString, OsString)>,
}

/// Launch configuration for running an external tool inside a Windows Job Object
/// with stdout and stderr redirected cleanly to files.
#[derive(Debug, Clone)]
pub struct RedirectedJobLaunch {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub current_dir: PathBuf,
    pub environment: Vec<(OsString, OsString)>,
    pub stdout_path: PathBuf,
    pub stderr_path: PathBuf,
    pub mutex_name: Option<String>,
    pub keep_awake: bool,
    pub create_no_window: bool,
}

/// Computes a dynamic capture timeout scaled from the number of planned takes (Trap T-28).
///
/// Examples:
/// - 1..=3 takes (1 throw): 15 minutes (`MIN_CAPTURE_TIMEOUT`)
/// - 48 takes (16 throws): 77 minutes
/// - 123 takes (41 throws, median published guide): 189.5 minutes
/// - 213 takes (71 throws, largest published guide): 324.5 minutes (~5.4 hours)
pub fn capture_timeout_for_take_count(planned_take_count: usize) -> Duration {
    let takes = u64::try_from(planned_take_count).unwrap_or(u64::MAX);
    let raw_secs =
        BASE_CAPTURE_BOOT_SECS.saturating_add(takes.saturating_mul(PER_PLANNED_TAKE_BUDGET_SECS));
    Duration::from_secs(raw_secs).clamp(MIN_CAPTURE_TIMEOUT, MAX_CAPTURE_TIMEOUT)
}

/// Computes a dynamic capture timeout scaled from planned grenade throws (3 camera takes per throw).
pub fn capture_timeout_for_throw_count(planned_throw_count: usize) -> Duration {
    capture_timeout_for_take_count(planned_throw_count.saturating_mul(3))
}

/// Computes a dynamic capture timeout from concrete planned takes, tick rate, and seek lead-in.
pub fn capture_timeout_for_planned_takes(
    takes: &[PlannedTake],
    tick_rate: f64,
    lead_in_seconds: f64,
) -> Duration {
    let count_floor = capture_timeout_for_take_count(takes.len());
    if takes.is_empty() || !tick_rate.is_finite() || tick_rate <= 0.0 {
        return count_floor;
    }
    let safe_lead_in = if lead_in_seconds.is_finite() && lead_in_seconds > 0.0 {
        lead_in_seconds
    } else {
        5.0
    };
    let mut total_secs = BASE_CAPTURE_BOOT_SECS as f64;
    for take in takes {
        let span_ticks = (take.end_tick - take.start_tick).max(0) as f64;
        let span_secs = span_ticks / tick_rate;
        // Frame-by-frame 1080p60 HLAE encoding can run ~4x slower than real-time on dense smokes,
        // plus seek/setup overhead per take.
        total_secs += safe_lead_in + (span_secs * 4.0) + 45.0;
    }
    let computed = Duration::from_secs(total_secs.ceil() as u64);
    computed.max(count_floor).min(MAX_CAPTURE_TIMEOUT)
}

/// Watches `con_logfile` (`runtime-console.log`) for progress so a hung CS2/HLAE session
/// is stopped promptly even when the overall batch timeout is several hours (Trap T-28).
pub struct StalledLogWatchdog {
    log_path: PathBuf,
    startup_grace: Duration,
    stall_timeout: Duration,
    started_at: Instant,
    last_progress_at: Instant,
    saw_log_file: bool,
    last_byte_len: u64,
    last_modified: Option<SystemTime>,
}

impl StalledLogWatchdog {
    pub fn new(log_path: PathBuf, startup_grace: Duration, stall_timeout: Duration) -> Self {
        let now = Instant::now();
        Self {
            log_path,
            startup_grace,
            stall_timeout,
            started_at: now,
            last_progress_at: now,
            saw_log_file: false,
            last_byte_len: 0,
            last_modified: None,
        }
    }

    pub fn production(log_path: PathBuf) -> Self {
        Self::new(
            log_path,
            DEFAULT_LOG_STARTUP_GRACE,
            DEFAULT_LOG_STALL_TIMEOUT,
        )
    }

    pub fn log_path(&self) -> &Path {
        &self.log_path
    }

    /// Inspects the watched console log file for creation or growth.
    /// Returns `Err` when startup grace or stall timeout expires without progress.
    pub fn poll(&mut self) -> Result<Option<String>, String> {
        match fs::metadata(&self.log_path) {
            Ok(meta) if meta.is_file() => {
                let len = meta.len();
                let modified = meta.modified().ok();
                let progressed = !self.saw_log_file
                    || len != self.last_byte_len
                    || (modified.is_some() && modified != self.last_modified);
                if progressed {
                    self.saw_log_file = true;
                    self.last_byte_len = len;
                    self.last_modified = modified;
                    self.last_progress_at = Instant::now();
                    return Ok(None);
                }
                let stalled_for = self.last_progress_at.elapsed();
                if stalled_for >= self.stall_timeout {
                    return Err(format!(
                        "capture console log stalled with no progress for {:.1}s ({} bytes at {})",
                        stalled_for.as_secs_f64(),
                        self.last_byte_len,
                        self.log_path.display()
                    ));
                }
                Ok(None)
            }
            _ => {
                let waiting_for = self.started_at.elapsed();
                if waiting_for >= self.startup_grace {
                    return Err(format!(
                        "capture console log did not appear within {:.1}s startup grace ({})",
                        self.startup_grace.as_secs_f64(),
                        self.log_path.display()
                    ));
                }
                Ok(None)
            }
        }
    }
}

#[cfg(not(windows))]
pub fn run_owned(
    _launch: OwnedLaunch,
    _cancel: &AtomicBool,
    _timeout: Duration,
    _progress: impl FnMut(String),
) -> Result<(), String> {
    Err("offline capture is supported on Windows only".into())
}

#[cfg(not(windows))]
pub fn run_owned_with_watchdog(
    _launch: OwnedLaunch,
    _cancel: &AtomicBool,
    _timeout: Duration,
    _label: &str,
    _watchdog: &mut StalledLogWatchdog,
    _progress: impl FnMut(String),
) -> Result<(), String> {
    Err("offline capture is supported on Windows only".into())
}

#[cfg(not(windows))]
pub fn run_owned_with_monitor(
    _launch: OwnedLaunch,
    _cancel: &AtomicBool,
    _timeout: Duration,
    _label: &str,
    _progress: impl FnMut(String),
    _monitor: impl FnMut() -> Result<Option<String>, String>,
) -> Result<(), String> {
    Err("owned media QC is supported on Windows only".into())
}

#[cfg(not(windows))]
pub fn run_redirected_in_job(
    _launch: RedirectedJobLaunch,
    _cancel: &AtomicBool,
    _timeout: Duration,
    _label: &str,
    _progress: impl FnMut(String),
    _monitor: impl FnMut() -> Result<Option<String>, String>,
) -> Result<u32, String> {
    Err("owned Windows Job Object execution is supported on Windows only".into())
}

#[cfg(windows)]
pub fn run_owned(
    launch: OwnedLaunch,
    cancel: &AtomicBool,
    timeout: Duration,
    progress: impl FnMut(String),
) -> Result<(), String> {
    run_owned_with_monitor(launch, cancel, timeout, "Offline capture", progress, || {
        Ok(None)
    })
}

#[cfg(windows)]
pub fn run_owned_with_watchdog(
    launch: OwnedLaunch,
    cancel: &AtomicBool,
    timeout: Duration,
    label: &str,
    watchdog: &mut StalledLogWatchdog,
    progress: impl FnMut(String),
) -> Result<(), String> {
    run_owned_with_monitor(launch, cancel, timeout, label, progress, || watchdog.poll())
}

#[cfg(windows)]
pub fn run_owned_with_monitor(
    launch: OwnedLaunch,
    cancel: &AtomicBool,
    timeout: Duration,
    label: &str,
    mut progress: impl FnMut(String),
    monitor: impl FnMut() -> Result<Option<String>, String>,
) -> Result<(), String> {
    let spec = JobExecutionSpec {
        program: launch.program,
        args: launch.args,
        current_dir: launch.current_dir,
        environment: launch.environment,
        mutex_name: Some("Local\\DemoStrikeOfflineCapture_v1".to_string()),
        keep_awake: true,
        create_no_window: false,
        std_io: None,
    };
    let exit_code = run_in_job_core(spec, cancel, timeout, label, &mut progress, monitor)?;
    if exit_code != 0 {
        return Err(format!(
            "{label} process exited with code {exit_code}; inspect its diagnostics"
        ));
    }
    progress(format!(
        "{label} process exited. Outputs remain unreviewed until a person inspects motion, POV, and audio."
    ));
    Ok(())
}

/// Runs an external tool inside an owned Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`),
/// redirecting stdout and stderr to explicit files and returning the process exit code.
#[cfg(windows)]
pub fn run_redirected_in_job(
    launch: RedirectedJobLaunch,
    cancel: &AtomicBool,
    timeout: Duration,
    label: &str,
    mut progress: impl FnMut(String),
    monitor: impl FnMut() -> Result<Option<String>, String>,
) -> Result<u32, String> {
    let spec = JobExecutionSpec {
        program: launch.program,
        args: launch.args,
        current_dir: launch.current_dir,
        environment: launch.environment,
        mutex_name: launch.mutex_name,
        keep_awake: launch.keep_awake,
        create_no_window: launch.create_no_window,
        std_io: Some((launch.stdout_path, launch.stderr_path)),
    };
    run_in_job_core(spec, cancel, timeout, label, &mut progress, monitor)
}

#[cfg(windows)]
struct JobExecutionSpec {
    program: PathBuf,
    args: Vec<OsString>,
    current_dir: PathBuf,
    environment: Vec<(OsString, OsString)>,
    mutex_name: Option<String>,
    keep_awake: bool,
    create_no_window: bool,
    std_io: Option<(PathBuf, PathBuf)>,
}

#[cfg(windows)]
fn run_in_job_core(
    launch: JobExecutionSpec,
    cancel: &AtomicBool,
    timeout: Duration,
    label: &str,
    progress: &mut dyn FnMut(String),
    mut monitor: impl FnMut() -> Result<Option<String>, String>,
) -> Result<u32, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{
        CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, WAIT_ABANDONED,
        WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::Storage::FileSystem::{
        CREATE_ALWAYS, CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE,
        OPEN_EXISTING,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JobObjectBasicAccountingInformation, JobObjectExtendedLimitInformation,
        QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_NO_WINDOW, CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateMutexW,
        CreateProcessW, GetExitCodeProcess, PROCESS_INFORMATION, ReleaseMutex, ResumeThread,
        STARTF_USESTDHANDLES, STARTUPINFOW, TerminateProcess, WaitForSingleObject,
    };

    struct Handle(HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: this handle was returned by the Windows API and is owned here.
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }
    struct CaptureMutex(Handle);
    impl Drop for CaptureMutex {
        fn drop(&mut self) {
            // SAFETY: this thread acquired the mutex below and still owns it.
            unsafe {
                ReleaseMutex(self.0.0);
            }
        }
    }
    fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
        value.encode_wide().chain([0]).collect()
    }
    fn quoted(value: &std::ffi::OsStr) -> Vec<u16> {
        let mut out = vec![b'"' as u16];
        let mut slashes = 0usize;
        for c in value.encode_wide() {
            if c == b'\\' as u16 {
                slashes += 1;
                continue;
            }
            if c == b'"' as u16 {
                out.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2 + 1));
            } else {
                out.extend(std::iter::repeat_n(b'\\' as u16, slashes));
            }
            slashes = 0;
            out.push(c);
        }
        out.extend(std::iter::repeat_n(b'\\' as u16, slashes * 2));
        out.push(b'"' as u16);
        out
    }
    fn open_inheritable_file(path: &std::ffi::OsStr, write: bool) -> Result<Handle, String> {
        let wide_path = wide(path);
        let sa = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: std::ptr::null_mut(),
            bInheritHandle: 1,
        };
        let access = if write { GENERIC_WRITE } else { GENERIC_READ };
        let disposition = if write { CREATE_ALWAYS } else { OPEN_EXISTING };
        // SAFETY: `wide_path` is NUL-terminated and `sa` lives for the call duration.
        let raw = unsafe {
            CreateFileW(
                wide_path.as_ptr(),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                &sa,
                disposition,
                FILE_ATTRIBUTE_NORMAL,
                std::ptr::null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE || raw.is_null() {
            return Err(format!(
                "cannot open redirected stdio file {}: {}",
                Path::new(path).display(),
                std::io::Error::last_os_error()
            ));
        }
        Ok(Handle(raw))
    }

    if cancel.load(Ordering::Relaxed) {
        return Err("capture canceled before launch".into());
    }
    if timeout.is_zero() || timeout > MAX_CAPTURE_TIMEOUT {
        return Err(format!(
            "capture time budget must be between one second and {} hours",
            MAX_CAPTURE_TIMEOUT.as_secs() / 3600
        ));
    }
    if !launch.program.is_file() || !launch.current_dir.is_dir() {
        return Err("capture executable or working directory is missing".into());
    }

    let _capture_mutex = if let Some(mutex_label) = launch.mutex_name.as_deref() {
        let mutex_name = wide(std::ffi::OsStr::new(mutex_label));
        // SAFETY: a null security descriptor uses the current process defaults.
        let mutex = Handle(unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) });
        if mutex.0.is_null() {
            return Err(format!(
                "cannot create capture lock: {}",
                std::io::Error::last_os_error()
            ));
        }
        // A second window cannot launch another pilot between preflight and spawn.
        let acquired = unsafe { WaitForSingleObject(mutex.0, 0) };
        if acquired == WAIT_TIMEOUT {
            return Err("another DemoStrike offline capture is already active".into());
        }
        if acquired != WAIT_OBJECT_0 && acquired != WAIT_ABANDONED {
            return Err(format!(
                "cannot acquire capture lock: {}",
                std::io::Error::last_os_error()
            ));
        }
        Some(CaptureMutex(mutex))
    } else {
        None
    };

    // Trap T-60: Keep Windows system and display awake for long multi-throw capture batches;
    // released automatically in Drop across normal exit, cancel, timeout, or monitor error.
    let _keep_awake = if launch.keep_awake {
        Some(crate::config_guard::KeepAwakeGuard::acquire()?)
    } else {
        None
    };

    let program = wide(launch.program.as_os_str());
    let cwd = wide(launch.current_dir.as_os_str());
    let mut command_line = quoted(launch.program.as_os_str());
    for arg in &launch.args {
        command_line.push(b' ' as u16);
        command_line.extend(quoted(arg));
    }
    command_line.push(0);

    // Windows may expose per-drive pseudo variables whose names begin with
    // '='. The child has an explicit working directory and does not need them.
    let mut environment: Vec<_> = std::env::vars_os()
        .filter(|(key, value)| {
            !key.to_string_lossy().contains('=')
                && !key.to_string_lossy().contains('\0')
                && !value.to_string_lossy().contains('\0')
        })
        .collect();
    for (key, value) in launch.environment {
        if key.to_string_lossy().contains('=')
            || key.to_string_lossy().contains('\0')
            || value.to_string_lossy().contains('\0')
        {
            return Err("capture environment override is invalid".into());
        }
        environment.retain(|(old, _)| {
            !old.to_string_lossy()
                .eq_ignore_ascii_case(&key.to_string_lossy())
        });
        environment.push((key, value));
    }
    environment.sort_by_key(|(key, _)| key.to_string_lossy().to_ascii_lowercase());
    let mut block: Vec<u16> = Vec::new();
    for (key, value) in environment {
        block.extend(key.encode_wide());
        block.push(b'=' as u16);
        block.extend(value.encode_wide());
        block.push(0);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);

    let stdio_handles = if let Some((stdout_path, stderr_path)) = launch.std_io.as_ref() {
        if let Some(parent) = stdout_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create stdout directory: {e}"))?;
        }
        if let Some(parent) = stderr_path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create stderr directory: {e}"))?;
        }
        let stdin_h = open_inheritable_file(std::ffi::OsStr::new("NUL"), false)?;
        let stdout_h = open_inheritable_file(stdout_path.as_os_str(), true)?;
        let stderr_h = open_inheritable_file(stderr_path.as_os_str(), true)?;
        Some((stdin_h, stdout_h, stderr_h))
    } else {
        None
    };

    // SAFETY: null security attributes and name are valid; the returned handle
    // is immediately placed in an RAII wrapper.
    let job = Handle(unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) });
    if job.0.is_null() {
        return Err(format!(
            "cannot create capture job: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: limits has the layout and byte size required for this information class.
    if unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
            std::mem::size_of_val(&limits) as u32,
        )
    } == 0
    {
        return Err(format!(
            "cannot set capture job limit: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut startup = STARTUPINFOW::default();
    startup.cb = std::mem::size_of_val(&startup) as u32;
    let inherit_handles = if let Some((ref stdin_h, ref stdout_h, ref stderr_h)) = stdio_handles {
        startup.dwFlags |= STARTF_USESTDHANDLES;
        startup.hStdInput = stdin_h.0;
        startup.hStdOutput = stdout_h.0;
        startup.hStdError = stderr_h.0;
        1
    } else {
        0
    };
    let mut creation_flags = CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT;
    if launch.create_no_window {
        creation_flags |= CREATE_NO_WINDOW;
    }
    let mut pi = PROCESS_INFORMATION::default();
    // SAFETY: all wide buffers are NUL terminated, command_line is mutable,
    // and process/thread handles are closed below on every path.
    if unsafe {
        CreateProcessW(
            program.as_ptr(),
            command_line.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            inherit_handles,
            creation_flags,
            block.as_ptr().cast(),
            cwd.as_ptr(),
            &startup,
            &mut pi,
        )
    } == 0
    {
        return Err(format!(
            "offline capture launch failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    // Close our duplicates of redirected stdio handles immediately once the child inherited them.
    drop(stdio_handles);

    let process = Handle(pi.hProcess);
    let thread = Handle(pi.hThread);
    // No game code runs before the process is assigned. An assignment failure
    // terminates the still-suspended launcher and refuses the capture.
    if unsafe { AssignProcessToJobObject(job.0, process.0) } == 0 {
        let error = std::io::Error::last_os_error();
        unsafe {
            TerminateProcess(process.0, 1);
        }
        return Err(format!("cannot own capture child process: {error}"));
    }
    if cancel.load(Ordering::Relaxed) {
        unsafe {
            TerminateJobObject(job.0, 1);
        }
        return Err("capture canceled before game start".into());
    }
    if unsafe { ResumeThread(thread.0) } == u32::MAX {
        let error = std::io::Error::last_os_error();
        unsafe {
            TerminateJobObject(job.0, 1);
        }
        return Err(format!("cannot start owned capture process: {error}"));
    }
    progress(format!(
        "{label} running in an owned Windows job (PID {}).",
        pi.dwProcessId
    ));
    let started = Instant::now();
    let poll_interval = Duration::from_millis(100);
    loop {
        if cancel.load(Ordering::Relaxed) {
            unsafe {
                TerminateJobObject(job.0, 1);
            }
            return Err("capture canceled; owned game processes were stopped".into());
        }
        if started.elapsed() >= timeout {
            unsafe {
                TerminateJobObject(job.0, 1);
            }
            return Err(format!(
                "{label} exceeded its {} minute time budget; owned processes were stopped",
                (timeout.as_secs() / 60).max(1)
            ));
        }
        match monitor() {
            Ok(Some(message)) => progress(message),
            Ok(None) => {}
            Err(error) => {
                unsafe {
                    TerminateJobObject(job.0, 1);
                }
                return Err(format!(
                    "{label} stopped by output or disk monitor: {error}"
                ));
            }
        }
        let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
        // SAFETY: accounting is a correctly sized output buffer for this job query.
        if unsafe {
            QueryInformationJobObject(
                job.0,
                JobObjectBasicAccountingInformation,
                (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                std::mem::size_of_val(&accounting) as u32,
                std::ptr::null_mut(),
            )
        } == 0
        {
            return Err(format!(
                "cannot inspect owned capture processes: {}",
                std::io::Error::last_os_error()
            ));
        }
        if accounting.ActiveProcesses == 0 {
            let mut launcher_code = 0_u32;
            if unsafe { GetExitCodeProcess(process.0, &mut launcher_code) } == 0 {
                return Err(format!(
                    "cannot read launcher exit code: {}",
                    std::io::Error::last_os_error()
                ));
            }
            return Ok(launcher_code);
        }
        std::thread::sleep(poll_interval);
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::config_guard::active_keep_awake_count;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicBool;

    static OWNED_PROCESS_TEST: Mutex<()> = Mutex::new(());

    #[test]
    fn canceled_capture_does_not_start_a_process() {
        let canceled = AtomicBool::new(true);
        let missing = OwnedLaunch {
            program: PathBuf::from("missing-hlae.exe"),
            args: Vec::new(),
            current_dir: PathBuf::from("."),
            environment: Vec::new(),
        };
        assert!(
            run_owned(missing, &canceled, Duration::from_secs(60), |_| {})
                .unwrap_err()
                .contains("canceled before launch")
        );
    }

    #[test]
    fn scaled_timeout_supports_71_throw_guide_and_enforces_bounds() {
        // 1 throw (3 takes) hits the 15-minute minimum floor.
        let one_throw = capture_timeout_for_throw_count(1);
        assert_eq!(one_throw, Duration::from_secs(15 * 60));

        // 16 throws (48 takes) exceeds the old 30-minute hard cap.
        let sixteen_throws = capture_timeout_for_throw_count(16);
        assert!(sixteen_throws > Duration::from_secs(30 * 60));

        // 71 throws (213 takes, largest published guide) scales to a multi-hour workable budget
        // (~324.5 minutes) within MAX_CAPTURE_TIMEOUT (12 hours).
        let seventy_one_throws = capture_timeout_for_throw_count(71);
        assert_eq!(seventy_one_throws, Duration::from_secs(300 + 213 * 90));
        assert!(seventy_one_throws > Duration::from_secs(5 * 60 * 60));
        assert!(seventy_one_throws <= MAX_CAPTURE_TIMEOUT);

        // Planned-takes calculator also scales cleanly for 71 throws (213 takes).
        let takes: Vec<PlannedTake> = (0..213)
            .map(|i| PlannedTake {
                camera_role: "player_pov".into(),
                start_tick: 1000 + i * 500,
                end_tick: 1640 + i * 500, // 10 seconds at 64 tick
            })
            .collect();
        let detailed = capture_timeout_for_planned_takes(&takes, 64.0, 5.0);
        assert!(detailed >= seventy_one_throws);
        assert!(detailed <= MAX_CAPTURE_TIMEOUT);

        // Zero and >12h timeouts are rejected cleanly.
        let missing = OwnedLaunch {
            program: PathBuf::from("missing-hlae.exe"),
            args: Vec::new(),
            current_dir: PathBuf::from("."),
            environment: Vec::new(),
        };
        assert!(run_owned(missing, &AtomicBool::new(false), Duration::ZERO, |_| {}).is_err());
        let missing2 = OwnedLaunch {
            program: PathBuf::from("missing-hlae.exe"),
            args: Vec::new(),
            current_dir: PathBuf::from("."),
            environment: Vec::new(),
        };
        assert!(
            run_owned(
                missing2,
                &AtomicBool::new(false),
                MAX_CAPTURE_TIMEOUT + Duration::from_secs(1),
                |_| {}
            )
            .is_err()
        );
    }

    #[test]
    fn owned_job_harmless_exit_and_cancellation_release_keep_awake() {
        let _serial = OWNED_PROCESS_TEST.lock().unwrap();
        let awake_before = active_keep_awake_count();
        let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows root"));
        let whoami = windows.join("System32/whoami.exe");
        let idle = AtomicBool::new(false);
        let harmless = OwnedLaunch {
            current_dir: whoami.parent().unwrap().to_path_buf(),
            program: whoami,
            args: Vec::new(),
            environment: Vec::new(),
        };
        // Use a 71-throw budget (> 30m) to verify run_owned accepts scaled batch limits!
        let batch_timeout = capture_timeout_for_throw_count(71);
        run_owned(harmless, &idle, batch_timeout, |_| {}).unwrap();
        assert_eq!(active_keep_awake_count(), awake_before);

        let powershell = windows.join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let signal = std::sync::Arc::clone(&stop);
        let sender = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            signal.store(true, Ordering::Relaxed);
        });
        let sleeper = OwnedLaunch {
            current_dir: powershell.parent().unwrap().to_path_buf(),
            program: powershell,
            args: [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 20",
            ]
            .into_iter()
            .map(OsString::from)
            .collect(),
            environment: Vec::new(),
        };
        let started = Instant::now();
        let result = run_owned(sleeper, &stop, batch_timeout, |_| {});
        sender.join().unwrap();
        assert!(result.unwrap_err().contains("canceled"));
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(active_keep_awake_count(), awake_before);
    }

    #[test]
    fn owned_monitor_failure_terminates_child_job_and_releases_keep_awake() {
        let _serial = OWNED_PROCESS_TEST.lock().unwrap();
        let awake_before = active_keep_awake_count();
        let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows root"));
        let powershell = windows.join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let launch = OwnedLaunch {
            current_dir: powershell.parent().unwrap().to_path_buf(),
            program: powershell,
            args: [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 20",
            ]
            .into_iter()
            .map(OsString::from)
            .collect(),
            environment: Vec::new(),
        };
        let started = Instant::now();
        let result = run_owned_with_monitor(
            launch,
            &AtomicBool::new(false),
            Duration::from_secs(10),
            "Synthetic QC",
            |_| {},
            || Err("diagnostic limit reached".into()),
        );
        let error = result.unwrap_err();
        assert!(error.contains("diagnostic limit reached"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(active_keep_awake_count(), awake_before);
    }

    #[test]
    fn stalled_log_watchdog_stops_stalled_process_under_71_throw_budget() {
        let _serial = OWNED_PROCESS_TEST.lock().unwrap();
        let awake_before = active_keep_awake_count();
        let dir = tempfile::TempDir::new().unwrap();
        let log_path = dir.path().join("runtime-console.log");
        // Seed initial console log line, then launch a process that never appends again.
        fs::write(&log_path, b"[DemoStrike] boot tick 96\n").unwrap();

        let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows root"));
        let powershell = windows.join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let launch = OwnedLaunch {
            current_dir: powershell.parent().unwrap().to_path_buf(),
            program: powershell,
            args: [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Start-Sleep -Seconds 30",
            ]
            .into_iter()
            .map(OsString::from)
            .collect(),
            environment: Vec::new(),
        };

        let mut watchdog = StalledLogWatchdog::new(
            log_path,
            Duration::from_millis(400),
            Duration::from_millis(350),
        );
        let started = Instant::now();
        let err = run_owned_with_watchdog(
            launch,
            &AtomicBool::new(false),
            capture_timeout_for_throw_count(71),
            "Batch capture",
            &mut watchdog,
            |_| {},
        )
        .unwrap_err();

        assert!(
            err.contains("console log stalled with no progress"),
            "unexpected watchdog error: {err}"
        );
        assert!(started.elapsed() < Duration::from_secs(6));
        assert_eq!(active_keep_awake_count(), awake_before);
    }

    #[test]
    fn redirected_job_captures_stdout_stderr_and_exit_code_without_keep_awake() {
        let _serial = OWNED_PROCESS_TEST.lock().unwrap();
        let awake_before = active_keep_awake_count();
        let dir = tempfile::TempDir::new().unwrap();
        let stdout_path = dir.path().join("stdout.txt");
        let stderr_path = dir.path().join("stderr.txt");

        let windows = PathBuf::from(std::env::var_os("SystemRoot").expect("Windows root"));
        let powershell = windows.join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let launch = RedirectedJobLaunch {
            current_dir: powershell.parent().unwrap().to_path_buf(),
            program: powershell,
            args: [
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Write-Output 'job-stdout-ok'; [Console]::Error.WriteLine('job-stderr-ok'); exit 0",
            ]
            .into_iter()
            .map(OsString::from)
            .collect(),
            environment: Vec::new(),
            stdout_path: stdout_path.clone(),
            stderr_path: stderr_path.clone(),
            mutex_name: Some("Local\\DemoStrikeJobRedirectTest_v1".into()),
            keep_awake: false,
            create_no_window: true,
        };
        let exit_code = run_redirected_in_job(
            launch,
            &AtomicBool::new(false),
            Duration::from_secs(15),
            "Redirected Job Test",
            |_| {},
            || Ok(None),
        )
        .unwrap();
        assert_eq!(exit_code, 0);
        let out = fs::read_to_string(&stdout_path).unwrap();
        let err = fs::read_to_string(&stderr_path).unwrap();
        assert!(out.contains("job-stdout-ok"), "stdout: {out:?}");
        assert!(err.contains("job-stderr-ok"), "stderr: {err:?}");
        assert_eq!(active_keep_awake_count(), awake_before);
    }
}
