use anyhow::Result;
use clap::Parser;

use sgca::cli::{Cli, Command};

mod commit;
mod lint;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Commit => commit::run()?,
        Command::Lint => lint::run()?,
        Command::Generate(args) => sgca::generate::run(&args.mode)?,
    }

    Ok(())
}
