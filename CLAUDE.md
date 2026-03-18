# Git Commit Helper

## Build & Test Commands
- Build: `cargo build`
- Run: `cargo run`
- Test all: `cargo test`
- Test single: `cargo test test_name`
- Lint: `cargo clippy -- -D warnings`
- Format: `cargo fmt`
- Format check: `cargo fmt -- --check`

## Code Conventions
- Rust 2024 edition
- All public items must have doc comments (`///`)
- Use `thiserror` for custom error types, `anyhow` for propagation
- Use `#[derive(Debug)]` on all structs and enums
- Clippy pedantic lints are enabled — fix all warnings
- Error messages should be user-friendly (no raw panic messages)
- Modules follow the `mod.rs` convention for directories
- Integration tests go in `tests/` directory
- Unit tests use `#[cfg(test)]` within source files
- Crate name in code: `git_commit_helper` (underscores, not hyphens)

## Architecture
- `src/cli.rs` — Clap command definitions
- `src/config/` — Configuration loading and storage
- `src/git/` — Git operations (diff, hooks, history)
- `src/ai/` — AI provider trait and implementations
- `src/tui/` — Terminal UI for configuration
- `src/errors.rs` — Centralized error types
