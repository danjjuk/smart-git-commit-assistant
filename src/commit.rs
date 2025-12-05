use anyhow::{Context, Result};

use crate::diff_parser::{get_staged_diff, summarize_diff};

pub fn run() -> Result<()> {
    let files = get_staged_diff().context("Failed to get staged diff")?;

    if files.is_empty() {
        println!("No staged changes found. Did you run `git add`?");
        return Ok(());
    }

    let commit_message = summarize_diff(&files);
    println!("\nSuggested commit message:\n");
    println!("{}", commit_message);

    Ok(())
}
