//! {{ project-title }} - MCP Server Binary
//!
//! {{ server-description }}

#![deny(clippy::print_stdout)]

mod cli;
mod logging;
mod transport;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging first (before any tracing calls)
    logging::init(cli.verbose, cli.quiet, cli.log_format.clone());

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "Starting {{ project-name }}"
    );

    // Load configuration
    let config = {{ project_name }}_core::config::load()?;

    // Create the server
    let server = {{ project_name }}_core::{{ ServerName }}Server::new(config.clone())?;

    // Run the appropriate command
    match cli.command {
{% if has_stdio %}
        Commands::Stdio => {
            transport::run_stdio(server).await
        }
{% endif %}
{% if has_http %}
        Commands::Serve { port, host, cors } => {
            transport::run_http(server, &host, port, cors).await
        }
{% endif %}
{% if has_configure_tui %}
        Commands::Configure { simple, enhanced, cli: cli_mode } => {
            {{ project_name }}_core::registration::configure(simple, enhanced, cli_mode).await
        }
{% endif %}
        Commands::Status { detailed, format } => {
            let fmt = match format {
                cli::OutputFormat::Text => {{ project_name }}_core::status::OutputFormat::Text,
                cli::OutputFormat::Json => {{ project_name }}_core::status::OutputFormat::Json,
            };
            {{ project_name }}_core::status::show(detailed, fmt)
        }
{% if has_tools %}
        Commands::Tools { format, verbose } => {
            let fmt = match format {
                cli::OutputFormat::Text => {{ project_name }}_core::tools::OutputFormat::Text,
                cli::OutputFormat::Json => {{ project_name }}_core::tools::OutputFormat::Json,
            };
            {{ project_name }}_core::tools::list_tools(&server, fmt, verbose)
        }
        Commands::Test { tool, verbose } => {
            {{ project_name }}_core::testing::run(&server, tool, verbose).await
        }
{% endif %}
    }
}
