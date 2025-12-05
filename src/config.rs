use anyhow::{Context, Result};
use serde::Deserialize;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct RulesConfig {
    pub enforce_scopes: Option<bool>,
    pub allowed_scopes: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub default_type: Option<String>,
    pub default_scope: Option<String>,
    pub max_summary_length: Option<usize>,
    pub rules: Option<RulesConfig>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_type: Some("chore".into()),
            default_scope: None,
            max_summary_length: Some(72),
            rules: Some(RulesConfig {
                enforce_scopes: Some(false),
                allowed_scopes: None,
            }),
        }
    }
}

pub fn load_config() -> Result<Config> {
    let path = ".sgca.yml";

    if !std::path::Path::new(path).exists() {
        return Ok(Config::default());
    }

    let data = fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path))?;

    let parsed: Config = serde_yaml::from_str(&data)
        .context("Failed to parse .sgca.yml")?;

    Ok(parsed)
}
