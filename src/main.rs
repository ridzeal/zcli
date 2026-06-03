mod cli;
mod commands;
mod config;
mod error;
mod output;
mod utils;

use clap::Parser;

fn main() -> error::Result<()> {
    let cli = cli::Cli::parse();

    match cli.command {
        cli::Commands::Install(args) => {
            commands::install::run(&args.profile, args.dry_run, args.force)?;
        }
    }

    Ok(())
}
