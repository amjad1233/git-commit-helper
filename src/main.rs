//! Git Commit Helper — AI-powered git commit message generator.
//!
//! This is the entry point for the CLI application.
//! Run `git-commit-helper --help` for usage information.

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
