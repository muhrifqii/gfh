use std::{
    path::Path,
    process::{Command, Output},
};

use crate::{
    backend::{GitBackend, GitResult},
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
            if line.is_empty() || line.starts_with("##") {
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

    fn parse_porcelain_branch(&self, output: &str) -> (BranchInfo, usize, usize) {
        for line in output.lines() {
            if !line.starts_with("##") {
                continue;
            }
            let line = &line[3..];
            return if let Some((branch_section, ab_section)) = line.split_once(' ') {
                // have diff OR in detached HEAD
                let (branch_name, upstream_name) = self.parse_branch(branch_section);
                let (detached, ahead, behind) = self.parse_ahead_behind(ab_section);
                (
                    BranchInfo {
                        name: branch_name,
                        upstream: upstream_name,
                        head_commit: String::new(),
                        detached,
                    },
                    ahead,
                    behind,
                )
            } else {
                let (branch_name, upstream_name) = self.parse_branch(line);
                (
                    BranchInfo {
                        name: branch_name,
                        upstream: upstream_name,
                        head_commit: String::new(),
                        detached: false,
                    },
                    0,
                    0,
                )
            };
        }
        (
            BranchInfo {
                name: "HEAD".to_string(),
                upstream: None,
                head_commit: String::new(),
                detached: false,
            },
            0,
            0,
        )
    }

    fn parse_ahead_behind(&self, output_part: &str) -> (bool, usize, usize) {
        if output_part == "(no branch)" {
            (true, 0, 0)
        } else if let Some(ahead_behind_part) = output_part.split('[').nth(1) {
            let ahead_behind = ahead_behind_part.trim_end_matches(']');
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
            (false, ahead, behind)
        } else {
            (false, 0, 0)
        }
    }

    fn parse_branch(&self, output_part: &str) -> (String, Option<String>) {
        let mut branch_section = output_part.split("...");
        let branch_name = branch_section
            .next()
            .map(str::to_string)
            .unwrap_or("HEAD".to_string());
        let upstream_name = branch_section.next().map(str::to_string);
        (branch_name, upstream_name)
    }

    fn parse_merged_with_ff(&self, output: &str) -> Option<GitResult> {
        if output.contains("Fast-forward") {
            // Extract commit range if available
            // Format: "Updating abc123..def456"
            if let Some(range_line) = output.lines().find(|l| l.contains("Updating")) {
                if let Some(range) = range_line.split_whitespace().nth(1) {
                    let parts: Vec<&str> = range.split("..").collect();
                    if parts.len() == 2 {
                        // Count commits (rough estimate from stats)
                        let commits = output
                            .lines()
                            .filter(|l| {
                                l.contains("changed")
                                    || l.contains("insertion")
                                    || l.contains("deletion")
                            })
                            .count();

                        return Some(GitResult::FastForward {
                            from_commit: parts[0].to_string(),
                            to_commit: parts[1].to_string(),
                            commits: commits.max(1),
                        });
                    }
                }
            }
        }
        None
    }

    fn git_success(output: &Output) -> GitResult {
        GitResult::Success {
            message: output_as_str(output),
        }
    }

    fn git_error(output: &Output, default_error: &str) -> Error {
        if output.stderr.is_empty() {
            Error::Git(default_error.to_string())
        } else {
            Error::Git(
                err_as_str(output)
                    .lines()
                    .next()
                    .unwrap_or(default_error)
                    .to_string(),
            )
        }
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
        let (mut branch, ahead, behind) = self.parse_porcelain_branch(&stdout);
        let is_dirty = staged > 0 || modified > 0 || untracked > 0 || conflicted > 0;

        // Get HEAD commit
        let commit_output = self.run_git(repo_path, &["rev-parse", "--short", "HEAD"])?;
        let head_commit = String::from_utf8_lossy(&commit_output.stdout)
            .trim()
            .to_string();
        branch.head_commit = head_commit;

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

    fn pull(&self, repo_path: &Path) -> Result<GitResult> {
        let output = self.run_git(repo_path, &["pull"])?;
        if output.status.success() {
            let output = output_as_str(&output);
            let output = output.trim();
            if output.contains("Already up to date") || output.contains("Already up-to-date") {
                return Ok(GitResult::AlreadyUpToDate);
            }
            // Try to parse fast-forward
            if let Some(ff_result) = self.parse_merged_with_ff(output) {
                return Ok(ff_result);
            }
            // Generic update
            return Ok(GitResult::Updated {
                summary: output
                    .lines()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" ")
                    .chars()
                    .take(100)
                    .collect(),
            });
        }
        Err(ShellBackend::git_error(&output, "Pull failed"))
    }

    fn push(&self, repo_path: &Path) -> Result<GitResult> {
        let output = self.run_git(repo_path, &["push"])?;
        if output.status.success() {
            Ok(ShellBackend::git_success(&output))
        } else {
            Err(ShellBackend::git_error(&output, "Push failed"))
        }
    }

    fn fetch(&self, repo_path: &Path) -> Result<GitResult> {
        let output = self.run_git(repo_path, &["fetch", "--all"])?;
        if output.status.success() {
            Ok(ShellBackend::git_success(&output))
        } else {
            Err(ShellBackend::git_error(&output, "Fetch failed"))
        }
    }

    fn execute(&self, repo_path: &Path, args: &[&str]) -> Result<GitResult> {
        let output = self.run_git(repo_path, args)?;
        if output.status.success() {
            Ok(ShellBackend::git_success(&output))
        } else {
            Err(ShellBackend::git_error(&output, "Execution failed"))
        }
    }
}

fn output_as_str(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn err_as_str(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[cfg(test)]
mod status_tests {
    use super::*;

    #[test]
    fn test_parse_porcelain_status() {
        let backend = ShellBackend::new();
        let output = "## master...origin/master [ahead 1, behind 2]\n M file1.md\n?? file2.sh\nA  file3.txt\nA  file4.txt\n?? file5.jpg\nUU conflict.txt\nAA added-by-both.txt";
        let (staged, modified, untracked, conflicted) = backend.parse_porcelain_status(output);
        assert_eq!(staged, 2); // A  file3.txt , A  file4.txt
        assert_eq!(modified, 1); // M file1.txt
        assert_eq!(untracked, 2); // ?? file2.txt, ?? file5.jpg
        assert_eq!(conflicted, 2); // UU conflict.txt, AA added-by-both.txt
    }

    #[test]
    fn should_parse_correctly_when_ahead_behind_shown() {
        let backend = ShellBackend::new();
        let output = "## main...origin/main [ahead 3, behind 5]\n?? file1.sh\n";
        let (branch, ahead, behind) = backend.parse_porcelain_branch(output);
        assert_eq!(ahead, 3);
        assert_eq!(behind, 5);
        assert_eq!(branch.name, "main");
        assert_eq!(branch.upstream, Some("origin/main".to_string()));
        assert!(!branch.detached);
    }

    #[test]
    fn should_parse_to_zero_when_ahead_behind_not_shown() {
        let backend = ShellBackend::new();
        let output = "## master...origin/master";
        let (branch, ahead, behind) = backend.parse_porcelain_branch(output);
        assert_eq!(ahead, 0);
        assert_eq!(behind, 0);
        assert_eq!(branch.name, "master");
        assert_eq!(branch.upstream, Some("origin/master".to_string()));
        assert!(!branch.detached);
        let output = "## feature/abc...origin/feature/abc [behind 100]";
        let (branch, ahead, behind) = backend.parse_porcelain_branch(output);
        assert_eq!(ahead, 0);
        assert_eq!(behind, 100);
        assert_eq!(branch.name, "feature/abc");
        assert_eq!(branch.upstream, Some("origin/feature/abc".to_string()));
        assert!(!branch.detached);
    }

    #[test]
    fn should_parse_to_zero_when_head_is_detached() {
        let backend = ShellBackend::new();
        let output = "## HEAD (no branch)";
        let (branch, ahead, behind) = backend.parse_porcelain_branch(output);
        assert_eq!(ahead, 0);
        assert_eq!(behind, 0);
        assert!(branch.detached);
        assert_eq!(branch.name, "HEAD");
        assert!(branch.upstream.is_none());
    }

    #[test]
    fn should_parse_nothing_when_git_output_empty() {
        let backend = ShellBackend::new();
        let output = "\n\n";
        let (branch, ahead, behind) = backend.parse_porcelain_branch(output);
        assert_eq!(ahead, 0);
        assert_eq!(behind, 0);
        assert!(branch.upstream.is_none());
        assert_eq!(branch.name, "HEAD");
    }
}
