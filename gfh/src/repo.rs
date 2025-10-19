use std::{path::PathBuf, sync::Arc};

use crate::{
    backend::GitBackend,
    error::{Error, Result},
};

#[derive(Debug, Clone)]
pub struct Repository {
    pub path: PathBuf,
    pub name: String,
    backend: Arc<dyn GitBackend>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BranchInfo {
    pub name: String,
    pub upstream: Option<String>,
    pub head_commit: String,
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

        Ok(Self {
            path,
            name,
            backend,
        })
    }

    pub fn status(&self) -> Result<RepoStatus> {
        self.backend.status(&self.path)
    }

    pub fn pull(&self) -> Result<crate::backend::GitOutput> {
        self.backend.pull(&self.path)
    }

    pub fn push(&self) -> Result<crate::backend::GitOutput> {
        self.backend.push(&self.path)
    }

    pub fn fetch(&self) -> Result<crate::backend::GitOutput> {
        self.backend.fetch(&self.path)
    }

    pub fn execute(&self, args: &[&str]) -> Result<crate::backend::GitOutput> {
        self.backend.execute(&self.path, args)
    }

    pub fn remotes(&self) -> Result<Vec<String>> {
        self.backend.remotes(&self.path)
    }

    pub fn branches(&self) -> Result<Vec<String>> {
        self.backend.branches(&self.path)
    }
}
