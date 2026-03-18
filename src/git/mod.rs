//! Git operations — diff extraction, hook management, and commit history.
//!
//! This module wraps git CLI commands into Rust functions.
//! We shell out to `git` rather than using libgit2 because:
//! 1. Simpler — no C library dependency
//! 2. Matches exactly what the user sees when they run git
//! 3. The operations we need are simple (diff, log, config)

pub mod diff;
pub mod history;
pub mod hooks;
