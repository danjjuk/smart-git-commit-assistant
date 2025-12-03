use anyhow::Result;
use crate::config::SgcaConfig;

/// Generate commit message from diff
/// TODO: Replace stub with real ML inference
pub async fn generate_commit_message(diff: &str, cfg: &SgcaConfig) -> Result<String> {

    // Placeholder logic (replace with ML model output)
    let summary = extract_summary(diff);

    let commit = format!(
        "{}({}): {}",
        cfg.default_type,
        cfg.default_scope,
        summary
    );

    Ok(commit)
}

fn extract_summary(diff: &str) -> String {
    // Extremely simplified example logic
    if diff.contains("TODO") {
        "add TODO implementation".to_string()
    } else if diff.contains("fix") || diff.contains("error") {
        "fix issue found in diff".to_string()
    } else {
        "update code".to_string()
    }
}
