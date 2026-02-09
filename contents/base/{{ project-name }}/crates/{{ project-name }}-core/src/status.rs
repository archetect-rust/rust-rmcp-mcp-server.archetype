//! Status display functionality

use crate::config::{config_paths, load};
use anyhow::Result;

/// Output format for status display.
#[derive(Clone, Copy, Debug, Default)]
pub enum OutputFormat {
    #[default]
    Text,
    Json,
}

/// Shows current configuration status.
pub fn show(detailed: bool, format: impl Into<OutputFormat>) -> Result<()> {
    let format = format.into();
    let config = load().ok();
    let paths = config_paths();

    match format {
        OutputFormat::Text => show_text(config.as_ref(), &paths, detailed),
        OutputFormat::Json => show_json(config.as_ref(), &paths, detailed),
    }
}

fn show_text(
    config: Option<&crate::config::ServerConfig>,
    paths: &crate::config::ConfigPaths,
    detailed: bool,
) -> Result<()> {
    eprintln!("{{ project-name }} v{}", env!("CARGO_PKG_VERSION"));
    eprintln!();

    eprintln!("Configuration Files:");
    if let Some(ref p) = paths.user_config {
        let exists = if p.exists() { "(exists)" } else { "(not found)" };
        eprintln!("  User:    {} {}", p.display(), exists);
    }
    if let Some(ref p) = paths.project_config {
        let exists = if p.exists() { "(exists)" } else { "(not found)" };
        eprintln!("  Project: {} {}", p.display(), exists);
    }
    if let Some(ref p) = paths.local_config {
        let exists = if p.exists() { "(exists)" } else { "(not found)" };
        eprintln!("  Local:   {} {}", p.display(), exists);
    }
    eprintln!();

    if let Some(cfg) = config {
        eprintln!("Active Configuration:");
        eprintln!("  server.name: {}", cfg.server.name);
        eprintln!("  server.version: {}", cfg.server.version);
        eprintln!("  settings.max_results: {}", cfg.settings.max_results);
        eprintln!("  settings.timeout_secs: {}", cfg.settings.timeout_secs);
        eprintln!("  logging.level: {}", cfg.logging.level);

        if detailed {
            eprintln!();
            eprintln!("Server Instructions:");
            eprintln!("  {}", cfg.server.instructions);
        }
    } else {
        eprintln!("Configuration: Unable to load (using defaults)");
    }

    Ok(())
}

fn show_json(
    config: Option<&crate::config::ServerConfig>,
    paths: &crate::config::ConfigPaths,
    _detailed: bool,
) -> Result<()> {
    let status = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "paths": {
            "user": paths.user_config.as_ref().map(|p| p.display().to_string()),
            "project": paths.project_config.as_ref().map(|p| p.display().to_string()),
            "local": paths.local_config.as_ref().map(|p| p.display().to_string()),
        },
        "config": config,
    });

    // Use eprintln for JSON output too, keeping stdout clean for protocol
    eprintln!("{}", serde_json::to_string_pretty(&status)?);
    Ok(())
}
