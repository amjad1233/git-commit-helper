//! Tests for diff extraction and smart truncation.
//!
//! These tests verify that diffs are truncated correctly and that
//! the truncation notice is informative.

use git_commit_helper::git::diff::{truncate_diff, DiffContext};

/// Small diffs should pass through unchanged — no truncation needed.
#[test]
fn test_small_diff_not_truncated() {
    let diff = "diff --git a/src/main.rs\n+hello world\n";
    let result = truncate_diff(diff, 4000);
    assert_eq!(result, diff);
}

/// Large diffs should be cut to the limit with a notice appended.
#[test]
fn test_large_diff_truncated_with_notice() {
    let diff = "a".repeat(5000);
    let result = truncate_diff(&diff, 100);
    // The result should contain exactly 100 chars of content + the notice
    assert!(result.contains("[truncated"));
    assert!(result.contains("5000 chars"));
    assert!(result.contains("first 100"));
}

/// An exact-length diff should not be truncated.
#[test]
fn test_exact_length_not_truncated() {
    let diff = "x".repeat(100);
    let result = truncate_diff(&diff, 100);
    assert_eq!(result, diff);
    assert!(!result.contains("[truncated"));
}

/// `DiffContext` should hold all the pieces the AI needs.
#[test]
fn test_diff_context_structure() {
    let ctx = DiffContext {
        diff: "some diff content".to_string(),
        stat: "1 file changed, 5 insertions(+)".to_string(),
        recent_commits: vec!["feat: add login".to_string(), "fix: typo".to_string()],
    };
    assert!(!ctx.stat.is_empty());
    assert_eq!(ctx.recent_commits.len(), 2);
    assert!(ctx.diff.contains("some diff"));
}
