use anyhow::{Context, Result};
use crate::config::load_config;
use crate::generator;
use crate::diff_parser::{get_staged_diff, parse_parsed_diff, FileDiff};
use std::process::Command;

use crate::cli::GenerateMode;

pub fn run(mode: &GenerateMode) -> Result<()> {
    match mode {
        GenerateMode::Commit { source: _ } => run_generate_commit(),
        GenerateMode::Pr { from_commits, title } => run_generate_pr(from_commits.as_deref(), title.as_deref()),
        GenerateMode::Changelog { since_tag } => run_generate_changelog(since_tag.as_deref()),
    }
}

fn run_generate_commit() -> Result<()> {
    let cfg = load_config()?;
    let files = get_staged_diff()?;

    if files.is_empty() {
        println!("No staged changes found. Did you run `git add`?");
        return Ok(());
    }

    let parsed = parse_parsed_diff(&format_diff(&files))?;
    let out = generator::generate_commit(&parsed, &cfg);
    println!("{}", out);
    Ok(())
}

fn format_diff(files: &[FileDiff]) -> String {
    // Build a simple unified diff-like text used by ParsedDiff parsing
    files
        .iter()
        .map(|f| {
            let mut s = format!("diff --git a/{} b/{}\n", f.file_path, f.file_path);
            for a in &f.additions { s.push_str(&format!("+{}\n", a)); }
            for d in &f.deletions { s.push_str(&format!("-{}\n", d)); }
            s
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_generate_pr(from_commits: Option<&str>, title: Option<&str>) -> Result<()> {
    let cfg = load_config()?;

    // Collect commit messages for the range if provided
    let changes = if let Some(range) = from_commits {
        let output = Command::new("git")
            .args(["log", "--pretty=format:%s (%h)", range])
            .output()
            .context("Failed to run git log for PR generation")?;

        String::from_utf8_lossy(&output.stdout).to_string()
    } else {
        // fallback: use staged diff summary
        let files = get_staged_diff()?;
        format_diff(&files)
    };

    let title = title.map(|s| s.to_string()).unwrap_or_else(|| {
        // Derive a title from the first line of changes
        changes.lines().next().unwrap_or("Update").to_string()
    });

    let out = generator::generate_pr(&title, &changes, &cfg);
    println!("{}", out);
    Ok(())
}

fn run_generate_changelog(since_tag: Option<&str>) -> Result<()> {
    let cfg = load_config()?;

    // Determine git range
    let range = if let Some(tag) = since_tag {
        if tag.contains("..") { tag.to_string() } else { format!("{}..HEAD", tag) }
    } else {
        // default: last tag..HEAD (best-effort)
        "HEAD~10..HEAD".into() // fallback small window
    };

    let output = Command::new("git")
        .args(["log", "--pretty=format:%s||%h", &range])
        .output()
        .context("Failed to run git log for changelog generation")?;

    let raw = String::from_utf8_lossy(&output.stdout).to_string();

    // Parse into (summary, type, sha)
    let commits: Vec<(String, String, String)> = raw
        .lines()
        .filter_map(|l| {
            let parts: Vec<&str> = l.split("||").collect();
            if parts.len() != 2 { return None; }
            let summary = parts[0].to_string();
            let sha = parts[1].to_string();
            // Infer type from conventional commit prefix
            let ctype = summary.split(':').next().unwrap_or("chore").split('(').next().unwrap_or("chore").trim().to_string();
            Some((summary, ctype, sha))
        })
        .collect();

    let out = generator::generate_changelog(&commits, &cfg);
    println!("{}", out);

    Ok(())
}
