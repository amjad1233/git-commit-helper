//! Prompt construction for AI commit message generation.
//!
//! Builds the system and user prompts that are sent to the AI provider.
//! The prompt varies based on the commit style (conventional vs repo-aware).

use crate::git::diff::DiffContext;

/// Builds the full prompt for the AI provider.
///
/// The prompt includes:
/// - Instructions for the commit message format
/// - The diff content
/// - File change statistics
/// - Recent commit messages (for repo-aware style)
///
/// # Arguments
///
/// - `context` — The diff and supporting information
/// - `style` — Either `"conventional"` or `"repo-aware"`
pub fn build_prompt(context: &DiffContext, style: &str) -> String {
    let style_instructions = match style {
        "repo-aware" => build_repo_aware_instructions(&context.recent_commits),
        _ => CONVENTIONAL_INSTRUCTIONS.to_string(),
    };

    format!(
        "{style_instructions}\n\n\
         ## File Changes\n\n\
         ```\n{stat}\n```\n\n\
         ## Diff\n\n\
         ```diff\n{diff}\n```\n\n\
         Generate a commit message now. Output ONLY the commit message, nothing else.",
        stat = context.stat,
        diff = context.diff,
    )
}

/// Instructions for Conventional Commits style.
///
/// Follows the spec at <https://www.conventionalcommits.org/>
const CONVENTIONAL_INSTRUCTIONS: &str = "\
You are a git commit message generator. Generate a concise, informative commit message \
following the Conventional Commits specification.

## Rules

1. Format: `<type>(<optional scope>): <description>`
2. Types: feat, fix, docs, style, refactor, perf, test, build, ci, chore
3. The description should be lowercase, imperative mood (\"add\" not \"added\")
4. Keep the first line under 72 characters
5. If needed, add a blank line then a body with more detail
6. Focus on WHY the change was made, not just WHAT changed
7. Do NOT include any markdown formatting, backticks, or code blocks in the output";

/// Builds instructions for repo-aware style matching.
///
/// Includes recent commit messages so the AI can match the existing pattern.
fn build_repo_aware_instructions(recent_commits: &[String]) -> String {
    let examples = if recent_commits.is_empty() {
        "No recent commits found. Use a clear, concise style.".to_string()
    } else {
        recent_commits
            .iter()
            .map(|msg| format!("- {msg}"))
            .collect::<Vec<_>>()
            .join("\n")
    };

    format!(
        "You are a git commit message generator. Analyze the recent commit messages below \
         and generate a new commit message that matches the same style and conventions.\n\n\
         ## Recent Commits (match this style)\n\n\
         {examples}\n\n\
         ## Rules\n\n\
         1. Match the style of the recent commits above (casing, prefixes, punctuation)\n\
         2. Keep the first line under 72 characters\n\
         3. Focus on WHY the change was made, not just WHAT changed\n\
         4. Do NOT include any markdown formatting, backticks, or code blocks in the output"
    )
}
