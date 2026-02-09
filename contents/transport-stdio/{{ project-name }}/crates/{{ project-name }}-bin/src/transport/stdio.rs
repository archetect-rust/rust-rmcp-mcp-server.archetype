//! Stdio transport implementation
//!
//! Handles MCP communication over stdin/stdout for local clients
//! like Claude Desktop and Claude Code.

use {{ project_name }}_core::{{ ServerName }}Server;
use anyhow::Result;
use rmcp::ServiceExt;
use tokio::io::{stdin, stdout};

/// Runs the MCP server using stdio transport.
///
/// Communication happens via JSON-RPC messages on stdin/stdout.
/// All logging goes to stderr to avoid corrupting the protocol stream.
pub async fn run_stdio(server: {{ ServerName }}Server) -> Result<()> {
    tracing::info!("Starting stdio transport");

    // Create the transport from stdin/stdout
    let transport = rmcp::transport::stdio::create_transport((stdin(), stdout()));

    // Serve the handler
    let service = server.serve(transport).await?;

    tracing::debug!("MCP server initialized, waiting for requests");

    // Run until the transport closes (client disconnects)
    service.waiting().await?;

    tracing::info!("Stdio transport closed");
    Ok(())
}
