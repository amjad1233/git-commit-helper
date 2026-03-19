//! Git Commit Helper — AI-powered git commit message generator.
//!
//! This is the entry point for the CLI application.
//! Run `git-commit-helper --help` for usage information.

use std::fs;
use std::process;

use anyhow::{Context, Result};
use clap::Parser;

mod cli;

/// Default maximum diff size in characters.
/// Roughly maps to ~3000 tokens for most models.
const MAX_DIFF_CHARS: usize = 12_000;

#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();

    // Run the command and print any errors in a user-friendly way
    if let Err(err) = run(cli.command).await {
        eprintln!("Error: {err:#}");
        process::exit(1);
    }
}

/// Dispatches the CLI command to the appropriate handler.
///
/// Separated from `main()` so errors can be handled cleanly.
async fn run(command: cli::Commands) -> Result<()> {
    match command {
        cli::Commands::Generate { commit_msg_file } => generate(commit_msg_file).await,
        cli::Commands::Config => {
            git_commit_helper::tui::run_tui()?;
            Ok(())
        }
        cli::Commands::Install => install(),
        cli::Commands::Uninstall => uninstall(),
        cli::Commands::Nuke => nuke(),
    }
}

/// Generates a commit message from staged changes using AI.
///
/// This is the core workflow:
/// 1. Load config (which provider, which model, which style)
/// 2. Gather the staged diff + context
/// 3. Build the prompt
/// 4. Send to AI provider
/// 5. Output the result (to stdout or to a file for git hooks)
async fn generate(commit_msg_file: Option<String>) -> Result<()> {
    // Step 0: Check if this project is excluded
    if should_skip_project()? {
        return Ok(());
    }

    // Step 1: Load config
    let config = git_commit_helper::config::storage::load_config()?;

    // Step 1.5: Check config-based exclusions
    if is_path_excluded(&config) {
        return Ok(());
    }

    // Step 2: Gather diff context
    let context = git_commit_helper::git::diff::gather_diff_context(MAX_DIFF_CHARS)?;

    // Step 3: Build prompt
    let prompt =
        git_commit_helper::ai::prompt::build_prompt(&context, &config.general.commit_style);

    // Step 4: Call AI provider
    let provider = git_commit_helper::ai::create_provider(&config)?;
    eprintln!(
        "  Asking {} to write your commit message...",
        provider.name()
    );
    let message = provider.generate(&prompt).await?;

    // Step 5: Output
    match commit_msg_file {
        Some(path) => {
            // Hook mode: write to the commit message file
            // Prepend AI message, keep any existing content (like comments) after
            let existing = fs::read_to_string(&path).unwrap_or_default();
            let combined = format!("{message}\n{existing}");
            fs::write(&path, combined)
                .with_context(|| format!("Failed to write commit message to {path}"))?;
        }
        None => {
            // Standalone mode: print to stdout
            println!("{message}");
        }
    }

    Ok(())
}

/// Installs the git hook and alias globally (all repos on this machine).
fn install() -> Result<()> {
    git_commit_helper::git::hooks::install_hook()?;
    git_commit_helper::git::hooks::install_alias()?;
    println!();
    println!("  All set! AI commit messages are now active for ALL your repos.");
    println!();
    println!("  Try it in any repo:");
    println!("    git add .");
    println!("    git commit          # AI writes the message, you review it");
    println!("    git ai-commit       # same thing, explicit command");
    println!();
    println!("  To configure: git-commit-helper config");
    println!("  To remove:    git-commit-helper uninstall");
    Ok(())
}

/// Checks if this repo has a `.no-ai-commit` marker file.
///
/// Drop a `.no-ai-commit` file in any repo root to skip AI generation.
/// The file can be empty — its existence is all that matters.
fn should_skip_project() -> Result<bool> {
    let cwd = std::env::current_dir().context("Could not determine current directory")?;

    // Walk up from cwd to find the repo root (where .git is)
    let mut dir = cwd.as_path();
    loop {
        if dir.join(".no-ai-commit").exists() {
            eprintln!("  Skipping AI — .no-ai-commit found in {}", dir.display());
            return Ok(true);
        }
        // Stop at .git (repo root)
        if dir.join(".git").exists() {
            break;
        }
        match dir.parent() {
            Some(parent) => dir = parent,
            None => break,
        }
    }

    Ok(false)
}

/// Checks if the current directory matches any `exclude_paths` in config.
///
/// Supports `~/` shorthand for the home directory.
fn is_path_excluded(config: &git_commit_helper::config::model::AppConfig) -> bool {
    let Ok(cwd) = std::env::current_dir() else {
        return false;
    };
    let cwd_str = cwd.to_string_lossy();

    let home = dirs::home_dir().unwrap_or_default();

    for exclude in &config.general.exclude_paths {
        // Expand ~/
        let expanded = if let Some(rest) = exclude.strip_prefix("~/") {
            home.join(rest).to_string_lossy().to_string()
        } else {
            exclude.clone()
        };

        if cwd_str.starts_with(&expanded) {
            eprintln!("  Skipping AI — project excluded in config: {exclude}");
            return true;
        }
    }

    false
}

/// Removes the global git hook and alias.
fn uninstall() -> Result<()> {
    git_commit_helper::git::hooks::uninstall_hook()?;
    git_commit_helper::git::hooks::uninstall_alias()?;
    println!("\n  Removed. Back to writing commit messages by hand. Good luck out there.");
    Ok(())
}

/// The nuclear option: remove everything git-commit-helper ever touched.
///
/// Safety measures:
/// - Only removes hooks/aliases that contain our "git-commit-helper" marker
/// - Warns about unexpected files before deleting the config directory
/// - Only deletes the binary from `~/.cargo/bin/` (where `cargo install` puts it)
/// - Never touches system directories (`/usr/`, `/opt/`, etc.)
/// - Reports errors instead of silently ignoring them
fn nuke() -> Result<()> {
    println!();
    println!("  Nuking git-commit-helper from orbit. It's the only way to be sure.");
    println!();

    // 1. Remove global hook and alias — report errors, don't swallow them
    match git_commit_helper::git::hooks::uninstall_hook() {
        Ok(()) => {}
        Err(e) => eprintln!("  WARNING: Could not remove hook: {e}. Clean up manually."),
    }
    match git_commit_helper::git::hooks::uninstall_alias() {
        Ok(()) => {}
        Err(e) => eprintln!("  WARNING: Could not remove alias: {e}. Clean up manually."),
    }

    // 2. Remove config directory (~/.git-commit-helper/)
    let home = dirs::home_dir().context("Could not determine home directory")?;
    let config_dir = home.join(".git-commit-helper");
    if config_dir.exists() {
        // Warn about any unexpected files (things we didn't create)
        warn_about_unexpected_files(&config_dir);

        fs::remove_dir_all(&config_dir)
            .with_context(|| format!("Failed to remove {}", config_dir.display()))?;
        println!("  Removed config directory: {}", config_dir.display());
    } else {
        println!("  No config directory found. Already clean.");
    }

    // 3. Remove the binary — ONLY from the cargo install location
    //    We never delete from system paths (/usr/, /opt/, etc.) because
    //    that could break package manager state (Homebrew, apt, etc.).
    let cargo_bin = home.join(".cargo").join("bin").join("git-commit-helper");
    if cargo_bin.exists() {
        // On Unix, a running binary can delete itself safely
        fs::remove_file(&cargo_bin)
            .with_context(|| format!("Failed to remove {}", cargo_bin.display()))?;
        println!("  Removed binary: {}", cargo_bin.display());
    } else if let Ok(exe) = std::env::current_exe() {
        // Binary isn't at the cargo location — it was installed differently
        println!(
            "  Binary is at {} (not installed via cargo).",
            exe.display()
        );
        println!("  Please remove it using your package manager or manually.");
    } else {
        println!("  No binary found at ~/.cargo/bin/. Already clean.");
    }

    println!();
    println!("  Everything's gone. Like it was never here.");
    println!("  To reinstall: cargo install --path <git-commit-helper-source-dir>");
    println!();

    Ok(())
}

/// Lists any files in the config directory that we didn't create.
///
/// Our expected files: `config.toml`, `hooks/`, `hooks/prepare-commit-msg`.
/// Anything else gets a warning so the user knows it's about to be deleted.
fn warn_about_unexpected_files(config_dir: &std::path::Path) {
    let expected = ["config.toml", "hooks", "hooks/prepare-commit-msg"];

    let Ok(entries) = walkdir_simple(config_dir) else {
        return;
    };

    for path in entries {
        let relative = path
            .strip_prefix(config_dir)
            .unwrap_or(&path)
            .to_string_lossy();

        if !expected.iter().any(|e| *e == relative.as_ref()) {
            eprintln!(
                "  WARNING: Unexpected file will be deleted: {}/{}",
                config_dir.display(),
                relative
            );
        }
    }
}

/// Simple recursive directory listing (no external dependency).
fn walkdir_simple(dir: &std::path::Path) -> Result<Vec<std::path::PathBuf>> {
    let mut results = Vec::new();
    if !dir.is_dir() {
        return Ok(results);
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            results.push(path.clone());
            results.extend(walkdir_simple(&path)?);
        } else {
            results.push(path);
        }
    }
    Ok(results)
}
