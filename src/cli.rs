use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "zcli", about = "Developer workspace CLI", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Install a workspace profile
    Install(InstallArgs),
}

#[derive(clap::Args)]
pub struct InstallArgs {
    /// Profile name to install
    pub profile: String,

    /// Preview changes without writing
    #[arg(long)]
    pub dry_run: bool,

    /// Overwrite existing files
    #[arg(long, short)]
    pub force: bool,
}
