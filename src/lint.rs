use anyhow::{Context, Result};
use regex::Regex;
use std::env;
use std::fs;

use crate::config::{load_config, Config};

/// Run the lint checks. This will attempt to read a commit message from:
///  - file indicated by `SGCA_COMMIT_MSG_FILE` env var (if set),
///  - `.git/COMMIT_EDITMSG` in the repository root,
///  - or STDIN (if neither file exists).
pub fn run() -> Result<()> {
    let config = load_config()?;

    println!("Checking commit message rules…");

    let msg = read_commit_message()?;

    let violations = lint_message(&msg, &config);

    if violations.is_empty() {
        println!("No linting issues found.");
        return Ok(());
    }

    println!("Found {} lint issue(s):", violations.len());
    for v in &violations {
        println!("- {}", v);
    }

    // Consider lint issues as failure in CI; return an error so callers can decide.
    Err(anyhow::anyhow!("Commit message lint failed ({} issues)", violations.len()))
}

fn read_commit_message() -> Result<String> {
    // Allow user to override path via env (useful in CI hooks)
    if let Ok(path) = env::var("SGCA_COMMIT_MSG_FILE") {
        let data = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read commit message from {}", path))?;
        return Ok(data);
    }

    // Try repository git commit message file
    let git_path = ".git/COMMIT_EDITMSG";
    if std::path::Path::new(git_path).exists() {
        let data = fs::read_to_string(git_path)
            .with_context(|| format!("Failed to read commit message from {}", git_path))?;
        return Ok(data);
    }

    // As a fallback, read from stdin (useful for piping in tests)
    use std::io::{self, Read};
    let mut buf = String::new();
    let n = io::stdin().read_to_string(&mut buf)?;
    if n == 0 {
        Err(anyhow::anyhow!("No commit message found (set SGCA_COMMIT_MSG_FILE, use .git/COMMIT_EDITMSG, or pipe to stdin)"))
    } else {
        Ok(buf)
    }
}

/// Lint the given commit message according to `Config` and return a list of issues.
pub fn lint_message(message: &str, cfg: &Config) -> Vec<String> {
    let mut issues = Vec::new();

    // Split header (first non-empty line) and body
    let mut lines = message.lines();
    let header = lines.find(|l| !l.trim().is_empty()).unwrap_or("");
    let body: Vec<&str> = message
        .lines()
        .skip_while(|l| *l != header)
        .skip(1)
        .collect();

    // Parse conventional commit header: type(scope)?: summary
    let re = Regex::new(r"(?i)^(?P<ty>[a-z0-9_+-]+)(?:\((?P<scope>[^)]+)\))?(?P<breaking>!)?: (?P<summary>.+)$").unwrap();

    if let Some(caps) = re.captures(header) {
        // summary length check
        let summary = caps.name("summary").map(|m| m.as_str()).unwrap_or("");
        let max_summary = cfg.max_summary_length.unwrap_or(72);
        if summary.chars().count() > max_summary {
            issues.push(format!("Summary length {} exceeds max {} characters", summary.chars().count(), max_summary));
        }

        // scope enforcement
        let scope_opt = caps.name("scope").map(|m| m.as_str());
        if let Some(rules) = &cfg.rules {
            if rules.enforce_scopes.unwrap_or(false) && scope_opt.is_none() {
                issues.push("No scope found but scopes are enforced by configuration".into());
            }

            if let (Some(allowed), Some(scope)) = (&rules.allowed_scopes, scope_opt) {
                if !allowed.iter().any(|s| s == scope) {
                    issues.push(format!("Scope '{}' is not in allowed scopes: {:?}", scope, allowed));
                }
            }
        }
    } else {
        issues.push("Header does not follow conventional commit format: 'type(scope): summary'".into());
    }

    // Body line length checks (hard limit 100 characters)
    for (i, &line) in body.iter().enumerate() {
        // skip leading blank line between header and body
        if i == 0 && line.trim().is_empty() { continue; }
        if line.len() > 100 {
            issues.push(format!("Body line {} exceeds 100 characters", i + 1));
        }
    }

    issues
}