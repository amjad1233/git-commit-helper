//! `OpenAI` provider implementation.
//!
//! Calls the `OpenAI` Chat Completions API to generate commit messages.
//! Supports GPT-4o, GPT-4o-mini, and other chat models.
//!
//! # API Reference
//!
//! Endpoint: `POST https://api.openai.com/v1/chat/completions`
//! Auth: `Authorization: Bearer <api_key>`

use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;

use super::AiProvider;
use crate::errors::AppError;

/// `OpenAI` provider — uses the Chat Completions API.
#[derive(Debug)]
pub struct OpenAiProvider {
    /// The API key for authentication
    api_key: String,
    /// The model to use (e.g., "gpt-4o")
    model: String,
    /// Reusable HTTP client
    client: reqwest::Client,
}

impl OpenAiProvider {
    /// Creates a new `OpenAI` provider with the given credentials.
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AiProvider for OpenAiProvider {
    fn name(&self) -> &'static str {
        "OpenAI"
    }

    async fn generate(&self, prompt: &str) -> Result<String> {
        let response = self
            .client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&json!({
                "model": self.model,
                "messages": [
                    {
                        "role": "user",
                        "content": prompt
                    }
                ],
                "temperature": 0.3,
                "max_tokens": 256
            }))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status().as_u16();
            // Don't dump the full response body — it may echo request details
            return Err(AppError::ProviderError {
                provider: "openai".to_string(),
                message: sanitize_api_error(status),
            }
            .into());
        }

        let body: serde_json::Value = response.json().await?;

        // Navigate the response: choices[0].message.content
        let content = body["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| AppError::ProviderError {
                provider: "openai".to_string(),
                message: "Unexpected response format — missing choices[0].message.content"
                    .to_string(),
            })?;

        Ok(content.trim().to_string())
    }
}

/// Returns a user-friendly error message without leaking API response bodies.
fn sanitize_api_error(status: u16) -> String {
    match status {
        401 => "Authentication failed. Check your API key in `git-commit-helper config`.".into(),
        403 => "Access denied. Your API key may lack permissions.".into(),
        429 => "Rate limit exceeded. Wait a moment and try again.".into(),
        500..=599 => "OpenAI server error. Try again in a few seconds.".into(),
        _ => format!("Request failed (HTTP {status}). Check your API key and network connection."),
    }
}
