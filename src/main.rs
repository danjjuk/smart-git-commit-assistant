use anyhow::Result;
use clap::Parser;

mod cli;
mod commit;
mod lint;
mod diff;
mod diff_parser;
pub mod config;

use cli::{Cli, Command};

fn main() -> Result<()> {
    // Parse command-line input
    let cli = Cli::parse();

    // Dispatch based on the selected subcommand
    match cli.command {
        Command::Commit => commit::run()?,
        Command::Lint => lint::run()?,
    }

    Ok(())
}
