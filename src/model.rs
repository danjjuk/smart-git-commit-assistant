use anyhow::Result;
use crate::{
    config::Config,
    diff_parser::ParsedDiff,
    generator,
};

pub async fn generate_commit_message(parsed: &ParsedDiff, cfg: &Config) -> Result<String> {
    // For now delegate to the generator module which provides template rendering
    Ok(generator::generate_commit(parsed, cfg))
}
