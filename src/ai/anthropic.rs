//! Anthropic/Claude provider implementation.
//!
//! Calls the Anthropic Messages API to generate commit messages.
//! Supports Claude Sonnet, Opus, Haiku, and other models.
//!
//! # API Reference
//!
//! Endpoint: `POST https://api.anthropic.com/v1/messages`
//! Auth: `x-api-key: <api_key>`

use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;

use super::AiProvider;
use crate::errors::AppError;

/// Anthropic provider — uses the Messages API.
#[derive(Debug)]
pub struct AnthropicProvider {
    /// The API key for authentication
    api_key: String,
    /// The model to use (e.g., "claude-sonnet-4-20250514")
    model: String,
    /// Reusable HTTP client
    client: reqwest::Client,
}

impl AnthropicProvider {
    /// Creates a new Anthropic provider with the given credentials.
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AiProvider for AnthropicProvider {
    fn name(&self) -> &'static str {
        "Anthropic"
    }

    async fn generate(&self, prompt: &str) -> Result<String> {
        let response = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&json!({
                "model": self.model,
                "max_tokens": 256,
                "messages": [
                    {
                        "role": "user",
                        "content": prompt
                    }
                ]
            }))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::ProviderError {
                provider: "anthropic".to_string(),
                message: format!("HTTP {status}: {body}"),
            }
            .into());
        }

        let body: serde_json::Value = response.json().await?;

        // Navigate the response: content[0].text
        let content =
            body["content"][0]["text"]
                .as_str()
                .ok_or_else(|| AppError::ProviderError {
                    provider: "anthropic".to_string(),
                    message: "Unexpected response format — missing content[0].text".to_string(),
                })?;

        Ok(content.trim().to_string())
    }
}
