use anyhow::Result;
use crate::{
    config::SgcaConfig,
    diff_parser::ParsedDiff,
};

pub async fn generate_commit_message(parsed: &ParsedDiff, cfg: &SgcaConfig) -> Result<String> {
    // Collapse added/removed lines
    let summary_text = parsed.summarize_changes();

    // Placeholder until ML inference added
    let summary = if summary_text.contains("error") || summary_text.contains("panic") {
        "fix error handling".to_string()
    } else if summary_text.contains("add") || summary_text.contains("+") {
        "add new functionality".to_string()
    } else if summary_text.contains("remove") || summary_text.contains("-") {
        "remove unused code".to_string()
    } else {
        "update code".to_string()
    };

    Ok(format!("{}({}): {}", cfg.default_type, cfg.default_scope, summary))
}
