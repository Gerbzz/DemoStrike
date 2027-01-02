// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/download-and-extract-xz-archive.ts
// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/download-and-extract-zip-archive.ts

//! Archive download and extraction command builders and runners (`.tar.xz` and `.zip`).

use super::super::os::TargetPlatform;
use super::errors::FilesystemError;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Maximum HTTP redirections followed when downloading archives.
pub const MAX_ARCHIVE_REDIRECTIONS: u32 = 5;

/// Command specification for extracting an `.xz` or `.zip` archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveCommandSpec {
    pub program: String,
    pub args: Vec<String>,
}

impl ArchiveCommandSpec {
    pub fn to_command_line(&self) -> String {
        format!("{} {}", self.program, self.args.join(" "))
    }
}

/// Extracts the filename component from an archive URL (ignoring query strings).
pub fn archive_filename_from_url(archive_url: &str) -> String {
    let without_query = archive_url.split('?').next().unwrap_or(archive_url);
    without_query
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("archive.bin")
        .to_string()
}

/// Builds the `curl` download command matching `maxRedirections: 5`.
pub fn build_download_command(archive_url: &str, archive_path: &Path) -> ArchiveCommandSpec {
    ArchiveCommandSpec {
        program: "curl".to_string(),
        args: vec![
            "-fsSL".to_string(),
            "--max-redirs".to_string(),
            MAX_ARCHIVE_REDIRECTIONS.to_string(),
            "-o".to_string(),
            archive_path.to_string_lossy().into_owned(),
            archive_url.to_string(),
        ],
    }
}

/// Builds the exact `tar -xJf <archivePath> -C <destinationPath> --strip=1` extraction command.
pub fn build_extract_xz_command(
    archive_path: &Path,
    destination_path: &Path,
) -> ArchiveCommandSpec {
    ArchiveCommandSpec {
        program: "tar".to_string(),
        args: vec![
            "-xJf".to_string(),
            archive_path.to_string_lossy().into_owned(),
            "-C".to_string(),
            destination_path.to_string_lossy().into_owned(),
            "--strip=1".to_string(),
        ],
    }
}

/// Builds the platform-appropriate ZIP extraction command.
pub fn build_extract_zip_command(
    zip_path: &Path,
    destination_path: &Path,
    platform: TargetPlatform,
) -> ArchiveCommandSpec {
    if platform.is_windows() {
        ArchiveCommandSpec {
            program: "tar".to_string(),
            args: vec![
                "-xf".to_string(),
                zip_path.to_string_lossy().into_owned(),
                "-C".to_string(),
                destination_path.to_string_lossy().into_owned(),
            ],
        }
    } else {
        ArchiveCommandSpec {
            program: "unzip".to_string(),
            args: vec![
                "-oq".to_string(),
                zip_path.to_string_lossy().into_owned(),
                "-d".to_string(),
                destination_path.to_string_lossy().into_owned(),
            ],
        }
    }
}

fn run_spec(spec: &ArchiveCommandSpec) -> Result<(), FilesystemError> {
    let output = Command::new(&spec.program).args(&spec.args).output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(FilesystemError::ArchiveError(format!(
            "{} failed ({:?}): {}",
            spec.program,
            output.status.code(),
            stderr.trim()
        )));
    }
    Ok(())
}

/// Downloads a `.tar.xz` archive into `app_folder_path`, extracts it into `destination_path`
/// with `--strip=1`, and removes the temporary archive file.
pub fn download_and_extract_xz_archive(
    archive_url: &str,
    destination_path: &Path,
    app_folder_path: &Path,
) -> Result<(), FilesystemError> {
    fs::create_dir_all(app_folder_path)?;
    let archive_path = app_folder_path.join(archive_filename_from_url(archive_url));
    run_spec(&build_download_command(archive_url, &archive_path))?;

    fs::create_dir_all(destination_path)?;
    let extract_res = run_spec(&build_extract_xz_command(&archive_path, destination_path));
    let _ = fs::remove_file(&archive_path);
    extract_res
}

/// Downloads a `.zip` archive into the system temp directory and extracts it into `destination_path`.
pub fn download_and_extract_zip_archive(
    archive_url: &str,
    destination_path: &Path,
) -> Result<PathBuf, FilesystemError> {
    let zip_path = std::env::temp_dir().join(archive_filename_from_url(archive_url));
    run_spec(&build_download_command(archive_url, &zip_path))?;
    fs::create_dir_all(destination_path)?;
    run_spec(&build_extract_zip_command(
        &zip_path,
        destination_path,
        TargetPlatform::current(),
    ))?;
    Ok(zip_path)
}
