// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/cs-server-plugin.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/cs2-server-plugin.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/csgo-server-plugin.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/counter-strike/launcher/define-cfg-folder-location.ts

use crate::node::cs_demo::counter_strike::errors::CounterStrikeError;
use crate::node::cs_demo::types::{Cs2PluginVersion, Game, Platform};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub const VULKAN_LAYER_NAME: &str = "VK_LAYER_csdm_overlay";
pub const VULKAN_LAYER_LIBRARY_NAME: &str = "libcsdm_vulkan_layer.so";
pub const VULKAN_LAYER_MANIFEST_NAME: &str = "csdm_overlay.json";
pub const VULKAN_LAYER_ENABLE_ENV_NAME: &str = "ENABLE_CSDM_OVERLAY";
pub const VULKAN_LAYER_DISABLE_ENV_NAME: &str = "DISABLE_CSDM_OVERLAY";

/// Returns `<app_folder>/cfg` (`define-cfg-folder-location.ts`).
pub fn get_cfg_folder_location(app_folder_path: &Path) -> PathBuf {
    app_folder_path.join("cfg")
}

/// Returns the environment variable pairs (`USRLOCALCSGO`, `USRLOCALcsgo`) that isolate
/// CS:GO and CS2 user configuration files without mutating the user's global Steam config.
pub fn build_cfg_folder_env(
    app_folder_path: &Path,
    custom_cfg_folder_path: Option<&Path>,
) -> BTreeMap<String, String> {
    let folder = custom_cfg_folder_path
        .map(Path::to_path_buf)
        .unwrap_or_else(|| get_cfg_folder_location(app_folder_path));
    let folder_str = folder.to_string_lossy().into_owned();
    let mut env = BTreeMap::new();
    env.insert("USRLOCALCSGO".to_string(), folder_str.clone());
    env.insert("USRLOCALcsgo".to_string(), folder_str);
    env
}

/// Path to `game/csgo/gameinfo.gi`.
pub fn get_cs2_game_info_file_path(csgo_folder_path: &Path) -> PathBuf {
    csgo_folder_path.join("game").join("csgo").join("gameinfo.gi")
}

/// Path to `game/csgo/csdm`.
pub fn get_cs2_server_plugin_folder(csgo_folder_path: &Path) -> PathBuf {
    csgo_folder_path.join("game").join("csgo").join("csdm")
}

/// Path to `game/csgo/csdm/vulkan`.
pub fn get_cs2_vulkan_layer_folder(csgo_folder_path: &Path) -> PathBuf {
    get_cs2_server_plugin_folder(csgo_folder_path).join("vulkan")
}

/// Path to `game/bin/<win64|linuxsteamrt64>`.
pub fn get_cs2_log_folder(csgo_folder_path: &Path, platform: Platform) -> PathBuf {
    csgo_folder_path
        .join("game")
        .join("bin")
        .join(if platform.is_windows() {
            "win64"
        } else {
            "linuxsteamrt64"
        })
}

/// Bundled CS2 server plugin filename (`server.dll`, `server_14152.dll`, `libserver.so`, etc.).
pub fn get_cs2_bundled_binary_name(version: &Cs2PluginVersion, platform: Platform) -> String {
    if !version.is_latest() {
        if platform.is_windows() {
            format!("server_{}.dll", version.as_str())
        } else {
            format!("libserver_{}.so", version.as_str())
        }
    } else if platform.is_windows() {
        "server.dll".to_string()
    } else {
        "libserver.so".to_string()
    }
}

/// Bundled Linux Vulkan overlay layer filename.
pub fn get_cs2_bundled_vulkan_layer_name(version: &Cs2PluginVersion) -> String {
    if version.is_latest() {
        VULKAN_LAYER_LIBRARY_NAME.to_string()
    } else {
        format!("libcsdm_vulkan_layer_{}.so", version.as_str())
    }
}

/// Implicit Vulkan layer JSON manifest written on Linux for CS2 overlay rendering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VulkanImplicitLayerManifest {
    pub file_format_version: String,
    pub layer: VulkanLayerDescriptor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VulkanLayerDescriptor {
    pub name: String,
    #[serde(rename = "type")]
    pub layer_type: String,
    pub library_path: String,
    pub api_version: String,
    pub implementation_version: String,
    pub description: String,
    pub enable_environment: BTreeMap<String, String>,
    pub disable_environment: BTreeMap<String, String>,
}

/// Constructs the implicit Vulkan layer manifest matching `cs2-server-plugin.ts`.
pub fn build_cs2_vulkan_layer_manifest(library_path: &Path) -> VulkanImplicitLayerManifest {
    let mut enable_environment = BTreeMap::new();
    enable_environment.insert(VULKAN_LAYER_ENABLE_ENV_NAME.to_string(), "1".to_string());
    let mut disable_environment = BTreeMap::new();
    disable_environment.insert(VULKAN_LAYER_DISABLE_ENV_NAME.to_string(), "1".to_string());

    VulkanImplicitLayerManifest {
        file_format_version: "1.2.0".to_string(),
        layer: VulkanLayerDescriptor {
            name: VULKAN_LAYER_NAME.to_string(),
            layer_type: "GLOBAL".to_string(),
            library_path: library_path.to_string_lossy().into_owned(),
            api_version: "1.3.0".to_string(),
            implementation_version: "1".to_string(),
            description: "CS Demo Manager in-game overlay".to_string(),
            enable_environment,
            disable_environment,
        },
    }
}

fn prepend_to_env_list(value: &str, current: Option<&str>) -> String {
    match current {
        Some(existing) if !existing.is_empty() => format!("{value}:{existing}"),
        _ => value.to_string(),
    }
}

/// Builds the Linux Vulkan loader environment variables (`VK_ADD_IMPLICIT_LAYER_PATH`,
/// `XDG_DATA_DIRS`, `ENABLE_CSDM_OVERLAY`, `VK_LOADER_DEBUG`) for CS2.
pub fn build_cs2_vulkan_layer_env(
    platform: Platform,
    static_folder_path: &Path,
    csgo_folder_path: &Path,
    version: &Cs2PluginVersion,
    current_vk_implicit_path: Option<&str>,
    current_xdg_data_dirs: Option<&str>,
    current_vk_loader_debug: Option<&str>,
) -> BTreeMap<String, String> {
    if !platform.is_linux() {
        return BTreeMap::new();
    }

    let bundled_layer = static_folder_path
        .join("cs2")
        .join(get_cs2_bundled_vulkan_layer_name(version));
    if !bundled_layer.exists() {
        return BTreeMap::new();
    }

    let layer_folder = get_cs2_vulkan_layer_folder(csgo_folder_path);
    let manifest_dir = layer_folder.join("implicit_layer.d");
    let manifest_path = manifest_dir.join(VULKAN_LAYER_MANIFEST_NAME);
    if !manifest_path.exists() {
        return BTreeMap::new();
    }

    let mut env = BTreeMap::new();
    env.insert(
        "VK_ADD_IMPLICIT_LAYER_PATH".to_string(),
        prepend_to_env_list(
            &manifest_dir.to_string_lossy(),
            current_vk_implicit_path,
        ),
    );
    env.insert(
        "XDG_DATA_DIRS".to_string(),
        prepend_to_env_list(
            &get_cs2_server_plugin_folder(csgo_folder_path).to_string_lossy(),
            Some(current_xdg_data_dirs.unwrap_or("/usr/local/share:/usr/share")),
        ),
    );
    env.insert(VULKAN_LAYER_ENABLE_ENV_NAME.to_string(), "1".to_string());
    env.insert(
        "VK_LOADER_DEBUG".to_string(),
        current_vk_loader_debug
            .unwrap_or("layer,error")
            .to_string(),
    );
    env
}

/// Patches CS2 `gameinfo.gi` content to inject `Game\tcsgo/csdm` before `Game\tcsgo`.
/// Returns `Some(patched)` if modified, or `None` if already patched.
pub fn patch_cs2_gameinfo_content(content: &str) -> Option<String> {
    if content.contains("Game\tcsgo/csdm") {
        return None;
    }
    Some(content.replacen("Game\tcsgo", "Game\tcsgo/csdm\n\t\t\tGame\tcsgo", 1))
}

/// Installs the CS2 server plugin (and Linux Vulkan overlay layer if bundled) into `csgo_folder_path`.
pub fn install_cs2_server_plugin(
    csgo_folder_path: &Path,
    static_folder_path: &Path,
    version: &Cs2PluginVersion,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    let plugin_folder = get_cs2_server_plugin_folder(csgo_folder_path);
    let bin_folder = if platform.is_windows() {
        plugin_folder.join("bin")
    } else {
        plugin_folder.join("bin").join("linuxsteamrt64")
    };

    // Delete old log files
    let log_folder = get_cs2_log_folder(csgo_folder_path, platform);
    let _ = fs::remove_file(log_folder.join("csdm.log"));
    let _ = fs::remove_file(log_folder.join("csdm-vulkan.log"));

    fs::create_dir_all(&bin_folder)?;
    let binary_name = if platform.is_windows() {
        "server.dll"
    } else {
        "libserver.so"
    };
    let source_bin = static_folder_path
        .join("cs2")
        .join(get_cs2_bundled_binary_name(version, platform));
    fs::copy(&source_bin, bin_folder.join(binary_name))?;

    if platform.is_linux() {
        let layer_folder = get_cs2_vulkan_layer_folder(csgo_folder_path);
        let layer_source = static_folder_path
            .join("cs2")
            .join(get_cs2_bundled_vulkan_layer_name(version));
        if layer_source.exists() {
            let manifest_folder = layer_folder.join("implicit_layer.d");
            fs::create_dir_all(&manifest_folder)?;
            let layer_lib_path = layer_folder.join(VULKAN_LAYER_LIBRARY_NAME);
            fs::copy(&layer_source, &layer_lib_path)?;
            let manifest = build_cs2_vulkan_layer_manifest(&layer_lib_path);
            fs::write(
                manifest_folder.join(VULKAN_LAYER_MANIFEST_NAME),
                serde_json::to_string_pretty(&manifest)?,
            )?;
        } else {
            let _ = fs::remove_dir_all(&layer_folder);
        }
    }

    let game_info_path = get_cs2_game_info_file_path(csgo_folder_path);
    let content = fs::read_to_string(&game_info_path)?;
    if let Some(patched) = patch_cs2_gameinfo_content(&content) {
        let backup_path = PathBuf::from(format!("{}.backup", game_info_path.to_string_lossy()));
        fs::copy(&game_info_path, backup_path)?;
        fs::write(&game_info_path, patched)?;
    }

    Ok(())
}

/// Uninstalls the CS2 server plugin and restores `gameinfo.gi` from `.backup`.
pub fn uninstall_cs2_server_plugin(csgo_folder_path: &Path) -> Result<(), CounterStrikeError> {
    let plugin_folder = get_cs2_server_plugin_folder(csgo_folder_path);
    if plugin_folder.exists() {
        fs::remove_dir_all(&plugin_folder)?;
    }

    let game_info_path = get_cs2_game_info_file_path(csgo_folder_path);
    let backup_path = PathBuf::from(format!("{}.backup", game_info_path.to_string_lossy()));
    if backup_path.exists() {
        fs::copy(&backup_path, &game_info_path)?;
        fs::remove_file(&backup_path)?;
    }
    Ok(())
}

/// Returns the CS:GO server plugin binary filename for the given platform.
pub const fn get_csgo_plugin_binary_name(platform: Platform) -> &'static str {
    match platform {
        Platform::Windows => "csdm.dll",
        Platform::MacOs => "csdm.dylib",
        Platform::Linux => "csdm_client.so",
    }
}

/// Installs the CS:GO server plugin (`csdm.dll`/`csdm.dylib`/`csdm_client.so` + `csdm.vdf`).
pub fn install_csgo_server_plugin(
    csgo_folder_path: &Path,
    static_folder_path: &Path,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    let plugin_folder = csgo_folder_path.join("csgo").join("addons");
    let _ = fs::remove_file(csgo_folder_path.join("csdm.log"));
    fs::create_dir_all(&plugin_folder)?;

    let binary_name = get_csgo_plugin_binary_name(platform);
    fs::copy(
        static_folder_path.join(binary_name),
        plugin_folder.join(binary_name),
    )?;
    fs::copy(
        static_folder_path.join("csdm.vdf"),
        plugin_folder.join("csdm.vdf"),
    )?;
    Ok(())
}

/// Uninstalls the CS:GO server plugin from `csgo/addons`.
pub fn uninstall_csgo_server_plugin(
    csgo_folder_path: &Path,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    let plugin_folder = csgo_folder_path.join("csgo").join("addons");
    let binary_name = get_csgo_plugin_binary_name(platform);
    let _ = fs::remove_file(plugin_folder.join(binary_name));
    let _ = fs::remove_file(plugin_folder.join("csdm.vdf"));
    Ok(())
}

/// Dispatcher installing either the CS:GO or CS2 server plugin (`cs-server-plugin.ts`).
pub fn install_counter_strike_server_plugin(
    game: Game,
    csgo_folder_path: &Path,
    static_folder_path: &Path,
    version: &Cs2PluginVersion,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    if game == Game::Csgo {
        install_csgo_server_plugin(csgo_folder_path, static_folder_path, platform)
    } else {
        install_cs2_server_plugin(csgo_folder_path, static_folder_path, version, platform)
    }
}

/// Dispatcher uninstalling either the CS:GO or CS2 server plugin (`cs-server-plugin.ts`).
pub fn uninstall_counter_strike_server_plugin(
    game: Game,
    csgo_folder_path: &Path,
    platform: Platform,
) -> Result<(), CounterStrikeError> {
    if game == Game::Csgo {
        uninstall_csgo_server_plugin(csgo_folder_path, platform)
    } else {
        uninstall_cs2_server_plugin(csgo_folder_path)
    }
}
