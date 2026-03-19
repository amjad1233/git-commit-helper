//! UI rendering — draws the TUI screens using ratatui widgets.
//!
//! Each screen is rendered based on the current [`TuiState`].

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs};

use super::app::{Screen, TuiState};

/// Draws the entire TUI frame.
///
/// Layout:
/// - Top: Tab bar (Provider | API Key | Model | Preferences)
/// - Middle: Screen content
/// - Bottom: Status bar
pub fn draw(frame: &mut Frame, state: &TuiState) {
    let chunks = Layout::vertical([
        Constraint::Length(3), // Tab bar
        Constraint::Min(5),    // Content
        Constraint::Length(3), // Status bar
    ])
    .split(frame.area());

    draw_tabs(frame, chunks[0], state);
    draw_content(frame, chunks[1], state);
    draw_status(frame, chunks[2], state);
}

/// Draws the tab bar at the top.
fn draw_tabs(frame: &mut Frame, area: Rect, state: &TuiState) {
    let titles = vec!["Provider", "API Key", "Model", "Preferences"];
    let selected = match state.screen {
        Screen::Provider => 0,
        Screen::ApiKey => 1,
        Screen::Model => 2,
        Screen::Preferences => 3,
    };

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Configuration "),
        )
        .select(selected)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );

    frame.render_widget(tabs, area);
}

/// Draws the main content area based on the current screen.
fn draw_content(frame: &mut Frame, area: Rect, state: &TuiState) {
    match state.screen {
        Screen::Provider => draw_provider_screen(frame, area, state),
        Screen::ApiKey => draw_api_key_screen(frame, area, state),
        Screen::Model => draw_model_screen(frame, area, state),
        Screen::Preferences => draw_preferences_screen(frame, area, state),
    }
}

/// Provider selection screen — list of available providers.
fn draw_provider_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let items: Vec<ListItem> = state
        .providers
        .iter()
        .enumerate()
        .map(|(i, &provider)| {
            let prefix = if i == state.selected_provider_idx {
                "▸ "
            } else {
                "  "
            };
            let style = if i == state.selected_provider_idx {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!("{prefix}{provider}")).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Select AI Provider (↑/↓ to navigate, Enter to select) "),
    );

    frame.render_widget(list, area);
}

/// API key input screen.
fn draw_api_key_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let provider = state.providers[state.selected_provider_idx];
    let label = if provider == "ollama" {
        "Ollama Host URL"
    } else {
        "API Key"
    };

    let hint = match provider {
        "openai" => "Starts with sk-...",
        "anthropic" => "Starts with sk-ant-...",
        "gemini" => "Google AI API key",
        "ollama" => "Default: http://localhost:11434",
        _ => "",
    };

    let content = vec![
        Line::from(vec![Span::styled(
            format!("{label}: "),
            Style::default().fg(Color::Yellow),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("▸ ", Style::default().fg(Color::Cyan)),
            Span::raw(mask_api_key(&state.input_buffer, provider)),
            Span::styled("█", Style::default().fg(Color::Cyan)), // cursor
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            format!("  Hint: {hint}"),
            Style::default().fg(Color::DarkGray),
        )]),
    ];

    let paragraph = Paragraph::new(content).block(Block::default().borders(Borders::ALL).title(
        format!(" {provider} — Enter {label} (type to enter, Backspace to delete) "),
    ));

    frame.render_widget(paragraph, area);
}

/// Model selection screen.
fn draw_model_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let items: Vec<ListItem> = state
        .models
        .iter()
        .enumerate()
        .map(|(i, &model)| {
            let prefix = if i == state.selected_model_idx {
                "▸ "
            } else {
                "  "
            };
            let style = if i == state.selected_model_idx {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!("{prefix}{model}")).style(style)
        })
        .collect();

    let provider = state.providers[state.selected_provider_idx];
    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" Select {provider} Model (↑/↓ to navigate) ")),
    );

    frame.render_widget(list, area);
}

/// Preferences screen — commit style and auto-commit toggle.
fn draw_preferences_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let style_indicator = |active: bool| {
        if active {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::DarkGray)
        }
    };

    let is_conventional = state.config.general.commit_style == "conventional";

    let content = vec![
        Line::from(vec![Span::styled(
            "Commit Style:",
            Style::default().fg(Color::Yellow),
        )]),
        Line::from(vec![
            Span::styled(
                if is_conventional { "  ▸ " } else { "    " },
                style_indicator(is_conventional),
            ),
            Span::styled("Conventional Commits", style_indicator(is_conventional)),
            Span::raw("  (feat:, fix:, docs:, ...)"),
        ]),
        Line::from(vec![
            Span::styled(
                if is_conventional { "    " } else { "  ▸ " },
                style_indicator(!is_conventional),
            ),
            Span::styled("Repo-Aware", style_indicator(!is_conventional)),
            Span::raw("  (matches your repo's existing style)"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Auto-Commit: ", Style::default().fg(Color::Yellow)),
            Span::styled(
                if state.config.general.auto_commit {
                    "ON"
                } else {
                    "OFF"
                },
                Style::default().fg(if state.config.general.auto_commit {
                    Color::Green
                } else {
                    Color::Red
                }),
            ),
            Span::raw("  (Enter to toggle)"),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  ↑/↓: change style  |  Enter: toggle auto-commit",
            Style::default().fg(Color::DarkGray),
        )]),
    ];

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Preferences "),
    );

    frame.render_widget(paragraph, area);
}

/// Draws the status bar at the bottom.
fn draw_status(frame: &mut Frame, area: Rect, state: &TuiState) {
    let status = Paragraph::new(state.status_message.as_str())
        .style(Style::default().fg(Color::Green))
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(status, area);
}

/// Masks API keys for display (shows first 4 and last 4 chars).
///
/// Ollama host URLs are shown in full since they're not secrets.
fn mask_api_key(key: &str, provider: &str) -> String {
    if provider == "ollama" || key.len() < 12 {
        return key.to_string();
    }
    let start = &key[..4];
    let end = &key[key.len() - 4..];
    let masked = "•".repeat(key.len() - 8);
    format!("{start}{masked}{end}")
}
