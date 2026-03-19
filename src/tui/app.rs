//! TUI application state and main loop.
//!
//! Manages the application lifecycle: initialize terminal → render loop
//! → restore terminal on exit.

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::DefaultTerminal;

use crate::config::model::{AnthropicConfig, AppConfig, GeminiConfig, OllamaConfig, OpenAiConfig};
use crate::config::storage::{load_config, save_config};

use super::input::handle_input;
use super::ui::draw;

/// Which screen/tab the user is viewing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// Select the AI provider
    Provider,
    /// Enter the API key
    ApiKey,
    /// Choose the model
    Model,
    /// Set preferences (commit style, auto-commit)
    Preferences,
}

/// All TUI state in one struct.
///
/// This is passed to both the rendering and input handling functions.
#[derive(Debug)]
pub struct TuiState {
    /// The configuration being edited
    pub config: AppConfig,
    /// Which screen is currently active
    pub screen: Screen,
    /// The text currently being typed in an input field
    pub input_buffer: String,
    /// Whether the user wants to quit
    pub should_quit: bool,
    /// Status message shown at the bottom (e.g., "Saved!", "Error: ...")
    pub status_message: String,
    /// Available providers for selection
    pub providers: Vec<&'static str>,
    /// Currently selected provider index
    pub selected_provider_idx: usize,
    /// Available models for the current provider
    pub models: Vec<&'static str>,
    /// Currently selected model index
    pub selected_model_idx: usize,
}

impl TuiState {
    /// Creates a new TUI state, loading existing config or using defaults.
    fn new() -> Self {
        let config = load_config().unwrap_or_default();

        let providers = vec!["openai", "anthropic", "gemini", "ollama"];
        let selected_provider_idx = providers
            .iter()
            .position(|&p| p == config.general.provider)
            .unwrap_or(0);

        let models = models_for_provider(providers[selected_provider_idx]);
        let selected_model_idx = 0;

        // Pre-fill the API key input if one exists
        let input_buffer = get_api_key(&config, providers[selected_provider_idx]);

        Self {
            config,
            screen: Screen::Provider,
            input_buffer,
            should_quit: false,
            status_message: "Welcome! Pick a provider to get started. Press q or Esc when done."
                .to_string(),
            providers,
            selected_provider_idx,
            models,
            selected_model_idx,
        }
    }

    /// Saves the current configuration to disk.
    pub fn save(&mut self) {
        // Update config from current selections
        self.config.general.provider = self.providers[self.selected_provider_idx].to_string();

        // Save the API key for the current provider
        let provider = self.providers[self.selected_provider_idx];
        let model = self
            .models
            .get(self.selected_model_idx)
            .copied()
            .unwrap_or("gpt-4o")
            .to_string();

        match provider {
            "openai" => {
                self.config.openai = Some(OpenAiConfig {
                    api_key: self.input_buffer.clone(),
                    model,
                });
            }
            "anthropic" => {
                self.config.anthropic = Some(AnthropicConfig {
                    api_key: self.input_buffer.clone(),
                    model,
                });
            }
            "gemini" => {
                self.config.gemini = Some(GeminiConfig {
                    api_key: self.input_buffer.clone(),
                    model,
                });
            }
            "ollama" => {
                let host = if self.input_buffer.is_empty() {
                    "http://localhost:11434".to_string()
                } else {
                    self.input_buffer.clone()
                };
                self.config.ollama = Some(OllamaConfig { host, model });
            }
            _ => {}
        }

        match save_config(&self.config) {
            Ok(()) => {
                self.status_message =
                    "Config saved! You're all set. Now go commit some code.".to_string();
            }
            Err(e) => self.status_message = format!("Uh oh, save failed: {e}"),
        }
    }

    /// Updates models list when provider changes.
    pub fn update_models(&mut self) {
        let provider = self.providers[self.selected_provider_idx];
        self.models = models_for_provider(provider);
        self.selected_model_idx = 0;
        self.input_buffer = get_api_key(&self.config, provider);
    }
}

/// Returns the list of available models for a given provider.
fn models_for_provider(provider: &str) -> Vec<&'static str> {
    match provider {
        "openai" => vec!["gpt-4o", "gpt-4o-mini", "gpt-4-turbo", "gpt-3.5-turbo"],
        "anthropic" => vec![
            "claude-sonnet-4-20250514",
            "claude-haiku-4-5-20251001",
            "claude-opus-4-20250514",
        ],
        "gemini" => vec!["gemini-2.0-flash", "gemini-2.0-pro", "gemini-1.5-flash"],
        "ollama" => vec!["llama3", "codellama", "mistral", "phi3"],
        _ => vec![],
    }
}

/// Gets the existing API key (or host for Ollama) from config.
fn get_api_key(config: &AppConfig, provider: &str) -> String {
    match provider {
        "openai" => config
            .openai
            .as_ref()
            .map_or(String::new(), |c| c.api_key.clone()),
        "anthropic" => config
            .anthropic
            .as_ref()
            .map_or(String::new(), |c| c.api_key.clone()),
        "gemini" => config
            .gemini
            .as_ref()
            .map_or(String::new(), |c| c.api_key.clone()),
        "ollama" => config
            .ollama
            .as_ref()
            .map_or(String::new(), |c| c.host.clone()),
        _ => String::new(),
    }
}

/// Runs the TUI application.
///
/// Initializes the terminal, enters the render loop, and restores
/// the terminal on exit (even on error, via the Drop guard).
///
/// # Errors
///
/// Returns an error if terminal initialization fails.
pub fn run() -> Result<()> {
    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = std::io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let mut terminal = ratatui::init();

    let mut state = TuiState::new();

    // Main loop
    let result = run_loop(&mut terminal, &mut state);

    // Always restore terminal, even on error
    disable_raw_mode()?;
    execute!(std::io::stdout(), LeaveAlternateScreen)?;
    ratatui::restore();

    result
}

/// The main render + input loop.
fn run_loop(terminal: &mut DefaultTerminal, state: &mut TuiState) -> Result<()> {
    loop {
        terminal.draw(|frame| draw(frame, state))?;

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            if key.code == KeyCode::Esc {
                state.save();
                state.should_quit = true;
            } else {
                handle_input(state, key);
            }
        }

        if state.should_quit {
            return Ok(());
        }
    }
}
