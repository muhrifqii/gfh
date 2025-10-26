use std::{path::PathBuf, sync::Arc};

use crate::{
    backend::GitBackend,
    error::{Error, Result},
};

#[derive(Debug, Clone)]
pub struct Repository {
    pub path: PathBuf,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BranchInfo {
    pub name: String,
    pub upstream: Option<String>,
    pub head_commit: String,
    pub detached: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepoStatus {
    pub branch: BranchInfo,
    pub is_dirty: bool,
    pub ahead: usize,
    pub behind: usize,
    pub untracked: usize,
    pub modified: usize,
    pub staged: usize,
    pub conflicted: usize,
}

impl Repository {
    pub fn new(path: PathBuf, backend: Arc<dyn GitBackend>) -> Result<Self> {
        if !backend.is_repo(&path) {
            return Err(Error::InvalidRepo(path));
        }

        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(Self { path, name })
    }
}
