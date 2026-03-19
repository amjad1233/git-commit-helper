//! UI rendering — draws the TUI screens using ratatui widgets.
//!
//! Each screen is rendered based on the current [`TuiState`].
//! We try to keep things fun — commit messages are boring enough already.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Tabs};

use super::app::{Screen, TuiState};

/// Draws the entire TUI frame.
///
/// Layout:
/// - Top: Tab bar
/// - Middle: Screen content
/// - Bottom: Keybinds help + status bar
pub fn draw(frame: &mut Frame, state: &TuiState) {
    let chunks = Layout::vertical([
        Constraint::Length(3), // Tab bar
        Constraint::Min(5),    // Content
        Constraint::Length(5), // Help + status
    ])
    .split(frame.area());

    draw_tabs(frame, chunks[0], state);
    draw_content(frame, chunks[1], state);
    draw_footer(frame, chunks[2], state);
}

/// Draws the tab bar at the top.
fn draw_tabs(frame: &mut Frame, area: Rect, state: &TuiState) {
    let titles = vec![
        " 1. Provider ",
        " 2. API Key ",
        " 3. Model ",
        " 4. Preferences ",
    ];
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
                .title(" git-commit-helper setup "),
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

/// Provider selection screen — pick your AI overlord.
fn draw_provider_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let descriptions: Vec<&str> = vec![
        "OpenAI       -- GPT-4o and friends (cloud, paid)",
        "Anthropic    -- Claude models (cloud, paid)",
        "Gemini       -- Google's models (cloud, free tier!)",
        "Ollama       -- Local models, your data stays home",
    ];

    let items: Vec<ListItem> = state
        .providers
        .iter()
        .enumerate()
        .map(|(i, &_provider)| {
            let prefix = if i == state.selected_provider_idx {
                " >> "
            } else {
                "    "
            };
            let style = if i == state.selected_provider_idx {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!("{prefix}{}", descriptions[i])).style(style)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Choose your AI provider (arrow keys + Enter) "),
    );

    frame.render_widget(list, area);
}

/// API key input screen — the secret handshake.
fn draw_api_key_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let provider = state.providers[state.selected_provider_idx];
    let label = if provider == "ollama" {
        "Ollama Host URL"
    } else {
        "API Key"
    };

    let (hint, how_to_get) = match provider {
        "openai" => (
            "Starts with sk-...",
            "Get one at: https://platform.openai.com/api-keys",
        ),
        "anthropic" => (
            "Starts with sk-ant-...",
            "Get one at: https://console.anthropic.com/settings/keys",
        ),
        "gemini" => (
            "Google AI API key",
            "Get one at: https://aistudio.google.com/apikey",
        ),
        "ollama" => (
            "Default: http://localhost:11434",
            "Install Ollama: https://ollama.com then run: ollama pull llama3",
        ),
        _ => ("", ""),
    };

    let content = vec![
        Line::from(""),
        Line::from(vec![Span::styled(
            format!("  {label} for {provider}:"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  > ", Style::default().fg(Color::Cyan)),
            Span::raw(mask_api_key(&state.input_buffer, provider)),
            Span::styled(
                "_",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::RAPID_BLINK),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            format!("  Format: {hint}"),
            Style::default().fg(Color::DarkGray),
        )]),
        Line::from(vec![Span::styled(
            format!("  {how_to_get}"),
            Style::default().fg(Color::Blue),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Just paste it in and press Enter. We won't judge your copy-paste skills.",
            Style::default().fg(Color::DarkGray),
        )]),
    ];

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" {provider} -- enter your secret handshake ")),
    );

    frame.render_widget(paragraph, area);
}

/// Model selection screen — choose your brain.
fn draw_model_screen(frame: &mut Frame, area: Rect, state: &TuiState) {
    let items: Vec<ListItem> = state
        .models
        .iter()
        .enumerate()
        .map(|(i, &model)| {
            let prefix = if i == state.selected_model_idx {
                " >> "
            } else {
                "    "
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
    let list = List::new(items).block(Block::default().borders(Borders::ALL).title(format!(
        " Pick a {provider} model (the smarter ones cost more, obviously) "
    )));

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
        Line::from(""),
        Line::from(vec![Span::styled(
            "  Commit Style:",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                if is_conventional { "  >> " } else { "     " },
                style_indicator(is_conventional),
            ),
            Span::styled("Conventional Commits", style_indicator(is_conventional)),
            Span::raw("  (feat:, fix:, docs:, ...)"),
        ]),
        Line::from(vec![
            Span::styled(
                if is_conventional { "     " } else { "  >> " },
                style_indicator(!is_conventional),
            ),
            Span::styled("Repo-Aware", style_indicator(!is_conventional)),
            Span::raw("  (copies your team's vibe)"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                "  Auto-Commit: ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                if state.config.general.auto_commit {
                    "ON  (living dangerously)"
                } else {
                    "OFF (you review first, smart choice)"
                },
                Style::default().fg(if state.config.general.auto_commit {
                    Color::Green
                } else {
                    Color::Blue
                }),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "  arrow keys: change style  |  Enter: toggle auto-commit",
            Style::default().fg(Color::DarkGray),
        )]),
    ];

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Almost done! Set your preferences "),
    );

    frame.render_widget(paragraph, area);
}

/// Draws the footer with keybinds and status message.
fn draw_footer(frame: &mut Frame, area: Rect, state: &TuiState) {
    let keybinds = Line::from(vec![
        Span::styled(" Tab", Style::default().fg(Color::Cyan)),
        Span::raw(": next  "),
        Span::styled("Shift+Tab", Style::default().fg(Color::Cyan)),
        Span::raw(": prev  "),
        Span::styled("Enter", Style::default().fg(Color::Cyan)),
        Span::raw(": select  "),
        Span::styled("q / Esc", Style::default().fg(Color::Yellow)),
        Span::raw(": "),
        Span::styled(
            "SAVE & EXIT",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    let status = Line::from(vec![Span::styled(
        format!(" {}", state.status_message),
        Style::default().fg(Color::Green),
    )]);

    let content = vec![keybinds, Line::from(""), status];

    let paragraph =
        Paragraph::new(content).block(Block::default().borders(Borders::ALL).title(" Controls "));

    frame.render_widget(paragraph, area);
}

/// Masks API keys for display (shows first 4 and last 4 chars).
///
/// Ollama host URLs are shown in full since they're not secrets.
fn mask_api_key(key: &str, provider: &str) -> String {
    let char_count = key.chars().count();
    if provider == "ollama" || char_count < 12 {
        return key.to_string();
    }
    // Use char-based iteration to avoid panicking on multi-byte UTF-8
    let start: String = key.chars().take(4).collect();
    let end: String = key.chars().skip(char_count - 4).collect();
    let masked = "*".repeat(char_count - 8);
    format!("{start}{masked}{end}")
}
