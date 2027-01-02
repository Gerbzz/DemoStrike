// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/assert-counter-strike-is-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-executable-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-log-file-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-counter-strike-process-names.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-csgo-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-custom-counter-strike-executable-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-default-counter-strike-folders.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/get-recording-folder-path.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/is-counter-strike-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/is-steam-running.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/kill-counter-strike-processes.ts

use crate::node::cs_demo::counter_strike::errors::CounterStrikeError;
use crate::node::cs_demo::types::{ErrorCode, Game, Platform, PlaybackSettings};
use crate::node::cs_demo::vdf::parse_steam_library_folders;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Steam App ID & folder name under `<library>/steamapps/common`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SteamAppSpec {
    pub app_id: &'static str,
    pub folder_name: &'static str,
}

/// Steam App spec for CS:GO Legacy (`4465480` / `csgo legacy`) vs CS2 (`730` / `Counter-Strike Global Offensive`).
pub const fn get_game_steam_app(game: Game) -> SteamAppSpec {
    match game {
        Game::Csgo => SteamAppSpec {
            app_id: "4465480",
            folder_name: "csgo legacy",
        },
        Game::Cs2 | Game::Cs2Lt => SteamAppSpec {
            app_id: "730",
            folder_name: "Counter-Strike Global Offensive",
        },
    }
}

/// Steam App spec for Steam Linux Runtime 3.0 (sniper), app ID `1628350`.
pub const STEAM_LINUX_RUNTIME_SNIPER_APP: SteamAppSpec = SteamAppSpec {
    app_id: "1628350",
    folder_name: "SteamLinuxRuntime_sniper",
};

/// Transforms Steam paths from Windows registry:
/// `c:/program files (x86)/steam/steam.exe` => `C:\program files (x86)\steam\steam.exe`.
pub fn sanitize_path_from_registry(raw_path: &str) -> String {
    let mut chars = raw_path.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let rest: String = chars.as_str().replace('/', "\\");
    format!("{}{}", first.to_ascii_uppercase(), rest)
}

/// Returns Counter-Strike executable/process names for the given platform.
pub const fn get_counter_strike_process_names_for_platform(platform: Platform) -> &'static [&'static str] {
    match platform {
        Platform::Windows => &["csgo.exe", "cs2.exe"],
        Platform::MacOs => &["csgo_osx64", "cs2"],
        Platform::Linux => &["csgo_linux64", "cs2"],
    }
}

/// Returns Counter-Strike process names for the current platform.
pub const fn get_counter_strike_process_names() -> &'static [&'static str] {
    get_counter_strike_process_names_for_platform(Platform::current())
}

/// Returns Steam client process names for the given platform (includes Steam China on Windows).
pub const fn get_steam_process_names_for_platform(platform: Platform) -> &'static [&'static str] {
    match platform {
        Platform::Windows => &["steam.exe", "steamchina.exe"],
        Platform::MacOs => &["steam_osx"],
        Platform::Linux => &["steam"],
    }
}

/// Trait abstracting OS process inspection & termination so callers & tests stay pure and deterministic.
pub trait ProcessManager {
    fn are_processes_running(&self, process_names: &[&str]) -> bool;
    fn kill_processes_by_names(&self, process_names: &[&str]) -> bool;
}

/// Native OS implementation backed by `tasklist`/`taskkill` (Windows) or `pgrep`/`pkill` (Unix).
#[derive(Debug, Default, Clone, Copy)]
pub struct OsProcessManager;

impl ProcessManager for OsProcessManager {
    fn are_processes_running(&self, process_names: &[&str]) -> bool {
        if Platform::current().is_windows() {
            let Ok(output) = Command::new("tasklist").args(["/fo", "csv", "/nh"]).output() else {
                return false;
            };
            let stdout = String::from_utf8_lossy(&output.stdout).to_ascii_lowercase();
            process_names
                .iter()
                .any(|name| stdout.contains(&format!("\"{}\"", name.to_ascii_lowercase())))
        } else {
            process_names.iter().any(|name| {
                Command::new("pgrep")
                    .args(["-x", name])
                    .output()
                    .map(|o| o.status.success())
                    .unwrap_or(false)
            })
        }
    }

    fn kill_processes_by_names(&self, process_names: &[&str]) -> bool {
        let mut killed_any = false;
        if Platform::current().is_windows() {
            for name in process_names {
                if let Ok(output) = Command::new("taskkill")
                    .args(["/F", "/IM", name])
                    .output()
                {
                    if output.status.success() {
                        killed_any = true;
                    }
                }
            }
        } else {
            for name in process_names {
                if let Ok(output) = Command::new("pkill").args(["-9", "-x", name]).output() {
                    if output.status.success() {
                        killed_any = true;
                    }
                }
            }
        }
        killed_any
    }
}

/// Checks if Counter-Strike is running via the supplied process manager.
pub fn is_counter_strike_running_with<P: ProcessManager>(pm: &P, platform: Platform) -> bool {
    pm.are_processes_running(get_counter_strike_process_names_for_platform(platform))
}

/// Checks if Counter-Strike is running on the current machine.
pub fn is_counter_strike_running() -> bool {
    is_counter_strike_running_with(&OsProcessManager, Platform::current())
}

/// Asserts Counter-Strike is running, returning [`CounterStrikeError::CounterStrikeNotRunning`] otherwise.
pub fn assert_counter_strike_is_running_with<P: ProcessManager>(
    pm: &P,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    if !is_counter_strike_running_with(pm, platform) {
        return Err(CounterStrikeError::CounterStrikeNotRunning);
    }
    Ok(())
}

/// Asserts Counter-Strike is running on the current machine.
pub fn assert_counter_strike_is_running() -> Result<(), CounterStrikeError> {
    assert_counter_strike_is_running_with(&OsProcessManager, Platform::current())
}

/// Checks if Steam is running via the supplied process manager.
pub fn is_steam_running_with<P: ProcessManager>(pm: &P, platform: Platform) -> bool {
    pm.are_processes_running(get_steam_process_names_for_platform(platform))
}

/// Checks if Steam is running on the current machine.
pub fn is_steam_running() -> bool {
    is_steam_running_with(&OsProcessManager, Platform::current())
}

/// Terminates running Counter-Strike processes; returns `true` if at least one was killed.
pub fn kill_counter_strike_processes_with<P: ProcessManager>(pm: &P, platform: Platform) -> bool {
    pm.kill_processes_by_names(get_counter_strike_process_names_for_platform(platform))
}

/// Terminates running Counter-Strike processes on the current machine.
pub fn kill_counter_strike_processes() -> bool {
    kill_counter_strike_processes_with(&OsProcessManager, Platform::current())
}

/// Reads `HKCU\Software\Valve\Steam\SteamPath` on Windows via `reg query`.
pub fn read_windows_steam_path_from_registry() -> Option<String> {
    if !Platform::current().is_windows() {
        return None;
    }
    let output = Command::new("reg")
        .args(["query", r"HKCU\Software\Valve\Steam", "/v", "SteamPath"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_reg_query_steam_path(&String::from_utf8_lossy(&output.stdout))
}

/// Parses `reg query HKCU\Software\Valve\Steam /v SteamPath` output.
pub fn parse_reg_query_steam_path(output: &str) -> Option<String> {
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.to_ascii_lowercase().starts_with("steampath") {
            if let Some(pos) = trimmed.find("REG_SZ") {
                let value = trimmed[pos + "REG_SZ".len()..].trim();
                if !value.is_empty() {
                    return Some(sanitize_path_from_registry(value));
                }
            }
        }
    }
    None
}

/// Resolves the Steam installation folder for a given platform and home directory / registry hint.
pub fn resolve_steam_folder_path(
    platform: Platform,
    home_dir: Option<&Path>,
    windows_registry_steam_path: Option<&str>,
) -> Option<PathBuf> {
    match platform {
        Platform::Windows => windows_registry_steam_path.map(|p| PathBuf::from(sanitize_path_from_registry(p))),
        Platform::MacOs => {
            let home = home_dir?;
            Some(home.join("Library").join("Application Support").join("Steam"))
        }
        Platform::Linux => {
            let home = home_dir?;
            let steam_home = home.join(".steam").join("steam");
            if steam_home.exists() {
                return Some(steam_home);
            }
            let steam_snap = home
                .join("snap")
                .join("steam")
                .join("common")
                .join(".local")
                .join("share")
                .join("Steam");
            if steam_snap.exists() {
                return Some(steam_snap);
            }
            Some(home.join(".local").join("share").join("Steam"))
        }
    }
}

/// Returns the user's home directory from environment variables (`USERPROFILE` or `HOME`).
pub fn current_home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Resolves the Steam folder path on the current OS.
pub fn get_steam_folder_path() -> Option<PathBuf> {
    let platform = Platform::current();
    let home = current_home_dir();
    let reg_path = if platform.is_windows() {
        read_windows_steam_path_from_registry()
    } else {
        None
    };
    resolve_steam_folder_path(platform, home.as_deref(), reg_path.as_deref())
}

/// Looks up a Steam app folder inside `steam_folder/steamapps/libraryfolders.vdf`.
pub fn find_steam_app_folder_path_from_vdf(
    vdf_content: &str,
    app: SteamAppSpec,
    check_exists: bool,
) -> Option<PathBuf> {
    let libraries = parse_steam_library_folders(vdf_content).ok()?;
    for lib in libraries {
        if !lib.app_ids.iter().any(|id| id == app.app_id) {
            continue;
        }
        let app_folder = PathBuf::from(&lib.path)
            .join("steamapps")
            .join("common")
            .join(app.folder_name);
        if !check_exists || app_folder.exists() {
            return Some(app_folder);
        }
    }
    None
}

/// Looks up a Steam app folder on disk using `<steam_folder>/steamapps/libraryfolders.vdf`.
pub fn find_steam_app_folder_path(steam_folder: &Path, app: SteamAppSpec) -> Option<PathBuf> {
    let vdf_path = steam_folder.join("steamapps").join("libraryfolders.vdf");
    let content = fs::read_to_string(vdf_path).ok()?;
    find_steam_app_folder_path_from_vdf(&content, app, true)
}

/// Returns the default Steam install folder for CS:GO or CS2.
pub fn get_csgo_folder_path_from_steam(steam_folder: &Path, game: Game) -> Option<PathBuf> {
    find_steam_app_folder_path(steam_folder, get_game_steam_app(game))
}

/// Returns the Steam Linux Runtime 3.0 (sniper) install folder.
pub fn get_steam_linux_runtime_sniper_folder_path(steam_folder: &Path) -> Option<PathBuf> {
    find_steam_app_folder_path(steam_folder, STEAM_LINUX_RUNTIME_SNIPER_APP)
}

/// Resolves the root game installation folder from a custom executable path:
/// - CS:GO: parent folder of `csgo.exe` / `csgo.sh`
/// - CS2 on Windows: 3 levels up from `.../game/bin/win64/cs2.exe`
/// - CS2 on Unix: 1 level up from `.../game/cs2.sh`
pub fn build_folder_path_from_custom_executable_path(
    custom_executable_path: &Path,
    game: Game,
    platform: Platform,
) -> PathBuf {
    let exe_dir = custom_executable_path
        .parent()
        .unwrap_or_else(|| Path::new(""));
    if game == Game::Csgo {
        return exe_dir.to_path_buf();
    }
    if platform.is_windows() {
        // Go up 3 levels cleanly (`game/bin/win64` -> root)
        exe_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .unwrap_or_else(|| exe_dir.join("..").join("..").join(".."))
    } else {
        // Go up 1 level (`game` -> root)
        exe_dir
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| exe_dir.join(".."))
    }
}

/// Returns the configured custom CS executable path if enabled and present on disk.
pub fn get_custom_counter_strike_executable_path(
    game: Game,
    settings: &PlaybackSettings,
) -> Result<Option<PathBuf>, CounterStrikeError> {
    if game != Game::Csgo && !settings.custom_cs2_location_enabled {
        return Ok(None);
    }
    if game == Game::Csgo && !settings.custom_csgo_location_enabled {
        return Ok(None);
    }
    let raw = if game == Game::Csgo {
        &settings.csgo_executable_path
    } else {
        &settings.cs2_executable_path
    };
    if raw.is_empty() {
        return Ok(None);
    }
    let path = PathBuf::from(raw);
    if !path.exists() {
        return Err(CounterStrikeError::CustomCounterStrikeExecutableNotFound { game });
    }
    Ok(Some(path))
}

/// Resolves the CS root install folder (preferring custom executable path, falling back to Steam library VDF).
pub fn get_csgo_folder_path_or_throw(
    game: Game,
    settings: &PlaybackSettings,
    steam_folder: Option<&Path>,
    platform: Platform,
) -> Result<PathBuf, CounterStrikeError> {
    if let Some(custom_exe) = get_custom_counter_strike_executable_path(game, settings)? {
        return Ok(build_folder_path_from_custom_executable_path(
            &custom_exe,
            game,
            platform,
        ));
    }

    let folder = steam_folder.and_then(|sf| get_csgo_folder_path_from_steam(sf, game));
    folder.ok_or(CounterStrikeError::CounterStrikeExecutableNotFound { game })
}

/// Computes the expected CS executable/script path inside a given game root folder (without requiring disk existence).
pub fn expected_counter_strike_executable_path(
    csgo_folder_path: &Path,
    game: Game,
    platform: Platform,
) -> String {
    match platform {
        Platform::Windows => {
            let p = if game == Game::Csgo {
                csgo_folder_path.join("csgo.exe")
            } else {
                csgo_folder_path
                    .join("game")
                    .join("bin")
                    .join("win64")
                    .join("cs2.exe")
            };
            p.to_string_lossy().into_owned()
        }
        Platform::MacOs => {
            let p = csgo_folder_path.join("csgo.sh");
            // Double quotes are important on macOS (upstream comment)
            format!("\"{}\"", p.to_string_lossy())
        }
        Platform::Linux => {
            let p = if game == Game::Csgo {
                csgo_folder_path.join("csgo.sh")
            } else {
                csgo_folder_path.join("game").join("cs2.sh")
            };
            p.to_string_lossy().into_owned()
        }
    }
}

/// Resolves the Counter-Strike executable (Windows) or run script (Linux/macOS), checking existence on disk.
pub fn get_counter_strike_executable_path(
    game: Game,
    settings: &PlaybackSettings,
    steam_folder: Option<&Path>,
    platform: Platform,
) -> Result<String, CounterStrikeError> {
    if let Some(custom) = get_custom_counter_strike_executable_path(game, settings)? {
        return Ok(custom.to_string_lossy().into_owned());
    }

    let Some(csgo_folder) = steam_folder.and_then(|sf| get_csgo_folder_path_from_steam(sf, game)) else {
        return Err(CounterStrikeError::CounterStrikeExecutableNotFound { game });
    };

    let raw_candidate = match platform {
        Platform::Windows => {
            if game == Game::Csgo {
                csgo_folder.join("csgo.exe")
            } else {
                csgo_folder.join("game").join("bin").join("win64").join("cs2.exe")
            }
        }
        Platform::MacOs => csgo_folder.join("csgo.sh"),
        Platform::Linux => {
            if game == Game::Csgo {
                csgo_folder.join("csgo.sh")
            } else {
                csgo_folder.join("game").join("cs2.sh")
            }
        }
    };

    if !raw_candidate.exists() {
        return Err(CounterStrikeError::CounterStrikeExecutableNotFound {
            game: if platform.is_mac() { Game::Csgo } else { game },
        });
    }

    if platform.is_mac() {
        Ok(format!("\"{}\"", raw_candidate.to_string_lossy()))
    } else {
        Ok(raw_candidate.to_string_lossy().into_owned())
    }
}

/// Computes the directory where the CS:DM game server plugin writes `csdm.log`.
pub fn get_counter_strike_log_folder_path_from_executable(
    executable_path: &str,
    game: Game,
    platform: Platform,
) -> PathBuf {
    let trimmed = executable_path.trim_matches('"');
    let exe_dir = Path::new(trimmed)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    if platform.is_linux() && game != Game::Csgo {
        exe_dir.join("bin").join("linuxsteamrt64")
    } else {
        exe_dir.to_path_buf()
    }
}

/// Locates `csdm.log` next to the Counter-Strike executable (or `bin/linuxsteamrt64` on Linux CS2).
pub fn get_counter_strike_log_file_path(
    game: Game,
    settings: &PlaybackSettings,
    steam_folder: Option<&Path>,
    platform: Platform,
) -> Result<PathBuf, CounterStrikeError> {
    let executable = match get_counter_strike_executable_path(game, settings, steam_folder, platform) {
        Ok(exe) => exe,
        Err(err)
            if matches!(
                err.error_code(),
                ErrorCode::CounterStrikeExecutableNotFound
                    | ErrorCode::CustomCounterStrikeExecutableNotFound
            ) =>
        {
            return Err(CounterStrikeError::FileNotFound {
                path: String::new(),
            });
        }
        Err(err) => return Err(err),
    };

    let log_file =
        get_counter_strike_log_folder_path_from_executable(&executable, game, platform)
            .join("csdm.log");
    if !log_file.exists() {
        return Err(CounterStrikeError::FileNotFound {
            path: log_file.to_string_lossy().into_owned(),
        });
    }
    Ok(log_file)
}

/// Detects and returns `[<game_csgo_folder>, <game_csgo_folder>/replays]` (creating `replays` if needed).
fn get_default_folders(
    steam_folder: &Path,
    game: Game,
    sub_folders: &[&str],
) -> Result<Vec<PathBuf>, CounterStrikeError> {
    let Some(root) = get_csgo_folder_path_from_steam(steam_folder, game) else {
        return Ok(Vec::new());
    };
    let mut game_folder = root;
    for sub in sub_folders {
        game_folder = game_folder.join(sub);
    }
    if !game_folder.exists() {
        return Ok(Vec::new());
    }
    let replays_folder = game_folder.join("replays");
    fs::create_dir_all(&replays_folder)?;
    Ok(vec![game_folder, replays_folder])
}

/// Returns default CS:GO demo folders (`csgo`, `csgo/replays`).
pub fn get_default_csgo_folders(steam_folder: &Path) -> Result<Vec<PathBuf>, CounterStrikeError> {
    get_default_folders(steam_folder, Game::Csgo, &["csgo"])
}

/// Returns default CS2 demo folders (`game/csgo`, `game/csgo/replays`).
pub fn get_default_cs2_folders(steam_folder: &Path) -> Result<Vec<PathBuf>, CounterStrikeError> {
    get_default_folders(steam_folder, Game::Cs2, &["game", "csgo"])
}

/// Computes the recording folder path where `startmovie` writes raw frames/screenshots.
pub fn get_recording_folder_path_from_root(csgo_folder_path: &Path, game: Game) -> PathBuf {
    if game == Game::Csgo {
        csgo_folder_path.join("csgo")
    } else {
        csgo_folder_path
            .join("game")
            .join("csgo")
            .join("csdm")
            .join("movie")
    }
}

/// Resolves the recording folder path for a given game.
pub fn get_recording_folder_path(
    game: Game,
    settings: &PlaybackSettings,
    steam_folder: Option<&Path>,
    platform: Platform,
) -> Result<PathBuf, CounterStrikeError> {
    let root = get_csgo_folder_path_or_throw(game, settings, steam_folder, platform)?;
    Ok(get_recording_folder_path_from_root(&root, game))
}
