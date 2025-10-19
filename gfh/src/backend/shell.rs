use std::{
    path::Path,
    process::{Command, Output},
};

use crate::{
    backend::{GitBackend, GitOutput},
    error::{Error, Result},
    repo::{BranchInfo, RepoStatus},
};

#[derive(Debug, Clone, Default)]
pub struct ShellBackend {
    git_binary: String,
}

impl ShellBackend {
    pub fn new() -> Self {
        Self {
            git_binary: "git".to_string(),
        }
    }

    fn run_git(&self, repo_path: &Path, args: &[&str]) -> Result<Output> {
        Command::new(&self.git_binary)
            .args(args)
            .current_dir(repo_path)
            .output()
            .map_err(|e| Error::Git(format!("{}", e)))
    }

    fn parse_porcelain_status(&self, output: &str) -> (usize, usize, usize, usize) {
        let mut staged = 0;
        let mut modified = 0;
        let mut untracked = 0;
        let mut conflicted = 0;

        for line in output.lines() {
            if line.is_empty() {
                continue;
            }

            let chars: Vec<char> = line.chars().collect();
            if chars.len() < 2 {
                continue;
            }

            let x = chars[0];
            let y = chars[1];

            match (x, y) {
                ('?', '?') => untracked += 1,
                ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => conflicted += 1,
                _ => {
                    if x != ' ' && x != '?' {
                        staged += 1;
                    }
                    if y != ' ' && y != '?' {
                        modified += 1;
                    }
                }
            }
        }

        (staged, modified, untracked, conflicted)
    }

    fn parse_ahead_behind(&self, output: &str) -> (usize, usize) {
        for line in output.lines() {
            if line.starts_with("##") {
                if let Some(tracking) = line.split("...").nth(1) {
                    if let Some(ahead_behind) = tracking.split('[').nth(1) {
                        let ahead_behind = ahead_behind.trim_end_matches(']');
                        let mut ahead = 0;
                        let mut behind = 0;

                        for part in ahead_behind.split(',') {
                            let part = part.trim();
                            if part.starts_with("ahead") {
                                ahead = part
                                    .split_whitespace()
                                    .nth(1)
                                    .and_then(|s| s.parse().ok())
                                    .unwrap_or(0);
                            } else if part.starts_with("behind") {
                                behind = part
                                    .split_whitespace()
                                    .nth(1)
                                    .and_then(|s| s.parse().ok())
                                    .unwrap_or(0);
                            }
                        }

                        return (ahead, behind);
                    }
                }
            }
        }
        (0, 0)
    }
}

impl GitBackend for ShellBackend {
    fn status(&self, repo_path: &Path) -> Result<RepoStatus> {
        let output = self.run_git(repo_path, &["status", "--porcelain=v1", "--branch"])?;

        if !output.status.success() {
            return Err(Error::Git(format!(
                "git status failed: {}",
                String::from_utf8_lossy(&output.stderr)
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let (staged, modified, untracked, conflicted) = self.parse_porcelain_status(&stdout);
        let (ahead, behind) = self.parse_ahead_behind(&stdout);

        let branch = self.branch_info(repo_path)?;
        let is_dirty = staged > 0 || modified > 0 || untracked > 0 || conflicted > 0;

        Ok(RepoStatus {
            branch,
            is_dirty,
            ahead,
            behind,
            untracked,
            modified,
            staged,
            conflicted,
        })
    }

    fn branch_info(&self, repo_path: &Path) -> Result<BranchInfo> {
        let output = self.run_git(repo_path, &["symbolic-ref", "--short", "HEAD"])?;

        let name = if output.status.success() {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        } else {
            // Detached HEAD state
            let output = self.run_git(repo_path, &["rev-parse", "--short", "HEAD"])?;
            format!("HEAD@{}", String::from_utf8_lossy(&output.stdout).trim())
        };

        // Get upstream
        let upstream_output = self.run_git(
            repo_path,
            &[
                "rev-parse",
                "--abbrev-ref",
                &format!("{}@{{upstream}}", name),
            ],
        );

        let upstream = upstream_output
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());

        // Get HEAD commit
        let commit_output = self.run_git(repo_path, &["rev-parse", "--short", "HEAD"])?;
        let head_commit = String::from_utf8_lossy(&commit_output.stdout)
            .trim()
            .to_string();

        Ok(BranchInfo {
            name,
            upstream,
            head_commit,
        })
    }

    fn pull(&self, repo_path: &Path) -> Result<GitOutput> {
        let output = self.run_git(repo_path, &["pull"])?;
        Ok(GitOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }

    fn push(&self, repo_path: &Path) -> Result<GitOutput> {
        let output = self.run_git(repo_path, &["push"])?;
        Ok(GitOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }

    fn fetch(&self, repo_path: &Path) -> Result<GitOutput> {
        let output = self.run_git(repo_path, &["fetch", "--all"])?;
        Ok(GitOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }

    fn execute(&self, repo_path: &Path, args: &[&str]) -> Result<GitOutput> {
        let output = self.run_git(repo_path, args)?;
        Ok(GitOutput {
            success: output.status.success(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }

    fn remotes(&self, repo_path: &Path) -> Result<Vec<String>> {
        let output = self.run_git(repo_path, &["remote"])?;
        if !output.status.success() {
            return Err(Error::Git("Failed to list remotes".to_string()));
        }

        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect())
    }

    fn branches(&self, repo_path: &Path) -> Result<Vec<String>> {
        let output = self.run_git(repo_path, &["branch", "--format=%(refname:short)"])?;
        if !output.status.success() {
            return Err(Error::Git("Failed to list branches".to_string()));
        }

        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_porcelain_status() {
        let backend = ShellBackend::new();
        let output =
            "## main...origin/main [ahead 1, behind 2]\n M file1.txt\n?? file2.txt\nA  file3.txt";
        let (staged, modified, untracked, _conflicted) = backend.parse_porcelain_status(output);
        assert_eq!(staged, 1); // A  file3.txt
        assert_eq!(modified, 1); // M file1.txt
        assert_eq!(untracked, 1); // ?? file2.txt
    }

    #[test]
    fn test_parse_ahead_behind() {
        let backend = ShellBackend::new();
        let output = "## main...origin/main [ahead 3, behind 5]";
        let (ahead, behind) = backend.parse_ahead_behind(output);
        assert_eq!(ahead, 3);
        assert_eq!(behind, 5);
    }
}
