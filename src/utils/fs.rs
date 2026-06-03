use include_dir::Dir;
use std::path::PathBuf;

use crate::error::Result;
use crate::output;

/// Resolve the user's home directory.
pub fn home_dir() -> PathBuf {
    std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/home/riadhi"))
}

/// Recursively copy a directory tree from an embedded `include_dir!` to the
/// filesystem. Returns the number of files written.
pub fn copy_tree(dir: &Dir, base: &std::path::Path, force: bool) -> Result<usize> {
    let mut copied = 0;

    for entry in dir.entries() {
        match entry {
            include_dir::DirEntry::File(f) => {
                let rel = f.path();
                let target = base.join(rel);

                if target.exists() && !force {
                    let rel_str = rel.to_string_lossy();
                    output::warn(&format!("{} already exists, skipping", rel_str));
                    continue;
                }

                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }

                std::fs::write(&target, f.contents())?;
                copied += 1;

                // Show per-file for top-level, grouped for subdirectories
                let rel_str = rel.to_string_lossy();
                if rel.parent().is_none() || rel.parent() == Some(std::path::Path::new("")) {
                    output::ok(&rel_str);
                }
            }
            include_dir::DirEntry::Dir(d) => {
                let count = copy_subtree(d, base, force)?;
                if count > 0 {
                    let dir_name = d.path().file_name().unwrap_or_default().to_string_lossy();
                    output::ok(&format!("{} ({})", dir_name, count));
                    copied += count;
                }
            }
        }
    }

    Ok(copied)
}

/// Recursively copy a subdirectory subtree. Quiet — no per-file output.
fn copy_subtree(dir: &Dir, base: &std::path::Path, force: bool) -> Result<usize> {
    let mut count = 0;
    for entry in dir.entries() {
        match entry {
            include_dir::DirEntry::File(f) => {
                let rel = f.path();
                let target = base.join(rel);
                if target.exists() && !force {
                    continue;
                }
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&target, f.contents())?;
                count += 1;
            }
            include_dir::DirEntry::Dir(d) => {
                count += copy_subtree(d, base, force)?;
            }
        }
    }
    Ok(count)
}

/// Count total files in an embedded directory tree.
pub fn count_files(dir: &Dir) -> usize {
    let mut count = 0;
    for entry in dir.entries() {
        match entry {
            include_dir::DirEntry::File(_) => count += 1,
            include_dir::DirEntry::Dir(d) => count += count_files(d),
        }
    }
    count
}

/// List files that would be copied in dry-run mode.
pub fn list_files_dry(dir: &Dir, dest: &std::path::Path) {
    for entry in dir.entries() {
        match entry {
            include_dir::DirEntry::File(f) => {
                let rel = f.path();
                let target = dest.join(rel);
                let target_rel = target.strip_prefix(home_dir()).unwrap_or(&target);
                output::dry_run_copy(&format!("~/{}", target_rel.display()));
            }
            include_dir::DirEntry::Dir(d) => list_files_dry(d, dest),
        }
    }
}
