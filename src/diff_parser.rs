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
        // Start of a new file section
        if line.starts_with("diff --git") {
            if let Some(file) = current_file.take() {
                files.push(file);
            }

            // Extract file path from "diff --git a/path b/path"
            let parts: Vec<&str> = line.split_whitespace().collect();
            let file_path = parts
                .get(2)
                .unwrap_or(&"a/unknown")
                .trim_start_matches("a/")
                .to_string();

            current_file = Some(FileDiff {
                file_path,
                additions: Vec::new(),
                deletions: Vec::new(),
            });
        }

        // Addition
        if let Some(f) = current_file.as_mut() {
            if line.starts_with('+') && !line.starts_with("+++ ") {
                f.additions.push(line[1..].to_string());
            }

            // Deletion
            if line.starts_with('-') && !line.starts_with("--- ") {
                f.deletions.push(line[1..].to_string());
            }
        }
    }

    // Push last file
    if let Some(file) = current_file.take() {
        files.push(file);
    }

    Ok(files)
}

pub fn summarize_diff(files: &[FileDiff]) -> String {
    if files.is_empty() {
        return "chore: update".into();
    }

    let mut summary = String::new();

    for f in files {
        summary.push_str(&format!(
            "{}: +{} / -{}\n",
            f.file_path,
            f.additions.len(),
            f.deletions.len()
        ));
    }

    // Simple heuristic for commit type
    let commit_type = if total_additions(files) > total_deletions(files) {
        "feat"
    } else if total_deletions(files) > total_additions(files) {
        "refactor"
    } else {
        "chore"
    };

    format!("{}: update files\n\n{}", commit_type, summary.trim())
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
