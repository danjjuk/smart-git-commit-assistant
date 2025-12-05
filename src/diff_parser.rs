use anyhow::{Result, Context, anyhow};
use std::process::Command;

#[derive(Debug)]
pub struct FileDiff {
    pub file_path: String,
    pub additions: Vec<String>,
    pub deletions: Vec<String>,
}

pub fn parse_git_diff(diff: &str) -> Result<Vec<FileDiff>> {
    let mut files = Vec::new();
    let mut current_file: Option<FileDiff> = None;

    for line in diff.lines() {
        if line.starts_with("diff --git") {
            if let Some(file) = current_file.take() {
                files.push(file);
            }
            current_file = Some(extract_file_diff(line));
        } else if let Some(ref mut f) = current_file {
            if line.starts_with('+') && !line.starts_with("+++ ") {
                f.additions.push(line[1..].to_string());
            } else if line.starts_with('-') && !line.starts_with("--- ") {
                f.deletions.push(line[1..].to_string());
            }
        }
    }

    if let Some(file) = current_file.take() {
        files.push(file);
    }

    Ok(files)
}

/// Extract file path from diff --git header line
fn extract_file_diff(line: &str) -> FileDiff {
    let file_path = line
        .split_whitespace()
        .nth(2)
        .unwrap_or("a/unknown")
        .trim_start_matches("a/")
        .to_string();

    FileDiff {
        file_path,
        additions: Vec::new(),
        deletions: Vec::new(),
    }
}

pub fn summarize_diff(files: &[FileDiff]) -> String {
    if files.is_empty() {
        return "chore: update".into();
    }

    let commit_type = determine_commit_type(files);
    let file_summary = build_file_summary(files);

    format!("{}: update files\n\n{}", commit_type, file_summary.trim())
}

/// Determine commit type based on additions vs deletions
fn determine_commit_type(files: &[FileDiff]) -> &'static str {
    let adds = total_additions(files);
    let dels = total_deletions(files);

    if adds > dels {
        "feat"
    } else if dels > adds {
        "refactor"
    } else {
        "chore"
    }
}

/// Build a summary of file changes
fn build_file_summary(files: &[FileDiff]) -> String {
    files
        .iter()
        .map(|f| format!("{}: +{} / -{}\n", f.file_path, f.additions.len(), f.deletions.len()))
        .collect::<String>()
}

fn total_additions(files: &[FileDiff]) -> usize {
    files.iter().map(|f| f.additions.len()).sum()
}

fn total_deletions(files: &[FileDiff]) -> usize {
    files.iter().map(|f| f.deletions.len()).sum()
}

/// Get staged diff from git and parse it into structured file diffs
pub fn get_staged_diff() -> Result<Vec<FileDiff>> {
    let output = Command::new("git")
        .args(["diff", "--staged"])
        .output()
        .context("Failed to execute git diff")?;

    if !output.status.success() {
        return Err(anyhow!("Git diff command failed"));
    }

    let diff_text = String::from_utf8_lossy(&output.stdout).to_string();
    parse_git_diff(&diff_text)
}
