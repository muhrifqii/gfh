pub mod shell;

use std::{fmt::Debug, path::Path};

use crate::{error::Result, repo::RepoStatus};

#[derive(Debug, Clone)]
pub enum GitResult {
    /// Repository was already up to date
    AlreadyUpToDate,
    /// Successfully updated with changes
    Updated { summary: String },
    /// Fast-forward merge
    FastForward {
        from_commit: String,
        to_commit: String,
        commits: usize,
    },
    /// Custom success message
    Success { message: String },
}

impl GitResult {
    pub fn format(&self) -> String {
        match self {
            Self::AlreadyUpToDate => "Already up to date".to_string(),
            Self::Updated { summary } => summary.clone(),
            Self::FastForward {
                from_commit,
                to_commit,
                commits,
            } => {
                format!(
                    "Fast-forward {}..{} ({} commit{})",
                    &from_commit[..7.min(from_commit.len())],
                    &to_commit[..7.min(to_commit.len())],
                    commits,
                    if *commits == 1 { "" } else { "s" }
                )
            }
            Self::Success { message } => message.clone(),
        }
    }
}

/// Trait for git backend implementations
///
/// This allows swapping between different git implementations:
/// - Shell-based (calling git CLI)
/// - Native libraries (gix, git2)
/// - Mock implementations for testing
pub trait GitBackend: Debug + Send + Sync + 'static {
    /// Get the status of a repository
    fn status(&self, repo_path: &Path) -> Result<RepoStatus>;

    /// Pull from remote
    fn pull(&self, repo_path: &Path) -> Result<GitResult>;

    /// Push to remote
    fn push(&self, repo_path: &Path) -> Result<GitResult>;

    /// Fetch from remote
    fn fetch(&self, repo_path: &Path) -> Result<GitResult>;

    /// Execute arbitrary git command
    fn execute(&self, repo_path: &Path, args: &[&str]) -> Result<GitResult>;

    /// Check if a directory is a git repository
    fn is_repo(&self, path: &Path) -> bool {
        path.join(".git").exists()
    }
}

pub type DefaultBackend = shell::ShellBackend;
