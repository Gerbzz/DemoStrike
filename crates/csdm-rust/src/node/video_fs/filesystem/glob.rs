// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/filesystem/glob.ts

//! Pure-Rust filesystem globbing supporting `*`, `?`, and `**` patterns.

use super::errors::FilesystemError;
use std::fs;
use std::path::{Path, PathBuf};

/// Options mirroring `tinyglobby`'s `GlobOptions` as used across CS Demo Manager.
#[derive(Debug, Clone)]
pub struct GlobOptions {
    pub cwd: PathBuf,
    pub absolute: bool,
    pub only_files: bool,
    pub only_directories: bool,
    pub deep: Option<usize>,
    pub follow_symbolic_links: bool,
}

impl Default for GlobOptions {
    fn default() -> Self {
        Self {
            cwd: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            absolute: false,
            only_files: true,
            only_directories: false,
            deep: None,
            follow_symbolic_links: true,
        }
    }
}

/// Matches a single path segment against a wildcard pattern containing `*` and `?`.
pub fn match_segment(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let mut star_idx: Option<usize> = None;
    let mut match_ti = 0usize;

    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_ti = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_ti += 1;
            ti = match_ti;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

/// Matches a relative Unix-separated path against a glob pattern supporting `*`, `?`, and `**`.
pub fn glob_match(pattern: &str, relative_path: &str) -> bool {
    let norm_pat = pattern.replace('\\', "/");
    let norm_path = relative_path.replace('\\', "/");
    let pat_segs: Vec<&str> = norm_pat.split('/').filter(|s| !s.is_empty()).collect();
    let path_segs: Vec<&str> = norm_path.split('/').filter(|s| !s.is_empty()).collect();
    match_segments(&pat_segs, &path_segs)
}

fn match_segments(pat: &[&str], path: &[&str]) -> bool {
    if pat.is_empty() {
        return path.is_empty();
    }
    if pat[0] == "**" {
        if match_segments(&pat[1..], path) {
            return true;
        }
        if !path.is_empty() {
            return match_segments(pat, &path[1..]);
        }
        return false;
    }
    if path.is_empty() {
        return false;
    }
    match_segment(pat[0], path[0]) && match_segments(&pat[1..], &path[1..])
}

/// Finds files and/or directories matching any pattern in `patterns` under `options.cwd`.
///
/// Results are sorted lexicographically for deterministic ordering.
pub fn glob(patterns: &[&str], options: &GlobOptions) -> Result<Vec<PathBuf>, FilesystemError> {
    if !options.cwd.exists() {
        return Ok(Vec::new());
    }

    let mut matches = Vec::new();
    walk_dir(&options.cwd, &options.cwd, 1, patterns, options, &mut matches)?;
    matches.sort();
    matches.dedup();
    Ok(matches)
}

fn walk_dir(
    root: &Path,
    dir: &Path,
    depth: usize,
    patterns: &[&str],
    options: &GlobOptions,
    matches: &mut Vec<PathBuf>,
) -> Result<(), FilesystemError> {
    if let Some(max_depth) = options.deep
        && depth > max_depth
    {
        return Ok(());
    }

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if file_type.is_symlink() && !options.follow_symbolic_links {
            continue;
        }

        let is_dir = if file_type.is_symlink() {
            fs::metadata(&path).map(|m| m.is_dir()).unwrap_or(false)
        } else {
            file_type.is_dir()
        };
        let is_file = if file_type.is_symlink() {
            fs::metadata(&path).map(|m| m.is_file()).unwrap_or(false)
        } else {
            file_type.is_file()
        };

        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");

        let type_ok = if options.only_directories {
            is_dir
        } else if options.only_files {
            is_file
        } else {
            true
        };

        if type_ok && patterns.iter().any(|pat| glob_match(pat, &rel)) {
            if options.absolute {
                matches.push(path.clone());
            } else {
                matches.push(PathBuf::from(&rel));
            }
        }

        if is_dir {
            walk_dir(root, &path, depth + 1, patterns, options, matches)?;
        }
    }
    Ok(())
}
