//! Configuration system using figment for layered configuration.
//!
//! Configuration is loaded from multiple sources with increasing precedence:
//! 1. Compiled defaults
//! 2. User config: `~/.config/{{ project-name }}/config.toml`
//! 3. Project config: `.mcp/{{ project-name }}/config.toml`
//! 4. Local config: `.mcp/{{ project-name }}/config.local.toml` (gitignored)
//! 5. Environment variables: `{{ PROJECT_NAME }}_*`

use figment::{
    providers::{Env, Format, Serialized, Toml},
    Figment,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

use crate::error::ServerError;

/// Root configuration for the MCP server.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ServerConfig {
    /// Server identity and metadata
    pub server: ServerSection,

    /// Behavioral settings
    pub settings: SettingsSection,

    /// External service connections
    pub connections: ConnectionsSection,

    /// Logging and observability
    pub logging: LoggingSection,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ServerSection {
    /// Server name reported in MCP handshake
    pub name: String,

    /// Server version reported in MCP handshake
    pub version: String,

    /// Human-readable description for LLM clients
    pub instructions: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct SettingsSection {
    /// Maximum results from list operations
    pub max_results: usize,

    /// Timeout for tool execution in seconds
    pub timeout_secs: u64,

    /// Enable experimental features
    pub experimental: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ConnectionsSection {
    /// External API endpoint (if applicable)
    pub api_endpoint: Option<String>,

    /// API authentication token
    #[serde(skip_serializing)] // Never write secrets back to files
    pub api_token: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct LoggingSection {
    /// Log level filter (trace, debug, info, warn, error)
    pub level: String,

    /// Log format (auto, pretty, compact, json)
    pub format: String,

    /// Include target in log output
    pub show_target: bool,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            server: ServerSection::default(),
            settings: SettingsSection::default(),
            connections: ConnectionsSection::default(),
            logging: LoggingSection::default(),
        }
    }
}

impl Default for ServerSection {
    fn default() -> Self {
        Self {
            name: env!("CARGO_PKG_NAME").to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            instructions: "{{ server-description }}".to_string(),
        }
    }
}

impl Default for SettingsSection {
    fn default() -> Self {
        Self {
            max_results: 100,
            timeout_secs: 30,
            experimental: false,
        }
    }
}

impl Default for ConnectionsSection {
    fn default() -> Self {
        Self {
            api_endpoint: None,
            api_token: None,
        }
    }
}

impl Default for LoggingSection {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "auto".to_string(),
            show_target: false,
        }
    }
}

impl ServerConfig {
    /// Validates configuration values.
    pub fn validate(&self) -> Result<(), ServerError> {
        if self.settings.timeout_secs == 0 {
            return Err(ServerError::config_validation("timeout_secs must be greater than 0"));
        }
        if self.settings.max_results == 0 {
            return Err(ServerError::config_validation("max_results must be greater than 0"));
        }
        Ok(())
    }

    /// Returns the timeout as a Duration.
    pub fn timeout(&self) -> Duration {
        Duration::from_secs(self.settings.timeout_secs)
    }
}

/// Loads configuration from all sources with proper precedence.
pub fn load() -> Result<ServerConfig, ServerError> {
    let server_name = "{{ project-name }}";
    let env_prefix = "{{ PROJECT_NAME }}_";

    let mut figment = Figment::new()
        // Layer 1: Compiled defaults
        .merge(Serialized::defaults(ServerConfig::default()));

    // Layer 2: User configuration
    if let Some(config_dir) = dirs::config_dir() {
        let user_config = config_dir.join(server_name).join("config.toml");
        if user_config.exists() {
            figment = figment.merge(Toml::file(&user_config).nested());
        }
    }

    // Layer 3 & 4: Project and local configuration
    if let Some(project_dir) = discover_project_dir() {
        let project_config = project_dir.join(".mcp").join(server_name).join("config.toml");
        let local_config = project_dir.join(".mcp").join(server_name).join("config.local.toml");

        if project_config.exists() {
            figment = figment.merge(Toml::file(&project_config).nested());
        }
        if local_config.exists() {
            figment = figment.merge(Toml::file(&local_config).nested());
        }
    }

    // Layer 5: Environment variables
    // {{ PROJECT_NAME }}_SERVER_NAME -> server.name
    figment = figment.merge(Env::prefixed(env_prefix).split("_").lowercase(true));

    figment.extract().map_err(|e| ServerError::config_load(e.to_string()))
}

/// Discovers the project directory by looking for markers.
fn discover_project_dir() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;

    // Check if CWD has project markers
    if cwd.join(".mcp").exists() || cwd.join(".git").exists() {
        return Some(cwd);
    }

    // Walk up looking for markers
    for ancestor in cwd.ancestors().skip(1) {
        if ancestor.join(".mcp").exists() || ancestor.join(".git").exists() {
            return Some(ancestor.to_path_buf());
        }
    }

    None
}

/// Returns paths to configuration files for display.
pub fn config_paths() -> ConfigPaths {
    let server_name = "{{ project-name }}";
    let user_dir = dirs::config_dir().map(|d| d.join(server_name));
    let project_dir = discover_project_dir();

    ConfigPaths {
        user_config: user_dir.as_ref().map(|d| d.join("config.toml")),
        project_config: project_dir.as_ref().map(|d| d.join(".mcp").join(server_name).join("config.toml")),
        local_config: project_dir.as_ref().map(|d| d.join(".mcp").join(server_name).join("config.local.toml")),
    }
}

/// Configuration file paths.
#[derive(Debug)]
pub struct ConfigPaths {
    pub user_config: Option<PathBuf>,
    pub project_config: Option<PathBuf>,
    pub local_config: Option<PathBuf>,
}
