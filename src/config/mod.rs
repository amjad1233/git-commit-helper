//! Configuration management.
//!
//! This module handles loading, saving, and validating the application
//! configuration stored at `~/.git-commit-helper/config.toml`.
//!
//! # Structure
//!
//! - [`model`] — Data structures that map to the TOML file
//! - [`storage`] — File I/O for reading and writing the config

pub mod model;
pub mod storage;
