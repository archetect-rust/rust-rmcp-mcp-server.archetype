# Rust MCP Server Archetype (rmcp)

![Latest Release](https://img.shields.io/github/v/release/archetect-rust/rust-rmcp-mcp.archetype?style=flat-square&label=Latest%20Release&color=blue)

An [Archetect](https://archetect.github.io/) archetype for generating production-grade
[Model Context Protocol (MCP)](https://modelcontextprotocol.io/) servers in Rust using
the official [rmcp](https://crates.io/crates/rmcp) SDK.

## Features

- **rmcp SDK** — Official Rust MCP SDK with proc macro ergonomics (`#[tool]`, `#[tool_router]`, `#[tool_handler]`)
- **Multiple Transports** — Stdio for local clients (Claude Desktop, Claude Code), HTTP for remote deployments
- **Configuration System** — Layered configuration via [figment](https://crates.io/crates/figment) (user/project/local/env/CLI)
- **Installation CLI** — Interactive `configure` command for registering with Claude Desktop, Cursor, etc.
- **Structured Logging** — [tracing](https://crates.io/crates/tracing) with TTY-aware formatting, JSON output support
- **CLI Framework** — [clap](https://crates.io/crates/clap) with subcommands, env var fallbacks
- **Workspace Structure** — Binary/core split for testability and library reuse
- **Build Automation** — Optional xtask scaffolding

## Rendering

```sh
archetect render git@github.com:archetect-rust/rust-rmcp-mcp.archetype.git
```

Or from a local clone:

```sh
archetect render /path/to/rust-rmcp-mcp.archetype
```

## Prompts

| Prompt | Type | Description |
|--------|------|-------------|
| Project Author | Text | Author name and email |
| Github Organization | Text | GitHub org or username for repository |
| Server Name | Text | Core server name (e.g., `my-tool`) |
| Prefix with `mcp-`? | Bool | Whether to prefix project name with `mcp-` |
| Server Description | Text | Description shown to LLM clients |
| Transport Protocol | Select | Stdio, StreamableHttp, or both |
| MCP Capabilities | MultiSelect | Tools, Resources, Prompts |
| Initial Tools | List | Tool names to scaffold |
| Project Features | MultiSelect | xtask, configure-tui |

## Generated Structure

```
mcp-my-tool/
├── Cargo.toml                      # Workspace with dependency management
├── README.md                       # Project docs with Claude Desktop config
├── crates/
│   ├── mcp-my-tool-bin/            # Binary: CLI, logging, transport
│   │   └── src/
│   │       ├── main.rs
│   │       ├── cli.rs
│   │       └── transport/
│   └── mcp-my-tool-core/           # Library: server, tools, config
│       └── src/
│           ├── lib.rs
│           ├── server.rs
│           ├── config.rs
│           ├── error.rs
│           └── tools/
├── xtask/                          # (optional) Build automation
└── .mcp/mcp-my-tool/               # MCP configuration directory
```

## Documentation

See the [specs/](specs/) directory for detailed specifications:

- [OVERVIEW.md](specs/OVERVIEW.md) — Vision and design philosophy
- [CLI.md](specs/CLI.md) — Command-line interface
- [CONFIGURATION.md](specs/CONFIGURATION.md) — Figment-based configuration system
- [INSTALLATION.md](specs/INSTALLATION.md) — Agent registration (Claude, Cursor, etc.)
- [LOGGING.md](specs/LOGGING.md) — Tracing setup
- [TOOLS.md](specs/TOOLS.md) — Tool implementation patterns
- [TRANSPORT.md](specs/TRANSPORT.md) — Transport layer
- [ERROR_HANDLING.md](specs/ERROR_HANDLING.md) — Error types
- [PROJECT_STRUCTURE.md](specs/PROJECT_STRUCTURE.md) — Generated layout
- [TESTING.md](specs/TESTING.md) — Testing strategies

## License

MIT
