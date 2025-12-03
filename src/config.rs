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
    let yaml = fs::read_to_string(".sgca.yml")
        .context("Could not read .sgca.yml config")?;

    let cfg: SgcaConfig = serde_yaml::from_str(&yaml)
        .context("Invalid config format")?;

    Ok(cfg)
}

pub fn validate_commit_history(cfg: &SgcaConfig) -> Result<()> {
    // Placeholder: later, walk git log and enforce rules
    println!("Validating commit history with {:?}", cfg);
    Ok(())
}
