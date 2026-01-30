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

    // Generation templates and options
    pub commit_template: Option<String>,
    pub pr_template: Option<String>,
    pub changelog_template: Option<String>,

    // Changelog options
    pub changelog_grouping: Option<Vec<String>>,
    pub changelog_filename: Option<String>,
    pub changelog_unreleased_title: Option<String>,
    pub default_changelog_since: Option<String>,

    // Generation tuning
    pub generation_model: Option<String>,
    pub generation_temperature: Option<f32>,
    pub generation_max_tokens: Option<usize>,

    // Issue extraction
    pub issue_regex: Option<String>,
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

            // Default templates (these are simple examples; users can override in .sgca.yml)
            commit_template: Some(r#"{{type}}{{#scope}}({{scope}}){{/scope}}{{#breaking}}!{{/breaking}}: {{summary}}

{{body}}

{{footer}}"#.into()),

            pr_template: Some(r#"# {{title}}

## Summary

{{summary}}

## Changes

{{changes}}

## Testing

{{testing}}

## Related Issues

{{issues}}"#.into()),

            changelog_template: Some(r#"## {{unreleased_title}}

{{#groups}}
### {{name}}

{{#items}}
- {{summary}} ({{commit}})
{{/items}}
{{/groups}}"#.into()),

            changelog_grouping: Some(vec!["feat".into(), "fix".into(), "perf".into(), "docs".into(), "chore".into()]),
            changelog_filename: Some("CHANGELOG.md".into()),
            changelog_unreleased_title: Some("Unreleased".into()),
            default_changelog_since: Some("last-tag".into()),

            generation_model: Some("default-model".into()),
            generation_temperature: Some(0.2),
            generation_max_tokens: Some(1024),

            issue_regex: Some(r"(?i)(?:close[sd]?|fix(?:es)?|resolve[sd]?)\s+#(?P<num>\d+)".into()),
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
