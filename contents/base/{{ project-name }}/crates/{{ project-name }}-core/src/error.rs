//! Error types for the {{ project-title }} server.

use rmcp::model::ErrorData;
use thiserror::Error;

/// Errors that can occur during server operation.
#[derive(Debug, Error)]
pub enum ServerError {
    // ─────────────────────────────────────────────────────────────────────────
    // Tool Errors
    // ─────────────────────────────────────────────────────────────────────────

    /// A requested tool was not found.
    #[error("Unknown tool: {name}")]
    ToolNotFound { name: String },

    /// Tool execution failed.
    #[error("Tool '{tool}' failed: {message}")]
    ToolExecution {
        tool: String,
        message: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },

    /// Tool parameters failed validation.
    #[error("Invalid parameters for '{tool}': {message}")]
    InvalidParameters {
        tool: String,
        message: String,
        field: Option<String>,
    },

    // ─────────────────────────────────────────────────────────────────────────
    // Configuration Errors
    // ─────────────────────────────────────────────────────────────────────────

    /// Configuration could not be loaded.
    #[error("Failed to load configuration: {message}")]
    ConfigLoad { message: String },

    /// Configuration validation failed.
    #[error("Configuration error: {message}")]
    ConfigValidation { message: String },

    // ─────────────────────────────────────────────────────────────────────────
    // External Errors
    // ─────────────────────────────────────────────────────────────────────────

    /// IO operation failed.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization/deserialization failed.
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    // ─────────────────────────────────────────────────────────────────────────
    // Catch-all
    // ─────────────────────────────────────────────────────────────────────────

    /// Unexpected error with context.
    #[error("{context}: {message}")]
    Internal { context: String, message: String },
}

/// A `Result` type alias for server operations.
pub type Result<T> = std::result::Result<T, ServerError>;

// ─────────────────────────────────────────────────────────────────────────────
// Factory Methods
// ─────────────────────────────────────────────────────────────────────────────

impl ServerError {
    /// Creates a tool not found error.
    pub fn tool_not_found(name: impl Into<String>) -> Self {
        Self::ToolNotFound { name: name.into() }
    }

    /// Creates a tool execution error without source.
    pub fn tool_execution(tool: impl Into<String>, message: impl Into<String>) -> Self {
        Self::ToolExecution {
            tool: tool.into(),
            message: message.into(),
            source: None,
        }
    }

    /// Creates a tool execution error with source.
    pub fn tool_execution_with_source<E>(
        tool: impl Into<String>,
        message: impl Into<String>,
        source: E,
    ) -> Self
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        Self::ToolExecution {
            tool: tool.into(),
            message: message.into(),
            source: Some(Box::new(source)),
        }
    }

    /// Creates a parameter validation error.
    pub fn invalid_params(tool: impl Into<String>, message: impl Into<String>) -> Self {
        Self::InvalidParameters {
            tool: tool.into(),
            message: message.into(),
            field: None,
        }
    }

    /// Creates a parameter validation error for a specific field.
    pub fn invalid_field(
        tool: impl Into<String>,
        field: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self::InvalidParameters {
            tool: tool.into(),
            message: message.into(),
            field: Some(field.into()),
        }
    }

    /// Creates a configuration load error.
    pub fn config_load(message: impl Into<String>) -> Self {
        Self::ConfigLoad {
            message: message.into(),
        }
    }

    /// Creates a configuration validation error.
    pub fn config_validation(message: impl Into<String>) -> Self {
        Self::ConfigValidation {
            message: message.into(),
        }
    }

    /// Creates an internal error with context.
    pub fn internal(context: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Internal {
            context: context.into(),
            message: message.into(),
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Conversion to MCP ErrorData
// ─────────────────────────────────────────────────────────────────────────────

impl From<ServerError> for ErrorData {
    fn from(err: ServerError) -> Self {
        match err {
            ServerError::ToolNotFound { name } => {
                ErrorData::method_not_found(format!("Unknown tool: {}", name), None)
            }
            ServerError::InvalidParameters { tool, message, field } => {
                let detail = match field {
                    Some(f) => format!("{}: field '{}': {}", tool, f, message),
                    None => format!("{}: {}", tool, message),
                };
                ErrorData::invalid_params(detail, None)
            }
            ServerError::ToolExecution { tool, message, .. } => {
                ErrorData::internal_error(format!("Tool '{}' failed: {}", tool, message), None)
            }
            ServerError::ConfigLoad { message } => {
                ErrorData::internal_error(format!("Configuration error: {}", message), None)
            }
            ServerError::ConfigValidation { message } => {
                ErrorData::internal_error(format!("Configuration error: {}", message), None)
            }
            ServerError::Io(err) => {
                ErrorData::internal_error(format!("IO error: {}", err), None)
            }
            ServerError::Json(err) => {
                ErrorData::internal_error(format!("JSON error: {}", err), None)
            }
            ServerError::Internal { context, message } => {
                ErrorData::internal_error(format!("{}: {}", context, message), None)
            }
        }
    }
}
