//! Input handling for the TUI.
//!
//! Maps keyboard events to state changes. Each screen has its own
//! input behavior (e.g., typing on the API Key screen, selecting
//! on the Provider screen).

use crossterm::event::{KeyCode, KeyEvent};

use super::app::{Screen, TuiState};

/// Handles a key press event by updating the TUI state.
///
/// The behavior depends on which screen is active:
/// - **Provider/Model screens:** arrow keys navigate the list
/// - **API Key screen:** typing inserts characters, Backspace deletes
/// - **Preferences screen:** arrow keys toggle style, Enter toggles auto-commit
/// - **All screens:** Tab = next screen, q/Esc = save & quit
pub fn handle_input(state: &mut TuiState, key: KeyEvent) {
    // Global keys (work on every screen)
    match key.code {
        KeyCode::Tab => {
            state.screen = next_screen(state.screen);
            return;
        }
        KeyCode::BackTab => {
            state.screen = prev_screen(state.screen);
            return;
        }
        // 'q' quits on every screen EXCEPT the API key screen
        // (where the user might literally be typing the letter q)
        KeyCode::Char('q') if state.screen != Screen::ApiKey => {
            state.save();
            state.should_quit = true;
            return;
        }
        _ => {}
    }

    // Screen-specific keys
    match state.screen {
        Screen::Provider => handle_provider_input(state, key),
        Screen::ApiKey => handle_api_key_input(state, key),
        Screen::Model => handle_model_input(state, key),
        Screen::Preferences => handle_preferences_input(state, key),
    }
}

/// Cycles to the next screen.
fn next_screen(current: Screen) -> Screen {
    match current {
        Screen::Provider => Screen::ApiKey,
        Screen::ApiKey => Screen::Model,
        Screen::Model => Screen::Preferences,
        Screen::Preferences => Screen::Provider,
    }
}

/// Cycles to the previous screen.
fn prev_screen(current: Screen) -> Screen {
    match current {
        Screen::Provider => Screen::Preferences,
        Screen::ApiKey => Screen::Provider,
        Screen::Model => Screen::ApiKey,
        Screen::Preferences => Screen::Model,
    }
}

/// Provider selection: arrow keys to navigate, Enter to confirm.
fn handle_provider_input(state: &mut TuiState, key: KeyEvent) {
    match key.code {
        KeyCode::Up => {
            if state.selected_provider_idx > 0 {
                state.selected_provider_idx -= 1;
                state.update_models();
            }
        }
        KeyCode::Down => {
            if state.selected_provider_idx < state.providers.len() - 1 {
                state.selected_provider_idx += 1;
                state.update_models();
            }
        }
        KeyCode::Enter => {
            state.config.general.provider =
                state.providers[state.selected_provider_idx].to_string();
            state.status_message = format!(
                "Nice pick! {} it is. Now let's get your API key...",
                state.providers[state.selected_provider_idx]
            );
            state.screen = Screen::ApiKey;
        }
        _ => {}
    }
}

/// Maximum length for API key / host input (1KB should be plenty).
const MAX_INPUT_LENGTH: usize = 1024;

/// API key input: typing adds characters, Backspace removes.
fn handle_api_key_input(state: &mut TuiState, key: KeyEvent) {
    match key.code {
        KeyCode::Char(c) => {
            if state.input_buffer.len() >= MAX_INPUT_LENGTH {
                state.status_message =
                    "Input too long. That's not an API key, that's a novel.".to_string();
                return;
            }
            // Allow printable ASCII only — API keys and URLs don't need anything else
            if !c.is_ascii_graphic() && c != ' ' {
                return;
            }
            state.input_buffer.push(c);
        }
        KeyCode::Backspace => {
            state.input_buffer.pop();
        }
        KeyCode::Enter => {
            if state.input_buffer.is_empty() {
                state.status_message =
                    "Psst... you need to actually paste a key first.".to_string();
            } else {
                state.status_message = "Key saved! Let's pick a model...".to_string();
                state.screen = Screen::Model;
            }
        }
        _ => {}
    }
}

/// Model selection: arrow keys to navigate.
fn handle_model_input(state: &mut TuiState, key: KeyEvent) {
    match key.code {
        KeyCode::Up => {
            if state.selected_model_idx > 0 {
                state.selected_model_idx -= 1;
            }
        }
        KeyCode::Down => {
            if state.selected_model_idx < state.models.len() - 1 {
                state.selected_model_idx += 1;
            }
        }
        KeyCode::Enter => {
            state.status_message = format!(
                "{} selected. Last step -- preferences!",
                state.models[state.selected_model_idx]
            );
            state.screen = Screen::Preferences;
        }
        _ => {}
    }
}

/// Preferences: arrow keys for commit style, Enter for auto-commit toggle.
fn handle_preferences_input(state: &mut TuiState, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Down => {
            // Toggle between conventional and repo-aware
            state.config.general.commit_style =
                if state.config.general.commit_style == "conventional" {
                    "repo-aware".to_string()
                } else {
                    "conventional".to_string()
                };
        }
        KeyCode::Enter => {
            state.config.general.auto_commit = !state.config.general.auto_commit;
            state.status_message = if state.config.general.auto_commit {
                "Auto-commit ON. You trust AI more than I would.".to_string()
            } else {
                "Auto-commit OFF. Trust but verify. Wise.".to_string()
            };
        }
        _ => {}
    }
}
