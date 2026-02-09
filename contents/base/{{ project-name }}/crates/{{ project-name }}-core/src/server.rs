//! MCP Server implementation

use rmcp::{
    ServerHandler,
    model::*,
    tool_handler,
{% if has_tools %}
    tool, tool_router,
    handler::server::tool::ToolRouter,
{% endif %}
};
use std::sync::Arc;

use crate::config::ServerConfig;
use crate::error::ServerError;

/// The {{ project-title }} MCP server.
#[derive(Clone)]
pub struct {{ ServerName }}Server {
    config: Arc<ServerConfig>,
{% if has_tools %}
    tool_router: ToolRouter<Self>,
{% endif %}
}

impl {{ ServerName }}Server {
    /// Creates a new server instance with the given configuration.
    pub fn new(config: ServerConfig) -> Result<Self, ServerError> {
        config.validate()?;
        Ok(Self {
            config: Arc::new(config),
{% if has_tools %}
            tool_router: Self::tool_router(),
{% endif %}
        })
    }

    /// Returns a reference to the server configuration.
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }
}

{% if has_tools %}
#[tool_router]
impl {{ ServerName }}Server {
    /// Echo tool - demonstrates the basic tool pattern.
    ///
    /// This is a placeholder tool. Replace or remove it with your actual tools.
    #[tool(description = "Echoes the input message back to the caller")]
    async fn echo(
        &self,
        #[tool(param, description = "The message to echo")]
        message: String,
    ) -> Result<CallToolResult, ErrorData> {
        tracing::debug!(message = %message, "Executing echo tool");
        Ok(CallToolResult::success(vec![Content::text(message)]))
    }
}
{% endif %}

#[tool_handler]
impl ServerHandler for {{ ServerName }}Server {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder()
{% if has_tools %}
                .enable_tools()
{% endif %}
{% if has_resources %}
                .enable_resources()
{% endif %}
{% if has_prompts %}
                .enable_prompts()
{% endif %}
                .build(),
            server_info: Implementation::from_build_env(),
            instructions: Some(self.config.server.instructions.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_server() -> {{ ServerName }}Server {
        let config = ServerConfig::default();
        {{ ServerName }}Server::new(config).unwrap()
    }

    #[test]
    fn test_server_creation() {
        let server = test_server();
        assert!(!server.config().server.instructions.is_empty());
    }

    #[test]
    fn test_server_info() {
        let server = test_server();
        let info = server.get_info();
        assert_eq!(info.protocol_version, ProtocolVersion::V_2024_11_05);
{% if has_tools %}
        assert!(info.capabilities.tools.is_some());
{% endif %}
    }

{% if has_tools %}
    #[tokio::test]
    async fn test_echo_tool() {
        let server = test_server();
        let result = server.echo("hello".to_string()).await.unwrap();
        assert!(!result.is_error.unwrap_or(false));
        assert_eq!(result.content[0].as_text().unwrap(), "hello");
    }
{% endif %}
}
