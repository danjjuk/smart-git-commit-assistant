use crate::config::load_config;
use crate::diff_parser::{get_staged_diff, generate_grouped_suggestions};
use anyhow::Result;

pub fn run() -> Result<()> {
    let config = load_config()?;
    let files = get_staged_diff()?;

    if files.is_empty() {
        println!("No staged changes found. Did you run `git add`?");
        return Ok(());
    }

    let suggestions = generate_grouped_suggestions(&files, Some(&config));

    println!("\n=== Suggested commit messages ===\n");

    if suggestions.len() == 1 {
        // Single suggestion
        let (_commit_type, _file_paths, message) = &suggestions[0];
        let final_message = apply_length_limit(message, config.max_summary_length);
        println!("{}", final_message);
    } else {
        // Multiple suggestions grouped by type
        for (idx, (_commit_type, file_paths, message)) in suggestions.iter().enumerate() {
            let final_message = apply_length_limit(message, config.max_summary_length);
            println!("--- Option {} ---", idx + 1);
            println!("Files: {}", file_paths.join(", "));
            println!("{}\n", final_message);
        }
        println!("Choose one of the above messages or customise as needed.");
    }

    Ok(())
}

/// Apply max length limit to commit message if configured
fn apply_length_limit(message: &str, max_len: Option<usize>) -> &str {
    match max_len {
        Some(len) if message.len() > len => &message[..len],
        _ => message,
    }
}