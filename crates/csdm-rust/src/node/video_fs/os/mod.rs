//! Ported `node/os` helpers (9 TypeScript source files).

pub mod platform;
pub mod process;
pub mod process_exit_code;
pub mod windows_exe_version;
pub mod windows_registry;

pub use platform::{IS_LINUX, IS_MAC, IS_WINDOWS, IS_X64, TargetPlatform, is_linux, is_mac, is_windows};
pub use process::{
    ProcessCommandSpec, are_processes_running, build_are_processes_running_commands,
    build_kill_processes_commands, is_process_alive, kill_processes_by_names,
    parse_windows_tasklist_contains_any,
};
pub use process_exit_code::{
    ProcessExitCodeError, build_wait_for_process_powershell_script, get_running_process_exit_code,
    normalize_windows_process_stem,
};
pub use windows_exe_version::{
    EXE_VERSION_SCAN_BUFFER_SIZE, WindowsExeVersionError, get_windows_exe_version,
    parse_windows_exe_version_from_bytes,
};
pub use windows_registry::{
    RegistryKeyOptions, WindowsRegistryError, build_reg_query_args, build_reg_write_args,
    format_hkcu_key_path, get_registry_string_key, parse_reg_query_stdout,
    write_registry_string_key,
};
