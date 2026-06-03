use crate::config::workspace;
use crate::error::Result;
use crate::output;
use crate::utils::{fs, symlinks};

pub fn run(profile_name: &str, dry_run: bool, force: bool) -> Result<()> {
    let profile = workspace::get_profile(profile_name).ok_or_else(|| {
        let available = workspace::list_profiles().join(", ");
        anyhow::anyhow!(
            "unknown profile '{}'. Available: {}",
            profile_name,
            available
        )
    })?;

    let home = fs::home_dir();
    let dest = home.join(profile.dest);

    if dry_run {
        dry_run_preview(profile, &dest, &home)?;
        return Ok(());
    }

    output::info(&format!("Installing {}...", profile_name));

    // Phase 1: copy profile files to destination
    let copied = fs::copy_tree(profile.dir, &dest, force)?;

    // Phase 2: create symlinks
    let mut linked = 0;
    let symlink_pairs = (profile.symlinks)(&home);
    for (link_path, target_path) in symlink_pairs {
        let link_rel = link_path.strip_prefix(&home).unwrap_or(&link_path);
        let created = symlinks::create_symlink(&link_path, &target_path, force)?;
        if created {
            output::ok(&format!("~/{}", link_rel.display()));
            linked += 1;
        } else {
            output::warn(&format!("~/{} already exists, skipping", link_rel.display()));
        }
    }

    output::summary(copied, linked, false);
    println!();
    output::info(&format!("{} profile ready.", profile_name));

    Ok(())
}

fn dry_run_preview(
    profile: workspace::ProfileDef,
    dest: &std::path::Path,
    home: &std::path::PathBuf,
) -> Result<()> {
    let file_count = fs::count_files(profile.dir);

    output::header(&format!("[DRY RUN] {} profile", profile.name));
    output::info(&format!("Destination: ~/{}/", profile.dest));
    println!();

    fs::list_files_dry(profile.dir, dest);
    println!();

    let symlink_pairs = (profile.symlinks)(home);
    for (link_path, target_path) in &symlink_pairs {
        let link_rel = link_path.strip_prefix(home).unwrap_or(&link_path);
        let target_rel = target_path.strip_prefix(home).unwrap_or(&target_path);
        output::dry_run_link(
            &format!("~/{}", link_rel.display()),
            &format!("~/{}", target_rel.display()),
        );
    }

    output::summary(file_count, symlink_pairs.len(), true);
    Ok(())
}
