//! Tests for prompt construction.
//!
//! Verifies that prompts include the right content for each commit style
//! and that all necessary context is passed through.

use git_commit_helper::ai::prompt::build_prompt;
use git_commit_helper::git::diff::DiffContext;

/// Conventional style should include the Conventional Commits instructions.
#[test]
fn test_conventional_prompt_includes_diff() {
    let ctx = DiffContext {
        diff: "+pub fn hello() {}".to_string(),
        stat: "1 file changed, 1 insertion(+)".to_string(),
        recent_commits: vec![],
    };
    let prompt = build_prompt(&ctx, "conventional");
    assert!(prompt.contains("+pub fn hello() {}"));
    assert!(prompt.contains("Conventional Commits"));
    assert!(prompt.contains("1 file changed"));
}

/// Repo-aware style should include recent commit messages.
#[test]
fn test_repo_aware_prompt_includes_history() {
    let ctx = DiffContext {
        diff: "+code".to_string(),
        stat: "1 file changed".to_string(),
        recent_commits: vec![
            "feat: add login".to_string(),
            "fix: resolve crash".to_string(),
        ],
    };
    let prompt = build_prompt(&ctx, "repo-aware");
    assert!(prompt.contains("feat: add login"));
    assert!(prompt.contains("fix: resolve crash"));
    assert!(prompt.contains("match this style"));
}

/// Repo-aware with no history should fall back gracefully.
#[test]
fn test_repo_aware_no_history_fallback() {
    let ctx = DiffContext {
        diff: "+code".to_string(),
        stat: "1 file changed".to_string(),
        recent_commits: vec![],
    };
    let prompt = build_prompt(&ctx, "repo-aware");
    assert!(prompt.contains("No recent commits found"));
}

/// The prompt should always include the diff and stats.
#[test]
fn test_prompt_always_includes_context() {
    let ctx = DiffContext {
        diff: "+important change".to_string(),
        stat: "3 files changed, 10 insertions(+), 5 deletions(-)".to_string(),
        recent_commits: vec![],
    };

    for style in &["conventional", "repo-aware"] {
        let prompt = build_prompt(&ctx, style);
        assert!(
            prompt.contains("+important change"),
            "Missing diff for style {style}"
        );
        assert!(
            prompt.contains("3 files changed"),
            "Missing stat for style {style}"
        );
        assert!(
            prompt.contains("ONLY the commit message"),
            "Missing output instruction for style {style}"
        );
    }
}
