use std::process::Command;
use anyhow::{Result, anyhow};

pub fn get_staged_diff() -> Result<String> {
    let output = Command::new("git")
        .args(["diff", "--staged"])
        .output()?;

    if !output.status.success() {
        return Err(anyhow!("Failed to get staged diff"));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}
