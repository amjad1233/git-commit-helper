//! Git Commit Helper — AI-powered git commit message generator.
//!
//! This is the entry point for the CLI application.
//! Run `git-commit-helper --help` for usage information.

use std::fs;
use std::path::Path;
use std::process;
use std::time::SystemTime;

use anyhow::{Context, Result};
use clap::Parser;

mod cli;

/// Default maximum diff size in characters.
/// Roughly maps to ~3000 tokens for most models.
const MAX_DIFF_CHARS: usize = 12_000;

/// Minimum seconds between API calls to prevent accidental cost spikes.
const MIN_REQUEST_INTERVAL_SECS: u64 = 2;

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
async fn run(command: cli::Commands) -> Result<()> {
    match command {
        cli::Commands::Generate { commit_msg_file } => generate(commit_msg_file).await,
        cli::Commands::Config => {
            git_commit_helper::tui::run_tui()?;
            Ok(())
        }
        cli::Commands::Init => init_project(),
        cli::Commands::Exclude => exclude_project(),
        cli::Commands::Status => {
            status();
            Ok(())
        }
        cli::Commands::Install => install(),
        cli::Commands::Uninstall => uninstall(),
        cli::Commands::Nuke => nuke(),
    }
}

// ---------------------------------------------------------------------------
// Generate
// ---------------------------------------------------------------------------

/// Generates a commit message from staged changes using AI.
///
/// Only works in projects that have been enabled with `git-commit-helper init`.
/// Silently exits in non-initialized projects (so the hook doesn't interfere).
async fn generate(commit_msg_file: Option<String>) -> Result<()> {
    // Step 1: Load config
    let config = git_commit_helper::config::storage::load_config()?;

    // Step 2: Check if this project is enabled
    if !is_project_enabled(&config) {
        // In hook mode, silently exit so git commit works normally
        // In standalone mode, tell the user how to enable
        if commit_msg_file.is_none() {
            eprintln!("  This project isn't set up for AI commits.");
            eprintln!("  Run `git-commit-helper init` to enable it.");
        }
        return Ok(());
    }

    // Step 3: Gather diff context
    let context = git_commit_helper::git::diff::gather_diff_context(MAX_DIFF_CHARS)?;

    // Step 4: Build prompt
    let prompt =
        git_commit_helper::ai::prompt::build_prompt(&context, &config.general.commit_style);

    // Step 5: Rate limit check — prevents accidental cost spikes from rapid commits
    check_rate_limit()?;

    // Step 6: Call AI provider
    let provider = git_commit_helper::ai::create_provider(&config)?;

    // Warn if sending code to cloud (skip for Ollama which is local)
    if config.general.provider != "ollama" && commit_msg_file.is_none() {
        eprintln!(
            "  Note: Your diff will be sent to {} (cloud). Use Ollama for local-only.",
            provider.name()
        );
    }

    eprintln!(
        "  Asking {} to write your commit message...",
        provider.name()
    );
    let message = provider.generate(&prompt).await?;

    // Step 6: Output
    match commit_msg_file {
        Some(path) => {
            // Hook mode: write to the commit message file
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

/// Checks if the current directory is inside an enabled project.
///
/// Expands `~/` in project paths to the home directory.
fn is_project_enabled(config: &git_commit_helper::config::model::AppConfig) -> bool {
    let Ok(cwd) = std::env::current_dir() else {
        return false;
    };
    let home = dirs::home_dir().unwrap_or_default();

    for project in &config.general.projects {
        let expanded = expand_home(project, &home);
        let project_path = Path::new(&expanded);
        // Path::starts_with checks path *components*, so ~/my-app
        // won't accidentally match ~/my-application
        if cwd.starts_with(project_path) {
            return true;
        }
    }

    false
}

// ---------------------------------------------------------------------------
// Init / Exclude / Status
// ---------------------------------------------------------------------------

/// Enables AI commits for the current project.
///
/// Adds the current directory (canonicalized) to the projects list.
fn init_project() -> Result<()> {
    let cwd = std::env::current_dir().context("Could not determine current directory")?;
    let cwd_str = shorten_home(&cwd);

    let mut config = git_commit_helper::config::storage::load_config().unwrap_or_default();

    // Check if already enabled
    let home = dirs::home_dir().unwrap_or_default();
    let already = config
        .general
        .projects
        .iter()
        .any(|p| expand_home(p, &home) == expand_home(&cwd_str, &home));

    if already {
        println!("  Already enabled for: {cwd_str}");
        return Ok(());
    }

    config.general.projects.push(cwd_str.clone());
    git_commit_helper::config::storage::save_config(&config)?;

    println!();
    println!("  AI commits enabled for: {cwd_str}");
    println!();
    println!("  Now just commit normally:");
    println!("    git add .");
    println!("    git commit");
    println!();
    println!("  To disable: git-commit-helper exclude");
    Ok(())
}

/// Disables AI commits for the current project.
///
/// Removes the current directory from the projects list.
fn exclude_project() -> Result<()> {
    let cwd = std::env::current_dir().context("Could not determine current directory")?;
    let cwd_str = shorten_home(&cwd);

    let mut config = git_commit_helper::config::storage::load_config()?;

    let home = dirs::home_dir().unwrap_or_default();
    let expanded_cwd = expand_home(&cwd_str, &home);
    let before = config.general.projects.len();

    config
        .general
        .projects
        .retain(|p| expand_home(p, &home) != expanded_cwd);

    if config.general.projects.len() == before {
        println!("  This project wasn't enabled. Nothing to remove.");
        return Ok(());
    }

    git_commit_helper::config::storage::save_config(&config)?;

    println!();
    println!("  AI commits disabled for: {cwd_str}");
    println!("  Normal git commit behavior restored.");
    Ok(())
}

/// Shows which projects have AI commits enabled.
fn status() {
    let config = git_commit_helper::config::storage::load_config().unwrap_or_default();

    println!();
    if config.general.projects.is_empty() {
        println!("  No projects enabled yet.");
        println!();
        println!("  To enable a project, cd into it and run:");
        println!("    git-commit-helper init");
    } else {
        println!("  AI commits enabled for:");
        println!();
        for project in &config.general.projects {
            println!("    {project}");
        }
        println!();
        println!(
            "  Provider: {}  |  Style: {}",
            config.general.provider, config.general.commit_style
        );
    }
    println!();
}

// ---------------------------------------------------------------------------
// Install / Uninstall / Nuke
// ---------------------------------------------------------------------------

/// Installs the git hook and alias globally.
///
/// The hook fires on every `git commit`, but only generates AI messages
/// in projects that have been enabled with `git-commit-helper init`.
fn install() -> Result<()> {
    git_commit_helper::git::hooks::install_hook()?;
    git_commit_helper::git::hooks::install_alias()?;
    println!();
    println!("  Global hook installed. It only activates in projects you've enabled.");
    println!();
    println!("  Next steps:");
    println!("    cd your-project");
    println!("    git-commit-helper init   # enable AI commits for that project");
    println!("    git add . && git commit  # AI writes the message");
    println!();
    println!("  To see enabled projects: git-commit-helper status");
    println!("  To remove:               git-commit-helper uninstall");
    Ok(())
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
        warn_about_unexpected_files(&config_dir);
        fs::remove_dir_all(&config_dir)
            .with_context(|| format!("Failed to remove {}", config_dir.display()))?;
        println!("  Removed config directory: {}", config_dir.display());
    } else {
        println!("  No config directory found. Already clean.");
    }

    // 3. Remove the binary — ONLY from the cargo install location
    let cargo_bin = home.join(".cargo").join("bin").join("git-commit-helper");
    if cargo_bin.exists() {
        fs::remove_file(&cargo_bin)
            .with_context(|| format!("Failed to remove {}", cargo_bin.display()))?;
        println!("  Removed binary: {}", cargo_bin.display());
    } else if let Ok(exe) = std::env::current_exe() {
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

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Simple file-based rate limiter.
///
/// Writes a timestamp to `~/.git-commit-helper/.last_request`.
/// If the last request was less than `MIN_REQUEST_INTERVAL_SECS` ago,
/// waits for the remaining time. Prevents accidental cost spikes
/// from rapid-fire commits (e.g., `git commit --amend` loops).
fn check_rate_limit() -> Result<()> {
    let config_dir = git_commit_helper::config::storage::config_dir()?;
    let stamp_file = config_dir.join(".last_request");

    if let Ok(metadata) = fs::metadata(&stamp_file)
        && let Ok(modified) = metadata.modified()
        && let Ok(elapsed) = SystemTime::now().duration_since(modified)
        && elapsed.as_secs() < MIN_REQUEST_INTERVAL_SECS
    {
        let wait = MIN_REQUEST_INTERVAL_SECS - elapsed.as_secs();
        std::thread::sleep(std::time::Duration::from_secs(wait));
    }

    // Touch the file to record this request
    fs::write(&stamp_file, "").ok();
    Ok(())
}

/// Expands `~/` to the home directory in a path string.
fn expand_home(path: &str, home: &Path) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        home.join(rest).to_string_lossy().to_string()
    } else {
        path.to_string()
    }
}

/// Replaces the home directory prefix with `~/` for display.
fn shorten_home(path: &Path) -> String {
    let home = dirs::home_dir().unwrap_or_default();
    let path_str = path.to_string_lossy();
    let home_str = home.to_string_lossy();

    if path_str.starts_with(home_str.as_ref()) {
        format!("~{}", &path_str[home_str.len()..])
    } else {
        path_str.to_string()
    }
}

/// Lists any files in the config directory that we didn't create.
fn warn_about_unexpected_files(config_dir: &Path) {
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
fn walkdir_simple(dir: &Path) -> Result<Vec<std::path::PathBuf>> {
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
