# Git Commit Helper Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Rust CLI tool that generates AI-powered git commit messages via git hooks and aliases, with TUI configuration and multi-provider support.

**Architecture:** Single Rust binary using clap for CLI, ratatui for TUI, reqwest for AI API calls. Provider trait pattern for extensibility. Config stored in `~/.git-commit-helper/config.toml`.

**Tech Stack:** Rust 2024 edition, clap 4.6, tokio 1.50, reqwest 0.13, ratatui 0.30, crossterm 0.29, serde, toml 0.9, thiserror, anyhow

---

### Task 1: Project Scaffold & Tooling

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `rustfmt.toml`
- Create: `clippy.toml`
- Create: `.github/workflows/ci.yml`
- Create: `LICENSE`
- Create: `README.md`
- Create: `.gitignore`
- Create: `CLAUDE.md`

- [ ] **Step 1: Initialize git repo**

```bash
cd /Users/amjad/sites/personal/git-commit-helper
git init
```

- [ ] **Step 2: Create Cargo.toml**

```toml
[package]
name = "git-commit-helper"
version = "0.1.0"
edition = "2024"
description = "AI-powered git commit message generator with TUI configuration"
license = "MIT"
repository = "https://github.com/amasad/git-commit-helper"
readme = "README.md"
keywords = ["git", "ai", "commit", "cli", "tui"]
categories = ["command-line-utilities", "development-tools"]

[dependencies]
# CLI argument parsing
clap = { version = "4.6", features = ["derive"] }

# Async runtime
tokio = { version = "1.50", features = ["full"] }

# HTTP client for AI provider APIs
reqwest = { version = "0.13", features = ["json"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Config file format
toml = "0.9"

# TUI framework
ratatui = "0.30"
crossterm = "0.29"

# Error handling
thiserror = "2"
anyhow = "1"

# Async trait support
async-trait = "0.1"

[dev-dependencies]
# Test utilities
tempfile = "3"

[profile.release]
# Optimize for binary size — users install this globally
opt-level = "z"
lto = true
strip = true

[lints.rust]
unsafe_code = "forbid"

[lints.clippy]
# Pedantic lints catch subtle bugs and enforce idiomatic Rust
pedantic = { level = "warn", priority = -1 }
# These pedantic lints are too noisy for our codebase
module_name_repetitions = "allow"
must_use_candidate = "allow"
```

- [ ] **Step 3: Create minimal src/main.rs**

```rust
//! Git Commit Helper — AI-powered git commit message generator.
//!
//! This is the entry point for the CLI application.
//! Run `git-commit-helper --help` for usage information.

fn main() {
    println!("git-commit-helper v0.1.0");
}
```

- [ ] **Step 4: Create rustfmt.toml**

```toml
# Rust formatting configuration
# Run with: cargo fmt
edition = "2024"
max_width = 100
tab_spaces = 4
use_field_init_shorthand = true
use_try_shorthand = true
```

- [ ] **Step 5: Create .gitignore**

```
/target
*.swp
*.swo
.DS_Store
```

- [ ] **Step 6: Create CLAUDE.md**

```markdown
# Git Commit Helper

## Build & Test Commands
- Build: `cargo build`
- Run: `cargo run`
- Test all: `cargo test`
- Test single: `cargo test test_name`
- Lint: `cargo clippy -- -D warnings`
- Format: `cargo fmt`
- Format check: `cargo fmt -- --check`

## Code Conventions
- Rust 2024 edition
- All public items must have doc comments (///)
- Use `thiserror` for custom error types, `anyhow` for propagation
- Use `#[derive(Debug)]` on all structs and enums
- Clippy pedantic lints are enabled — fix all warnings
- Error messages should be user-friendly (no raw panic messages)
- Modules follow the `mod.rs` convention for directories
- Tests go in `tests/` directory for integration, `#[cfg(test)]` for unit tests

## Architecture
- `src/cli.rs` — Clap command definitions
- `src/config/` — Configuration loading and storage
- `src/git/` — Git operations (diff, hooks, history)
- `src/ai/` — AI provider trait and implementations
- `src/tui/` — Terminal UI for configuration
- `src/errors.rs` — Centralized error types
```

- [ ] **Step 7: Create CI workflow**

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

env:
  CARGO_TERM_COLOR: always

jobs:
  check:
    name: Check, Lint, Test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
      - name: Check
        run: cargo check
      - name: Format
        run: cargo fmt -- --check
      - name: Clippy
        run: cargo clippy -- -D warnings
      - name: Test
        run: cargo test
```

- [ ] **Step 8: Create LICENSE (MIT)**

Standard MIT license with author "Amjad Masad".

- [ ] **Step 9: Create README.md**

A comprehensive README covering: what the tool does, the market gaps it fills, installation, quick start, configuration, supported providers, contributing guide, and a Rust quick reference for contributors.

- [ ] **Step 10: Verify build compiles and clippy passes**

```bash
cargo build
cargo clippy -- -D warnings
cargo fmt -- --check
```

- [ ] **Step 11: Commit scaffold**

```bash
git add -A
git commit -m "chore: initial project scaffold with Cargo.toml, CI, and tooling"
```

---

### Task 2: Error Types & Configuration

**Files:**
- Create: `src/errors.rs`
- Create: `src/config/mod.rs`
- Create: `src/config/model.rs`
- Create: `src/config/storage.rs`
- Create: `tests/config_test.rs`
- Modify: `src/main.rs`

- [ ] **Step 1: Write config model tests**

```rust
// tests/config_test.rs
use git_commit_helper::config::model::{AppConfig, GeneralConfig, OpenAiConfig};

#[test]
fn test_default_config_has_conventional_style() {
    let config = AppConfig::default();
    assert_eq!(config.general.commit_style, "conventional");
    assert!(!config.general.auto_commit);
}

#[test]
fn test_config_roundtrip_toml() {
    let config = AppConfig::default();
    let toml_str = toml::to_string_pretty(&config).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed.general.commit_style, config.general.commit_style);
}
```

- [ ] **Step 2: Run tests — verify they fail**

```bash
cargo test
```
Expected: compilation error — modules don't exist yet.

- [ ] **Step 3: Create src/errors.rs**

```rust
//! Centralized error types for the application.
//!
//! We use `thiserror` to define structured error variants that produce
//! user-friendly messages. The rest of the app uses `anyhow::Result`
//! for convenient error propagation with context.
//!
//! # Error Reporting Guide (for contributors)
//!
//! When adding a new error variant:
//! 1. Add it to `AppError` with a `#[error("...")]` message
//! 2. The message should be actionable — tell the user what to do
//! 3. Use `#[from]` for automatic conversion from library errors
//! 4. Wrap unknown errors in the existing variants, don't add catch-alls
//!
//! Example:
//! ```rust
//! // GOOD: tells the user what happened and what to do
//! #[error("API key not configured for provider '{0}'. Run `git-commit-helper config` to set up.")]
//! MissingApiKey(String),
//!
//! // BAD: raw technical error, not helpful
//! #[error("{0}")]
//! Unknown(String),
//! ```

use thiserror::Error;

/// All errors that can occur in the application.
///
/// Each variant maps to a specific failure mode with a human-readable message.
/// Use `anyhow::Context` to add extra detail when propagating these errors.
#[derive(Debug, Error)]
pub enum AppError {
    /// No files have been staged with `git add`.
    #[error("No staged changes found. Stage files with `git add` first.")]
    NoStagedChanges,

    /// The config file at ~/.git-commit-helper/config.toml doesn't exist.
    #[error("Configuration not found. Run `git-commit-helper config` to set up.")]
    ConfigNotFound,

    /// The selected provider doesn't have an API key in the config.
    #[error("API key not configured for provider '{0}'. Run `git-commit-helper config` to set up.")]
    MissingApiKey(String),

    /// The AI provider returned an error (rate limit, invalid key, etc.).
    #[error("AI provider '{provider}' failed: {message}")]
    ProviderError {
        provider: String,
        message: String,
    },

    /// A git command failed (not in a repo, git not installed, etc.).
    #[error("Git error: {0}")]
    GitError(String),

    /// An HTTP request to an AI provider failed.
    #[error("Network error: could not reach AI provider. Check your internet connection.\n  Details: {0}")]
    NetworkError(#[from] reqwest::Error),

    /// The config file exists but contains invalid TOML.
    #[error("Invalid configuration file: {0}")]
    ConfigParseError(String),

    /// File system error (can't read/write config, hooks, etc.).
    #[error("File system error: {0}")]
    IoError(#[from] std::io::Error),
}
```

- [ ] **Step 4: Create src/config/model.rs**

```rust
//! Configuration data structures.
//!
//! These structs map directly to the TOML config file at
//! `~/.git-commit-helper/config.toml`. Serde handles the
//! serialization/deserialization automatically.

use serde::{Deserialize, Serialize};

/// Top-level application configuration.
///
/// Each section corresponds to a `[section]` in the TOML file.
/// Optional provider sections are `None` if the user hasn't configured them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    /// General settings (active provider, commit style, etc.)
    pub general: GeneralConfig,

    /// OpenAI provider settings (optional — only if user configures it)
    pub openai: Option<OpenAiConfig>,

    /// Anthropic/Claude provider settings
    pub anthropic: Option<AnthropicConfig>,

    /// Google Gemini provider settings
    pub gemini: Option<GeminiConfig>,

    /// Local Ollama provider settings
    pub ollama: Option<OllamaConfig>,
}

/// General application settings.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeneralConfig {
    /// Which AI provider to use: "openai", "anthropic", "gemini", "ollama"
    pub provider: String,

    /// Commit message style: "conventional" or "repo-aware"
    pub commit_style: String,

    /// If true, skip the editor and commit directly with the generated message
    pub auto_commit: bool,
}

/// OpenAI-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpenAiConfig {
    pub api_key: String,
    pub model: String,
}

/// Anthropic/Claude-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnthropicConfig {
    pub api_key: String,
    pub model: String,
}

/// Google Gemini-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeminiConfig {
    pub api_key: String,
    pub model: String,
}

/// Ollama (local model) configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OllamaConfig {
    /// Ollama server URL (default: http://localhost:11434)
    pub host: String,
    pub model: String,
}

// ---------------------------------------------------------------------------
// Default implementations — these define the "out of the box" experience
// ---------------------------------------------------------------------------

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            openai: None,
            anthropic: None,
            gemini: None,
            ollama: None,
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            commit_style: "conventional".to_string(),
            auto_commit: false,
        }
    }
}
```

- [ ] **Step 5: Create src/config/storage.rs**

```rust
//! Config file I/O — loading and saving the TOML configuration.
//!
//! The config lives at `~/.git-commit-helper/config.toml`.
//! This module handles finding that path, reading, and writing.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

use super::model::AppConfig;
use crate::errors::AppError;

/// Returns the path to the config directory: `~/.git-commit-helper/`
///
/// Creates the directory if it doesn't exist.
pub fn config_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not determine home directory")?;
    let dir = home.join(".git-commit-helper");
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create config directory: {}", dir.display()))?;
    }
    Ok(dir)
}

/// Returns the path to the config file: `~/.git-commit-helper/config.toml`
pub fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

/// Loads the configuration from disk.
///
/// Returns `AppError::ConfigNotFound` if the file doesn't exist.
/// Returns `AppError::ConfigParseError` if the TOML is malformed.
pub fn load_config() -> Result<AppConfig> {
    let path = config_path()?;
    if !path.exists() {
        return Err(AppError::ConfigNotFound.into());
    }
    let contents = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    let config: AppConfig =
        toml::from_str(&contents).map_err(|e| AppError::ConfigParseError(e.to_string()))?;
    Ok(config)
}

/// Saves the configuration to disk.
///
/// Creates the config directory if it doesn't exist.
/// Overwrites the existing config file.
pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path()?;
    let contents = toml::to_string_pretty(config)
        .context("Failed to serialize config to TOML")?;
    fs::write(&path, contents)
        .with_context(|| format!("Failed to write config file: {}", path.display()))?;
    Ok(())
}
```

- [ ] **Step 6: Create src/config/mod.rs**

```rust
//! Configuration management.
//!
//! This module handles loading, saving, and validating the application
//! configuration stored at `~/.git-commit-helper/config.toml`.

pub mod model;
pub mod storage;
```

- [ ] **Step 7: Update src/main.rs to expose modules as a library**

We need a `src/lib.rs` to make modules accessible from tests:

```rust
//! Git Commit Helper library.
//!
//! This module exposes the core functionality so that integration tests
//! (in the `tests/` directory) can import and test it.

pub mod config;
pub mod errors;
```

- [ ] **Step 8: Add `dirs` dependency to Cargo.toml**

Add `dirs = "6"` to `[dependencies]`.

- [ ] **Step 9: Run tests — verify they pass**

```bash
cargo test
cargo clippy -- -D warnings
```

- [ ] **Step 10: Commit**

```bash
git add -A
git commit -m "feat: add error types and configuration module with TOML storage"
```

---

### Task 3: CLI Interface

**Files:**
- Create: `src/cli.rs`
- Modify: `src/main.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Create src/cli.rs with clap derive commands**

```rust
//! CLI command definitions using `clap`.
//!
//! This module defines all the subcommands and flags that
//! `git-commit-helper` accepts. Clap auto-generates help text
//! and shell completions from these definitions.

use clap::{Parser, Subcommand};

/// AI-powered git commit message generator.
///
/// Generates high-quality commit messages from your staged changes
/// using AI providers (OpenAI, Anthropic, Gemini, Ollama).
#[derive(Debug, Parser)]
#[command(name = "git-commit-helper")]
#[command(version, about, long_about = None)]
pub struct Cli {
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

    /// Install the git hook and alias in the current repository.
    ///
    /// Sets up:
    /// - `prepare-commit-msg` hook (auto-generates messages on `git commit`)
    /// - `git ai-commit` alias (explicit command to generate and commit)
    Install,

    /// Remove the git hook and alias from the current repository.
    Uninstall,
}
```

- [ ] **Step 2: Update src/main.rs**

```rust
//! Git Commit Helper — AI-powered git commit message generator.
//!
//! Entry point that parses CLI arguments and dispatches to the
//! appropriate handler.

use clap::Parser;

mod cli;

fn main() {
    let cli = cli::Cli::parse();

    match cli.command {
        cli::Commands::Generate { commit_msg_file } => {
            println!("generate (file: {commit_msg_file:?})");
        }
        cli::Commands::Config => {
            println!("Opening configuration TUI...");
        }
        cli::Commands::Install => {
            println!("Installing git hook and alias...");
        }
        cli::Commands::Uninstall => {
            println!("Removing git hook and alias...");
        }
    }
}
```

- [ ] **Step 3: Verify CLI works**

```bash
cargo run -- --help
cargo run -- generate
cargo run -- config
cargo run -- install
cargo run -- uninstall
```

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: add CLI interface with clap subcommands"
```

---

### Task 4: Git Operations (Diff, Hooks, History)

**Files:**
- Create: `src/git/mod.rs`
- Create: `src/git/diff.rs`
- Create: `src/git/hooks.rs`
- Create: `src/git/history.rs`
- Create: `tests/diff_test.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Write diff preprocessing tests**

```rust
// tests/diff_test.rs
use git_commit_helper::git::diff::{truncate_diff, DiffContext};

#[test]
fn test_small_diff_not_truncated() {
    let diff = "diff --git a/src/main.rs\n+hello world\n";
    let result = truncate_diff(diff, 4000);
    assert_eq!(result, diff);
}

#[test]
fn test_large_diff_truncated_with_notice() {
    let diff = "a".repeat(5000);
    let result = truncate_diff(&diff, 100);
    assert!(result.len() <= 200); // truncated + notice
    assert!(result.contains("[truncated"));
}

#[test]
fn test_diff_context_includes_stats() {
    let ctx = DiffContext {
        diff: "some diff".to_string(),
        stat: "1 file changed, 5 insertions(+)".to_string(),
        recent_commits: vec!["feat: add login".to_string()],
    };
    assert!(!ctx.stat.is_empty());
    assert_eq!(ctx.recent_commits.len(), 1);
}
```

- [ ] **Step 2: Run tests — verify they fail**

- [ ] **Step 3: Implement src/git/diff.rs**

Extracts staged diff, runs smart truncation, gathers file stats.

- [ ] **Step 4: Implement src/git/history.rs**

Reads recent N commit messages for repo-aware style matching.

- [ ] **Step 5: Implement src/git/hooks.rs**

Writes/removes `prepare-commit-msg` hook script, sets/unsets `git alias.ai-commit`.

- [ ] **Step 6: Create src/git/mod.rs**

```rust
pub mod diff;
pub mod history;
pub mod hooks;
```

- [ ] **Step 7: Run tests — verify they pass**

```bash
cargo test
cargo clippy -- -D warnings
```

- [ ] **Step 8: Commit**

```bash
git add -A
git commit -m "feat: add git operations — diff extraction, hooks, and history"
```

---

### Task 5: AI Provider Trait & Prompt Construction

**Files:**
- Create: `src/ai/mod.rs`
- Create: `src/ai/prompt.rs`
- Create: `tests/prompt_test.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Write prompt construction tests**

```rust
// tests/prompt_test.rs
use git_commit_helper::ai::prompt::build_prompt;
use git_commit_helper::git::diff::DiffContext;

#[test]
fn test_conventional_prompt_includes_diff() {
    let ctx = DiffContext {
        diff: "+pub fn hello() {}".to_string(),
        stat: "1 file changed".to_string(),
        recent_commits: vec![],
    };
    let prompt = build_prompt(&ctx, "conventional");
    assert!(prompt.contains("+pub fn hello() {}"));
    assert!(prompt.contains("Conventional Commits"));
}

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
}
```

- [ ] **Step 2: Run tests — verify they fail**

- [ ] **Step 3: Implement src/ai/mod.rs with provider trait**

```rust
//! AI provider abstraction.
//!
//! The `AiProvider` trait defines a common interface for all AI backends.
//! Each provider (OpenAI, Anthropic, etc.) implements this trait.

pub mod prompt;

use anyhow::Result;
use async_trait::async_trait;

/// Common interface for AI providers.
///
/// Implementing a new provider requires just two methods:
/// - `name()` — human-readable label for error messages
/// - `generate()` — send a prompt, get a commit message back
///
/// # Example
/// ```rust,ignore
/// struct MyProvider;
///
/// #[async_trait]
/// impl AiProvider for MyProvider {
///     fn name(&self) -> &str { "MyProvider" }
///     async fn generate(&self, prompt: &str) -> Result<String> {
///         Ok("feat: my commit".to_string())
///     }
/// }
/// ```
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Human-readable name for this provider (e.g., "OpenAI").
    fn name(&self) -> &str;

    /// Generate a commit message from the given prompt text.
    async fn generate(&self, prompt: &str) -> Result<String>;
}
```

- [ ] **Step 4: Implement src/ai/prompt.rs**

Build the system + user prompt from diff context and commit style.

- [ ] **Step 5: Run tests — verify they pass**

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "feat: add AI provider trait and prompt construction"
```

---

### Task 6: AI Provider Implementations

**Files:**
- Create: `src/ai/openai.rs`
- Create: `src/ai/anthropic.rs`
- Create: `src/ai/gemini.rs`
- Create: `src/ai/ollama.rs`
- Modify: `src/ai/mod.rs`

- [ ] **Step 1: Implement OpenAI provider**

POST to `https://api.openai.com/v1/chat/completions` with the prompt as a user message. Parse response JSON for `choices[0].message.content`.

- [ ] **Step 2: Implement Anthropic provider**

POST to `https://api.anthropic.com/v1/messages` with `x-api-key` header and Messages API format. Parse response for `content[0].text`.

- [ ] **Step 3: Implement Gemini provider**

POST to `https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={api_key}`. Parse response for `candidates[0].content.parts[0].text`.

- [ ] **Step 4: Implement Ollama provider**

POST to `{host}/api/generate` with model and prompt. Parse response for `response` field.

- [ ] **Step 5: Add provider factory function**

In `src/ai/mod.rs`, add a function that takes config and returns the right `Box<dyn AiProvider>`.

- [ ] **Step 6: Verify compilation**

```bash
cargo build
cargo clippy -- -D warnings
```

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat: add OpenAI, Anthropic, Gemini, and Ollama provider implementations"
```

---

### Task 7: Generate Command (End-to-End)

**Files:**
- Modify: `src/main.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Wire up the generate command**

In `main.rs`, the `Generate` handler should:
1. Load config
2. Get staged diff + context
3. Build prompt
4. Call AI provider
5. Output to stdout or write to commit message file

- [ ] **Step 2: Add tokio async runtime to main**

Change `fn main()` to `#[tokio::main] async fn main()`.

- [ ] **Step 3: Test manually**

```bash
# In a git repo with staged changes:
cargo run -- generate
```

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: wire up generate command end-to-end"
```

---

### Task 8: Install/Uninstall Commands

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Wire up install command**

Call `hooks::install_hook()` and `hooks::install_alias()`.

- [ ] **Step 2: Wire up uninstall command**

Call `hooks::uninstall_hook()` and `hooks::uninstall_alias()`.

- [ ] **Step 3: Test manually**

```bash
cargo run -- install
cat .git/hooks/prepare-commit-msg
git config alias.ai-commit
cargo run -- uninstall
```

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: add install/uninstall commands for git hooks and aliases"
```

---

### Task 9: TUI Configuration

**Files:**
- Create: `src/tui/mod.rs`
- Create: `src/tui/app.rs`
- Create: `src/tui/ui.rs`
- Create: `src/tui/input.rs`
- Modify: `src/main.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Create TUI app state (src/tui/app.rs)**

Define `TuiApp` struct with: current screen, selected provider, input fields, cursor position.

- [ ] **Step 2: Create UI rendering (src/tui/ui.rs)**

Use ratatui widgets:
- Tab bar for sections (Provider, API Key, Model, Preferences)
- Input fields for API keys
- List selection for providers and models
- Status bar showing current config

- [ ] **Step 3: Create input handling (src/tui/input.rs)**

Handle keyboard events: Tab/Shift-Tab for navigation, Enter for selection, Esc to quit, typing for input fields.

- [ ] **Step 4: Create TUI module (src/tui/mod.rs)**

Wire together app state, rendering, and input into a main `run_tui()` function.

- [ ] **Step 5: Wire up config command in main.rs**

Call `tui::run_tui()` from the `Config` command handler.

- [ ] **Step 6: Test manually**

```bash
cargo run -- config
```

Verify: TUI opens, can navigate tabs, enter API key, select provider, save and exit.

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat: add TUI configuration interface"
```

---

### Task 10: README & Documentation

**Files:**
- Create/update: `README.md`

- [ ] **Step 1: Write comprehensive README**

Sections:
- Hero description + badges
- Market Gaps (why this tool exists)
- Features list
- Quick Start (install, configure, use)
- Configuration reference
- Supported AI providers table
- How It Works (architecture diagram as text)
- Rust Quick Reference for Contributors
- Error Handling Guide for Contributors
- Contributing guidelines
- License

- [ ] **Step 2: Verify all doc comments render**

```bash
cargo doc --open
```

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "docs: add comprehensive README and documentation"
```

---

### Task 11: Final Polish & Release Prep

**Files:**
- Various

- [ ] **Step 1: Run full test suite**

```bash
cargo test
cargo clippy -- -D warnings
cargo fmt -- --check
```

- [ ] **Step 2: Test end-to-end flow**

```bash
cargo run -- install
echo "test" > testfile.txt
git add testfile.txt
git commit  # Should trigger hook and generate message
git reset --soft HEAD~1
rm testfile.txt
cargo run -- uninstall
```

- [ ] **Step 3: Verify binary size**

```bash
cargo build --release
ls -lh target/release/git-commit-helper
```

- [ ] **Step 4: Final commit**

```bash
git add -A
git commit -m "chore: final polish and release preparation"
```
