//! Registration and configuration management for AI tool integration.
//!
//! This module provides functionality to register {{ project-name }} with
//! AI tools like Claude Desktop, Claude Code, Cursor, etc.

mod manager;
mod tui;

pub use manager::{Assistant, RegistrationLevel, RegistrationManager};

use anyhow::Result;

/// Runs the interactive configuration interface.
pub async fn configure(simple: bool, enhanced: bool, cli_mode: bool) -> Result<()> {
    if cli_mode {
        // Non-interactive: just show current status
        show_cli_status()?;
    } else if enhanced {
        // Full TUI with config editing
        tui::run_enhanced().await?;
    } else {
        // Simple TUI for registration only
        tui::run_simple().await?;
    }
    Ok(())
}

fn show_cli_status() -> Result<()> {
    let manager = RegistrationManager::new()?;

    eprintln!("{{ project-name }} Registration Status");
    eprintln!();

    for assistant in Assistant::all() {
        eprintln!("{}:", assistant.display_name());
        for level in RegistrationLevel::all() {
            let registered = manager.is_registered(*assistant, *level)?;
            let marker = if registered { "[x]" } else { "[ ]" };
            let path = manager.config_path(*assistant, *level)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "(unavailable)".to_string());
            eprintln!("  {} {:8} {}", marker, level.name(), path);
        }
        eprintln!();
    }

    Ok(())
}
