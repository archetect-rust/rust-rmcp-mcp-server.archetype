//! {{ tool-name }} tool implementation.
//!
//! This module provides the `{{ tool-name }}` tool which can be called by MCP clients.

use rmcp::model::{CallToolResult, Content, TextContent};
use rmcp::tool;
use schemars::JsonSchema;
use serde::Deserialize;

/// Input parameters for the {{ tool-name }} tool.
///
/// Define your tool's input parameters here. These will be automatically
/// validated and documented in the tool's JSON schema.
#[derive(Debug, Deserialize, JsonSchema)]
pub struct {{ ToolName }}Input {
    /// Example required parameter
    pub message: String,

    /// Example optional parameter with default
    #[serde(default)]
    pub verbose: bool,
}

/// {{ tool-name }} - TODO: Add description
///
/// Provide a detailed description of what this tool does. This description
/// will be shown to LLM clients to help them understand when to use this tool.
#[tool(
    name = "{{ tool-name }}",
    description = "TODO: Describe what {{ tool-name }} does"
)]
pub async fn {{ tool_name }}(
    #[tool(aggr)] input: {{ ToolName }}Input,
) -> CallToolResult {
    // TODO: Implement your tool logic here

    let result = if input.verbose {
        format!("{{ tool-name }} received: {} (verbose mode)", input.message)
    } else {
        format!("{{ tool-name }} received: {}", input.message)
    };

    Ok(vec![Content::Text(TextContent::new(result))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_{{ tool_name }}_basic() {
        let input = {{ ToolName }}Input {
            message: "hello".to_string(),
            verbose: false,
        };

        let result = {{ tool_name }}(input).await;
        assert!(result.is_ok());

        let contents = result.unwrap();
        assert_eq!(contents.len(), 1);
    }

    #[tokio::test]
    async fn test_{{ tool_name }}_verbose() {
        let input = {{ ToolName }}Input {
            message: "hello".to_string(),
            verbose: true,
        };

        let result = {{ tool_name }}(input).await;
        assert!(result.is_ok());

        let contents = result.unwrap();
        assert_eq!(contents.len(), 1);

        if let Content::Text(text) = &contents[0] {
            assert!(text.text.contains("verbose"));
        } else {
            panic!("Expected text content");
        }
    }
}
