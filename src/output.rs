use colored::Colorize;

pub fn info(msg: &str) {
    println!("  {}", msg.dimmed());
}

pub fn ok(msg: &str) {
    println!("  {} {}", "✓".green(), msg);
}

pub fn warn(msg: &str) {
    println!("  {} {}", "⚠".yellow(), msg);
}

#[allow(dead_code)]
pub fn err(msg: &str) {
    eprintln!("  {} {}", "✗".red(), msg);
}

pub fn dry_run_copy(path: &str) {
    println!("  {} {}", "[COPY]".blue(), path);
}

pub fn dry_run_link(link: &str, target: &str) {
    println!("  {} {}  →  {}", "[LINK]".cyan(), link, target);
}

#[allow(dead_code)]
pub fn header(msg: &str) {
    println!();
    println!("  {}", msg.bold());
    println!();
}

pub fn summary(copied: usize, linked: usize, dry_run: bool) {
    println!();
    let action = if dry_run { "nothing changed" } else { "done" };
    info(&format!(
        "{} file{} · {} symlink{} · {}",
        copied,
        if copied == 1 { "" } else { "s" },
        linked,
        if linked == 1 { "" } else { "s" },
        action
    ));
}
