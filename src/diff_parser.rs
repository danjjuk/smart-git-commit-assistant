use anyhow::{Result, Context, anyhow};
use std::process::Command;

/// Conventional commit types based on Angular/Commitizen convention
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitType {
    Feat,     // New feature
    Fix,      // Bug fix
    Docs,     // Documentation changes
    Style,    // Code style changes (formatting, semicolons, etc)
    Refactor, // Code refactoring without feature changes
    Perf,     // Performance improvements
    Test,     // Adding or updating tests
    Chore,    // Maintenance, dependencies, etc
    Ci,       // CI/CD configuration changes
    Build,    // Build system changes
}

impl CommitType {
    /// Convert to conventional commit type string
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Feat => "feat",
            Self::Fix => "fix",
            Self::Docs => "docs",
            Self::Style => "style",
            Self::Refactor => "refactor",
            Self::Perf => "perf",
            Self::Test => "test",
            Self::Chore => "chore",
            Self::Ci => "ci",
            Self::Build => "build",
        }
    }
}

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

    let commit_type = detect_commit_type(files);
    let file_summary = build_file_summary(files);

    format!("{}: update files\n\n{}", commit_type.as_str(), file_summary.trim())
}

/// Determine commit type based on conventional commits
/// Analyzes file patterns and change content to suggest appropriate type
fn detect_commit_type(files: &[FileDiff]) -> CommitType {
    let adds = total_additions(files);
    let dels = total_deletions(files);

    // Detect fix commits - look for error handling, bug fixes
    if has_error_keywords(files) {
        return CommitType::Fix;
    }

    // Detect docs commits
    if all_files_match_pattern(files, |f| is_docs_file(&f.file_path)) {
        return CommitType::Docs;
    }

    // Detect test commits
    if all_files_match_pattern(files, |f| is_test_file(&f.file_path)) {
        return CommitType::Test;
    }

    // Detect CI/CD commits
    if all_files_match_pattern(files, |f| is_ci_file(&f.file_path)) {
        return CommitType::Ci;
    }

    // Detect build commits
    if all_files_match_pattern(files, |f| is_build_file(&f.file_path)) {
        return CommitType::Build;
    }

    // Detect style commits - only whitespace/formatting changes
    if is_style_only_change(files) {
        return CommitType::Style;
    }

    // Detect perf commits - optimization related
    if has_perf_keywords(files) {
        return CommitType::Perf;
    }

    // Detect refactor commits - more deletions than additions
    if dels > adds && dels > 0 && adds > 0 {
        return CommitType::Refactor;
    }

    // Default to feat for new code, otherwise chore
    if adds > dels {
        CommitType::Feat
    } else {
        CommitType::Chore
    }
}

/// Check if files contain error/bug fix related keywords
fn has_error_keywords(files: &[FileDiff]) -> bool {
    let keywords = [
        "error", "fix", "bug", "crash", "panic", "exception", "handle",
        "catch", "throw", "return err", "invalid", "null check",
    ];

    files.iter().any(|f| {
        f.additions.iter().any(|line| {
            keywords.iter().any(|kw| line.to_lowercase().contains(kw))
        })
    })
}

/// Check if files contain performance related keywords
fn has_perf_keywords(files: &[FileDiff]) -> bool {
    let keywords = [
        "performance", "optimize", "cache", "memory", "speed", "faster",
        "efficient", "loop", "algorithm", "benchmark",
    ];

    files.iter().any(|f| {
        f.additions.iter().any(|line| {
            keywords.iter().any(|kw| line.to_lowercase().contains(kw))
        })
    })
}

/// Check if change is primarily whitespace/formatting
fn is_style_only_change(files: &[FileDiff]) -> bool {
    files.iter().all(|f| {
        f.additions.iter().all(|line| is_whitespace_change(line)) &&
        f.deletions.iter().all(|line| is_whitespace_change(line))
    })
}

/// Check if a line is just whitespace/formatting
fn is_whitespace_change(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.is_empty() || line == line.trim() && (
        trimmed.contains(';') ||
        trimmed.contains(',') ||
        trimmed.contains('{') ||
        trimmed.contains('}') ||
        trimmed.contains('(') ||
        trimmed.contains(')')
    )
}

/// Check if a file is a test file
fn is_test_file(path: &str) -> bool {
    path.contains("test") || 
    path.contains("spec") || 
    path.ends_with("_test.rs") ||
    path.ends_with(".test.rs")
}

/// Check if a file is documentation
fn is_docs_file(path: &str) -> bool {
    path.ends_with(".md") ||
    path.ends_with(".txt") ||
    path.contains("doc/") ||
    path.contains("README")
}

/// Check if a file is CI/CD configuration
fn is_ci_file(path: &str) -> bool {
    path.contains(".github/workflows/") ||
    path.contains(".gitlab-ci") ||
    path.contains("Jenkinsfile") ||
    path.contains(".circleci") ||
    path.contains("travis") ||
    path.contains(".drone")
}

/// Check if a file is build configuration
fn is_build_file(path: &str) -> bool {
    path.contains("Cargo.toml") ||
    path.contains("package.json") ||
    path.contains("Makefile") ||
    path.contains("build.gradle") ||
    path.contains("pom.xml") ||
    path.contains("setup.py") ||
    path.ends_with(".lock")
}

/// Check if all files match a given pattern
fn all_files_match_pattern<F>(files: &[FileDiff], predicate: F) -> bool
where
    F: Fn(&FileDiff) -> bool,
{
    !files.is_empty() && files.iter().all(predicate)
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
