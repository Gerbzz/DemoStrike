// Ported from: rust-candidate/upstream/cs-demo-manager/src/electron-main/system-startup-behavior.ts

//! Cross-platform OS login startup behavior management (Windows Registry Run key, macOS Login Items,
//! and Linux freedesktop `.desktop` autostart files).

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::desktop::types::{DesktopError, Platform, StartupBehavior};

/// Windows HKCU Run registry key path used to inspect/configure login autostart.
pub const WINDOWS_RUN_REGISTRY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Windows Run registry value name matching the AppUserModelId.
pub const WINDOWS_RUN_REGISTRY_NAME: &str = "com.akiver.csdm";

/// Linux freedesktop autostart `.desktop` file path (`~/.config/autostart/cs-demo-manager.desktop`).
pub fn get_linux_desktop_file_path(home_dir: &Path) -> PathBuf {
    home_dir
        .join(".config")
        .join("autostart")
        .join("cs-demo-manager.desktop")
}

/// Interpret a Windows `Run` registry value into [`StartupBehavior`].
pub fn parse_windows_run_entry(registry_data: Option<&str>) -> StartupBehavior {
    match registry_data {
        None => StartupBehavior::Off,
        Some(data) if data.trim().is_empty() => StartupBehavior::Off,
        Some(data) if data.contains("--minimized") => StartupBehavior::Minimized,
        Some(_) => StartupBehavior::On,
    }
}

/// Interpret a Linux `.desktop` autostart file content into [`StartupBehavior`].
pub fn parse_linux_desktop_file(content: &str) -> StartupBehavior {
    if content.contains("--minimized") {
        StartupBehavior::Minimized
    } else {
        StartupBehavior::On
    }
}

/// Build login launch CLI arguments for Windows/macOS `setLoginItemSettings`.
pub fn build_login_args(behavior: StartupBehavior) -> Vec<&'static str> {
    match behavior {
        StartupBehavior::Minimized => vec!["--login", "--minimized"],
        StartupBehavior::On | StartupBehavior::Off => vec!["--login"],
    }
}

/// Build the quoted Windows Registry `Run` command value when `exe_path` contains spaces
/// (workaround for Electron issue #32657 where unquoted paths break autostart).
pub fn build_windows_quoted_run_value(exe_path: &str, behavior: StartupBehavior) -> Option<String> {
    if behavior == StartupBehavior::Off || !exe_path.contains(' ') {
        return None;
    }
    let args = build_login_args(behavior).join(" ");
    Some(format!("\"{exe_path}\" {args}"))
}

/// Render the freedesktop autostart `.desktop` entry for Linux.
pub fn render_linux_desktop_entry(exec_path: &str, behavior: StartupBehavior) -> String {
    let mut exec_line = format!("Exec={exec_path} --login");
    if behavior == StartupBehavior::Minimized {
        exec_line.push_str(" --minimized");
    }
    format!(
        "\n[Desktop Entry]\nVersion=1.0\nType=Application\n{exec_line}\nName=CS Demo Manager\nComment=Counter-Strike Demo Manager\nTerminal=false\n"
    )
}

/// Inputs used to resolve the active [`StartupBehavior`] without directly touching OS APIs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartupBehaviorProbe<'a> {
    pub is_dev: bool,
    pub platform: Option<Platform>,
    pub windows_registry_value: Option<&'a str>,
    pub mac_open_at_login: bool,
    pub mac_start_minimized_setting: bool,
    pub linux_desktop_file_content: Option<&'a str>,
}

/// Resolve [`StartupBehavior`] using the exact platform precedence in `system-startup-behavior.ts`.
pub fn resolve_system_startup_behavior(probe: &StartupBehaviorProbe<'_>) -> StartupBehavior {
    if probe.is_dev {
        return StartupBehavior::Off;
    }
    let platform = probe.platform.unwrap_or_else(Platform::current);
    match platform {
        Platform::Windows => parse_windows_run_entry(probe.windows_registry_value),
        Platform::MacOs => {
            if !probe.mac_open_at_login {
                StartupBehavior::Off
            } else if probe.mac_start_minimized_setting {
                StartupBehavior::Minimized
            } else {
                StartupBehavior::On
            }
        }
        Platform::Linux => match probe.linux_desktop_file_content {
            Some(content) => parse_linux_desktop_file(content),
            None => StartupBehavior::Off,
        },
    }
}

/// Concrete OS update plan returned by [`plan_system_startup_update`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum SystemStartupUpdatePlan {
    NoOpDevMode,
    Windows {
        open_at_login: bool,
        args: Vec<String>,
        quoted_registry_override: Option<String>,
    },
    MacOs {
        open_at_login: bool,
        args: Vec<String>,
        start_minimized_at_login_setting: bool,
    },
    LinuxRemoveDesktopFile {
        desktop_file_path: PathBuf,
    },
    LinuxWriteDesktopFile {
        desktop_file_path: PathBuf,
        content: String,
    },
}

/// Compute the platform-specific actions required to apply `behavior`.
pub fn plan_system_startup_update(
    platform: Platform,
    is_dev: bool,
    exe_path: &str,
    home_dir: &Path,
    behavior: StartupBehavior,
) -> SystemStartupUpdatePlan {
    if is_dev {
        return SystemStartupUpdatePlan::NoOpDevMode;
    }

    let args: Vec<String> = build_login_args(behavior)
        .into_iter()
        .map(str::to_string)
        .collect();

    match platform {
        Platform::Windows => SystemStartupUpdatePlan::Windows {
            open_at_login: behavior != StartupBehavior::Off,
            args,
            quoted_registry_override: build_windows_quoted_run_value(exe_path, behavior),
        },
        Platform::MacOs => SystemStartupUpdatePlan::MacOs {
            open_at_login: behavior != StartupBehavior::Off,
            args,
            start_minimized_at_login_setting: behavior == StartupBehavior::Minimized,
        },
        Platform::Linux => {
            let desktop_file_path = get_linux_desktop_file_path(home_dir);
            if behavior == StartupBehavior::Off {
                SystemStartupUpdatePlan::LinuxRemoveDesktopFile { desktop_file_path }
            } else {
                SystemStartupUpdatePlan::LinuxWriteDesktopFile {
                    desktop_file_path,
                    content: render_linux_desktop_entry(exe_path, behavior),
                }
            }
        }
    }
}

/// Apply the Linux `.desktop` autostart file action to disk (pure `std::fs`).
pub fn apply_linux_autostart_file(
    home_dir: &Path,
    exec_path: &str,
    behavior: StartupBehavior,
) -> Result<PathBuf, DesktopError> {
    let desktop_file_path = get_linux_desktop_file_path(home_dir);
    if behavior == StartupBehavior::Off {
        if desktop_file_path.exists() {
            fs::remove_file(&desktop_file_path)?;
        }
    } else {
        if let Some(parent) = desktop_file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = render_linux_desktop_entry(exec_path, behavior);
        fs::write(&desktop_file_path, content)?;
    }
    Ok(desktop_file_path)
}
