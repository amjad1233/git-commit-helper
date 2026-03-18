//! Centralized error types for the application.
//!
//! We use `thiserror` to define structured error variants that produce
//! user-friendly messages. The rest of the app uses `anyhow::Result`
//! for convenient error propagation with context.
//!
//! # Error Reporting Guide (for contributors)
//!
//! When adding a new error variant:
//! 1. Add it to [`AppError`] with a `#[error("...")]` message
//! 2. The message should be **actionable** — tell the user what to do
//! 3. Use `#[from]` for automatic conversion from library errors
//! 4. Wrap unknown errors in the existing variants, don't add catch-alls
//!
//! ## Good vs Bad Error Messages
//!
//! ```text
//! GOOD: "API key not configured for provider 'openai'. Run `git-commit-helper config` to set up."
//! BAD:  "missing key"
//! ```

use thiserror::Error;

/// All errors that can occur in the application.
///
/// Each variant maps to a specific failure mode with a human-readable message.
/// Use [`anyhow::Context`] to add extra detail when propagating these errors.
///
/// # Examples
///
/// ```
/// use git_commit_helper::errors::AppError;
///
/// let err = AppError::MissingApiKey("openai".to_string());
/// assert!(err.to_string().contains("openai"));
/// ```
#[derive(Debug, Error)]
pub enum AppError {
    /// No files have been staged with `git add`.
    /// This is the most common user mistake — the error message guides them.
    #[error("No staged changes found. Stage files with `git add` first.")]
    NoStagedChanges,

    /// The config file at `~/.git-commit-helper/config.toml` doesn't exist.
    /// Tells the user exactly how to fix it.
    #[error("Configuration not found. Run `git-commit-helper config` to set up.")]
    ConfigNotFound,

    /// The selected provider doesn't have an API key in the config.
    #[error(
        "API key not configured for provider '{0}'. Run `git-commit-helper config` to set up."
    )]
    MissingApiKey(String),

    /// The AI provider returned an error (rate limit, invalid key, etc.).
    #[error("AI provider '{provider}' failed: {message}")]
    ProviderError {
        /// Which provider failed (e.g., "openai", "anthropic")
        provider: String,
        /// The error message from the provider
        message: String,
    },

    /// A git command failed (not in a repo, git not installed, etc.).
    #[error("Git error: {0}")]
    GitError(String),

    /// An HTTP request to an AI provider failed.
    /// Wraps `reqwest::Error` automatically via `#[from]`.
    #[error(
        "Network error: could not reach AI provider. Check your internet connection.\n  Details: {0}"
    )]
    NetworkError(#[from] reqwest::Error),

    /// The config file exists but contains invalid TOML.
    #[error("Invalid configuration file: {0}")]
    ConfigParseError(String),

    /// File system error (can't read/write config, hooks, etc.).
    /// Wraps `std::io::Error` automatically via `#[from]`.
    #[error("File system error: {0}")]
    IoError(#[from] std::io::Error),
}
