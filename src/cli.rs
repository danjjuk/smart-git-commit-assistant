use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "sgca")]
#[command(about = "Smart Git Commit Assistant", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Suggest a commit message based on staged diffs
    Commit,

    /// Validate commit message format (used in CI)
    Lint,
}
