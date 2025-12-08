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
    // Path pattern lists to classify files (substring matching)
    pub test_paths: Option<Vec<String>>,
    pub docs_paths: Option<Vec<String>>,
    pub ci_paths: Option<Vec<String>>,
    pub build_paths: Option<Vec<String>>,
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
            test_paths: Some(vec!["test".into(), "spec".into(), "_test.rs".into(), ".test.rs".into()]),
            docs_paths: Some(vec![".md".into(), ".txt".into(), "doc/".into(), "README".into()]),
            ci_paths: Some(vec![".github/workflows/".into(), ".gitlab-ci".into(), "Jenkinsfile".into(), ".circleci".into(), "travis".into(), ".drone".into(), "azure-pipelines".into(), ".azure-pipelines/".into()]),
            build_paths: Some(vec!["Cargo.toml".into(), "package.json".into(), "Makefile".into(), "build.gradle".into(), "pom.xml".into(), "setup.py".into(), ".lock".into()]),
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
