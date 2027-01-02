// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/are-processes-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/is-process-alive.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/os/kill-processes-by-names.ts

//! Process detection, liveness checks, and process termination helpers.

use super::platform::TargetPlatform;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Built shell command description for process queries and termination.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessCommandSpec {
    pub program: String,
    pub args: Vec<String>,
}

impl ProcessCommandSpec {
    pub fn to_command_line(&self) -> String {
        if self.args.is_empty() {
            self.program.clone()
        } else {
            format!("{} {}", self.program, self.args.join(" "))
        }
    }
}

/// Builds the command(s) used to check whether the given processes are running on `platform`.
pub fn build_are_processes_running_commands(
    process_names: &[&str],
    platform: TargetPlatform,
) -> Vec<ProcessCommandSpec> {
    if platform.is_windows() {
        vec![ProcessCommandSpec {
            program: "tasklist".to_string(),
            args: Vec::new(),
        }]
    } else {
        process_names
            .iter()
            .map(|name| ProcessCommandSpec {
                program: "pgrep".to_string(),
                args: vec![(*name).to_string()],
            })
            .collect()
    }
}

/// Evaluates Windows `tasklist` stdout against a list of process names.
pub fn parse_windows_tasklist_contains_any(stdout: &str, process_names: &[&str]) -> bool {
    process_names.iter().any(|name| stdout.contains(name))
}

/// Returns `true` if any process in `process_names` is currently running.
pub fn are_processes_running(process_names: &[&str]) -> bool {
    if process_names.is_empty() {
        return false;
    }

    if TargetPlatform::current().is_windows() {
        let mut cmd = Command::new("tasklist");
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        match cmd.output() {
            Ok(output) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                parse_windows_tasklist_contains_any(&stdout, process_names)
            }
            _ => false,
        }
    } else {
        process_names.iter().any(|name| {
            Command::new("pgrep")
                .arg(name)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        })
    }
}

/// Builds the command(s) used to forcefully terminate processes by name on `platform`.
///
/// - Windows: `taskkill /f /im <name1> /im <name2> ...`
/// - Unix: one `pkill -9 <name>` per process name.
pub fn build_kill_processes_commands(
    names: &[&str],
    platform: TargetPlatform,
) -> Vec<ProcessCommandSpec> {
    if names.is_empty() {
        return Vec::new();
    }

    if platform.is_windows() {
        let mut args = Vec::with_capacity(1 + names.len() * 2);
        args.push("/f".to_string());
        for name in names {
            args.push("/im".to_string());
            args.push((*name).to_string());
        }
        vec![ProcessCommandSpec {
            program: "taskkill".to_string(),
            args,
        }]
    } else {
        names
            .iter()
            .map(|name| ProcessCommandSpec {
                program: "pkill".to_string(),
                args: vec!["-9".to_string(), (*name).to_string()],
            })
            .collect()
    }
}

/// Forcefully kills all processes matching `names`.
///
/// Mirrors `killProcessesByNames` in upstream TS:
/// - On Windows, returns `true` iff `taskkill` produces non-empty stdout.
/// - On Unix, returns `true` if any `pkill -9` call exits cleanly.
pub fn kill_processes_by_names(names: &[&str]) -> bool {
    let platform = TargetPlatform::current();
    let specs = build_kill_processes_commands(names, platform);
    if specs.is_empty() {
        return false;
    }

    let mut any_killed = false;
    for spec in specs {
        let mut cmd = Command::new(&spec.program);
        cmd.args(&spec.args);
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        if let Ok(output) = cmd.output() {
            let killed = if platform.is_windows() {
                !output.stdout.is_empty()
            } else {
                output.status.success()
            };
            if killed {
                any_killed = true;
            }
        }
    }
    any_killed
}

/// Checks whether a process with the given `pid` is currently alive.
///
/// Mirrors `isProcessAlive(pid)` using pure `std` without unsafe FFI.
pub fn is_process_alive(pid: u32) -> bool {
    if pid == 0 {
        return false;
    }

    if TargetPlatform::current().is_windows() {
        let mut cmd = Command::new("tasklist");
        cmd.args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]);
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        match cmd.output() {
            Ok(output) if output.status.success() => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let needle = format!("\"{pid}\"");
                stdout.contains(&needle)
            }
            _ => false,
        }
    } else {
        Command::new("kill")
            .args(["-0", &pid.to_string()])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
}
