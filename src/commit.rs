use anyhow::{Context, Result};
use std::process::Command;

use crate::diff_parser::{parse_git_diff, summarize_diff}; // adjust path if needed

pub fn run() -> Result<()> {
    // 1. Extract staged diff from git
    let diff_text = get_raw_diff().context("Failed to read staged diff")?;

    if diff_text.trim().is_empty() {
        println!("No staged changes found. Did you run `git add`?");
        return Ok(());
    }

    // 2. Parse the diff into structured data
    let files = parse_git_diff(&diff_text)
        .context("Failed to parse git diff output")?;

    // 3. Generate a suggested commit message
    let commit_message = summarize_diff(&files);

    println!("\nSuggested commit message:\n");
    println!("{}", commit_message);

    Ok(())
}

/// Run `git diff --staged` and return the raw diff text.
fn get_raw_diff() -> Result<String> {
    let output = Command::new("git")
        .args(["diff", "--staged"])
        .output()
        .context("Failed to execute git diff")?;

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
