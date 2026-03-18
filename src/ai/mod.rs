//! AI provider abstraction and prompt construction.
//!
//! The [`AiProvider`] trait defines a common interface for all AI backends.
//! Each provider (`OpenAI`, Anthropic, Gemini, Ollama) implements this trait.
//!
//! # Adding a New Provider
//!
//! 1. Create a new file `src/ai/your_provider.rs`
//! 2. Implement the [`AiProvider`] trait
//! 3. Add the module to this file
//! 4. Register it in [`create_provider`]
//! 5. Add config struct in `src/config/model.rs`

pub mod anthropic;
pub mod gemini;
pub mod ollama;
pub mod openai;
pub mod prompt;

use anyhow::{Result, bail};
use async_trait::async_trait;

use crate::config::model::AppConfig;

/// Common interface for AI providers.
///
/// Implementing a new provider requires just two methods:
/// - [`name()`](AiProvider::name) — human-readable label for error messages
/// - [`generate()`](AiProvider::generate) — send a prompt, get a commit message back
///
/// # Example
///
/// ```rust,ignore
/// struct MyProvider;
///
/// #[async_trait]
/// impl AiProvider for MyProvider {
///     fn name(&self) -> &str { "MyProvider" }
///     async fn generate(&self, prompt: &str) -> Result<String> {
///         Ok("feat: my commit".to_string())
///     }
/// }
/// ```
#[async_trait]
pub trait AiProvider: Send + Sync {
    /// Human-readable name for this provider (e.g., `"OpenAI"`).
    ///
    /// Used in error messages and logging.
    fn name(&self) -> &'static str;

    /// Generate a commit message from the given prompt text.
    ///
    /// The prompt includes the diff, file stats, and style instructions.
    /// The returned string should be a clean commit message ready to use.
    ///
    /// # Errors
    ///
    /// Returns an error if the API call fails (network, auth, rate limit, etc.).
    async fn generate(&self, prompt: &str) -> Result<String>;
}

/// Creates the appropriate AI provider based on the user's config.
///
/// Reads `config.general.provider` and returns a boxed provider instance.
/// This is the main entry point for getting an AI provider at runtime.
///
/// # Errors
///
/// Returns an error if:
/// - The provider name is unknown
/// - The provider's API key is missing from config
pub fn create_provider(config: &AppConfig) -> Result<Box<dyn AiProvider>> {
    match config.general.provider.as_str() {
        "openai" => {
            let provider_config = config
                .openai
                .as_ref()
                .ok_or_else(|| {
                    crate::errors::AppError::MissingApiKey("openai".to_string())
                })?;
            Ok(Box::new(openai::OpenAiProvider::new(
                provider_config.api_key.clone(),
                provider_config.model.clone(),
            )))
        }
        "anthropic" => {
            let provider_config = config
                .anthropic
                .as_ref()
                .ok_or_else(|| {
                    crate::errors::AppError::MissingApiKey("anthropic".to_string())
                })?;
            Ok(Box::new(anthropic::AnthropicProvider::new(
                provider_config.api_key.clone(),
                provider_config.model.clone(),
            )))
        }
        "gemini" => {
            let provider_config = config
                .gemini
                .as_ref()
                .ok_or_else(|| {
                    crate::errors::AppError::MissingApiKey("gemini".to_string())
                })?;
            Ok(Box::new(gemini::GeminiProvider::new(
                provider_config.api_key.clone(),
                provider_config.model.clone(),
            )))
        }
        "ollama" => {
            let provider_config = config
                .ollama
                .as_ref()
                .ok_or_else(|| {
                    crate::errors::AppError::MissingApiKey("ollama".to_string())
                })?;
            Ok(Box::new(ollama::OllamaProvider::new(
                provider_config.host.clone(),
                provider_config.model.clone(),
            )))
        }
        unknown => bail!("Unknown AI provider: '{unknown}'. Valid options: openai, anthropic, gemini, ollama"),
    }
}
