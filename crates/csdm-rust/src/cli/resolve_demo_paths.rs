// Ported from: rust-candidate/upstream/cs-demo-manager/src/cli/resolve-demo-paths.ts

use crate::cli::errors::InvalidArgument;
use std::fs;
use std::path::Path;

/// Returns `.dem` file paths from inputs that may be either `.dem` files or folders containing `.dem` files.
pub fn resolve_demo_paths<S: AsRef<str>>(paths: &[S]) -> Result<Vec<String>, InvalidArgument> {
    let mut demo_paths = Vec::new();

    for raw in paths {
        let demo_or_folder_path = raw.as_ref();
        let path = Path::new(demo_or_folder_path);
        let metadata = fs::metadata(path).ok();

        if let Some(meta) = metadata {
            if meta.is_dir() {
                let mut folder_demos = Vec::new();
                if let Ok(entries) = fs::read_dir(path) {
                    for entry in entries.flatten() {
                        let entry_path = entry.path();
                        let is_dem = entry_path.is_file()
                            && entry_path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .is_some_and(|name| name.ends_with(".dem"));
                        if is_dem {
                            let absolute = fs::canonicalize(&entry_path).unwrap_or_else(|_| {
                                std::env::current_dir()
                                    .map(|cwd| cwd.join(&entry_path))
                                    .unwrap_or(entry_path)
                            });
                            folder_demos.push(absolute.to_string_lossy().to_string());
                        }
                    }
                }
                folder_demos.sort();
                demo_paths.extend(folder_demos);
                continue;
            } else if meta.is_file() && demo_or_folder_path.ends_with(".dem") {
                demo_paths.push(demo_or_folder_path.to_string());
                continue;
            }
        }

        return Err(InvalidArgument::new(format!(
            "Invalid demo path: {demo_or_folder_path}"
        )));
    }

    Ok(demo_paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn resolves_dem_files_and_folders_and_rejects_invalid_paths() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("csdm_resolve_test_{unique}"));
        fs::create_dir_all(&dir).unwrap();

        let demo_a = dir.join("a.dem");
        let demo_b = dir.join("b.dem");
        let other = dir.join("readme.txt");
        fs::write(&demo_a, b"HL2DEMO").unwrap();
        fs::write(&demo_b, b"HL2DEMO").unwrap();
        fs::write(&other, b"ignore").unwrap();

        let from_dir = resolve_demo_paths(&[dir.to_string_lossy().to_string()]).unwrap();
        assert_eq!(from_dir.len(), 2);
        assert!(from_dir.iter().all(|p| p.ends_with(".dem")));

        let from_file = resolve_demo_paths(&[demo_a.to_string_lossy().to_string()]).unwrap();
        assert_eq!(from_file.len(), 1);

        let err = resolve_demo_paths(&[other.to_string_lossy().to_string()]).unwrap_err();
        assert!(err.message.starts_with("Invalid demo path: "));

        let missing = dir.join("missing.dem");
        let err_missing =
            resolve_demo_paths(&[missing.to_string_lossy().to_string()]).unwrap_err();
        assert!(err_missing.message.starts_with("Invalid demo path: "));

        let _ = fs::remove_dir_all(&dir);
    }
}
