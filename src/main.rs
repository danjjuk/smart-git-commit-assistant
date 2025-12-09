use anyhow::Result;
use clap::Parser;

mod cli;
mod commit;
mod lint;
pub mod diff_parser;
pub mod config;
pub mod classifier;

use cli::{Cli, Command};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Commit => commit::run()?,
        Command::Lint => lint::run()?,
    }

    Ok(())
}
