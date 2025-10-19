pub mod shell;

use std::{fmt::Debug, path::Path};

use crate::{
    error::Result,
    repo::{BranchInfo, RepoStatus},
};

/// Trait for git backend implementations
///
/// This allows swapping between different git implementations:
/// - Shell-based (calling git CLI)
/// - Native libraries (gix, git2)
/// - Mock implementations for testing
pub trait GitBackend: Debug + Send + Sync + 'static {
    /// Get the status of a repository
    fn status(&self, repo_path: &Path) -> Result<RepoStatus>;

    /// Get current branch information
    fn branch_info(&self, repo_path: &Path) -> Result<BranchInfo>;

    /// Pull from remote
    fn pull(&self, repo_path: &Path) -> Result<GitOutput>;

    /// Push to remote
    fn push(&self, repo_path: &Path) -> Result<GitOutput>;

    /// Fetch from remote
    fn fetch(&self, repo_path: &Path) -> Result<GitOutput>;

    /// Execute arbitrary git command
    fn execute(&self, repo_path: &Path, args: &[&str]) -> Result<GitOutput>;

    /// Check if a directory is a git repository
    fn is_repo(&self, path: &Path) -> bool {
        path.join(".git").exists()
    }

    /// Get list of remotes
    fn remotes(&self, repo_path: &Path) -> Result<Vec<String>>;

    /// Get list of branches
    fn branches(&self, repo_path: &Path) -> Result<Vec<String>>;
}

pub type DefaultBackend = shell::ShellBackend;

/// Result of a git operation
#[derive(Debug, Clone)]
pub struct GitOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}
