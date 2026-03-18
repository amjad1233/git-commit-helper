# Git Commit Helper — Design Specification

## Problem Statement

Developers write inconsistent, low-quality commit messages. Existing AI commit tools are either JavaScript-based (slow, require Node.js runtime), support limited AI providers, lack proper configuration UX, or don't adapt to a repository's existing commit style.

## Market Gaps This Tool Fills

1. **No Rust tool has a proper TUI** — existing tools use CLI flags/env vars for config
2. **No Rust tool supports all major providers** (OpenAI + Anthropic + Gemini + Ollama)
3. **No tool does repo-aware style matching** — they force a style rather than learning from history
4. **Most have weak diff preprocessing** — few do smart truncation with context
5. **Configuration UX is universally poor** — env vars and CLI flags, no interactive setup

## Solution

A fast, single-binary Rust CLI tool (`git-commit-helper`) that:

- Integrates as a **git prepare-commit-msg hook** and a **git alias** (`git ai-commit`)
- Generates high-quality commit messages using AI (multiple providers)
- Provides a **TUI (terminal UI)** for configuration (API keys, model selection, preferences)
- Supports **Conventional Commits** by default, with **repo-aware style matching** as an option
- Preprocesses diffs with **smart truncation + context** (file names, stats, recent history)

## Architecture

### Single Rust Binary

```
git-commit-helper
├── src/
│   ├── main.rs              # Entry point, CLI argument parsing
│   ├── cli.rs               # Clap command definitions
│   ├── config/
│   │   ├── mod.rs            # Config module root
│   │   ├── model.rs          # Config struct definitions
│   │   └── storage.rs        # Load/save ~/.git-commit-helper/config.toml
│   ├── git/
│   │   ├── mod.rs            # Git module root
│   │   ├── diff.rs           # Diff extraction and smart truncation
│   │   ├── hooks.rs          # Hook installation/removal
│   │   └── history.rs        # Commit history analysis for style matching
│   ├── ai/
│   │   ├── mod.rs            # AI module root, provider trait
│   │   ├── prompt.rs         # Prompt construction
│   │   ├── openai.rs         # OpenAI provider
│   │   ├── anthropic.rs      # Anthropic/Claude provider
│   │   ├── gemini.rs         # Google Gemini provider
│   │   └── ollama.rs         # Local Ollama provider
│   ├── tui/
│   │   ├── mod.rs            # TUI module root
│   │   ├── app.rs            # TUI application state
│   │   ├── ui.rs             # UI rendering
│   │   └── input.rs          # Input handling
│   └── errors.rs             # Custom error types
├── tests/
│   ├── config_test.rs        # Config loading/saving tests
│   ├── diff_test.rs          # Diff preprocessing tests
│   ├── prompt_test.rs        # Prompt construction tests
│   └── integration_test.rs   # End-to-end tests
├── Cargo.toml
├── rustfmt.toml              # Formatting config
├── clippy.toml               # Linter config
├── .github/
│   └── workflows/
│       └── ci.yml            # CI pipeline
├── LICENSE                   # MIT
└── README.md                 # Project documentation
```

### Core Components

#### 1. CLI Interface (`clap`)
```
git-commit-helper generate       # Generate commit message from staged diff
git-commit-helper config         # Open TUI configuration
git-commit-helper install        # Install git hook + alias
git-commit-helper uninstall      # Remove git hook + alias
git-commit-helper --version      # Show version
```

#### 2. AI Provider Trait
```rust
/// Every AI provider implements this trait.
/// Adding a new provider = implementing these two methods.
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Returns a human-readable name (e.g., "OpenAI", "Ollama")
    fn name(&self) -> &str;

    /// Generates a commit message from the given prompt.
    async fn generate(&self, prompt: &str) -> Result<String>;
}
```

Providers: OpenAI, Anthropic, Gemini, Ollama — all implement this trait.

#### 3. Diff Preprocessing
- Extract staged diff via `git diff --staged`
- If diff exceeds token limit (~3000 tokens):
  - Keep all file names and stats (`--stat`)
  - Truncate individual file diffs proportionally
  - Include last 5 commit messages for context
- Always include: file names, insertions/deletions count, recent commit history

#### 4. Prompt Construction
- System prompt instructs the AI to generate a commit message
- Includes: commit style rules, diff content, file stats, recent history
- Conventional Commits format by default
- Repo-aware mode: includes 10 recent commit messages as style examples

#### 5. Configuration (`~/.git-commit-helper/config.toml`)
```toml
[general]
provider = "openai"           # Active provider
commit_style = "conventional" # "conventional" or "repo-aware"
auto_commit = false           # true = no editor, just commit

[openai]
api_key = "sk-..."
model = "gpt-4o"

[anthropic]
api_key = "sk-ant-..."
model = "claude-sonnet-4-20250514"

[gemini]
api_key = "..."
model = "gemini-2.0-flash"

[ollama]
host = "http://localhost:11434"
model = "llama3"
```

#### 6. Git Hook Integration
- `install` command writes a `prepare-commit-msg` hook script
- Hook calls `git-commit-helper generate` and writes to the commit message file
- Skips if user already provided `-m` flag
- `install` also sets up `git alias.ai-commit`

#### 7. TUI Configuration
- Built with `ratatui` + `crossterm`
- Screens: provider selection → API key entry → model selection → preferences
- Tab-based navigation between sections
- Real-time validation (test API key connectivity)

### Commit Message Workflow

```
User runs `git commit`
    ↓
prepare-commit-msg hook fires
    ↓
git-commit-helper generate
    ↓
Extract staged diff + stats + recent history
    ↓
Smart truncation if diff is too large
    ↓
Build prompt (style rules + diff + context)
    ↓
Send to configured AI provider
    ↓
Write generated message to commit file
    ↓
User's editor opens with pre-filled message
    ↓
User edits (or accepts) and saves
    ↓
Commit created
```

### Error Handling Strategy

All errors use `thiserror` for typed errors, `anyhow` for propagation:

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("No staged changes found. Stage files with `git add` first.")]
    NoStagedChanges,

    #[error("Configuration not found. Run `git-commit-helper config` to set up.")]
    ConfigNotFound,

    #[error("API key not configured for provider '{0}'.")]
    MissingApiKey(String),

    #[error("AI provider '{provider}' failed: {message}")]
    ProviderError { provider: String, message: String },

    #[error("Git error: {0}")]
    GitError(String),

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),
}
```

### Tech Stack

| Crate | Version | Purpose |
|-------|---------|---------|
| clap | 4.6 | CLI argument parsing |
| tokio | 1.50 | Async runtime |
| reqwest | 0.13 | HTTP client for AI APIs |
| serde + serde_json | 1.x | JSON serialization |
| toml | 0.9 | Config file parsing |
| ratatui | 0.30 | Terminal UI framework |
| crossterm | 0.29 | Terminal backend |
| thiserror | latest | Custom error types |
| anyhow | latest | Error propagation |

**Rust Edition:** 2024 (stable since Rust 1.85.0)

### Testing Strategy

- **Unit tests:** Config parsing, diff truncation, prompt construction
- **Integration tests:** End-to-end with mock AI responses
- **Manual testing:** Hook installation, TUI interaction

### Future Scope (Not in v1)

- Pull request message generation
- GitHub/GitLab integration
- Team-shared configuration
- Custom prompt templates
