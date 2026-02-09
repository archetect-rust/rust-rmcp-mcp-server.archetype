//! Command-line interface definition

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser)]
#[command(name = env!("CARGO_PKG_NAME"))]
#[command(version, about = "{{ server-description }}", long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Increase logging verbosity (can be repeated: -v, -vv, -vvv)
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Suppress all output except errors
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Log format
    #[arg(long, global = true, default_value = "auto", env = "{{ PROJECT_NAME }}_LOG_FORMAT")]
    pub log_format: LogFormat,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
{% if has_stdio %}
    /// Run the MCP server in stdio mode
    Stdio,
{% endif %}

{% if has_http %}
    /// Run the MCP server as an HTTP server
    Serve {
        /// Port to listen on
        #[arg(short, long, default_value = "3000", env = "{{ PROJECT_NAME }}_PORT")]
        port: u16,

        /// Host to bind to
        #[arg(short = 'H', long, default_value = "127.0.0.1", env = "{{ PROJECT_NAME }}_HOST")]
        host: String,

        /// Enable CORS headers for browser clients
        #[arg(long)]
        cors: bool,
    },
{% endif %}

{% if has_configure_tui %}
    /// Interactive setup for AI tool integration (Claude, Cursor, etc.)
    Configure {
        /// Use simplified TUI (registration only)
        #[arg(long)]
        simple: bool,

        /// Use full-featured TUI with config editing
        #[arg(long)]
        enhanced: bool,

        /// Non-interactive mode, print current config
        #[arg(long)]
        cli: bool,
    },
{% endif %}

    /// Show current registration and configuration status
    Status {
        /// Show all configuration values and file locations
        #[arg(long)]
        detailed: bool,

        /// Output format
        #[arg(long, default_value = "text")]
        format: OutputFormat,
    },

{% if has_tools %}
    /// List available tools with their descriptions
    Tools {
        /// Output format
        #[arg(long, default_value = "text")]
        format: OutputFormat,

        /// Include full JSON schemas for parameters
        #[arg(long)]
        verbose: bool,
    },

    /// Validate tool implementations without a transport connection
    Test {
        /// Test only the specified tool
        #[arg(long)]
        tool: Option<String>,

        /// Show detailed test output
        #[arg(long)]
        verbose: bool,
    },
{% endif %}
}

#[derive(Clone, ValueEnum)]
pub enum LogFormat {
    /// Pretty if TTY, compact otherwise
    Auto,
    /// Human-readable with colors and indentation
    Pretty,
    /// Single-line, minimal formatting
    Compact,
    /// Structured JSON for log aggregation
    Json,
}

#[derive(Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}
