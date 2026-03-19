//! Ollama (local model) provider implementation.
//!
//! Calls a local Ollama server to generate commit messages.
//! No API key needed — models run on the user's machine.
//!
//! # Setup
//!
//! 1. Install Ollama: <https://ollama.com>
//! 2. Pull a model: `ollama pull llama3`
//! 3. The server starts automatically on `http://localhost:11434`
//!
//! # API Reference
//!
//! Endpoint: `POST {host}/api/generate`

use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;

use super::AiProvider;
use crate::errors::AppError;

/// Ollama provider — runs models locally via the Ollama server.
#[derive(Debug)]
pub struct OllamaProvider {
    /// The Ollama server URL (e.g., `http://localhost:11434`)
    host: String,
    /// The model to use (e.g., "llama3")
    model: String,
    /// Reusable HTTP client
    client: reqwest::Client,
}

impl OllamaProvider {
    /// Creates a new Ollama provider pointing at the given host.
    pub fn new(host: String, model: String) -> Self {
        Self {
            host,
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    fn name(&self) -> &'static str {
        "Ollama"
    }

    async fn generate(&self, prompt: &str) -> Result<String> {
        let url = format!("{}/api/generate", self.host.trim_end_matches('/'));

        let response = self
            .client
            .post(&url)
            .json(&json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false,
                "options": {
                    "temperature": 0.3
                }
            }))
            .send()
            .await
            .map_err(|_| AppError::ProviderError {
                provider: "ollama".to_string(),
                message:
                    "Could not connect to Ollama. Is it running? Check `git-commit-helper config`."
                        .to_string(),
            })?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            return Err(AppError::ProviderError {
                provider: "ollama".to_string(),
                message: format!(
                    "Request failed (HTTP {status}). Check that the model is pulled and Ollama is running."
                ),
            }
            .into());
        }

        let body: serde_json::Value = response.json().await?;

        let content = body["response"]
            .as_str()
            .ok_or_else(|| AppError::ProviderError {
                provider: "ollama".to_string(),
                message: "Unexpected response format — missing 'response' field".to_string(),
            })?;

        Ok(content.trim().to_string())
    }
}
