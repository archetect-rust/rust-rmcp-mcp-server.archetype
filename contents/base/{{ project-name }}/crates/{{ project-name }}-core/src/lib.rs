//! {{ project-title }} - Core Library
//!
//! {{ server-description }}
//!
//! This crate contains the server implementation, tool definitions,
//! and supporting infrastructure.

#![deny(clippy::print_stdout)]

pub mod config;
pub mod error;
{% if has_configure_tui %}
pub mod registration;
{% endif %}
pub mod server;
pub mod status;
{% if has_tools %}
pub mod testing;
pub mod tools;
{% endif %}

pub use config::ServerConfig;
pub use error::{Result, ServerError};
pub use server::{{ ServerName }}Server;
