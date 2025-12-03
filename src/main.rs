mod cli;
mod diff;
mod model;
mod config;
mod errors;

use cli::Cli;
use clap::Parser;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        cli::Command::Commit => {
            let diff = diff::get_staged_diff()?;
            let cfg = config::load_config()?;

            let suggestion = model::generate_commit_message(&diff, &cfg).await?;

            println!("Suggested commit message:\n\n{}", suggestion);
        }

        cli::Command::Lint => {
            let cfg = config::load_config()?;
            config::validate_commit_history(&cfg)?;
        }
    }

    Ok(())
}
