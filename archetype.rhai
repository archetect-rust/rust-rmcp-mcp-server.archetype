// Rust MCP Server Archetype (rmcp)
// Generates production-grade MCP servers using the official rmcp SDK

let context = #{};

// ═══════════════════════════════════════════════════════════════════════════════
// Identity Prompts
// ═══════════════════════════════════════════════════════════════════════════════

context += prompt("Project Author:", "author-full", #{
    placeholder: "Your Name <your.name@example.com>",
});

context += prompt("Github Organization:", "organization-name", #{
    help: "Github Organization or Username for repository",
});

context += prompt("Server Name:", "server-name", #{
    cases: [CasedIdentityCasedValue(PROGRAMMING_CASES)],
    placeholder: "my-tool",
    help: "Server name without mcp- prefix (use compound names like 'my-tool')",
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

// ═══════════════════════════════════════════════════════════════════════════════
// Transport Prompt
// ═══════════════════════════════════════════════════════════════════════════════

context += prompt("Transport Protocol:", "protocol", #{
    type: Select(["Stdio", "StreamableHttp", "Stdio+StreamableHttp"]),
    defaults_with: "Stdio",
    help: "Stdio for local clients (Claude Desktop), HTTP for remote deployments",
});

// ═══════════════════════════════════════════════════════════════════════════════
// Capabilities Prompt
// ═══════════════════════════════════════════════════════════════════════════════

context += prompt("MCP Capabilities:", "capabilities", #{
    type: MultiSelect(["Tools", "Resources", "Prompts"]),
    defaults_with: ["Tools"],
    help: "Capabilities to advertise to MCP clients",
});

// ═══════════════════════════════════════════════════════════════════════════════
// Tools Prompt (conditional on Tools capability)
// ═══════════════════════════════════════════════════════════════════════════════

if context.capabilities.contains("Tools") {
    context += prompt("Initial Tools:", "tools", #{
        type: List,
        help: "Tool names to scaffold (e.g., 'search', 'list-files'). Use compound names.",
    });
} else {
    context.tools = [];
}

// ═══════════════════════════════════════════════════════════════════════════════
// Features Prompt
// ═══════════════════════════════════════════════════════════════════════════════

context += prompt("Project Features:", "features", #{
    type: MultiSelect(["xtask", "configure-tui"]),
    defaults_with: ["xtask", "configure-tui"],
    help: "Optional project features to include",
});

// ═══════════════════════════════════════════════════════════════════════════════
// Derived Context
// ═══════════════════════════════════════════════════════════════════════════════

// Set transport feature flags for templates
context.has_stdio = context.protocol == "Stdio" || context.protocol == "Stdio+StreamableHttp";
context.has_http = context.protocol == "StreamableHttp" || context.protocol == "Stdio+StreamableHttp";
context.has_both_transports = context.protocol == "Stdio+StreamableHttp";

// Set capability flags
context.has_tools = context.capabilities.contains("Tools");
context.has_resources = context.capabilities.contains("Resources");
context.has_prompts = context.capabilities.contains("Prompts");

// Set feature flags
context.has_xtask = context.features.contains("xtask");
context.has_configure_tui = context.features.contains("configure-tui");

// Pre-process tools list with all case variants for template iteration
let tools_data = [];
for tool in context.tools {
    let tool_ctx = set("tool-name", tool, #{
        cases: [CasedIdentityCasedValue(PROGRAMMING_CASES)],
    });
    tools_data.push(#{
        kebab: render("{{ tool-name }}", tool_ctx),
        snake: render("{{ tool_name }}", tool_ctx),
        pascal: render("{{ ToolName }}", tool_ctx),
        camel: render("{{ toolName }}", tool_ctx),
        screaming: render("{{ TOOL_NAME }}", tool_ctx),
    });
}
context.tools_data = tools_data;

// ═══════════════════════════════════════════════════════════════════════════════
// Rendering
// ═══════════════════════════════════════════════════════════════════════════════

// Base structure (always rendered)
render(Directory("contents/base"), context);

// Transport-specific code
if context.has_stdio {
    render(Directory("contents/transport-stdio"), context);
}
if context.has_http {
    render(Directory("contents/transport-http"), context);
}

// Feature-specific code
if context.has_xtask {
    render(Directory("contents/xtask"), context);
}
if context.has_configure_tui {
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

// ═══════════════════════════════════════════════════════════════════════════════
// Post-Generation Instructions
// ═══════════════════════════════════════════════════════════════════════════════

display();
log(Info, "Your MCP server has been generated!");
display();

log(Info, "Build and test:");
display(render("  cd {{ project-name }}", context));
display("  cargo build");
display(render("  cargo run --bin {{ project-name }} -- tools", context));
display(render("  cargo run --bin {{ project-name }} -- test", context));
display();

if context.has_configure_tui {
    log(Info, "Register with Claude Desktop:");
    display(render("  cargo run --bin {{ project-name }} -- configure", context));
    display();
}

log(Info, "Publish to GitHub:");
display("  git init -b main");
display(render("  gh repo create {{ organization-name }}/{{ project-name }} --public --source=. --remote=origin", context));
display("  git add .");
display("  git commit -m 'initial commit'");
display("  git push -u origin HEAD");
display();
