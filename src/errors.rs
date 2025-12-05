use thiserror::Error;

#[derive(Error, Debug)]
pub enum SgcaError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Model error: {0}")]
    Model(String),
}
