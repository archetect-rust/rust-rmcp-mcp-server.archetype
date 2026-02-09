# Rust rmcp MCP Server Archetype — Specification Overview

## Purpose

This archetype generates production-grade MCP (Model Context Protocol) server projects in Rust
using the official `rmcp` SDK. It encodes best practices for MCP server development — transport
wiring, tool definition patterns, error handling, logging, CLI structure, and project layout — so
that new MCP servers can be created rapidly with consistent, correct foundations.

The archetype exists to multiply capability. Every idea for extending AI assistant capabilities
becomes a 30-second render away from a compiling, functional MCP server. The architectural
boilerplate, transport wiring, error handling, tracing setup, CLI structure, and Claude Desktop
configuration are all encoded once and inherited by every generated project. Engineers focus
exclusively on domain-specific tool logic.

## Design Philosophy

This archetype is built on three principles:

**Consistency across the catalog.** Every MCP server generated from this archetype shares the
same project structure, CLI conventions, logging patterns, error handling approach, and module
organization. An engineer picking up any server from the catalog immediately recognizes the
patterns because they all originate from the same archetype.

**Best practices by default.** Getting structured tracing wired correctly through an async Rust
application, getting clap configured with proper subcommands and environment variable fallbacks,
getting the MCP initialization handshake and capability negotiation right — these are things
that are figured out once, encoded into the archetype, and never thought about again. There are
no corners to cut because the right answer is the default.

**Domain logic is the only variable.** The generated project compiles and runs a functional MCP
server out of the box. The only work remaining is implementing the actual tool logic that makes
each server unique.

## Why rmcp

The official Rust SDK (`rmcp`, crate version 0.8.x as of February 2025) is the clear choice for
the foundation of this archetype. Key factors:

- **Official SDK** under the `modelcontextprotocol` GitHub organization, maintained by Anthropic
  and the community (2.6k stars, 100+ contributors, 280+ commits).
- **Origin story**: The community crate `4t145/rmcp` was so well-designed it was merged into the
  official SDK. This is not a corporate afterthought; it's community-driven quality.
- **Proc macro ergonomics**: The `#[tool]`, `#[tool_router]`, and `#[tool_handler]` macros
  dramatically reduce boilerplate. Tool parameter schemas are auto-generated via `schemars`.
  This is a generational improvement over the `rust-mcp-sdk` approach used in the older
  archetype, which required manual `tool_box!` macro invocations, explicit `ServerHandler` trait
  implementations, and per-transport handler wrappers.
- **Transport support**: stdio, streamable HTTP, SSE, WebSocket, child process — all built in.
- **Tokio-native**: First-class async with tokio, no `async-trait` indirection.
- **Active development**: Regular releases tracking the evolving MCP specification.

### MCP Protocol Landscape (as of February 2025)

The latest MCP specification is **2025-11-25**, which introduced Tasks (long-running operations
with status tracking), Extensions (composable protocol add-ons), and authorization extensions.
Earlier 2025 releases added Elicitation (server-initiated user input), Structured tool output,
and Tool annotations (`readOnly`, `destructive`, `idempotent`).

The `rmcp` SDK currently documents protocol version 2024-11-05 in its stable release but is
actively being updated. For the purposes of this archetype, the core patterns (tools, resources,
transports, initialization) are stable across protocol versions. The archetype should track
`rmcp`'s crates.io releases and update version pins as the SDK catches up to the latest spec.

### Alternatives Considered

- **`mcpkit`** (praxiomlabs): Claims 2025-11-25 compliance, has an elegant `#[mcp_server]`
  unified macro, runtime-agnostic design with typestate connection lifecycle. However, it has
  minimal community traction (1 star) and is too new to bet on for a foundational archetype.
  Worth watching — if it matures, its ergonomics could be superior.
- **`rust-mcp-sdk`** (rust-mcp-stack): The SDK used in the older `rust-mcp-sdk-server.archetype`.
  Requires `async-trait`, manual handler wiring, `tool_box!` macro, and per-transport handler
  structs. Functional but significantly more boilerplate than `rmcp`'s macro approach.
- **`mcp-protocol-sdk`**: Low adoption (5k downloads), more verbose API surface.

## Contrast with Previous Archetype

The existing `rust-mcp-sdk-server.archetype` provides valuable lessons but has structural
overhead that `rmcp` eliminates:

| Aspect | Old (`rust-mcp-sdk`) | New (`rmcp`) |
|---|---|---|
| Tool definition | `#[mcp_tool]` on struct + manual `call()` impl | `#[tool]` on method, params from signature |
| Tool routing | `tool_box!` macro + manual match dispatch | `#[tool_router]` auto-generates routing |
| Transport handlers | Separate `StdioHandler`/`SseHandler` structs wrapping `CoreHandler` | Single `ServerHandler` impl, transport chosen at startup |
| State management | Custom `ToolContext` with `StatefulTool` trait | `&self` on tool methods, state lives in server struct |
| Handler wiring | Manual `handle_list_tools_request` / `handle_call_tool_request` | `#[tool_handler]` macro generates everything |
| Protocol types | Re-exported through `protocol.rs` facade | Direct use of `rmcp::model::*` |

The net effect is that the new archetype can achieve the same functionality with roughly 60-70%
less boilerplate code, while being more idiomatic to the `rmcp` SDK patterns that the broader
community is converging on.

## Archetype Prompts

See [ARCHETYPE.md](ARCHETYPE.md) for the complete specification of prompts, template
variables, and rendering logic.

**Summary of prompts:**

| Category | Prompts |
|----------|---------|
| Identity | `author-full`, `organization-name`, `server-name`, `prefixed`, `server-description` |
| Transport | `protocol` (Stdio, StreamableHttp, or both) |
| Capabilities | `capabilities` (Tools, Resources, Prompts) |
| Tools | `tools` (list of tool names to scaffold) |
| Features | `features` (xtask, configure-tui) |

## Generated Project Structure

Given inputs: server-name=`example`, prefixed=true, protocol=`Stdio+StreamableHttp`:

```
mcp-example/
├── Cargo.toml                          # Workspace root with dependency management
├── README.md                           # Project docs with Claude Desktop config snippet
├── SPECIFICATION.md                    # Placeholder for domain-specific specification
├── crates/
│   ├── mcp-example-bin/                # Binary crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs                 # Entrypoint: tracing init, CLI parse, server launch
│   │       └── cli.rs                  # Clap CLI definition with transport subcommands
│   └── mcp-example-core/              # Library crate (all server logic)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs                  # Public API surface
│           ├── server.rs               # Server struct, #[tool_router], #[tool_handler]
│           ├── error.rs                # Error types with McpError conversions
│           └── tools/
│               ├── mod.rs              # Tool module re-exports
│               └── example.rs          # Example tool demonstrating the full pattern
├── .cargo/config.toml                  # (if xtask) Alias configuration
├── xtask/                              # (if xtask) Build automation
│   ├── Cargo.toml
│   └── src/main.rs
└── .gitignore                          # Via archetect-common/dot-gitignore component
```

### Why a Workspace with bin/core Split

This structure is inherited from the existing archetype patterns and serves important purposes:

- **The core crate is a library.** It can be depended on by integration tests, benchmarks, and
  other tooling without pulling in the binary's CLI dependencies.
- **The bin crate is thin.** It handles CLI parsing, tracing initialization, and transport
  selection, then delegates entirely to the core crate. This keeps the binary minimal and the
  logic testable.
- **Workspace dependency management.** All dependency versions are declared once at the workspace
  level, ensuring consistency and simplifying updates.

## Key Generated Files — Design Rationale

### `Cargo.toml` (workspace root)

Workspace-level dependency declarations for all shared dependencies:

```toml
[workspace.dependencies]
mcp-example-core = { path = "crates/mcp-example-core", version = "0.1.0" }

# MCP SDK
rmcp = { version = "0.8", features = ["server", "transport-io"] }

# Async runtime
tokio = { version = "1", features = ["full"] }

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"
schemars = "0.8"

# Error handling
anyhow = "1"
thiserror = "2"

# CLI
clap = { version = "4", features = ["cargo", "derive", "env", "string"] }

# Observability
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

The `rmcp` features are conditionally extended based on the transport selection:
- Stdio: `"transport-io"`
- StreamableHttp: `"transport-streamable-http-server"`
- Both: both features included

### `server.rs` — The Core Pattern

This is the most important generated file. It establishes the idiomatic `rmcp` pattern:

```rust
use rmcp::{
    ServerHandler, model::*, schemars,
    tool, tool_handler, tool_router,
    handler::server::tool::ToolRouter,
};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct ExampleServer {
    // State accessible to all tool methods via &self
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl ExampleServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "A demonstration tool that echoes input")]
    async fn echo(
        &self,
        #[tool(param)]
        #[schemars(description = "The message to echo back")]
        message: String,
    ) -> Result<CallToolResult, ErrorData> {
        Ok(CallToolResult::success(vec![Content::text(message)]))
    }
}

#[tool_handler]
impl ServerHandler for ExampleServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder()
                .enable_tools()
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some("Example MCP Server".to_string()),
        }
    }
}
```

Key observations about this pattern:

- **`#[tool_router]`** on the impl block auto-generates a `Self::tool_router()` constructor and
  the routing table. Each `#[tool]` method is automatically registered.
- **`#[tool_handler]`** on the `ServerHandler` impl generates `handle_request` to dispatch
  `tools/list` and `tools/call` requests to the router. No manual match statement needed.
- **State lives in the struct.** Tools access shared state through `&self`. This is vastly
  simpler than the old archetype's `ToolContext` + `StatefulTool` trait approach.
- **`ErrorData`** (aliased as `McpError` in many examples) is rmcp's error type that maps
  directly to JSON-RPC error responses.

### `error.rs` — Structured Error Types

The generated error module provides domain-specific error types with conversions to `rmcp`'s
`ErrorData`:

```rust
use rmcp::model::ErrorData;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("Tool execution error: {0}")]
    ToolExecution(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<ServerError> for ErrorData {
    fn from(err: ServerError) -> Self {
        ErrorData::internal_error(err.to_string(), None)
    }
}
```

This is significantly leaner than the old archetype's error module while providing the same
categorization. The `From<ServerError> for ErrorData` conversion allows tool methods to use `?`
with domain errors that automatically convert to MCP protocol errors.

### `main.rs` — Transport Bootstrap

The binary entrypoint handles three concerns: tracing initialization, CLI parsing, and transport
selection. Critical detail: tracing output MUST go to stderr, not stdout, because stdout is the
MCP transport channel for stdio mode. The old archetype gets this right and the new one must
preserve this.

```rust
use tracing_subscriber::{EnvFilter, fmt};
use std::io::IsTerminal;

// Tracing to stderr with TTY-aware ANSI color support
let filter = EnvFilter::try_from_default_env()
    .unwrap_or_else(|_| EnvFilter::new("info"));

fmt()
    .with_ansi(std::io::stderr().is_terminal())
    .with_env_filter(filter)
    .with_target(false)
    .with_writer(std::io::stderr)
    .init();
```

### `cli.rs` — Transport Subcommands

The CLI structure adapts based on the transport selection prompt:

- **Stdio only**: Single `stdio` subcommand (or no subcommands, just run directly).
- **StreamableHttp only**: Single `serve` subcommand with `--port` flag.
- **Both**: `stdio` and `serve` subcommands.

All variants include a `test` subcommand for validating tool implementations without a transport
connection, following the pattern established in the old archetype.

### `README.md` — Claude Desktop Configuration

The generated README includes the Claude Desktop configuration snippet, since this is the
primary integration point for most MCP servers:

```json
{
  "mcpServers": {
    "{{ server-name }}": {
      "command": "/path/to/mcp-{{ server-name }}",
      "args": ["stdio"]
    }
  }
}
```

## Example Tool Pattern

The generated example tool file demonstrates the complete pattern for adding new tools:

```rust
// tools/example.rs
use rmcp::{model::*, schemars, tool};

// For tools with multiple related parameters, use an aggregate struct:
#[derive(Debug, serde::Deserialize, schemars::JsonSchema)]
pub struct GreetRequest {
    #[schemars(description = "Name of the person to greet")]
    pub name: String,
    #[schemars(description = "Optional greeting style")]
    pub style: Option<String>,
}

// The tool method is defined in the #[tool_router] impl block on the server struct.
// This file provides the supporting types. The actual #[tool] method lives in server.rs
// or can be split into separate impl blocks if the server grows large.
```

The example demonstrates both the `#[tool(param)]` pattern for simple parameters and the
`#[tool(aggr)]` pattern for aggregate structs, with clear comments explaining when to use each.

## Future Considerations

### MCP Spec Evolution

As `rmcp` adds support for newer MCP features, the archetype should incorporate:

- **Tool annotations** (`readOnly`, `destructive`, `idempotent`): These should be exposed as
  additional `#[tool]` macro attributes when `rmcp` supports them.
- **Resources**: If the `capabilities` prompt includes Resources, generate resource handler
  scaffolding following `rmcp`'s resource patterns.
- **Tasks**: For long-running operations, generate task handler scaffolding when `rmcp` exposes
  the task lifecycle from the 2025-11-25 spec.

### Archetect MCP Integration

When Archetect gains native MCP capabilities, this archetype becomes a tool that Claude can use
to generate more tools for itself — a bootstrapping loop. The archetype should be designed with
this in mind: clean, predictable prompts that an LLM can answer programmatically, and generated
output that can be validated by building and testing without human intervention.

### Composability

Consider whether this should eventually be decomposed into smaller archetypes:
- A base MCP server atom (just the transport + handler scaffold)
- Tool atoms (individual tool patterns that can be composed into a server)
- Transport atoms (add HTTP transport to an existing stdio-only server)

This would align with the Archetect atom/organism composition model discussed in prior
conversations about Archetect's MCP integration.

## First Customer: capture-one-mcp

The first project rendered from this archetype will be `capture-one-mcp`, a photography workflow
MCP server. Its prompt answers would be:

- server-name: `capture-one`
- prefixed: true → project-name: `mcp-capture-one`
- protocol: `Stdio`
- capabilities: `Tools`
- features: `xtask`

The domain-specific tools (`list_sessions`, `list_images`, `get_image_preview`, `get_exif`,
`set_rating`, `move_to_selects`, etc.) would then be implemented as the only post-generation
work, following the patterns established by the example tool in the archetype.
