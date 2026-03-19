# git-commit-helper

> Because life's too short to write commit messages by hand.

A fast, AI-powered git commit message generator with an interactive TUI for configuration.

Built in Rust. Zero runtime dependencies. Single binary. 3.9MB.

```
  +------------------------------------------+
  |  $ git add .                             |
  |  $ git commit                            |
  |                                          |
  |  Asking Gemini to write your commit...   |
  |                                          |
  |  feat(auth): add OAuth2 login flow       |
  |                                          |
  |  You didn't write that. AI did. Nice.    |
  +------------------------------------------+
```

## Why This Exists

There are many AI commit tools out there (OpenCommit, aicommits, gptcommit, etc.), but they all share common gaps:

| Gap | Existing Tools | git-commit-helper |
|-----|---------------|-------------------|
| **TUI Configuration** | CLI flags, env vars, `.env` files | Interactive terminal UI for setup |
| **Multi-Provider Support** | Usually 1-2 providers | OpenAI, Anthropic, Gemini, Ollama |
| **Repo-Aware Style** | Force a single style | Learns from your commit history |
| **Smart Diff Handling** | Send raw diff, hope it fits | Truncation with file stats and context |
| **Runtime Dependencies** | Node.js, Python, etc. | Single binary, nothing else needed |

## Features

- **Git hook integration** -- `prepare-commit-msg` hook auto-generates messages on `git commit`
- **Git alias** -- `git ai-commit` for when you want to be explicit about it
- **Interactive TUI** -- set up API keys, choose models, configure preferences (and yes, you can press `q` to quit)
- **4 AI providers** -- OpenAI, Anthropic (Claude), Google Gemini, Ollama (local/private)
- **Conventional Commits** -- default format, following the [spec](https://www.conventionalcommits.org/)
- **Repo-aware mode** -- analyzes recent commits and copies your team's vibe
- **Smart truncation** -- large diffs are intelligently trimmed with file stats preserved
- **User-friendly errors** -- every error tells you what to do, not just what went wrong

## Quick Start

### 1. Install

```bash
# Build from source (requires Rust -- https://rustup.rs)
cargo install --path .

# Or build in release mode for a smaller binary
cargo build --release
cp target/release/git-commit-helper ~/.local/bin/
```

### 2. Get an API Key

You need an API key from at least one provider. Pick your favorite:

<details>
<summary><b>OpenAI</b> (GPT-4o -- the popular kid)</summary>

1. Go to [platform.openai.com/api-keys](https://platform.openai.com/api-keys)
2. Sign in (or create an account)
3. Click **"Create new secret key"**
4. Copy the key (starts with `sk-`)
5. Add a payment method at [platform.openai.com/settings/organization/billing](https://platform.openai.com/settings/organization/billing) -- GPT-4o costs ~$2.50/1M input tokens

</details>

<details>
<summary><b>Anthropic</b> (Claude -- the thoughtful one)</summary>

1. Go to [console.anthropic.com/settings/keys](https://console.anthropic.com/settings/keys)
2. Sign in (or create an account)
3. Click **"Create Key"**
4. Copy the key (starts with `sk-ant-`)
5. Add credits at [console.anthropic.com/settings/billing](https://console.anthropic.com/settings/billing) -- Claude Sonnet costs ~$3/1M input tokens

</details>

<details>
<summary><b>Google Gemini</b> (free tier! -- the budget-friendly option)</summary>

1. Go to [aistudio.google.com/apikey](https://aistudio.google.com/apikey)
2. Sign in with your Google account
3. Click **"Create API Key"**
4. Copy the key
5. That's it -- Gemini has a generous free tier (no credit card needed!)

> Gemini 2.0 Flash is fast, cheap (free!), and good enough for commit messages. Great starting choice.

</details>

<details>
<summary><b>Ollama</b> (local -- your data never leaves your machine)</summary>

1. Install Ollama: [ollama.com/download](https://ollama.com/download)
2. Pull a model:
   ```bash
   ollama pull llama3       # general purpose, 8B params
   ollama pull codellama    # code-focused
   ollama pull mistral      # fast and capable
   ```
3. Ollama starts a server automatically at `http://localhost:11434`
4. No API key needed -- everything runs on your hardware

> Best for sensitive/private repos where you can't send code to the cloud.

</details>

### 3. Configure

```bash
# Opens the interactive TUI
git-commit-helper config
```

The TUI walks you through selecting a provider, entering your key, picking a model, and setting preferences.

**TUI controls:**
- `Tab` / `Shift+Tab` -- switch between screens
- Arrow keys -- navigate options
- `Enter` -- select/confirm
- **`q` or `Esc` -- save and exit** (you won't get stuck, we promise)

### 4. Install in Your Repo

```bash
cd your-project
git-commit-helper install
```

This sets up:
- A `prepare-commit-msg` hook (auto-generates messages when you run `git commit`)
- A `git ai-commit` alias (explicit command for AI commits)

### 5. Use It

```bash
# Option A: Just commit normally -- the hook does the work
git add .
git commit       # AI writes the message, your editor opens to review

# Option B: Use the alias
git ai-commit

# Option C: Generate a message without committing
git-commit-helper generate
```

## Configuration

The config file lives at `~/.git-commit-helper/config.toml`:

```toml
[general]
provider = "openai"           # "openai", "anthropic", "gemini", "ollama"
commit_style = "conventional" # "conventional" or "repo-aware"
auto_commit = false           # true = skip editor, commit directly (brave)

[openai]
api_key = "sk-..."
model = "gpt-4o"              # gpt-4o, gpt-4o-mini, gpt-4-turbo, gpt-3.5-turbo

[anthropic]
api_key = "sk-ant-..."
model = "claude-sonnet-4-20250514"

[gemini]
api_key = "..."
model = "gemini-2.0-flash"    # free tier!

[ollama]
host = "http://localhost:11434"
model = "llama3"              # llama3, codellama, mistral, phi3
```

You can edit this file directly or use `git-commit-helper config` for the TUI.

## Supported Providers

| Provider | Models | API Key | Cost | Best For |
|----------|--------|---------|------|----------|
| **OpenAI** | gpt-4o, gpt-4o-mini | Yes | Paid | Best quality |
| **Anthropic** | claude-sonnet, claude-haiku | Yes | Paid | Thoughtful messages |
| **Google Gemini** | gemini-2.0-flash, gemini-2.0-pro | Yes | **Free tier!** | Getting started |
| **Ollama** | llama3, codellama, mistral | No | Free (local) | Privacy-sensitive repos |

## CLI Reference

```
git-commit-helper <COMMAND>

Commands:
  generate    Generate a commit message from staged changes
  config      Open the TUI to configure providers and preferences
  install     Install the git hook and alias in the current repository
  uninstall   Remove the git hook and alias from the current repository
  help        Print help
  --version   Print version
```

### `generate`

```bash
# Print generated message to stdout
git-commit-helper generate

# Write to a file (used internally by the git hook)
git-commit-helper generate --commit-msg-file .git/COMMIT_EDITMSG
```

### `install` / `uninstall`

```bash
# Install hook + alias in the current repo
git-commit-helper install

# Remove them
git-commit-helper uninstall
```

The hook is safe -- it skips AI generation when you:
- Use `git commit -m "your message"` (you clearly have opinions)
- Are doing a merge commit
- Are doing a squash commit

## How It Works

```
  you run: git commit
       |
       v
  prepare-commit-msg hook fires
       |
       v
  git-commit-helper generate
       |
       +-- 1. Load config (~/.git-commit-helper/config.toml)
       +-- 2. Run git diff --staged + git diff --staged --stat
       +-- 3. Smart truncation if diff > 12,000 chars
       +-- 4. Build prompt (style rules + diff + file stats + recent history)
       +-- 5. Send to AI provider
       +-- 6. Write generated message to commit file
       |
       v
  Editor opens with AI-generated message pre-filled
       |
       v
  You review, edit if needed, save
       |
       v
  Commit created. You look like a 10x developer.
```

## Architecture

```
src/
├── main.rs           # Entry point, CLI dispatch
├── cli.rs            # Clap command definitions
├── errors.rs         # User-friendly error types
├── lib.rs            # Library root (for tests)
├── config/
│   ├── model.rs      # Config structs (maps to TOML)
│   └── storage.rs    # Load/save config file
├── git/
│   ├── diff.rs       # Diff extraction + smart truncation
│   ├── hooks.rs      # Hook install/uninstall
│   └── history.rs    # Recent commit history
├── ai/
│   ├── mod.rs        # Provider trait + factory
│   ├── prompt.rs     # Prompt construction
│   ├── openai.rs     # OpenAI implementation
│   ├── anthropic.rs  # Anthropic implementation
│   ├── gemini.rs     # Gemini implementation
│   └── ollama.rs     # Ollama implementation
└── tui/
    ├── app.rs        # TUI state + main loop
    ├── ui.rs         # Screen rendering
    └── input.rs      # Keyboard input handling
```

## For Rust Beginners

If you're new to Rust (welcome!), here's what you need to know:

### Build & Run

```bash
cargo build              # Compile (debug mode, fast compile)
cargo build --release    # Compile (optimized, slow compile, fast binary)
cargo run -- generate    # Run with arguments
cargo run -- --help      # Show help
```

### Test & Lint

```bash
cargo test               # Run all tests
cargo test test_name     # Run a specific test
cargo clippy             # Run linter (we use pedantic mode, because we're fancy)
cargo fmt                # Auto-format code
cargo doc --open         # Generate and view documentation
```

### Error Handling Pattern

This project uses two error crates that work together:

- **`thiserror`** -- defines the error types (`AppError` in `src/errors.rs`)
- **`anyhow`** -- propagates errors with `.context("what was happening")`

```rust
// Define errors with thiserror (in errors.rs)
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("No staged changes. Run `git add` first.")]
    NoStagedChanges,
}

// Propagate errors with anyhow (everywhere else)
fn do_something() -> anyhow::Result<()> {
    let data = std::fs::read_to_string("file.txt")
        .context("Failed to read file.txt")?;  // adds context on error
    Ok(())
}
```

### Adding a New AI Provider

1. Create `src/ai/your_provider.rs`
2. Implement the `AiProvider` trait (just `name()` and `generate()`)
3. Add it to `src/ai/mod.rs`
4. Add config struct to `src/config/model.rs`
5. Register in `create_provider()` in `src/ai/mod.rs`

That's it. The trait is two methods. You can do this.

## Contributing

1. Fork the repository
2. Create a feature branch: `git checkout -b feat/your-feature`
3. Make your changes
4. Run checks: `cargo test && cargo clippy -- -D warnings && cargo fmt -- --check`
5. Commit using conventional commits: `feat: add your feature`
6. Open a pull request

## Roadmap

- [ ] Pull request message generation
- [ ] GitHub/GitLab integration
- [ ] Custom prompt templates
- [ ] Team-shared configuration
- [ ] Shell completions (bash, zsh, fish)
- [ ] Homebrew / crates.io distribution

## License

MIT -- see [LICENSE](LICENSE) for details.
