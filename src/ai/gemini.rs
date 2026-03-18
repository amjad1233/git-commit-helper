//! Google Gemini provider implementation.
//!
//! Calls the Gemini `generateContent` API to generate commit messages.
//! Supports Gemini 2.0 Flash, Pro, and other models.
//!
//! # API Reference
//!
//! Endpoint: `POST https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent`
//! Auth: `?key=<api_key>` query parameter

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
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model, self.api_key
        );

        let response = self
            .client
            .post(&url)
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
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::ProviderError {
                provider: "gemini".to_string(),
                message: format!("HTTP {status}: {body}"),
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
