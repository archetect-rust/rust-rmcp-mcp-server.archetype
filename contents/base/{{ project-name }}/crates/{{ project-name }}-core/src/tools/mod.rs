//! Tool implementations and utilities
//!
//! This module contains all MCP tool implementations for {{ project-name }}.
{% if has_tools %}
use crate::{{ ServerName }}Server;
use anyhow::Result;
use rmcp::tool_router;
{% for tool in tools_data %}
mod {{ tool.snake }};
pub use {{ tool.snake }}::*;
{% endfor %}

/// Tool router combining all tool implementations.
///
/// This router is used by the server to dispatch tool calls to the
/// appropriate handler functions.
#[tool_router]
impl {{ ServerName }}Server {
{% for tool in tools_data %}
    #[tool_handler]
    async fn handle_{{ tool.snake }}(
        &self,
        input: {{ tool.pascal }}Input,
    ) -> rmcp::model::CallToolResult {
        {{ tool.snake }}(input).await
    }
{% endfor %}
}

/// Output format for tool listing.
#[derive(Clone, Copy, Debug, Default)]
pub enum OutputFormat {
    #[default]
    Text,
    Json,
}

/// Lists all available tools.
pub fn list_tools(server: &{{ ServerName }}Server, format: impl Into<OutputFormat>, verbose: bool) -> Result<()> {
    let format = format.into();
    let _info = server.get_info();

    let tools = vec![
{% for tool in tools_data %}
        ToolInfo {
            name: "{{ tool.kebab }}".to_string(),
            description: "TODO: Add description for {{ tool.kebab }}".to_string(),
        },
{% endfor %}
    ];

    match format {
        OutputFormat::Text => {
            eprintln!("Available Tools:");
            eprintln!();
            for tool in &tools {
                eprintln!("  {}", tool.name);
                eprintln!("    {}", tool.description);
                if verbose {
                    eprintln!("    (use --format json for full schema)");
                }
                eprintln!();
            }
        }
        OutputFormat::Json => {
            let output = serde_json::json!({
                "tools": tools,
            });
            eprintln!("{}", serde_json::to_string_pretty(&output)?);
        }
    }

    Ok(())
}

#[derive(serde::Serialize)]
struct ToolInfo {
    name: String,
    description: String,
}
{% else %}
// Tools capability not enabled
{% endif %}
