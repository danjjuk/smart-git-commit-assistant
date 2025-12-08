use anyhow::{Result, Context, anyhow};
use crate::config::Config;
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

pub fn summarize_diff(files: &[FileDiff], cfg: Option<&Config>) -> String {
    if files.is_empty() {
        return "chore: update".into();
    }

    let commit_type = detect_commit_type(files, cfg);
    let file_summary = build_file_summary(files);

    format!("{}: ath\n\n{}", commit_type.as_str(), file_summary.trim())
}

/// Determine commit type based on conventional commits
/// Analyzes file patterns and change content to suggest appropriate type
fn detect_commit_type(files: &[FileDiff], cfg: Option<&Config>) -> CommitType {
    let adds = total_additions(files);
    let dels = total_deletions(files);

    // Detect fix commits - look for error handling, bug fixes
    if has_error_keywords(files, cfg) {
        return CommitType::Fix;
    }

    // Detect perf commits - optimization related
    if has_perf_keywords(files, cfg) {
        return CommitType::Perf;
    }

    // Detect CI/CD commits BEFORE test (since .github/workflows/ contains "test")
    if files.iter().any(|f| is_ci_file(&f.file_path, cfg)) {
        return CommitType::Ci;
    }

    // Detect docs commits
    if all_files_match_pattern(files, |f| is_docs_file(&f.file_path, cfg)) {
        return CommitType::Docs;
    }

    // Detect test commits
    if all_files_match_pattern(files, |f| is_test_file(&f.file_path, cfg)) {
        return CommitType::Test;
    }

    // Detect build commits - must contain build system changes
    if files.iter().any(|f| is_build_file(&f.file_path, cfg)) {
        return CommitType::Build;
    }

    // Detect style commits - only whitespace/formatting changes
    if is_style_only_change(files) {
        return CommitType::Style;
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
/// Only detects actual bug fixes, not code about bug detection
fn has_error_keywords(files: &[FileDiff], cfg: Option<&Config>) -> bool {
    // Only check actual source code files, not test/build/ci
    let actual_code_files: Vec<_> = files
        .iter()
        .filter(|f| {
            !is_test_file(&f.file_path, cfg) && 
            !is_build_file(&f.file_path, cfg) &&
            !is_ci_file(&f.file_path, cfg) && 
            !is_docs_file(&f.file_path, cfg)
        })
        .collect();

    actual_code_files.iter().any(|f| {
        // Only count significant additions (not one-liners or strings)
        f.additions.iter().any(|line| {
            let lower = line.to_lowercase();
            // Skip anything that looks like metadata or string literals
                if line.len() < 20 || line.contains("[") || line.contains("\"") || 
                    line.contains("//") || line.contains("/*") || !line.chars().any(|c| c.is_alphanumeric()) {
                return false;
            }
            // Real bug fixes usually involve actual statements
            (lower.contains("crash") || lower.contains("bug")) &&
            (lower.contains("if") || lower.contains("match") || lower.contains("handle"))
        })
    })
}

/// Check if files contain performance related keywords
fn has_perf_keywords(files: &[FileDiff], cfg: Option<&Config>) -> bool {
    // Only check actual source code files, not test/build/ci
    let actual_code_files: Vec<_> = files
        .iter()
        .filter(|f| {
            !is_test_file(&f.file_path, cfg) && 
            !is_build_file(&f.file_path, cfg) &&
            !is_ci_file(&f.file_path, cfg) && 
            !is_docs_file(&f.file_path, cfg)
        })
        .collect();

    actual_code_files.iter().any(|f| {
        f.additions.iter().any(|line| {
            let lower = line.to_lowercase();
            // Skip metadata/strings/short lines
                if line.len() < 20 || line.contains("[") || line.contains("\"") ||
                    line.contains("//") || line.contains("/*") {
                return false;
            }
            // Real optimization usually involves actual logic changes
            (lower.contains("optimize") || lower.contains("optimise")) &&
            (lower.contains("for") || lower.contains("loop") || lower.contains("hash") || 
             lower.contains("cache") || lower.contains("algorithm"))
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
    // Only count as whitespace change if the line is empty or only contains punctuation
    trimmed.is_empty() || (
        trimmed.len() <= 3 && (
            trimmed.contains(';') ||
            trimmed.contains(',') ||
            trimmed.contains('{') ||
            trimmed.contains('}') ||
            trimmed.contains('(') ||
            trimmed.contains(')')
        )
    )
}

/// Check if a file is a test file, consult config patterns first
fn is_test_file(path: &str, cfg: Option<&Config>) -> bool {
    if let Some(cfg) = cfg {
        if let Some(patterns) = &cfg.test_paths {
            for p in patterns {
                if path.contains(p) {
                    return true;
                }
            }
        }
    }

    path.contains("test") || 
    path.contains("spec") || 
    path.ends_with("_test.rs") ||
    path.ends_with(".test.rs")
}

/// Check if a file is documentation, consult config patterns first
fn is_docs_file(path: &str, cfg: Option<&Config>) -> bool {
    if let Some(cfg) = cfg {
        if let Some(patterns) = &cfg.docs_paths {
            for p in patterns {
                if path.contains(p) {
                    return true;
                }
            }
        }
    }

    path.ends_with(".md") ||
    path.ends_with(".txt") ||
    path.contains("doc/") ||
    path.contains("README")
}

/// Check if a file is CI/CD configuration, consult config patterns first
fn is_ci_file(path: &str, cfg: Option<&Config>) -> bool {
    if let Some(cfg) = cfg {
        if let Some(patterns) = &cfg.ci_paths {
            for p in patterns {
                if path.contains(p) {
                    return true;
                }
            }
        }
    }

    // GitHub Actions
    path.contains(".github/workflows/") ||
    // GitLab CI
    path.contains(".gitlab-ci") ||
    // Jenkins
    path.contains("Jenkinsfile") ||
    // CircleCI
    path.contains(".circleci") ||
    // Travis CI
    path.contains("travis") ||
    // Drone CI
    path.contains(".drone") ||
    // Azure DevOps
    path.contains("azure-pipelines") ||
    path.ends_with("azure-pipelines.yml") ||
    path.ends_with("azure-pipelines.yaml") ||
    path.contains(".azure-pipelines/")
}

/// Check if a file is build configuration, consult config patterns first
fn is_build_file(path: &str, cfg: Option<&Config>) -> bool {
    if let Some(cfg) = cfg {
        if let Some(patterns) = &cfg.build_paths {
            for p in patterns {
                if path.contains(p) {
                    return true;
                }
            }
        }
    }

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
