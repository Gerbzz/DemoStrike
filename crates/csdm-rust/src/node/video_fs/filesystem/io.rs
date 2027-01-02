// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/is-path-writable.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/move-files.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/write-base64-file.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/write-json-file.ts

//! General filesystem writeability, file move, Base64, and validated JSON I/O helpers.

use super::super::types::base64_decode;
use super::errors::FilesystemError;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

/// Checks whether `path` exists and is writable by the current process.
///
/// Mirrors `fs.access(path, constants.W_OK)`.
pub fn is_path_writable(path: &Path) -> bool {
    let Ok(metadata) = fs::metadata(path) else {
        return false;
    };
    if metadata.permissions().readonly() {
        return false;
    }

    if metadata.is_dir() {
        let probe_name = format!(
            ".csdm-write-probe-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        );
        let probe_path = path.join(probe_name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe_path)
        {
            Ok(_) => {
                let _ = fs::remove_file(&probe_path);
                true
            }
            Err(_) => false,
        }
    } else {
        OpenOptions::new().write(true).open(path).is_ok()
    }
}

/// Moves a single file or directory from `src` to `dst`, falling back to copy + remove across devices.
pub fn move_path(src: &Path, dst: &Path, overwrite: bool) -> Result<(), FilesystemError> {
    if !src.exists() {
        return Err(FilesystemError::FileNotFound(
            src.to_string_lossy().into_owned(),
        ));
    }

    if dst.exists() {
        if !overwrite {
            return Err(FilesystemError::Io(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                format!("Destination already exists: {}", dst.display()),
            )));
        }
        if dst.is_dir() {
            fs::remove_dir_all(dst)?;
        } else {
            fs::remove_file(dst)?;
        }
    }

    if let Some(parent) = dst.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) => {
            if src.is_dir() {
                copy_dir_recursive(src, dst)?;
                fs::remove_dir_all(src)?;
            } else {
                fs::copy(src, dst)?;
                fs::remove_file(src)?;
            }
            Ok(())
        }
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), FilesystemError> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_child = entry.path();
        let dst_child = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_recursive(&src_child, &dst_child)?;
        } else {
            fs::copy(&src_child, &dst_child)?;
        }
    }
    Ok(())
}

/// Moves every file in `files` into `output_folder_path`, preserving each file's basename.
pub fn move_files(files: &[PathBuf], output_folder_path: &Path) -> Result<(), FilesystemError> {
    fs::create_dir_all(output_folder_path)?;
    for file in files {
        let Some(file_name) = file.file_name() else {
            continue;
        };
        let dst = output_folder_path.join(file_name);
        move_path(file, &dst, false)?;
    }
    Ok(())
}

/// Decodes `data` from Base64 and writes the raw bytes to `file_path`.
pub fn write_base64_file(file_path: &Path, data: &str) -> Result<(), FilesystemError> {
    let bytes = base64_decode(data).map_err(FilesystemError::InvalidBase64)?;
    if let Some(parent) = file_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(file_path, bytes)?;
    Ok(())
}

/// Validates that `file_path` ends with `.json` and `data` is syntactically valid JSON,
/// then writes `data` to `file_path`.
pub fn write_json_file(file_path: &Path, data: &str) -> Result<(), FilesystemError> {
    let path_str = file_path.to_string_lossy();
    if !path_str.ends_with(".json") {
        return Err(FilesystemError::InvalidFileExtension);
    }

    if serde_json::from_str::<serde_json::Value>(data).is_err() {
        return Err(FilesystemError::InvalidJson);
    }

    if let Some(parent) = file_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(file_path, data)?;
    Ok(())
}

/// Computes a deterministic 64-bit FNV-1a hex checksum of a byte slice (useful for change tracking).
pub fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Computes a deterministic FNV-1a checksum of a file's contents.
pub fn file_checksum_hex(file_path: &Path) -> Result<String, FilesystemError> {
    let bytes = fs::read(file_path)?;
    Ok(fnv1a_64_hex(&bytes))
}
