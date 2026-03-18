//! Git hook installation and removal.
//!
//! Manages the `prepare-commit-msg` hook and the `git ai-commit` alias.
//! The hook auto-generates commit messages when the user runs `git commit`.
//! The alias provides an explicit `git ai-commit` command.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use anyhow::{Context, Result};

use crate::errors::AppError;

/// The content of the prepare-commit-msg hook script.
///
/// This script:
/// 1. Checks if the user provided a `-m` flag (if so, skip AI generation)
/// 2. Calls `git-commit-helper generate` with the commit message file path
/// 3. Falls back gracefully if `git-commit-helper` isn't installed
const HOOK_SCRIPT: &str = r#"#!/bin/sh
# Git Commit Helper — AI-powered commit message generation
# Installed by: git-commit-helper install
# Remove with:  git-commit-helper uninstall

COMMIT_MSG_FILE="$1"
COMMIT_SOURCE="$2"

# Skip if the user provided their own message (-m flag) or is amending
if [ "$COMMIT_SOURCE" = "message" ] || [ "$COMMIT_SOURCE" = "merge" ] || [ "$COMMIT_SOURCE" = "squash" ]; then
    exit 0
fi

# Generate commit message using AI
if command -v git-commit-helper >/dev/null 2>&1; then
    git-commit-helper generate --commit-msg-file "$COMMIT_MSG_FILE" || true
fi
"#;

/// Returns the path to the git hooks directory for the current repo.
///
/// # Errors
///
/// Returns [`AppError::GitError`] if not in a git repository.
fn hooks_dir() -> Result<PathBuf> {
    let output = Command::new("git")
        .args(["rev-parse", "--git-dir"])
        .output()
        .context("Failed to find git directory. Are you in a git repository?")?;

    if !output.status.success() {
        return Err(AppError::GitError("Not in a git repository.".to_string()).into());
    }

    let git_dir = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(PathBuf::from(git_dir).join("hooks"))
}

/// Installs the `prepare-commit-msg` hook in the current repository.
///
/// Creates the hooks directory if needed, writes the hook script,
/// and sets executable permissions.
///
/// # Errors
///
/// Returns an error if the hook file can't be written or chmod'd.
pub fn install_hook() -> Result<()> {
    let dir = hooks_dir()?;
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create hooks directory: {}", dir.display()))?;

    let hook_path = dir.join("prepare-commit-msg");

    // Warn if a hook already exists that we didn't create
    if hook_path.exists() {
        let existing = fs::read_to_string(&hook_path).unwrap_or_default();
        if !existing.contains("git-commit-helper") {
            anyhow::bail!(
                "A prepare-commit-msg hook already exists at {}.\n\
                 Back it up first, then run install again.",
                hook_path.display()
            );
        }
    }

    fs::write(&hook_path, HOOK_SCRIPT)
        .with_context(|| format!("Failed to write hook: {}", hook_path.display()))?;

    // Make the hook executable (rwxr-xr-x)
    let permissions = fs::Permissions::from_mode(0o755);
    fs::set_permissions(&hook_path, permissions)
        .with_context(|| format!("Failed to set hook permissions: {}", hook_path.display()))?;

    println!("Installed prepare-commit-msg hook at {}", hook_path.display());
    Ok(())
}

/// Removes the `prepare-commit-msg` hook if it was installed by us.
///
/// Only removes hooks that contain the "git-commit-helper" marker.
/// Leaves other hooks untouched.
///
/// # Errors
///
/// Returns an error if the file can't be read or deleted.
pub fn uninstall_hook() -> Result<()> {
    let hook_path = hooks_dir()?.join("prepare-commit-msg");

    if !hook_path.exists() {
        println!("No prepare-commit-msg hook found. Nothing to remove.");
        return Ok(());
    }

    let contents = fs::read_to_string(&hook_path)
        .with_context(|| format!("Failed to read hook: {}", hook_path.display()))?;

    if !contents.contains("git-commit-helper") {
        println!(
            "The existing prepare-commit-msg hook wasn't installed by us. Leaving it alone."
        );
        return Ok(());
    }

    fs::remove_file(&hook_path)
        .with_context(|| format!("Failed to remove hook: {}", hook_path.display()))?;

    println!("Removed prepare-commit-msg hook.");
    Ok(())
}

/// Sets up the `git ai-commit` alias in the current repository.
///
/// The alias runs `git-commit-helper generate` and then commits
/// with the generated message.
///
/// # Errors
///
/// Returns an error if `git config` fails.
pub fn install_alias() -> Result<()> {
    let output = Command::new("git")
        .args([
            "config",
            "alias.ai-commit",
            "!git-commit-helper generate | git commit -F -",
        ])
        .output()
        .context("Failed to set git alias")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("Failed to set alias: {stderr}")).into());
    }

    println!("Installed git alias: git ai-commit");
    Ok(())
}

/// Removes the `git ai-commit` alias from the current repository.
///
/// # Errors
///
/// Returns an error if `git config` fails.
pub fn uninstall_alias() -> Result<()> {
    let output = Command::new("git")
        .args(["config", "--unset", "alias.ai-commit"])
        .output()
        .context("Failed to unset git alias")?;

    // Exit code 5 means the key didn't exist — that's fine
    if !output.status.success() && output.status.code() != Some(5) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("Failed to unset alias: {stderr}")).into());
    }

    println!("Removed git alias: git ai-commit");
    Ok(())
}
