use lazy_static::lazy_static;
use std::collections::HashSet;

// Define pattern categories for better organization
const VCS_PATTERNS: &[&str] = &[".git"];

const BUILD_PATTERNS: &[&str] = &["build", "dist", "out", "bin", "obj", "target", "classes"];

const DEPENDENCY_PATTERNS: &[&str] = &["node_modules", "vendor", "packages", ".gradle", ".m2"];

const EDITOR_PATTERNS: &[&str] = &[".idea", ".vscode", ".vs"];

const CACHE_PATTERNS: &[&str] = &[".cache", ".npm", ".yarn", "__pycache__", ".pytest_cache"];

const TEMP_PATTERNS: &[&str] = &[
    "tmp",
    "temp",
    ".DS_Store",
    "Thumbs.db",
    "*.swp",
    ".env",
    "venv",
    "logs",
    "*.log",
];

lazy_static! {
    /// Default set of ignore patterns
    static ref DEFAULT_IGNORE_PATTERNS: HashSet<String> = {
        let mut patterns = HashSet::new();

        let mut add_patterns = |pat_list: &[&str]| {
            patterns.extend(pat_list.iter().map(|&s| s.to_string()));
        };

        add_patterns(VCS_PATTERNS);
        add_patterns(BUILD_PATTERNS);
        add_patterns(DEPENDENCY_PATTERNS);
        add_patterns(EDITOR_PATTERNS);
        add_patterns(CACHE_PATTERNS);
        add_patterns(TEMP_PATTERNS);

        patterns
    };
}

/// Get the default set of ignore patterns
pub fn get_default_patterns() -> Vec<String> {
    DEFAULT_IGNORE_PATTERNS.iter().cloned().collect()
}

/// Merge user-provided patterns with default patterns
pub fn merge_with_defaults(user_patterns: &[String]) -> Vec<String> {
    let mut patterns = DEFAULT_IGNORE_PATTERNS.clone();
    patterns.extend(user_patterns.iter().cloned());
    patterns.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_patterns_not_empty() {
        assert!(!get_default_patterns().is_empty());
    }

    #[test]
    fn test_merge_with_defaults() {
        let user_patterns = vec!["custom-dir".to_string()];
        let merged = merge_with_defaults(&user_patterns);
        assert!(merged.contains(&"custom-dir".to_string()));
        assert!(merged.contains(&".git".to_string()));
    }
}
