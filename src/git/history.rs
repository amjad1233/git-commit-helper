//! Commit history analysis for repo-aware style matching.
//!
//! Reads recent commit messages so the AI can match the repository's
//! existing commit style (e.g., if the team uses emoji prefixes,
//! all-lowercase subjects, etc.).

use std::process::Command;

use anyhow::{Context, Result};

/// Returns the last `count` commit messages (subject lines only).
///
/// Used for repo-aware commit style matching — the AI sees recent
/// messages and mimics the pattern.
///
/// Returns an empty vec if the repo has no commits yet.
///
/// # Errors
///
/// Returns an error if `git log` fails (e.g., not in a git repo).
pub fn recent_commit_messages(count: usize) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args([
            "log",
            &format!("-{count}"),
            "--pretty=format:%s", // Subject line only
        ])
        .output()
        .context("Failed to run `git log`")?;

    // If git log fails (e.g., no commits yet), return empty vec
    if !output.status.success() {
        return Ok(Vec::new());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let messages: Vec<String> = stdout
        .lines()
        .filter(|line| !line.is_empty())
        .map(String::from)
        .collect();

    Ok(messages)
}
