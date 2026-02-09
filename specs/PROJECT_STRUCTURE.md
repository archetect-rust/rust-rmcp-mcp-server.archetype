# Project Structure Specification

This document specifies the generated project layout for MCP servers created by this
archetype. The structure follows Rust workspace conventions with a binary/library split
for testability and reusability.

## Design Principles

1. **Workspace organization.** The project is a Cargo workspace with multiple crates,
   enabling clear separation of concerns and independent versioning.

2. **Binary/core split.** CLI and transport code live in the binary crate; server logic
   lives in the core library. This allows the core to be tested and reused independently.

3. **Workspace dependency management.** All dependency versions are declared at the workspace
   level, ensuring consistency across crates.

4. **Convention over configuration.** File names and module organization follow predictable
   patterns that work across all generated servers.

## Generated Structure

For a server named `my-mcp`:

```
my-mcp/
├── Cargo.toml                      # Workspace root
├── README.md                       # Project documentation
├── SPECIFICATION.md                # Domain-specific specification (placeholder)
├── .gitignore                      # Git ignore rules
│
├── crates/
│   ├── my-mcp-bin/                 # Binary crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs             # Entry point
│   │       ├── cli.rs              # CLI definition
│   │       ├── logging.rs          # Tracing setup
│   │       └── transport/          # Transport implementations
│   │           ├── mod.rs
│   │           ├── stdio.rs        # (if stdio enabled)
│   │           └── http.rs         # (if http enabled)
│   │
│   └── my-mcp-core/                # Library crate
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs              # Public API
│           ├── server.rs           # Server struct, #[tool_handler]
│           ├── config.rs           # Configuration types
│           ├── error.rs            # Error types
│           ├── registration.rs     # Registration manager
│           └── tools/              # Tool implementations
│               ├── mod.rs
│               └── example.rs      # Example tool
│
├── .cargo/                         # (if xtask)
│   └── config.toml                 # Cargo aliases
│
├── xtask/                          # (if xtask)
│   ├── Cargo.toml
│   └── src/
│       └── main.rs                 # Build automation
│
└── .mcp/                           # MCP configuration directory
    └── my-mcp/
        └── config.toml.example     # Example configuration
```

## Workspace Root (`Cargo.toml`)

```toml
[workspace]
resolver = "2"
members = ["crates/*", "xtask"]
default-members = ["crates/my-mcp-bin"]

[workspace.package]
edition = "2024"
license = "MIT"
version = "0.1.0"
authors = ["{{ author_full }}"]
repository = "https://github.com/{{ organization-name }}/my-mcp"

[workspace.dependencies]
# Internal crates
my-mcp-core = { path = "crates/my-mcp-core", version = "0.1.0" }

# MCP SDK
rmcp = { version = "0.8", features = ["server", "transport-io"] }

# Async runtime
tokio = { version = "1", features = ["full"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"
schemars = "0.8"

# Configuration
figment = { version = "0.10", features = ["toml", "env"] }
toml = "0.8"
dirs = "5"

# Error handling
anyhow = "1"
thiserror = "2"

# CLI
clap = { version = "4", features = ["cargo", "derive", "env", "string"] }

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }

# TUI (for configure command)
ratatui = "0.29"
crossterm = "0.28"

# HTTP transport (optional)
axum = { version = "0.7", optional = true }
tower = { version = "0.5", optional = true }
tower-http = { version = "0.6", features = ["cors"], optional = true }
```

## Binary Crate

### `crates/my-mcp-bin/Cargo.toml`

```toml
[package]
name = "my-mcp"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true
publish = false

[[bin]]
name = "my-mcp"
path = "src/main.rs"

[dependencies]
my-mcp-core.workspace = true
rmcp.workspace = true
tokio.workspace = true
clap.workspace = true
tracing.workspace = true
tracing-subscriber.workspace = true
anyhow.workspace = true

# TUI dependencies
ratatui.workspace = true
crossterm.workspace = true

[features]
default = ["stdio-transport"]
stdio-transport = ["rmcp/transport-io"]
http-transport = [
    "rmcp/transport-streamable-http-server",
    "axum",
    "tower",
    "tower-http",
]
full = ["stdio-transport", "http-transport"]
```

### `src/main.rs`

```rust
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

    // Initialize logging first
    logging::init(cli.verbose, cli.quiet, cli.log_format.clone());

    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "Starting my-mcp"
    );

    // Load configuration
    let config = my_mcp_core::config::load()?;

    // Create the server
    let server = my_mcp_core::MyMcpServer::new(config)?;

    // Run the appropriate command
    match cli.command {
        Commands::Stdio { .. } => {
            transport::run_stdio(server).await
        }
        #[cfg(feature = "http-transport")]
        Commands::Serve { port, host, cors } => {
            transport::run_http(server, &host, port, cors).await
        }
        Commands::Configure { simple, enhanced, cli: cli_mode } => {
            my_mcp_core::registration::configure(simple, enhanced, cli_mode).await
        }
        Commands::Status { detailed, format } => {
            my_mcp_core::registration::status(detailed, format).await
        }
        Commands::Tools { format, verbose } => {
            my_mcp_core::tools::list(server, format, verbose)
        }
        Commands::Test { tool, verbose } => {
            my_mcp_core::testing::run(server, tool, verbose).await
        }
    }
}
```

### `src/cli.rs`

See [CLI.md](CLI.md) for the full CLI specification.

### `src/logging.rs`

See [LOGGING.md](LOGGING.md) for the logging implementation.

### `src/transport/mod.rs`

```rust
#[cfg(feature = "stdio-transport")]
mod stdio;
#[cfg(feature = "stdio-transport")]
pub use stdio::run_stdio;

#[cfg(feature = "http-transport")]
mod http;
#[cfg(feature = "http-transport")]
pub use http::run_http;
```

## Library Crate

### `crates/my-mcp-core/Cargo.toml`

```toml
[package]
name = "my-mcp-core"
version.workspace = true
edition.workspace = true
license.workspace = true
authors.workspace = true

[dependencies]
rmcp.workspace = true
tokio.workspace = true
serde.workspace = true
serde_json.workspace = true
schemars.workspace = true
figment.workspace = true
toml.workspace = true
dirs.workspace = true
thiserror.workspace = true
tracing.workspace = true

# TUI for configure
ratatui.workspace = true
crossterm.workspace = true

[dev-dependencies]
tokio = { workspace = true, features = ["test-util"] }
```

### `src/lib.rs`

```rust
//! My MCP Server - Core Library
//!
//! This crate contains the server implementation, tool definitions,
//! and supporting infrastructure for the my-mcp MCP server.

#![deny(clippy::print_stdout)]

pub mod config;
pub mod error;
pub mod registration;
pub mod server;
pub mod testing;
pub mod tools;

pub use error::{Result, ServerError};
pub use server::MyMcpServer;
```

### `src/server.rs`

```rust
use rmcp::{
    ServerHandler, model::*,
    tool, tool_handler, tool_router,
    handler::server::tool::ToolRouter,
};
use std::sync::Arc;

use crate::config::ServerConfig;
use crate::error::ServerError;

/// The MCP server implementation.
#[derive(Clone)]
pub struct MyMcpServer {
    config: Arc<ServerConfig>,
    tool_router: ToolRouter<Self>,
}

impl MyMcpServer {
    /// Creates a new server instance with the given configuration.
    pub fn new(config: ServerConfig) -> Result<Self, ServerError> {
        config.validate()?;
        Ok(Self {
            config: Arc::new(config),
            tool_router: Self::tool_router(),
        })
    }

    /// Returns the server configuration.
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }
}

#[tool_router]
impl MyMcpServer {
    #[tool(description = "Echoes the input message back to the caller")]
    async fn echo(
        &self,
        #[tool(param, description = "The message to echo")]
        message: String,
    ) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![Content::text(message)]))
    }
}

#[tool_handler]
impl ServerHandler for MyMcpServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(self.config.server.instructions.clone()),
        }
    }
}
```

### `src/config.rs`

See [CONFIGURATION.md](CONFIGURATION.md) for the configuration implementation.

### `src/error.rs`

See [ERROR_HANDLING.md](ERROR_HANDLING.md) for the error implementation.

### `src/registration.rs`

See [INSTALLATION.md](INSTALLATION.md) for the registration implementation.

### `src/tools/mod.rs`

```rust
//! Tool implementations for the MCP server.

mod example;

pub use example::*;

use crate::MyMcpServer;
use crate::cli::OutputFormat;

/// Lists all available tools.
pub fn list(server: MyMcpServer, format: OutputFormat, verbose: bool) -> anyhow::Result<()> {
    let tools = server.tool_router.list_tools();

    match format {
        OutputFormat::Text => {
            println!("Available Tools:\n");
            for tool in tools {
                println!("  {}", tool.name);
                println!("    {}", tool.description);
                if verbose {
                    println!("    Schema: {}", serde_json::to_string_pretty(&tool.input_schema)?);
                }
                println!();
            }
        }
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&tools)?);
        }
    }

    Ok(())
}
```

### `src/tools/example.rs`

```rust
//! Example tool demonstrating the aggregate parameter pattern.

use schemars::JsonSchema;
use serde::Deserialize;

/// Request for the greet tool.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct GreetRequest {
    /// The name of the person to greet
    pub name: String,

    /// Optional greeting style
    #[serde(default)]
    pub style: GreetStyle,
}

/// Style of greeting.
#[derive(Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GreetStyle {
    #[default]
    Friendly,
    Formal,
    Casual,
}
```

### `src/testing.rs`

See [TESTING.md](TESTING.md) for the testing implementation.

## XTask Crate (Optional)

### `xtask/Cargo.toml`

```toml
[package]
name = "xtask"
version = "0.1.0"
edition = "2024"
publish = false

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive"] }
```

### `xtask/src/main.rs`

```rust
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::Command;

#[derive(Parser)]
#[command(name = "xtask")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install the binary to ~/.cargo/bin
    Install,

    /// Run the server with arguments
    Run {
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Run tests
    Test {
        /// Run only unit tests
        #[arg(long)]
        unit: bool,

        /// Run only integration tests
        #[arg(long)]
        integration: bool,
    },

    /// Build release binary
    Build {
        /// Build with all features
        #[arg(long)]
        full: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Install => {
            cargo(&["install", "--path", "crates/my-mcp-bin"])?;
        }
        Commands::Run { args } => {
            let mut cmd_args = vec!["run", "--package", "my-mcp", "--"];
            cmd_args.extend(args.iter().map(|s| s.as_str()));
            cargo(&cmd_args)?;
        }
        Commands::Test { unit, integration } => {
            if unit || !integration {
                cargo(&["test", "--lib"])?;
            }
            if integration || !unit {
                cargo(&["test", "--test", "*"])?;
            }
        }
        Commands::Build { full } => {
            let mut args = vec!["build", "--release"];
            if full {
                args.push("--features=full");
            }
            cargo(&args)?;
        }
    }

    Ok(())
}

fn cargo(args: &[&str]) -> Result<()> {
    let status = Command::new("cargo")
        .args(args)
        .status()?;

    if !status.success() {
        anyhow::bail!("cargo command failed");
    }

    Ok(())
}
```

### `.cargo/config.toml`

```toml
[alias]
xtask = "run --manifest-path ./xtask/Cargo.toml --"
```

## Supporting Files

### `README.md`

```markdown
# my-mcp

{{ server-description }}

## Installation

### From Source

```bash
cargo install --path crates/my-mcp-bin
```

### Register with Claude Desktop

```bash
my-mcp configure
```

Or manually add to `~/.claude.json`:

```json
{
  "mcpServers": {
    "my-mcp": {
      "command": "my-mcp",
      "args": ["stdio"]
    }
  }
}
```

## Usage

### Available Tools

```bash
my-mcp tools
```

### Test Tools

```bash
my-mcp test
```

## Development

### Run Locally

```bash
cargo xtask run stdio
```

### Run Tests

```bash
cargo xtask test
```

## Configuration

See `.mcp/my-mcp/config.toml.example` for configuration options.

## License

MIT
```

### `.gitignore`

```gitignore
# Cargo
/target/
Cargo.lock

# IDE
.idea/
.vscode/
*.swp
*.swo

# Local configuration
*.local.toml
*.local.json

# Environment
.env
.env.local

# macOS
.DS_Store
```

### `SPECIFICATION.md`

```markdown
# my-mcp Specification

This document describes the domain-specific behavior of my-mcp.

## Overview

TODO: Describe what this MCP server does.

## Tools

TODO: Document each tool's purpose and parameters.

## Configuration

TODO: Document any domain-specific configuration.
```

## Naming Conventions

| Item | Convention | Example |
|------|------------|---------|
| Workspace | `kebab-case` | `my-mcp` |
| Binary crate | `{name}-bin` | `my-mcp-bin` |
| Core crate | `{name}-core` | `my-mcp-core` |
| Binary name | `{name}` | `my-mcp` |
| Rust modules | `snake_case` | `my_mcp_core` |
| Config files | `kebab-case` | `config.toml` |
| Env vars | `SCREAMING_SNAKE_CASE` | `MCP_MY_MCP_*` |

## See Also

- [ARCHETYPE.md](ARCHETYPE.md) — Archetype prompts and content directory structure
- [CLI.md](CLI.md) — Command-line interface
- [CONFIGURATION.md](CONFIGURATION.md) — Configuration system
- [TOOLS.md](TOOLS.md) — Tool implementations
