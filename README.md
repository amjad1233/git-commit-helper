# git-commit-helper

AI-powered git commit message generator with TUI configuration.

> **Work in progress** — see [docs/superpowers/specs/](docs/superpowers/specs/) for the design specification.

## What This Solves

Existing AI commit tools have gaps:

1. **No Rust tool has a proper TUI** — existing tools use CLI flags/env vars for config
2. **No Rust tool supports all major providers** (OpenAI + Anthropic + Gemini + Ollama)
3. **No tool does repo-aware style matching** — they force a style rather than learning from history
4. **Most have weak diff preprocessing** — few do smart truncation with context
5. **Configuration UX is universally poor** — env vars and CLI flags, no interactive setup

## Features

- Fast single binary (Rust, no runtime dependencies)
- Git hook integration (`prepare-commit-msg`) — works with `git commit`
- Git alias (`git ai-commit`) — explicit AI-powered commits
- TUI for configuration — interactive setup for API keys, models, preferences
- Multiple AI providers — OpenAI, Anthropic, Gemini, Ollama (local)
- Conventional Commits by default, repo-aware style matching optional
- Smart diff preprocessing — truncation with context for large changes

## Quick Start

```bash
# Build from source
cargo install --path .

# Configure (opens TUI)
git-commit-helper config

# Install hook in your repo
cd your-repo
git-commit-helper install

# Now just commit normally — AI generates the message
git add .
git commit
```

## License

MIT
