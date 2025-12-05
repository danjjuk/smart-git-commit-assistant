use anyhow::Result;

use super::config::{load_config, validate_commit_history}; // assuming you have config loader

pub fn run() -> Result<()> {
    let config = load_config()?;

    println!("SGCA Lint Results");
    println!("-------------------");
    println!("Configuration Loaded:");
    println!("  default_type: {}", config.default_type);
    println!("  default_scope: {}", config.default_scope);
    println!("  max_summary_length: {}", config.max_summary_length);

    // TODO: Validate commit messages or enforce rules
    println!("\n(No linting rules implemented yet.)");

    Ok(())
}
