use anyhow::Result;
use crate::config::load_config;

pub fn run() -> Result<()> {
    let config = load_config()?;

    println!("Checking commit message rules…");
    
    if let Some(rules) = &config.rules {
        if let Some(scopes) = &rules.allowed_scopes {
            println!("Allowed scopes: {:?}", scopes);
        }
        if let Some(enforce) = rules.enforce_scopes {
            println!("Enforce scopes: {}", enforce);
        }
    }

    println!("No linting logic implemented yet.");
    Ok(())
}