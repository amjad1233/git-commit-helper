//! Tests for the configuration module.
//!
//! These tests verify that config structs serialize/deserialize correctly
//! and that default values match our expected "out of the box" experience.

use git_commit_helper::config::model::{AppConfig, OllamaConfig, OpenAiConfig};

/// The default config should use conventional commits and not auto-commit.
/// This is the safest default — users opt into auto-commit explicitly.
#[test]
fn test_default_config_has_conventional_style() {
    let config = AppConfig::default();
    assert_eq!(config.general.commit_style, "conventional");
    assert!(!config.general.auto_commit);
    assert_eq!(config.general.provider, "openai");
}

/// Config should survive a round-trip through TOML serialization.
/// This catches serde attribute issues early.
#[test]
fn test_config_roundtrip_toml() {
    let config = AppConfig::default();
    let toml_str = toml::to_string_pretty(&config).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed, config);
}

/// A fully populated config (all providers set) should round-trip correctly.
#[test]
fn test_full_config_roundtrip() {
    let config = AppConfig {
        general: git_commit_helper::config::model::GeneralConfig {
            provider: "ollama".to_string(),
            commit_style: "repo-aware".to_string(),
            auto_commit: true,
            projects: vec!["~/sites/my-app".to_string(), "~/work/frontend".to_string()],
        },
        openai: Some(OpenAiConfig {
            api_key: "sk-FAKE-TEST-KEY-DO-NOT-USE".to_string(),
            model: "gpt-4o".to_string(),
        }),
        anthropic: Some(git_commit_helper::config::model::AnthropicConfig {
            api_key: "sk-ant-FAKE-TEST-KEY-DO-NOT-USE".to_string(),
            model: "claude-sonnet-4-20250514".to_string(),
        }),
        gemini: Some(git_commit_helper::config::model::GeminiConfig {
            api_key: "FAKE-TEST-KEY-DO-NOT-USE".to_string(),
            model: "gemini-2.0-flash".to_string(),
        }),
        ollama: Some(OllamaConfig {
            host: "http://localhost:11434".to_string(),
            model: "llama3".to_string(),
        }),
    };

    let toml_str = toml::to_string_pretty(&config).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed, config);
}

/// Default config should have no provider sections configured.
#[test]
fn test_default_config_no_providers() {
    let config = AppConfig::default();
    assert!(config.openai.is_none());
    assert!(config.anthropic.is_none());
    assert!(config.gemini.is_none());
    assert!(config.ollama.is_none());
}
