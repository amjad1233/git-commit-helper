//! Diff extraction and smart truncation.
//!
//! This module reads the staged git diff and prepares it for the AI prompt.
//! Large diffs are truncated proportionally to stay within token limits,
//! while preserving file names and stats for context.

use std::process::Command;

use anyhow::{Context, Result};

use crate::errors::AppError;

/// All the context needed to generate a commit message.
///
/// This struct bundles the diff itself with supporting information
/// that helps the AI understand what changed.
#[derive(Debug, Clone)]
pub struct DiffContext {
    /// The actual diff content (may be truncated for large changes)
    pub diff: String,

    /// Summary stats like "3 files changed, 45 insertions(+), 12 deletions(-)"
    pub stat: String,

    /// Recent commit messages (used for repo-aware style matching)
    pub recent_commits: Vec<String>,
}

/// Gathers all context needed to generate a commit message.
///
/// Runs `git diff --staged` and `git diff --staged --stat`, then
/// truncates the diff if it's too large (default: 4000 chars).
///
/// # Errors
///
/// - [`AppError::NoStagedChanges`] if nothing is staged
/// - [`AppError::GitError`] if git commands fail
pub fn gather_diff_context(max_diff_chars: usize) -> Result<DiffContext> {
    let diff = get_staged_diff()?;
    if diff.trim().is_empty() {
        return Err(AppError::NoStagedChanges.into());
    }

    let stat = get_staged_stat()?;
    let recent_commits = super::history::recent_commit_messages(5)?;
    let truncated_diff = truncate_diff(&diff, max_diff_chars);

    Ok(DiffContext {
        diff: truncated_diff,
        stat,
        recent_commits,
    })
}

/// Runs `git diff --staged` and returns the raw output.
///
/// # Errors
///
/// Returns [`AppError::GitError`] if the git command fails (e.g., not in a repo).
fn get_staged_diff() -> Result<String> {
    let output = Command::new("git")
        .args(["diff", "--staged"])
        .output()
        .context("Failed to run `git diff --staged`. Is git installed?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("`git diff --staged` failed: {stderr}")).into());
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Runs `git diff --staged --stat` for a summary of changes.
///
/// # Errors
///
/// Returns [`AppError::GitError`] if the git command fails.
fn get_staged_stat() -> Result<String> {
    let output = Command::new("git")
        .args(["diff", "--staged", "--stat"])
        .output()
        .context("Failed to run `git diff --staged --stat`")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(
            AppError::GitError(format!("`git diff --staged --stat` failed: {stderr}")).into(),
        );
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Truncates a diff to fit within `max_chars`, preserving useful context.
///
/// If the diff is small enough, it's returned as-is.
/// If it's too large, it's cut with a notice appended so the AI
/// knows the diff was truncated.
///
/// # Arguments
///
/// - `diff` — The full diff text
/// - `max_chars` — Maximum character count to allow (capped at 50,000)
pub fn truncate_diff(diff: &str, max_chars: usize) -> String {
    /// Hard ceiling to prevent unbounded memory usage.
    const ABSOLUTE_MAX_CHARS: usize = 50_000;

    let safe_max = max_chars.min(ABSOLUTE_MAX_CHARS);
    let char_count = diff.chars().count();
    if char_count <= safe_max {
        return diff.to_string();
    }

    // Use char_indices to find a safe byte boundary for truncation.
    // This avoids panicking on multi-byte UTF-8 characters (e.g., non-ASCII filenames).
    let byte_end = diff
        .char_indices()
        .nth(safe_max)
        .map_or(diff.len(), |(idx, _)| idx);
    let truncated = &diff[..byte_end];

    format!("{truncated}\n\n[truncated — diff was {char_count} chars, showing first {safe_max}]",)
}
