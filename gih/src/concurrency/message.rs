use std::time::Duration;

#[derive(Debug, Clone)]
pub enum Message {
    /// Operation started on a repository
    Started {
        repo_name: String,
        repo_path: String,
        index: usize,
        total: usize,
    },

    /// Progress update during operation
    Progress { repo_name: String, message: String },

    /// Operation completed successfully
    Completed {
        repo_name: String,
        result: GitResult,
        duration: Duration,
    },

    /// Operation failed with error
    Failed {
        repo_name: String,
        error: String,
        duration: Duration,
    },
}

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
