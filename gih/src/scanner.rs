use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use walkdir::WalkDir;

use crate::{backend::GitBackend, config::Settings, error::Result, repo::Repository};

pub struct RepoScanner {
    max_depth: usize,
    ignore_patterns: Vec<String>,
    backend: Arc<dyn GitBackend>,
}

impl RepoScanner {
    pub fn new(backend: Arc<dyn GitBackend>, settings: &Settings) -> Self {
        Self {
            max_depth: settings.scan_depth,
            ignore_patterns: settings.ignore_patterns.clone(),
            backend,
        }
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

        self.ignore_patterns.iter().any(|name| name == file_name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::shell::ShellBackend;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_should_skip() {
        let settings = Settings::default();
        let backend = Arc::new(ShellBackend::new());
        let scanner = RepoScanner::new(backend, &settings);

        assert!(scanner.should_skip(&std::path::Path::new("node_modules")));
        assert!(scanner.should_skip(&std::path::Path::new("build")));
        assert!(!scanner.should_skip(&std::path::Path::new("src")));
        assert!(!scanner.should_skip(&std::path::Path::new("project")));
    }

    // #[test]
    fn test_ignore_patterns_in_directory_traversal() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create a git repo in project1
        fs::create_dir_all(root.join("project1")).unwrap();
        fs::create_dir_all(root.join("project1/.git")).unwrap();

        // Create ignored directory with repo inside
        fs::create_dir_all(root.join("node_modules")).unwrap();
        fs::create_dir_all(root.join("node_modules/ignored_repo")).unwrap();
        fs::create_dir_all(root.join("node_modules/ignored_repo/.git")).unwrap();

        // Create build directory with repo inside
        fs::create_dir_all(root.join("build")).unwrap();
        fs::create_dir_all(root.join("build/ignored_repo2")).unwrap();
        fs::create_dir_all(root.join("build/ignored_repo2/.git")).unwrap();

        // Create another allowed git repo
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("src/project2")).unwrap();
        fs::create_dir_all(root.join("src/project2/.git")).unwrap();

        // Create nested allowed repo
        fs::create_dir_all(root.join("deep")).unwrap();
        fs::create_dir_all(root.join("deep/nested")).unwrap();
        fs::create_dir_all(root.join("deep/nested/project3")).unwrap();
        fs::create_dir_all(root.join("deep/nested/project3/.git")).unwrap();

        let settings = Settings::default();
        let backend = Arc::new(ShellBackend::new());
        let scanner = RepoScanner::new(backend, &settings);

        let paths = vec![root.to_path_buf()];
        let repos = scanner.scan(&paths).unwrap();

        // Should find 3 repos: project1, project2, project3
        assert_eq!(repos.len(), 3);

        let names: std::collections::HashSet<_> = repos.iter().map(|r| r.name.as_str()).collect();
        assert!(names.contains("project1"));
        assert!(names.contains("project2"));
        assert!(names.contains("project3"));
    }

    #[test]
    fn test_scan_with_no_ignore_patterns() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create repos in different directories
        fs::create_dir_all(root.join("project1/.git")).unwrap();
        fs::create_dir_all(root.join("node_modules/repo/.git")).unwrap();
        fs::create_dir_all(root.join("build/repo2/.git")).unwrap();

        let settings = Settings {
            scan_depth: 3,
            ignore_patterns: vec![], // no ignores
        };
        let backend = Arc::new(ShellBackend::new());
        let scanner = RepoScanner::new(backend, &settings);

        let paths = vec![root.to_path_buf()];
        let repos = scanner.scan(&paths).unwrap();

        // Should find 3 repos
        assert_eq!(repos.len(), 3);

        let names: std::collections::HashSet<_> = repos.iter().map(|r| r.name.as_str()).collect();
        assert!(names.contains("project1"));
        assert!(names.contains("repo"));
        assert!(names.contains("repo2"));
    }
}
