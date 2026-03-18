//! Terminal UI for interactive configuration.
//!
//! Built with `ratatui` and `crossterm`. Provides a keyboard-driven
//! interface for setting up AI providers, API keys, and preferences.
//!
//! # Screens
//!
//! 1. **Provider** — Select which AI provider to use
//! 2. **API Key** — Enter the API key for the selected provider
//! 3. **Model** — Choose which model to use
//! 4. **Preferences** — Set commit style, auto-commit, etc.

mod app;
mod input;
mod ui;

use anyhow::Result;

/// Launches the TUI configuration interface.
///
/// This takes over the terminal, renders the TUI, and returns
/// when the user saves or exits.
///
/// # Errors
///
/// Returns an error if the terminal cannot be initialized or
/// if the config cannot be saved.
pub fn run_tui() -> Result<()> {
    app::run()
}
