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
/// - **Provider/Model screens:** ↑/↓ navigate the list
/// - **API Key screen:** typing inserts characters, Backspace deletes
/// - **Preferences screen:** ↑/↓ toggle commit style, Enter toggles auto-commit
/// - **All screens:** Tab moves to the next screen, Esc saves and quits
pub fn handle_input(state: &mut TuiState, key: KeyEvent) {
    // Global keys
    match key.code {
        KeyCode::Tab => {
            state.screen = next_screen(state.screen);
            state.status_message =
                "Tab: next screen | Enter: select | Esc: save & quit".to_string();
            return;
        }
        KeyCode::BackTab => {
            state.screen = prev_screen(state.screen);
            state.status_message =
                "Tab: next screen | Enter: select | Esc: save & quit".to_string();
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

/// Provider selection: ↑/↓ to navigate, Enter to confirm.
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
                "Selected provider: {}",
                state.providers[state.selected_provider_idx]
            );
            state.screen = Screen::ApiKey;
        }
        _ => {}
    }
}

/// API key input: typing adds characters, Backspace removes.
fn handle_api_key_input(state: &mut TuiState, key: KeyEvent) {
    match key.code {
        KeyCode::Char(c) => {
            state.input_buffer.push(c);
        }
        KeyCode::Backspace => {
            state.input_buffer.pop();
        }
        KeyCode::Enter => {
            state.status_message = "API key updated. Press Tab to continue.".to_string();
            state.screen = Screen::Model;
        }
        _ => {}
    }
}

/// Model selection: ↑/↓ to navigate.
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
                "Selected model: {}",
                state.models[state.selected_model_idx]
            );
            state.screen = Screen::Preferences;
        }
        _ => {}
    }
}

/// Preferences: ↑/↓ for commit style, Enter for auto-commit toggle.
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
            state.status_message = format!(
                "Auto-commit: {}",
                if state.config.general.auto_commit {
                    "ON"
                } else {
                    "OFF"
                }
            );
        }
        _ => {}
    }
}
