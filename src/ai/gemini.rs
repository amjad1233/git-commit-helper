//! Google Gemini provider implementation.
//!
//! Calls the Gemini `generateContent` API to generate commit messages.
//! Supports Gemini 2.0 Flash, Pro, and other models.
//!
//! # API Reference
//!
//! Endpoint: `POST https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent`
//! Auth: `x-goog-api-key` header

use anyhow::Result;
use async_trait::async_trait;
use serde_json::json;

use super::AiProvider;
use crate::errors::AppError;

/// Google Gemini provider — uses the `generateContent` API.
#[derive(Debug)]
pub struct GeminiProvider {
    /// The API key for authentication
    api_key: String,
    /// The model to use (e.g., "gemini-2.0-flash")
    model: String,
    /// Reusable HTTP client
    client: reqwest::Client,
}

impl GeminiProvider {
    /// Creates a new Gemini provider with the given credentials.
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            api_key,
            model,
            client: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AiProvider for GeminiProvider {
    fn name(&self) -> &'static str {
        "Gemini"
    }

    async fn generate(&self, prompt: &str) -> Result<String> {
        // Use header auth instead of query parameter to avoid key leaking
        // into server logs, proxy logs, and referer headers.
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            self.model
        );

        let response = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .json(&json!({
                "contents": [
                    {
                        "parts": [
                            {
                                "text": prompt
                            }
                        ]
                    }
                ],
                "generationConfig": {
                    "temperature": 0.3,
                    "maxOutputTokens": 256
                }
            }))
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            return Err(AppError::ProviderError {
                provider: "gemini".to_string(),
                message: sanitize_api_error(status.as_u16()),
            }
            .into());
        }

        let body: serde_json::Value = response.json().await?;

        // Navigate: candidates[0].content.parts[0].text
        let content = body["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| AppError::ProviderError {
                provider: "gemini".to_string(),
                message: "Unexpected response format — missing candidates[0].content.parts[0].text"
                    .to_string(),
            })?;

        Ok(content.trim().to_string())
    }
}

/// Returns a user-friendly error message without leaking API response bodies.
fn sanitize_api_error(status: u16) -> String {
    match status {
        401 => "Authentication failed. Check your API key in `git-commit-helper config`.".into(),
        403 => "Access denied. Your API key may lack permissions or be disabled.".into(),
        429 => "Rate limit exceeded. Wait a moment and try again.".into(),
        500..=599 => "Gemini server error. Try again in a few seconds.".into(),
        _ => format!("Request failed (HTTP {status}). Check your API key and network connection."),
    }
}
