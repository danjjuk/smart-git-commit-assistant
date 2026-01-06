use anyhow::{Result, Context, anyhow};
use crate::config::Config;
use crate::classifier::{FileClassifier, ConfigurableFileClassifier};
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

#[derive(Debug, Clone)]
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

/// A lightweight wrapper around parsed file diffs representing a staged change set
/// Provides convenience helpers used by generators and tests.
#[derive(Debug, Clone)]
pub struct ParsedDiff {
    pub files: Vec<FileDiff>,
}

impl ParsedDiff {
    pub fn new(files: Vec<FileDiff>) -> Self {
        Self { files }
    }

    /// Summarise changes across files into a compact textual description
    pub fn summarize_changes(&self) -> String {
        summarize_diff(&self.files, None)
    }
}

/// Parse a raw git diff string into a ParsedDiff
pub fn parse_parsed_diff(diff: &str) -> Result<ParsedDiff> {
    let files = parse_git_diff(diff)?;
    Ok(ParsedDiff::new(files))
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
    let classifier = ConfigurableFileClassifier::new(cfg);
    summarize_diff_with_classifier(files, &classifier)
}

/// Generate multiple commit suggestions grouped by type
/// Returns a Vec of (CommitType, file list, suggestion message)
pub fn generate_grouped_suggestions(
    files: &[FileDiff],
    cfg: Option<&Config>,
) -> Vec<(CommitType, Vec<String>, String)> {
    if files.is_empty() {
        return vec![(CommitType::Chore, vec![], "chore: update".to_string())];
    }

    let classifier = ConfigurableFileClassifier::new(cfg);

    // Group files by their detected type
    let mut groups: std::collections::HashMap<String, (CommitType, Vec<&FileDiff>)> =
        std::collections::HashMap::new();

    for file in files {
        let commit_type = detect_commit_type(std::slice::from_ref(file), &classifier);
        let type_key = commit_type.as_str().to_string();

        groups
            .entry(type_key)
            .or_insert_with(|| (commit_type, Vec::new()))
            .1
            .push(file);
    }

    // Convert groups to suggestions
    let mut suggestions: Vec<_> = groups
        .into_iter()
        .map(|(_, (commit_type, file_group))| {
            // Convert Vec<&FileDiff> to Vec<FileDiff> for build_file_summary
            let file_diffs: Vec<FileDiff> = file_group.iter().map(|f| (*f).clone()).collect();
            let file_summary = build_file_summary(&file_diffs);
            let message = format!(
                "{}: {}\n\n{}",
                commit_type.as_str(),
                summarize_files(&file_group),
                file_summary.trim()
            );
            let file_paths = file_group.iter().map(|f| f.file_path.clone()).collect();
            (commit_type, file_paths, message)
        })
        .collect();

    // Sort by commit type for consistent ordering
    suggestions.sort_by_key(|s| format!("{:?}", s.0));

    suggestions
}

/// Create a brief summary of files in a group (comma-separated)
fn summarize_files(files: &[&FileDiff]) -> String {
    if files.is_empty() {
        return "update".to_string();
    }

    if files.len() == 1 {
        return files[0].file_path.clone();
    }

    // Take up to 3 file names and add "..." if there are more
    let shown = files.iter().take(3).map(|f| {
        f.file_path
            .split('/')
            .next_back()
            .unwrap_or(&f.file_path)
            .to_string()
    });

    let shown_str = shown.collect::<Vec<_>>().join(", ");

    if files.len() > 3 {
        format!("{} and {} more", shown_str, files.len() - 3)
    } else {
        shown_str
    }
}

/// Public API that accepts a classifier for better testability and extensibility
pub fn summarize_diff_with_classifier(
    files: &[FileDiff],
    classifier: &dyn FileClassifier,
) -> String {
    if files.is_empty() {
        return "chore: update".into();
    }

    let commit_type = detect_commit_type(files, classifier);
    let file_summary = build_file_summary(files);

    format!("{}: ath\n\n{}", commit_type.as_str(), file_summary.trim())
}

/// Determine commit type based on conventional commits.
/// Analyses file patterns and change content to suggest appropriate type.
fn detect_commit_type(files: &[FileDiff], classifier: &dyn FileClassifier) -> CommitType {
    let adds = total_additions(files);
    let dels = total_deletions(files);

    // Detect fix commits — look for error handling, bug fixes
    if has_error_keywords(files, classifier) {
        return CommitType::Fix;
    }

    // Detect perf commits — optimisation related
    if has_perf_keywords(files, classifier) {
        return CommitType::Perf;
    }

    // Detect CI/CD commits BEFORE test (since .github/workflows/ contains "test")
    if files.iter().any(|f| classifier.is_ci_file(&f.file_path)) {
        return CommitType::Ci;
    }

    // Detect docs commits
    if all_files_match_pattern(files, |f| classifier.is_docs_file(&f.file_path)) {
        return CommitType::Docs;
    }

    // Detect test commits
    if all_files_match_pattern(files, |f| classifier.is_test_file(&f.file_path)) {
        return CommitType::Test;
    }

    // Detect build commits — must contain build system changes
    if files.iter().any(|f| classifier.is_build_file(&f.file_path)) {
        return CommitType::Build;
    }

    // Detect style commits — only whitespace/formatting changes
    if is_style_only_change(files) {
        return CommitType::Style;
    }

    // Detect refactor commits — more deletions than additions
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

/// Check if files contain error/bug fix related keywords.
/// Only detects actual bug fixes, not code about bug detection.
fn has_error_keywords(files: &[FileDiff], classifier: &dyn FileClassifier) -> bool {
    // Only check actual source code files, not test/build/ci
    let actual_code_files: Vec<_> = files
        .iter()
        .filter(|f| {
            !classifier.is_test_file(&f.file_path) && 
            !classifier.is_build_file(&f.file_path) &&
            !classifier.is_ci_file(&f.file_path) && 
            !classifier.is_docs_file(&f.file_path)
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

/// Check if files contain performance-related keywords.
fn has_perf_keywords(files: &[FileDiff], classifier: &dyn FileClassifier) -> bool {
    // Only check actual source code files, not test/build/ci
    let actual_code_files: Vec<_> = files
        .iter()
        .filter(|f| {
            !classifier.is_test_file(&f.file_path) && 
            !classifier.is_build_file(&f.file_path) &&
            !classifier.is_ci_file(&f.file_path) && 
            !classifier.is_docs_file(&f.file_path)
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

// File classification functions are now encapsulated in the FileClassifier trait
// and implemented by ConfigurableFileClassifier in the classifier module.
// This improves Single Responsibility and Open/Closed principles by:
// - Separating classification logic from detection logic
// - Allowing new classification strategies without modifying diff_parser
// - Making the detection logic testable with mock classifiers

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
