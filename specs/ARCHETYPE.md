# Archetype Specification

This document specifies the Archetect archetype itself — the prompts collected during
rendering, the variables available in templates, and the conditional rendering logic.

## Archetype Metadata

```yaml
# archetype.yaml
description: "Rust MCP Server using rmcp"
authors: ["Jimmie Fulton <jimmie.fulton@gmail.com>"]
languages: ["Rust"]
frameworks: ["rmcp", "tokio", "clap", "tracing"]
tags: ["mcp", "ai", "model-context-protocol", "claude", "llm"]

requires:
  archetect: "2.0.3"

components:
  gitignore: git@github.com:archetect-common/dot-gitignore.archetype.git#v1
```

## Prompts

The archetype collects the following inputs during generation:

### Identity

| Prompt | Key | Type | Default | Description |
|--------|-----|------|---------|-------------|
| Project Author | `author-full` | Text | — | Author in `Name <email>` format |
| Github Organization | `organization-name` | Text | — | GitHub org or username |
| Server Name | `server-name` | Text | — | Core name without `mcp-` prefix |
| Prefix with `mcp-`? | `prefixed` | Bool | `true` | Whether to add `mcp-` prefix |
| Server Description | `server-description` | Text | — | Description for LLM clients |

### Transport

| Prompt | Key | Type | Default | Description |
|--------|-----|------|---------|-------------|
| Transport Protocol | `protocol` | Select | `Stdio` | Transport mode |

**Protocol Options:**
- `Stdio` — Standard I/O for local clients (Claude Desktop, Claude Code)
- `StreamableHttp` — HTTP transport for remote/web deployments
- `Stdio+StreamableHttp` — Both transports, selectable via CLI subcommand

### Capabilities

| Prompt | Key | Type | Default | Description |
|--------|-----|------|---------|-------------|
| MCP Capabilities | `capabilities` | MultiSelect | `["Tools"]` | Capabilities to advertise |

**Capability Options:**
- `Tools` — Expose callable tools (always recommended)
- `Resources` — Expose read-only data resources
- `Prompts` — Expose prompt templates

### Tools

| Prompt | Key | Type | Default | Description |
|--------|-----|------|---------|-------------|
| Initial Tools | `tools` | List | `[]` | Tool names to scaffold |

Only prompted if `Tools` capability is selected. Each tool name generates a tool module
with example implementation.

### Features

| Prompt | Key | Type | Default | Description |
|--------|-----|------|---------|-------------|
| Project Features | `features` | MultiSelect | `["xtask", "configure-tui"]` | Optional features |

**Feature Options:**
- `xtask` — Cargo xtask scaffolding for build automation
- `configure-tui` — Interactive TUI for agent registration

## Template Variables

After prompts, these variables are available in all templates. The casing strategy
`CasedIdentityCasedValue(PROGRAMMING_CASES)` generates the same logical value in
multiple case patterns.

### From `server-name` (e.g., input: `"my-tool"`)

| Variable | Case | Example |
|----------|------|---------|
| `server-name` | kebab-case | `my-tool` |
| `server_name` | snake_case | `my_tool` |
| `ServerName` | PascalCase | `MyTool` |
| `serverName` | camelCase | `myTool` |
| `SERVER_NAME` | CONSTANT_CASE | `MY_TOOL` |

### From `project-name` (e.g., derived: `"mcp-my-tool"`)

| Variable | Case | Example |
|----------|------|---------|
| `project-name` | kebab-case | `mcp-my-tool` |
| `project_name` | snake_case | `mcp_my_tool` |
| `ProjectName` | PascalCase | `McpMyTool` |
| `projectName` | camelCase | `mcpMyTool` |
| `PROJECT_NAME` | CONSTANT_CASE | `MCP_MY_TOOL` |
| `project-title` | Title Case | `Mcp My Tool` |

### From `tool-name` (in tool loop, e.g., input: `"list-files"`)

| Variable | Case | Example |
|----------|------|---------|
| `tool-name` | kebab-case | `list-files` |
| `tool_name` | snake_case | `list_files` |
| `ToolName` | PascalCase | `ListFiles` |
| `toolName` | camelCase | `listFiles` |
| `TOOL_NAME` | CONSTANT_CASE | `LIST_FILES` |

### Scalar Variables

| Variable | Type | Example |
|----------|------|---------|
| `author-full` | String | `"Jimmie Fulton <jimmie@example.com>"` |
| `organization-name` | String | `"my-org"` |
| `server-description` | String | `"An MCP server for..."` |
| `protocol` | String | `"Stdio"` / `"StreamableHttp"` / `"Stdio+StreamableHttp"` |
| `prefixed` | Bool | `true` |

### Array Variables

| Variable | Type | Example |
|----------|------|---------|
| `capabilities` | Array | `["Tools", "Resources"]` |
| `features` | Array | `["xtask", "configure-tui"]` |
| `tools` | Array | `["echo", "list-files", "search"]` |

## Rendering Logic

The `archetype.rhai` script orchestrates rendering:

```rhai
let context = #{};

// ─── Identity Prompts ───────────────────────────────────────────────
context += prompt("Project Author:", "author-full", #{
    placeholder: "Your Name <your.name@example.com>",
});

context += prompt("Github Organization:", "organization-name", #{
    help: "Github Organization or Username",
});

context += prompt("Server Name:", "server-name", #{
    cases: [CasedIdentityCasedValue(PROGRAMMING_CASES)],
    placeholder: "my-tool",
    help: "Server name without mcp- prefix",
});

// Derive project-name based on prefix choice
if prompt("Prefix with `mcp-`?", #{ type: Bool, defaults_with: true, answer_key: "prefixed" }) {
    context += set("project-name", render("mcp-{{ server-name }}", context), #{
        cases: [
            CasedIdentityCasedValue(PROGRAMMING_CASES),
            FixedKeyCasedValue("project-title", TitleCase),
        ],
    });
} else {
    context += set("project-name", render("{{ server-name }}", context), #{
        cases: [
            CasedIdentityCasedValue(PROGRAMMING_CASES),
            FixedKeyCasedValue("project-title", TitleCase),
        ],
    });
}

context += prompt("Server Description:", "server-description", #{
    placeholder: "An MCP server for...",
    help: "Description shown to LLM clients in ServerInfo.instructions",
});

// ─── Transport Prompt ───────────────────────────────────────────────
context += prompt("Transport Protocol:", "protocol", #{
    type: Select(["Stdio", "StreamableHttp", "Stdio+StreamableHttp"]),
    defaults_with: "Stdio",
});

// ─── Capabilities Prompt ────────────────────────────────────────────
context += prompt("MCP Capabilities:", "capabilities", #{
    type: MultiSelect(["Tools", "Resources", "Prompts"]),
    defaults_with: ["Tools"],
});

// ─── Tools Prompt (conditional) ─────────────────────────────────────
if context.capabilities.contains("Tools") {
    context += prompt("Initial Tools:", "tools", #{
        type: List,
        help: "Tool names to scaffold (e.g., 'search', 'list-files')",
    });
}

// ─── Features Prompt ────────────────────────────────────────────────
context += prompt("Project Features:", "features", #{
    type: MultiSelect(["xtask", "configure-tui"]),
    defaults_with: ["xtask", "configure-tui"],
});

// ─── Rendering ──────────────────────────────────────────────────────

// Base structure (always rendered)
render(Directory("contents/base"), context);

// Transport-specific code
if context.protocol == "Stdio" || context.protocol == "Stdio+StreamableHttp" {
    render(Directory("contents/transport-stdio"), context);
}
if context.protocol == "StreamableHttp" || context.protocol == "Stdio+StreamableHttp" {
    render(Directory("contents/transport-http"), context);
}

// Feature-specific code
if context.features.contains("xtask") {
    render(Directory("contents/xtask"), context);
}
if context.features.contains("configure-tui") {
    render(Directory("contents/configure-tui"), context);
}

// Tool scaffolding (per tool)
for tool in context.tools {
    let tool_context = context + set("tool-name", tool, #{
        cases: [CasedIdentityCasedValue(PROGRAMMING_CASES)],
    });
    render(Directory("contents/tool"), tool_context);
}

// Gitignore component
render(Archetype("gitignore"), Path(`${context["project-name"]}`), #{
    ignore: ["IDEA", "VSCode", "Eclipse", "Claude", "Rust"]
});

// Post-generation instructions
display();
log(Info, "Your MCP server has been generated!");
display();
log(Info, "Next steps:");
display(render("  cd {{ project-name }}", context));
display("  cargo build");
display(render("  cargo run --bin {{ project-name }} -- tools", context));
display();
log(Info, "To register with Claude Desktop:");
display(render("  cargo run --bin {{ project-name }} -- configure", context));
```

## Content Directory Structure

```
contents/
├── base/                              # Always rendered
│   └── {{ project-name }}/
│       ├── Cargo.toml
│       ├── README.md
│       ├── SPECIFICATION.md
│       ├── .mcp/
│       │   └── {{ project-name }}/
│       │       └── config.toml.example
│       └── crates/
│           ├── {{ project-name }}-bin/
│           │   ├── Cargo.toml
│           │   └── src/
│           │       ├── main.rs
│           │       ├── cli.rs
│           │       ├── logging.rs
│           │       └── transport/
│           │           └── mod.rs
│           └── {{ project-name }}-core/
│               ├── Cargo.toml
│               └── src/
│                   ├── lib.rs
│                   ├── server.rs
│                   ├── config.rs
│                   ├── error.rs
│                   └── tools/
│                       └── mod.rs
│
├── transport-stdio/                   # If Stdio or Stdio+StreamableHttp
│   └── {{ project-name }}/
│       └── crates/{{ project-name }}-bin/src/transport/
│           └── stdio.rs
│
├── transport-http/                    # If StreamableHttp or Stdio+StreamableHttp
│   └── {{ project-name }}/
│       └── crates/{{ project-name }}-bin/src/transport/
│           └── http.rs
│
├── xtask/                             # If xtask feature
│   └── {{ project-name }}/
│       ├── .cargo/
│       │   └── config.toml
│       └── xtask/
│           ├── Cargo.toml
│           └── src/
│               └── main.rs
│
├── configure-tui/                     # If configure-tui feature
│   └── {{ project-name }}/
│       └── crates/{{ project-name }}-core/src/
│           └── registration/
│               ├── mod.rs
│               ├── manager.rs
│               └── tui.rs
│
└── tool/                              # Per-tool (rendered for each tool in tools list)
    └── {{ project-name }}/
        └── crates/{{ project-name }}-core/src/tools/
            └── {{ tool_name }}.rs
```

## Template Syntax Examples

### Conditional Content

```jinja2
{% if capabilities is containing("Resources") %}
use crate::resources;
{% endif %}

{% if protocol == "Stdio+StreamableHttp" %}
    Commands::Stdio { .. } => transport::run_stdio(server).await,
    Commands::Serve { port, host, cors } => transport::run_http(server, &host, port, cors).await,
{% elif protocol == "Stdio" %}
    // Only stdio transport available
    transport::run_stdio(server).await
{% else %}
    // Only HTTP transport available
    transport::run_http(server, &host, port, cors).await
{% endif %}
```

### Loops

```jinja2
// In tools/mod.rs
{% for tool in tools %}
mod {{ tool_name }};
pub use {{ tool_name }}::*;
{% endfor %}
```

### Case Usage

```jinja2
# {{ project-title }}

{{ server-description }}

## Installation

```bash
cargo install --path crates/{{ project-name }}-bin
```

## Usage

```rust
use {{ project_name }}_core::{{ ServerName }}Server;

let server = {{ ServerName }}Server::new(config)?;
```

Environment variable prefix: `{{ PROJECT_NAME }}_`
```

## Answer Files

Users can provide answers via YAML files to skip prompts:

```yaml
# answers.yaml
author-full: "Jimmie Fulton <jimmie@example.com>"
organization-name: "my-org"
server-name: "photo-tools"
prefixed: true
server-description: "MCP server for photo management"
protocol: "Stdio"
capabilities:
  - Tools
tools:
  - list-albums
  - get-photo
  - set-rating
features:
  - xtask
  - configure-tui
```

```bash
archetect render --answer-file answers.yaml /path/to/archetype
```

## See Also

- [OVERVIEW.md](OVERVIEW.md) — Design philosophy and rmcp rationale
- [CLI.md](CLI.md) — Generated CLI structure
- [PROJECT_STRUCTURE.md](PROJECT_STRUCTURE.md) — Generated file layout
