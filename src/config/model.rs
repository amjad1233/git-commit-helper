//! Configuration data structures.
//!
//! These structs map directly to the TOML config file at
//! `~/.git-commit-helper/config.toml`. Serde handles the
//! serialization/deserialization automatically.
//!
//! # Example TOML
//!
//! ```toml
//! [general]
//! provider = "openai"
//! commit_style = "conventional"
//! auto_commit = false
//!
//! [openai]
//! api_key = "sk-..."
//! model = "gpt-4o"
//! ```

use serde::{Deserialize, Serialize};

/// Top-level application configuration.
///
/// Each section corresponds to a `[section]` in the TOML file.
/// Optional provider sections are `None` if the user hasn't configured them.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppConfig {
    /// General settings (active provider, commit style, etc.)
    pub general: GeneralConfig,

    /// `OpenAI` provider settings (optional — only if user configures it)
    pub openai: Option<OpenAiConfig>,

    /// Anthropic/Claude provider settings
    pub anthropic: Option<AnthropicConfig>,

    /// Google Gemini provider settings
    pub gemini: Option<GeminiConfig>,

    /// Local Ollama provider settings
    pub ollama: Option<OllamaConfig>,
}

/// General application settings.
///
/// These control the overall behavior of the tool, independent of
/// which AI provider is active.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeneralConfig {
    /// Which AI provider to use: `"openai"`, `"anthropic"`, `"gemini"`, `"ollama"`
    pub provider: String,

    /// Commit message style: `"conventional"` or `"repo-aware"`
    ///
    /// - `"conventional"` — follows the Conventional Commits spec (e.g., `feat:`, `fix:`)
    /// - `"repo-aware"` — analyzes recent commits and matches the repo's existing style
    pub commit_style: String,

    /// If `true`, skip the editor and commit directly with the generated message.
    /// If `false` (default), pre-fill the editor so the user can review/edit.
    pub auto_commit: bool,

    /// Projects where AI commit messages are active.
    ///
    /// AI only generates messages when the current directory is inside
    /// one of these paths. Managed by `git-commit-helper init` and `exclude`.
    /// Supports home dir shorthand `~/`.
    ///
    /// Example: `["~/sites/personal/my-app", "~/work/frontend"]`
    #[serde(default)]
    pub projects: Vec<String>,
}

/// `OpenAI`-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpenAiConfig {
    /// `OpenAI` API key (starts with `sk-`)
    pub api_key: String,
    /// Model to use (e.g., `"gpt-4o"`, `"gpt-4o-mini"`)
    pub model: String,
}

/// Anthropic/Claude-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnthropicConfig {
    /// Anthropic API key (starts with `sk-ant-`)
    pub api_key: String,
    /// Model to use (e.g., `"claude-sonnet-4-20250514"`)
    pub model: String,
}

/// Google Gemini-specific configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GeminiConfig {
    /// Google AI API key
    pub api_key: String,
    /// Model to use (e.g., `"gemini-2.0-flash"`)
    pub model: String,
}

/// Ollama (local model) configuration.
///
/// Ollama runs models locally, so no API key is needed — just
/// the host URL and model name.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OllamaConfig {
    /// Ollama server URL (default: `http://localhost:11434`)
    pub host: String,
    /// Model to use (e.g., `"llama3"`, `"codellama"`)
    pub model: String,
}

// ---------------------------------------------------------------------------
// Default implementations — these define the "out of the box" experience
// ---------------------------------------------------------------------------

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            provider: "openai".to_string(),
            commit_style: "conventional".to_string(),
            auto_commit: false,
            projects: Vec::new(),
        }
    }
}
