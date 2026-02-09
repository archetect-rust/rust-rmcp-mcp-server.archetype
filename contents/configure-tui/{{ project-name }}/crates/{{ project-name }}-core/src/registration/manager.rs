//! Registration manager for AI tool integration.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const SERVER_NAME: &str = "{{ project-name }}";

/// Supported AI assistants/tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assistant {
    /// Claude Desktop and Claude Code
    Claude,
}

impl Assistant {
    /// Returns all supported assistants.
    pub fn all() -> &'static [Assistant] {
        &[Assistant::Claude]
    }

    /// Returns the display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            Assistant::Claude => "Claude (Desktop & Code)",
        }
    }
}

/// Registration level (scope).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationLevel {
    /// User-wide registration
    User,
    /// Project-specific registration
    Project,
}

impl RegistrationLevel {
    /// Returns all registration levels.
    pub fn all() -> &'static [RegistrationLevel] {
        &[RegistrationLevel::User, RegistrationLevel::Project]
    }

    /// Returns the level name.
    pub fn name(&self) -> &'static str {
        match self {
            RegistrationLevel::User => "User",
            RegistrationLevel::Project => "Project",
        }
    }
}

/// Manages registration with AI tools.
pub struct RegistrationManager {
    project_dir: PathBuf,
    binary_path: PathBuf,
}

impl RegistrationManager {
    /// Creates a new registration manager.
    pub fn new() -> Result<Self> {
        let project_dir = std::env::current_dir()?;
        let binary_path = std::env::current_exe()?;
        Ok(Self {
            project_dir,
            binary_path,
        })
    }

    /// Returns the config file path for an assistant at a level.
    pub fn config_path(&self, assistant: Assistant, level: RegistrationLevel) -> Option<PathBuf> {
        match (assistant, level) {
            (Assistant::Claude, RegistrationLevel::User) => {
                dirs::home_dir().map(|h| h.join(".claude.json"))
            }
            (Assistant::Claude, RegistrationLevel::Project) => {
                Some(self.project_dir.join(".mcp.json"))
            }
        }
    }

    /// Checks if the server is registered.
    pub fn is_registered(&self, assistant: Assistant, level: RegistrationLevel) -> Result<bool> {
        let path = match self.config_path(assistant, level) {
            Some(p) => p,
            None => return Ok(false),
        };

        if !path.exists() {
            return Ok(false);
        }

        let content = fs::read_to_string(&path)?;
        let config: ClaudeConfig = serde_json::from_str(&content)?;

        Ok(config.mcp_servers.contains_key(SERVER_NAME))
    }

    /// Registers the server.
    pub fn register(&self, assistant: Assistant, level: RegistrationLevel) -> Result<()> {
        let path = self.config_path(assistant, level)
            .ok_or_else(|| anyhow::anyhow!("Cannot determine config path"))?;

        let mut config = if path.exists() {
            let content = fs::read_to_string(&path)?;
            serde_json::from_str(&content)?
        } else {
            ClaudeConfig::default()
        };

        let entry = ServerEntry {
            command: self.binary_path.display().to_string(),
            args: vec!["stdio".to_string()],
            env: HashMap::new(),
        };

        config.mcp_servers.insert(SERVER_NAME.to_string(), entry);

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = serde_json::to_string_pretty(&config)?;
        fs::write(&path, content)?;

        tracing::info!("Registered {} at {:?}", SERVER_NAME, path);
        Ok(())
    }

    /// Unregisters the server.
    pub fn unregister(&self, assistant: Assistant, level: RegistrationLevel) -> Result<()> {
        let path = match self.config_path(assistant, level) {
            Some(p) => p,
            None => return Ok(()),
        };

        if !path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&path)?;
        let mut config: ClaudeConfig = serde_json::from_str(&content)?;

        config.mcp_servers.remove(SERVER_NAME);

        let content = serde_json::to_string_pretty(&config)?;
        fs::write(&path, content)?;

        tracing::info!("Unregistered {} from {:?}", SERVER_NAME, path);
        Ok(())
    }
}

/// Claude Desktop/Code configuration file format.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ClaudeConfig {
    #[serde(default)]
    mcp_servers: HashMap<String, ServerEntry>,

    #[serde(flatten)]
    other: HashMap<String, serde_json::Value>,
}

/// MCP server entry in the config.
#[derive(Debug, Serialize, Deserialize)]
struct ServerEntry {
    command: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    args: Vec<String>,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    env: HashMap<String, String>,
}
