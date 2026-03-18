//! Git Commit Helper library.
//!
//! This module exposes the core functionality so that integration tests
//! (in the `tests/` directory) can import and test it.
//!
//! # Crate naming
//!
//! The package is named `git-commit-helper` (with hyphens) in Cargo.toml,
//! but Rust converts hyphens to underscores for the crate name.
//! In code, import as: `use git_commit_helper::...`

pub mod ai;
pub mod config;
pub mod errors;
pub mod git;
pub mod tui;
