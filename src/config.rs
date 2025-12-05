use serde::{Serialize, Deserialize};
use serde_yaml;
use anyhow::{Result, Context};
use std::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct SgcaConfig {
    pub default_type: String,
    pub default_scope: String,
    pub max_summary_length: usize,
}

pub fn load_config() -> Result<SgcaConfig> {
    match fs::read_to_string(".sgca.yml") {
        Ok(yaml) => {
            serde_yaml::from_str(&yaml)
                .context("Invalid .sgca.yml config format")
        }
        Err(_) => {
            // Return default config if file not found
            Ok(SgcaConfig {
                default_type: "chore".to_string(),
                default_scope: "core".to_string(),
                max_summary_length: 72,
            })
        }
    }
}

pub fn validate_commit_history(cfg: &SgcaConfig) -> Result<()> {
    // Placeholder: later, walk git log and enforce rules
    println!("Validating commit history with {:?}", cfg);
    Ok(())
}
