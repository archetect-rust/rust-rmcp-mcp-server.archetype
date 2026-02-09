//! HTTP transport implementation
//!
//! Handles MCP communication over HTTP for remote clients
//! and multi-client scenarios.

use {{ project_name }}_core::{{ ServerName }}Server;
use anyhow::Result;
use axum::Router;
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};

/// Runs the MCP server using HTTP transport.
///
/// Endpoints:
/// - POST /message - Client messages (JSON-RPC requests)
/// - GET /sse - Server-sent events stream (JSON-RPC responses)
pub async fn run_http(
    server: {{ ServerName }}Server,
    host: &str,
    port: u16,
    enable_cors: bool,
) -> Result<()> {
    let addr: SocketAddr = format!("{}:{}", host, port).parse()?;

    tracing::info!(%addr, "Starting HTTP transport");

    // Create the streamable HTTP router
    let config = rmcp::transport::streamable_http_server::Config::default();
    let app = rmcp::transport::streamable_http_server::create_router(server, config);

    // Optionally add CORS for browser clients
    let app: Router = if enable_cors {
        tracing::info!("CORS enabled for all origins");
        app.layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
    } else {
        app
    };

    tracing::info!("HTTP endpoints:");
    tracing::info!("  POST http://{}/message - Send JSON-RPC messages", addr);
    tracing::info!("  GET  http://{}/sse - SSE stream for responses", addr);

    // Bind and serve
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
