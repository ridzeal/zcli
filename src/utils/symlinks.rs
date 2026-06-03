use std::fs;
use std::os::unix::fs as unix_fs;
use std::path::Path;

use crate::error::Result;

/// Create a single symlink. Removes existing symlink first; skips if target
/// exists and is not a symlink (unless --force).
pub fn create_symlink(link: &Path, target: &Path, force: bool) -> Result<bool> {
    // Ensure parent dir exists
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }

    if link.exists() || link.symlink_metadata().is_ok() {
        // Something exists at link path
        if link.is_symlink() {
            if force {
                fs::remove_file(link)?;
            } else {
                return Ok(false); // already linked
            }
        } else {
            // Regular file or dir in the way
            if force {
                if link.is_dir() {
                    fs::remove_dir_all(link)?;
                } else {
                    fs::remove_file(link)?;
                }
            } else {
                return Ok(false);
            }
        }
    }

    unix_fs::symlink(target, link)?;
    Ok(true)
}
