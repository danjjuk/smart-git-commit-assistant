use clap::{Parser, Subcommand, Args};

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

    /// Generate commit, PR, or changelog outputs
    Generate(GenerateArgs),
}

#[derive(Args, Debug, Clone)]
pub struct GenerateArgs {
    #[command(subcommand)]
    pub mode: GenerateMode,
}

#[derive(Subcommand, Debug, Clone)]
pub enum GenerateMode {
    /// Generate a full commit message from staged changes
    Commit {
        /// Source (staged/diff) — currently only `staged` is supported
        #[arg(long, default_value = "staged")]
        source: String,
    },

    /// Generate a PR description from a commit range
    Pr {
        /// Commit range (e.g., HEAD~5..HEAD)
        #[arg(long)]
        from_commits: Option<String>,

        /// Optional title override
        #[arg(long)]
        title: Option<String>,
    },

    /// Generate a changelog (Unreleased) from commits since a tag or range
    Changelog {
        /// Tag or range to use as start (e.g., v1.2.0 or v1.2.0..HEAD)
        #[arg(long)]
        since_tag: Option<String>,
    },
}
