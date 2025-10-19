use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use walkdir::WalkDir;

use crate::{backend::GitBackend, error::Result, repo::Repository};

pub struct RepoScanner {
    max_depth: usize,
    backend: Arc<dyn GitBackend>,
}

impl RepoScanner {
    pub fn new(backend: Arc<dyn GitBackend>) -> Self {
        Self {
            max_depth: 3,
            backend,
        }
    }

    pub fn with_max_depth(backend: Arc<dyn GitBackend>, max_depth: usize) -> Self {
        Self { max_depth, backend }
    }

    pub fn scan(&self, paths: &[PathBuf]) -> Result<Vec<Repository>> {
        let mut repos = Vec::new();

        for path in paths {
            if !path.exists() {
                continue;
            }

            if self.backend.is_repo(path) {
                if let Ok(repo) = Repository::new(path.clone(), Arc::clone(&self.backend)) {
                    repos.push(repo);
                }
                continue;
            }

            for entry in WalkDir::new(path)
                .max_depth(self.max_depth)
                .follow_links(false)
                .into_iter()
                .filter_entry(|e| !self.should_skip(e.path()))
                .filter_map(|e| e.ok())
            {
                if entry.file_type().is_dir() && self.backend.is_repo(entry.path()) {
                    if let Ok(repo) =
                        Repository::new(entry.path().to_path_buf(), Arc::clone(&self.backend))
                    {
                        repos.push(repo);
                    }
                }
            }
        }

        Ok(repos)
    }

    fn should_skip(&self, path: &Path) -> bool {
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

        matches!(
            file_name,
            "node_modules" | "target" | ".git" | "vendor" | "dist" | "build"
        )
    }
}
