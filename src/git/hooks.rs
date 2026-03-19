//! Git hook installation and removal.
//!
//! By default, installs globally using `git config --global core.hooksPath`.
//! This means every repo on your machine gets AI commit messages automatically.
//! No need to run `install` in each project.
//!
//! The alias `git ai-commit` is also set globally.

use std::fs;
#[cfg(unix)]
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

/// Returns the path to the global hooks directory: `~/.git-commit-helper/hooks/`
///
/// This is where we store the hook script. We then point git's
/// `core.hooksPath` to this directory.
///
/// # Errors
///
/// Returns an error if the home directory can't be determined.
fn global_hooks_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not determine home directory")?;
    let dir = home.join(".git-commit-helper").join("hooks");
    Ok(dir)
}

/// Installs the `prepare-commit-msg` hook globally for all repositories.
///
/// 1. Writes the hook script to `~/.git-commit-helper/hooks/prepare-commit-msg`
/// 2. Sets `git config --global core.hooksPath` to point there
///
/// If the user already has a `core.hooksPath` set to a different directory,
/// we warn them and offer guidance.
///
/// # Errors
///
/// Returns an error if the hook file can't be written or git config fails.
pub fn install_hook() -> Result<()> {
    let dir = global_hooks_dir()?;
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create hooks directory: {}", dir.display()))?;

    // Restrict hooks directory to owner-only (0700) — the hook script
    // runs with your git permissions, so keep it locked down.
    #[cfg(unix)]
    {
        let dir_permissions = fs::Permissions::from_mode(0o700);
        fs::set_permissions(&dir, dir_permissions)
            .with_context(|| format!("Failed to secure hooks directory: {}", dir.display()))?;
    }

    // Check if user already has a custom hooksPath pointing elsewhere
    let existing_hooks_path = get_global_hooks_path();
    if let Some(ref existing) = existing_hooks_path {
        let existing_path = PathBuf::from(existing);
        if existing_path != dir && existing_path.exists() {
            anyhow::bail!(
                "Git already has a global hooksPath set to: {existing}\n\
                 We don't want to override that and break your existing hooks.\n\n\
                 Options:\n\
                 1. Copy your existing hooks into ~/.git-commit-helper/hooks/ and re-run install\n\
                 2. Add our hook script manually to your existing hooks directory"
            );
        }
    }

    let hook_path = dir.join("prepare-commit-msg");

    // If our hook already exists, just overwrite it (it's ours)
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

    // Write the hook script
    fs::write(&hook_path, HOOK_SCRIPT)
        .with_context(|| format!("Failed to write hook: {}", hook_path.display()))?;

    // Make it executable, owner-only (rwx------) — Unix only
    #[cfg(unix)]
    {
        let permissions = fs::Permissions::from_mode(0o700);
        fs::set_permissions(&hook_path, permissions)
            .with_context(|| format!("Failed to set hook permissions: {}", hook_path.display()))?;
    }

    // Point git's global hooksPath to our directory
    let output = Command::new("git")
        .args([
            "config",
            "--global",
            "core.hooksPath",
            &dir.to_string_lossy(),
        ])
        .output()
        .context("Failed to set global core.hooksPath")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("Failed to set core.hooksPath: {stderr}")).into());
    }

    println!("  Installed global hook at {}", hook_path.display());
    println!(
        "  Set git config --global core.hooksPath = {}",
        dir.display()
    );
    Ok(())
}

/// Removes the global `prepare-commit-msg` hook and unsets `core.hooksPath`.
///
/// Only removes hooks that contain the "git-commit-helper" marker.
/// Only unsets `core.hooksPath` if it points to our directory.
///
/// # Errors
///
/// Returns an error if the file can't be read or deleted.
pub fn uninstall_hook() -> Result<()> {
    let dir = global_hooks_dir()?;
    let hook_path = dir.join("prepare-commit-msg");

    if hook_path.exists() {
        let contents = fs::read_to_string(&hook_path)
            .with_context(|| format!("Failed to read hook: {}", hook_path.display()))?;

        if contents.contains("git-commit-helper") {
            fs::remove_file(&hook_path)
                .with_context(|| format!("Failed to remove hook: {}", hook_path.display()))?;
            println!("  Removed global prepare-commit-msg hook.");
        } else {
            println!(
                "  Hook at {} wasn't ours. Leaving it alone.",
                hook_path.display()
            );
        }
    } else {
        println!("  No global hook found. Nothing to remove.");
    }

    // Unset core.hooksPath only if it points to our directory
    if let Some(ref existing) = get_global_hooks_path() {
        if *existing == dir.to_string_lossy() {
            let output = Command::new("git")
                .args(["config", "--global", "--unset", "core.hooksPath"])
                .output()
                .context("Failed to unset core.hooksPath")?;

            if output.status.success() || output.status.code() == Some(5) {
                println!("  Unset git config --global core.hooksPath.");
            }
        } else {
            println!("  core.hooksPath points to {existing}, not ours. Leaving it alone.");
        }
    }

    Ok(())
}

/// Sets up the `git ai-commit` alias globally.
///
/// # Errors
///
/// Returns an error if `git config` fails.
pub fn install_alias() -> Result<()> {
    let output = Command::new("git")
        .args([
            "config",
            "--global",
            "alias.ai-commit",
            "!git-commit-helper generate | git commit -F -",
        ])
        .output()
        .context("Failed to set git alias")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("Failed to set alias: {stderr}")).into());
    }

    println!("  Installed global git alias: git ai-commit");
    Ok(())
}

/// Removes the `git ai-commit` alias globally.
///
/// Only removes the alias if it contains "git-commit-helper" — we don't
/// want to delete an alias set by the user or another tool.
///
/// # Errors
///
/// Returns an error if `git config` fails.
pub fn uninstall_alias() -> Result<()> {
    // First, check what the alias currently points to
    let check = Command::new("git")
        .args(["config", "--global", "alias.ai-commit"])
        .output()
        .context("Failed to read git alias")?;

    if !check.status.success() {
        // Alias doesn't exist — nothing to do
        println!("  No git ai-commit alias found. Already clean.");
        return Ok(());
    }

    let current_value = String::from_utf8_lossy(&check.stdout).trim().to_string();
    if !current_value.contains("git-commit-helper") {
        // Alias exists but wasn't set by us — hands off
        println!("  git ai-commit alias exists but wasn't set by us. Leaving it alone.");
        return Ok(());
    }

    // Safe to remove — it's ours
    let output = Command::new("git")
        .args(["config", "--global", "--unset", "alias.ai-commit"])
        .output()
        .context("Failed to unset git alias")?;

    if !output.status.success() && output.status.code() != Some(5) {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(AppError::GitError(format!("Failed to unset alias: {stderr}")).into());
    }

    println!("  Removed global git alias: git ai-commit");
    Ok(())
}

/// Reads the current global `core.hooksPath` setting, if any.
fn get_global_hooks_path() -> Option<String> {
    let output = Command::new("git")
        .args(["config", "--global", "core.hooksPath"])
        .output()
        .ok()?;

    if output.status.success() {
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if path.is_empty() { None } else { Some(path) }
    } else {
        None
    }
}
