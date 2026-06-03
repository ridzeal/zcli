use include_dir::{include_dir, Dir};
use std::path::PathBuf;

// ── Embedded profile directories ────────────────────────────────────────────

pub static AI_WORKSPACE_DIR: Dir = include_dir!("profiles/ai-workspace");
pub static DOTFILES_DIR: Dir = include_dir!("profiles/dotfiles");

// ── Profile definition ──────────────────────────────────────────────────────

pub struct ProfileDef {
    pub name: &'static str,
    pub dir: &'static Dir<'static>,
    /// Destination relative to home (e.g. ".agents" or ".dotfiles").
    pub dest: &'static str,
    /// Symlink pairs: (link_path, target_path) — relative to home.
    pub symlinks: fn(&PathBuf) -> Vec<(PathBuf, PathBuf)>,
}

// ── Symlink definitions per profile ─────────────────────────────────────────

fn ai_workspace_symlinks(home: &PathBuf) -> Vec<(PathBuf, PathBuf)> {
    vec![
        (home.join(".claude/CLAUDE.md"), home.join(".agents/AGENTS.md")),
        (home.join(".claude/agents"), home.join(".agents/agents")),
        (home.join(".claude/skills"), home.join(".agents/skills")),
        (home.join(".qwen/memory.md"), home.join(".agents/AGENTS.md")),
        (home.join(".qwen/agents"), home.join(".agents/agents")),
        (home.join(".qwen/skills"), home.join(".agents/skills")),
    ]
}

fn dotfiles_symlinks(home: &PathBuf) -> Vec<(PathBuf, PathBuf)> {
    let dotfiles = home.join(".dotfiles");
    vec![
        (home.join(".gitconfig"), dotfiles.join("git/.gitconfig")),
        (home.join(".tmux.conf"), dotfiles.join("tmux/.tmux.conf")),
        (home.join(".vimrc"), dotfiles.join("editor/.vimrc")),
        (home.join(".inputrc"), dotfiles.join("shell/.inputrc")),
        (home.join(".gitignore_global"), dotfiles.join("git/.gitignore_global")),
        (home.join(".bash_aliases"), dotfiles.join("shell/.bash_aliases")),
    ]
}

// ── Profile registry ────────────────────────────────────────────────────────

pub fn get_profile(name: &str) -> Option<ProfileDef> {
    match name {
        "ai-workspace" => Some(ProfileDef {
            name: "ai-workspace",
            dir: &AI_WORKSPACE_DIR,
            dest: ".agents",
            symlinks: ai_workspace_symlinks,
        }),
        "dotfiles" => Some(ProfileDef {
            name: "dotfiles",
            dir: &DOTFILES_DIR,
            dest: ".dotfiles",
            symlinks: dotfiles_symlinks,
        }),
        _ => None,
    }
}

pub fn list_profiles() -> Vec<&'static str> {
    vec!["ai-workspace", "dotfiles"]
}
