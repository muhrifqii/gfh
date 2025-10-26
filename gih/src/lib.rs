use std::sync::Arc;

use crate::{
    backend::GitBackend, config::Config, error::Result, repo::Repository, scanner::RepoScanner,
};

pub mod backend;
pub mod config;
pub mod error;
pub mod ignore;
pub mod repo;
pub mod scanner;

/// Main library facade for managing repositories
pub struct Gih {
    config: Config,
    backend: Arc<dyn GitBackend>,
}

impl Gih {
    /// Create a new Gih instance with the given config and backend
    pub fn new(config: Config, backend: Arc<dyn GitBackend>) -> Self {
        Self { config, backend }
    }

    /// Create with default backend (shell-based)
    pub fn with_config(config: Config) -> Self {
        Self::new(config, Arc::new(backend::DefaultBackend::new()))
    }

    /// Load configuration from default location with default backend
    pub fn from_config_file(path: Option<&std::path::Path>) -> Result<Self> {
        let config = Config::load(path)?;
        Ok(Self::with_config(config))
    }

    /// Get all repositories from config
    pub fn repos(&self) -> Result<Vec<Repository>> {
        self.config
            .repos()
            .iter()
            .map(|rc| Repository::new(rc.path.clone(), Arc::clone(&self.backend)))
            .collect()
    }

    /// Scan for repositories in given paths
    pub fn scan(&self, paths: &[std::path::PathBuf]) -> Result<Vec<Repository>> {
        let scanner = RepoScanner::new(Arc::clone(&self.backend), &self.config.settings);
        scanner.scan(paths)
    }

    /// Get the configuration
    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Get mutable reference to configuration
    pub fn config_mut(&mut self) -> &mut Config {
        &mut self.config
    }

    /// Get the backend
    pub fn backend(&self) -> &Arc<dyn GitBackend> {
        &self.backend
    }
}

#[cfg(test)]
mod tests {
    use crate::config::RepoConfig;

    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_new_gih() {
        let config = Config::default();
        let gih = Gih::with_config(config);
        assert_eq!(gih.config().repos().len(), 0);
    }

    #[test]
    fn test_add_repo_to_config() {
        let mut config = Config::default();
        config.add_repo(RepoConfig {
            name: "test".to_string(),
            path: PathBuf::from("/tmp/test"),
            tags: vec!["test".to_string()],
        });
        assert_eq!(config.repos().len(), 1);
        assert_eq!(config.repos()[0].name, "test");
    }
}
