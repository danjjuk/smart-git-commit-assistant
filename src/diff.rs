use std::process::Command;
use anyhow::{Result, anyhow};
use crate::diff_parser::{FileDiff, parse_git_diff};

pub fn get_parsed_diff() -> Result<Vec<FileDiff>> {
    let output = Command::new("git")
        .args(["diff", "--staged"])
        .output()?;

    if !output.status.success() {
        return Err(anyhow!("Failed to get staged diff"));
    }

    let diff_text = String::from_utf8_lossy(&output.stdout).to_string();

    parse_git_diff(&diff_text)
}
