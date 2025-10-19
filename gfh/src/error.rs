use std::path::PathBuf;
use thiserror::Error;

pub(crate) type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Git error: {0}")]
    Git(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Repository not found: {0}")]
    RepoNotFound(PathBuf),

    #[error("Invalid repository path: {0}")]
    InvalidRepo(PathBuf),

    #[error("Serialization error: {0}")]
    Serialization(#[from] toml::ser::Error),

    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),
}
