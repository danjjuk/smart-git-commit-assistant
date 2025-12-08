use crate::config::load_config;
use crate::diff_parser::{get_staged_diff, summarize_diff};
use anyhow::Result;

pub fn run() -> Result<()> {
    let config = load_config()?;
    let files = get_staged_diff()?;

    if files.is_empty() {
        println!("No staged changes found. Did you run `git add`?");
        return Ok(());
    }

    let commit_message = summarize_diff(&files, Some(&config));
    let final_message = apply_length_limit(&commit_message, config.max_summary_length);

    println!("\nSuggested commit message:\n{}", final_message);
    Ok(())
}

/// Apply max length limit to commit message if configured
fn apply_length_limit(message: &str, max_len: Option<usize>) -> &str {
    match max_len {
        Some(len) if message.len() > len => &message[..len],
        _ => message,
    }
}