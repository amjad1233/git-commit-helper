//! CLI command definitions using `clap`.
//!
//! This module defines all the subcommands and flags that
//! `git-commit-helper` accepts. Clap auto-generates `--help` text
//! and shell completions from these definitions.
//!
//! # Commands
//!
//! - `generate` — Create a commit message from staged changes
//! - `config` — Open TUI for interactive configuration
//! - `install` — Set up git hook and alias in current repo
//! - `uninstall` — Remove git hook and alias
//! - `nuke` — Full uninstall: hooks, alias, config, binary — everything

use clap::{Parser, Subcommand};

/// AI-powered git commit message generator.
///
/// Generates high-quality commit messages from your staged changes
/// using AI providers (`OpenAI`, Anthropic, Gemini, Ollama).
#[derive(Debug, Parser)]
#[command(name = "git-commit-helper")]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Generate a commit message from staged changes.
    ///
    /// Reads `git diff --staged`, sends it to the configured AI provider,
    /// and outputs the generated commit message.
    Generate {
        /// Path to the commit message file (used by git hooks).
        /// If provided, writes the message to this file instead of stdout.
        #[arg(long)]
        commit_msg_file: Option<String>,
    },

    /// Open the TUI to configure providers and preferences.
    Config,

    /// Install the git hook and alias globally (all repos on this machine).
    ///
    /// Sets up:
    /// - Global `prepare-commit-msg` hook via `core.hooksPath`
    /// - Global `git ai-commit` alias
    Install,

    /// Remove the global git hook and alias.
    Uninstall,

    /// Full uninstall: remove hooks, alias, config, and the binary itself.
    ///
    /// The nuclear option. Removes everything git-commit-helper ever touched:
    /// - Global `prepare-commit-msg` hook
    /// - Global `git ai-commit` alias
    /// - Config directory (`~/.git-commit-helper/`)
    /// - The binary itself (`~/.cargo/bin/git-commit-helper`)
    Nuke,
}
