//! Config file I/O — loading and saving the TOML configuration.
//!
//! The config lives at `~/.git-commit-helper/config.toml`.
//! This module handles finding that path, reading, and writing.
//!
//! # File Location
//!
//! The config directory is determined by the user's home directory:
//! - macOS: `/Users/<name>/.git-commit-helper/config.toml`
//! - Linux: `/home/<name>/.git-commit-helper/config.toml`

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use anyhow::{Context, Result};

use super::model::AppConfig;
use crate::errors::AppError;

/// Returns the path to the config directory: `~/.git-commit-helper/`
///
/// Creates the directory if it doesn't exist yet.
///
/// # Errors
///
/// Returns an error if the home directory cannot be determined or the
/// config directory cannot be created.
pub fn config_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Could not determine home directory")?;
    let dir = home.join(".git-commit-helper");
    if !dir.exists() {
        fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create config directory: {}", dir.display()))?;

        // Restrict directory to owner-only (0700) — it contains API keys.
        #[cfg(unix)]
        {
            let permissions = fs::Permissions::from_mode(0o700);
            fs::set_permissions(&dir, permissions).with_context(|| {
                format!("Failed to set secure permissions on {}", dir.display())
            })?;
        }
    }
    Ok(dir)
}

/// Returns the path to the config file: `~/.git-commit-helper/config.toml`
///
/// # Errors
///
/// Returns an error if the config directory cannot be resolved.
pub fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

/// Loads the configuration from disk.
///
/// # Errors
///
/// - [`AppError::ConfigNotFound`] if the file doesn't exist
/// - [`AppError::ConfigParseError`] if the TOML is malformed
pub fn load_config() -> Result<AppConfig> {
    let path = config_path()?;
    if !path.exists() {
        return Err(AppError::ConfigNotFound.into());
    }

    // Check permissions on load — warn and fix if the file is world-readable.
    // This catches cases where the file was created before we added permission hardening.
    #[cfg(unix)]
    {
        if let Ok(metadata) = fs::metadata(&path) {
            let mode = metadata.permissions().mode();
            if mode & 0o077 != 0 {
                eprintln!(
                    "  WARNING: Config file has insecure permissions ({:o}). Fixing to 600.",
                    mode & 0o777
                );
                let secure = fs::Permissions::from_mode(0o600);
                let _ = fs::set_permissions(&path, secure);
            }
        }
    }

    let contents = fs::read_to_string(&path)
        .with_context(|| format!("Failed to read config file: {}", path.display()))?;
    let config: AppConfig =
        toml::from_str(&contents).map_err(|e| AppError::ConfigParseError(e.to_string()))?;
    Ok(config)
}

/// Saves the configuration to disk.
///
/// Creates the config directory if it doesn't exist.
/// Overwrites the existing config file completely.
///
/// # Errors
///
/// Returns an error if the config cannot be serialized or written to disk.
pub fn save_config(config: &AppConfig) -> Result<()> {
    let path = config_path()?;
    let contents = toml::to_string_pretty(config).context("Failed to serialize config to TOML")?;
    fs::write(&path, contents)
        .with_context(|| format!("Failed to write config file: {}", path.display()))?;

    // Restrict permissions to owner-only (0600) since the file contains API keys.
    // Without this, other users on the system could read your keys.
    #[cfg(unix)]
    {
        let permissions = fs::Permissions::from_mode(0o600);
        fs::set_permissions(&path, permissions)
            .with_context(|| format!("Failed to set secure permissions on {}", path.display()))?;
    }

    Ok(())
}
