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
    // Step 1: Load config
    let config = git_commit_helper::config::storage::load_config()?;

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

/// Removes the git hook and alias from the current repository.
fn uninstall() -> Result<()> {
    git_commit_helper::git::hooks::uninstall_hook()?;
    git_commit_helper::git::hooks::uninstall_alias()?;
    println!("\n  Removed. Back to writing commit messages by hand. Good luck out there.");
    Ok(())
}
