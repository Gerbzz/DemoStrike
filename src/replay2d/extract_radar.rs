//! External Source2Viewer-CLI 21.2 radar extraction with CS2 `steam.inf`
//! cache invalidation (Traps T-44 and T-46; ADR-7 rule 6 & rule 8).
//!
//! Valve radar PNGs are extracted locally from the user's own CS2 VPKs and
//! are never committed to the repository.

use crate::error::{AppError, AppResult};
use crate::replay2d::maps::radar_image_names_for;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const CACHE_VERSION_FILE: &str = "cs2-version.json";
pub const EXPECTED_VRF_LABEL: &str = "Source2Viewer-CLI 21.2";

#[derive(Debug, Clone)]
pub struct Cs2Install {
    pub root: PathBuf,
    pub exe: PathBuf,
    pub pak01: PathBuf,
    pub steam_inf: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cs2VersionInfo {
    pub client_version: String,
    pub patch_version: String,
    pub source_revision: Option<String>,
    pub version_date: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RadarCacheManifest {
    pub version: Cs2VersionInfo,
    pub extractor: String,
}

fn quoted_value(line: &str, key: &str) -> Option<String> {
    let mut parts = line.split('"').filter(|part| !part.trim().is_empty());
    let parsed_key = parts.next()?.trim();
    let value = parts.next()?.trim();
    parsed_key
        .eq_ignore_ascii_case(key)
        .then(|| value.replace("\\\\", "\\"))
}

fn steam_library_paths(contents: &str) -> Vec<PathBuf> {
    contents
        .lines()
        .filter_map(|line| quoted_value(line, "path"))
        .map(PathBuf::from)
        .collect()
}

fn app_install_dir(contents: &str) -> Option<String> {
    contents
        .lines()
        .find_map(|line| quoted_value(line, "installdir"))
}

fn install_from_library(library: &Path) -> Option<Cs2Install> {
    let steamapps = library.join("steamapps");
    let manifest = fs::read_to_string(steamapps.join("appmanifest_730.acf")).ok()?;
    let install_dir = app_install_dir(&manifest)?;
    let root = steamapps.join("common").join(install_dir);
    let exe = root.join("game/bin/win64/cs2.exe");
    let pak01 = root.join("game/csgo/pak01_dir.vpk");
    let steam_inf = root.join("game/csgo/steam.inf");
    (exe.is_file() && pak01.is_file()).then_some(Cs2Install {
        root,
        exe,
        pak01,
        steam_inf,
    })
}

/// Discovers a local CS2 installation via Steam library manifests.
pub fn discover() -> AppResult<Cs2Install> {
    let mut roots = BTreeSet::new();
    for variable in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(program_files) = std::env::var_os(variable) {
            roots.insert(PathBuf::from(program_files).join("Steam"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        roots.insert(PathBuf::from(local).join("Steam"));
    }

    let primary: Vec<_> = roots.iter().cloned().collect();
    for steam_root in primary {
        if let Ok(contents) = fs::read_to_string(steam_root.join("steamapps/libraryfolders.vdf")) {
            roots.extend(steam_library_paths(&contents));
        }
    }

    roots
        .iter()
        .find_map(|root| install_from_library(root))
        .ok_or_else(|| {
            AppError::Install(
                "Counter-Strike 2 was not found in any Steam library. Install CS2 in Steam and retry."
                    .into(),
            )
        })
}

/// Sanitizes a map name so it can never escape the radar cache directory.
pub fn safe_map_name(map_name: &str) -> String {
    map_name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

/// Parses CS2's `game/csgo/steam.inf` version metadata.
pub fn parse_steam_inf(contents: &str) -> Option<Cs2VersionInfo> {
    let mut client_version = None;
    let mut patch_version = None;
    let mut source_revision = None;
    let mut version_date = None;

    for raw_line in contents.lines() {
        let line = raw_line.trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        if key.eq_ignore_ascii_case("ClientVersion") {
            client_version = Some(value.to_string());
        } else if key.eq_ignore_ascii_case("PatchVersion") {
            patch_version = Some(value.to_string());
        } else if key.eq_ignore_ascii_case("SourceRevision") {
            source_revision = Some(value.to_string());
        } else if key.eq_ignore_ascii_case("VersionDate") {
            version_date = Some(value.to_string());
        }
    }

    Some(Cs2VersionInfo {
        client_version: client_version?,
        patch_version: patch_version?,
        source_revision,
        version_date,
    })
}

/// Reads and parses CS2 `steam.inf` from disk.
pub fn read_cs2_version(steam_inf_path: &Path) -> AppResult<Cs2VersionInfo> {
    let contents = fs::read_to_string(steam_inf_path)?;
    parse_steam_inf(&contents).ok_or_else(|| {
        AppError::Invalid(format!(
            "missing ClientVersion/PatchVersion in {}",
            steam_inf_path.display()
        ))
    })
}

/// Returns `true` if `maps_dir/cs2-version.json` matches `current`.
pub fn cache_is_fresh(maps_dir: &Path, current: &Cs2VersionInfo) -> bool {
    let manifest_path = maps_dir.join(CACHE_VERSION_FILE);
    let Ok(bytes) = fs::read(manifest_path) else {
        return false;
    };
    let Ok(manifest) = serde_json::from_slice::<RadarCacheManifest>(&bytes) else {
        return false;
    };
    manifest.version.client_version == current.client_version
        && manifest.version.patch_version == current.patch_version
}

/// Invalidates all cached radar PNGs in `maps_dir` when CS2's version changes
/// (Trap T-46). Returns `true` if the cache was stale and invalidated.
pub fn invalidate_cache_if_stale(maps_dir: &Path, current: &Cs2VersionInfo) -> AppResult<bool> {
    fs::create_dir_all(maps_dir)?;
    if cache_is_fresh(maps_dir, current) {
        return Ok(false);
    }

    for entry in fs::read_dir(maps_dir)? {
        let entry = entry?;
        let path = entry.path();
        let is_png = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));
        if path.is_file() && is_png {
            fs::remove_file(&path)?;
        }
    }

    let manifest = RadarCacheManifest {
        version: current.clone(),
        extractor: EXPECTED_VRF_LABEL.to_string(),
    };
    let json = serde_json::to_vec_pretty(&manifest)?;
    let pending = maps_dir.join(format!(".{CACHE_VERSION_FILE}.pending"));
    let destination = maps_dir.join(CACHE_VERSION_FILE);
    fs::write(&pending, json)?;
    fs::rename(&pending, &destination)?;
    Ok(true)
}

/// Builds single-resource `Source2Viewer-CLI` 21.2 extraction arguments.
/// (Multiple `-f` flags only extract the last resource in CLI 21.2, so each
/// radar image is extracted in its own invocation.)
pub fn build_vrf_args(pak01: &Path, output_dir: &Path, resource: &str) -> Vec<OsString> {
    vec![
        OsString::from("-i"),
        pak01.as_os_str().to_os_string(),
        OsString::from("-o"),
        output_dir.as_os_str().to_os_string(),
        OsString::from("-d"),
        OsString::from("-f"),
        OsString::from(resource),
    ]
}

/// Extracts a single radar image (`<map>` or `<map>_lower`) from `cs2.pak01`
/// using external `Source2Viewer-CLI` 21.2, invalidating stale caches first.
pub fn extract_radar_from_install(
    vrf_cli: &Path,
    cs2: &Cs2Install,
    maps_dir: &Path,
    map_name: &str,
) -> AppResult<PathBuf> {
    let safe = safe_map_name(map_name);
    if safe.is_empty() || safe != map_name {
        return Err(AppError::Invalid(format!("invalid map name: {map_name}")));
    }

    if cs2.steam_inf.is_file() {
        let version = read_cs2_version(&cs2.steam_inf)?;
        invalidate_cache_if_stale(maps_dir, &version)?;
    }

    let destination = maps_dir.join(format!("{safe}.png"));
    if destination.is_file() {
        return Ok(destination);
    }
    if !vrf_cli.is_file() {
        return Err(AppError::Install(format!(
            "Source2Viewer-CLI 21.2 not found at {}",
            vrf_cli.display()
        )));
    }

    fs::create_dir_all(maps_dir)?;
    let temp = tempfile::Builder::new()
        .prefix("radar-")
        .tempdir_in(maps_dir)?;
    let resource = format!("panorama/images/overheadmaps/{safe}_radar_psd.vtex_c");
    let args = build_vrf_args(&cs2.pak01, temp.path(), &resource);
    let output = Command::new(vrf_cli).args(&args).output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let detail = stderr
            .lines()
            .chain(stdout.lines())
            .last()
            .unwrap_or("Source2Viewer-CLI failed");
        return Err(AppError::Install(format!(
            "could not extract the {safe} radar from CS2: {detail}"
        )));
    }

    let extracted = temp
        .path()
        .join(format!("panorama/images/overheadmaps/{safe}_radar_psd.png"));
    if !extracted.is_file() {
        return Err(AppError::NotFound(format!(
            "CS2 does not contain a radar image for {safe}"
        )));
    }
    let pending = maps_dir.join(format!(".{safe}.pending.png"));
    fs::copy(&extracted, &pending)?;
    fs::rename(&pending, &destination)?;
    Ok(destination)
}

/// Discovers CS2 and extracts a single radar PNG into `maps_dir`.
pub fn extract_radar(vrf_cli: &Path, maps_dir: &Path, map_name: &str) -> AppResult<PathBuf> {
    let cs2 = discover()?;
    extract_radar_from_install(vrf_cli, &cs2, maps_dir, map_name)
}

/// Extracts the base radar PNG and, for 2-level maps, the corresponding `*_lower` PNG.
pub fn extract_radar_set_from_install(
    vrf_cli: &Path,
    cs2: &Cs2Install,
    maps_dir: &Path,
    map_name: &str,
) -> AppResult<(PathBuf, Option<PathBuf>)> {
    let names = radar_image_names_for(map_name);
    let upper = extract_radar_from_install(vrf_cli, cs2, maps_dir, &names[0])?;
    let lower = if let Some(lower_name) = names.get(1) {
        Some(extract_radar_from_install(
            vrf_cli, cs2, maps_dir, lower_name,
        )?)
    } else {
        None
    };
    Ok((upper, lower))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modern_steam_library_file() {
        let contents = r#"
            "libraryfolders"
            {
                "0"
                {
                    "path" "C:\\Program Files (x86)\\Steam"
                }
                "1"
                {
                    "path" "D:\\Games\\SteamLibrary"
                }
            }
        "#;
        assert_eq!(
            steam_library_paths(contents),
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\Games\SteamLibrary")
            ]
        );
    }

    #[test]
    fn parses_cs2_manifest_install_dir() {
        assert_eq!(
            app_install_dir(r#""installdir" "Counter-Strike Global Offensive""#),
            Some("Counter-Strike Global Offensive".into())
        );
    }

    #[test]
    fn map_names_cannot_escape_the_maps_directory() {
        assert_eq!(safe_map_name("de_inferno"), "de_inferno");
        assert_eq!(safe_map_name("de_nuke_lower"), "de_nuke_lower");
        assert_eq!(safe_map_name("../../inferno"), "inferno");
    }

    #[test]
    fn parses_steam_inf_version() {
        let sample = "\
ClientVersion=2000955\n\
ServerVersion=2000955\n\
PatchVersion=1.42.0.2\n\
ProductName=cs2\n\
SourceRevision=11349698\n\
VersionDate=Dec 16 2026\n";
        let info = parse_steam_inf(sample).expect("steam.inf parses");
        assert_eq!(info.client_version, "2000955");
        assert_eq!(info.patch_version, "1.42.0.2");
        assert_eq!(info.source_revision.as_deref(), Some("11349698"));
        assert_eq!(info.version_date.as_deref(), Some("Dec 16 2026"));
    }

    #[test]
    fn cache_invalidates_when_cs2_steam_inf_version_changes() {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();

        let v1 = Cs2VersionInfo {
            client_version: "2000900".into(),
            patch_version: "1.41.6.7".into(),
            source_revision: None,
            version_date: None,
        };
        let v2 = Cs2VersionInfo {
            client_version: "2000955".into(),
            patch_version: "1.42.0.2".into(),
            source_revision: None,
            version_date: None,
        };

        assert!(invalidate_cache_if_stale(dir, &v1).unwrap());
        let cached_png = dir.join("de_mirage.png");
        let keep_txt = dir.join("notes.txt");
        fs::write(&cached_png, b"fake-old-radar").unwrap();
        fs::write(&keep_txt, b"keep-me").unwrap();

        // Same version keeps cached radar intact.
        assert!(!invalidate_cache_if_stale(dir, &v1).unwrap());
        assert!(cached_png.is_file());

        // Bumped CS2 version wipes stale PNGs and refreshes manifest.
        assert!(invalidate_cache_if_stale(dir, &v2).unwrap());
        assert!(!cached_png.exists());
        assert!(keep_txt.is_file());
        assert!(cache_is_fresh(dir, &v2));
        assert!(!cache_is_fresh(dir, &v1));
    }

    #[test]
    fn builds_single_resource_vrf_cli_args() {
        let args = build_vrf_args(
            Path::new("pak01_dir.vpk"),
            Path::new("out"),
            "panorama/images/overheadmaps/de_cbble_radar_psd.vtex_c",
        );
        let strings: Vec<String> = args
            .iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            strings,
            vec![
                "-i",
                "pak01_dir.vpk",
                "-o",
                "out",
                "-d",
                "-f",
                "panorama/images/overheadmaps/de_cbble_radar_psd.vtex_c"
            ]
        );
    }
}
