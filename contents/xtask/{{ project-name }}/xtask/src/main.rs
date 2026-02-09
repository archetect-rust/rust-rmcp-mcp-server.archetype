//! Build automation tasks for {{ project-title }}
//!
//! Usage: cargo xtask <command>

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::Command;

#[derive(Parser)]
#[command(name = "xtask")]
#[command(about = "Build automation for {{ project-name }}")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install the binary to ~/.cargo/bin
    Install,

    /// Run the server with arguments
    Run {
        /// Arguments to pass to the server
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Run tests
    Test {
        /// Run only unit tests
        #[arg(long)]
        unit: bool,

        /// Run only integration tests
        #[arg(long)]
        integration: bool,
    },

    /// Build release binary
    Build {
        /// Build with all features
        #[arg(long)]
        full: bool,
    },

    /// Check code without building
    Check,

    /// Run clippy lints
    Clippy,

    /// Format code
    Fmt {
        /// Check formatting without modifying files
        #[arg(long)]
        check: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Install => {
            cargo(&["install", "--path", "crates/{{ project-name }}-bin"])?;
        }

        Commands::Run { args } => {
            let mut cmd_args = vec!["run", "--package", "{{ project-name }}", "--"];
            cmd_args.extend(args.iter().map(|s| s.as_str()));
            cargo(&cmd_args)?;
        }

        Commands::Test { unit, integration } => {
            if unit || !integration {
                println!("Running unit tests...");
                cargo(&["test", "--lib"])?;
            }
            if integration || !unit {
                println!("Running integration tests...");
                cargo(&["test", "--test", "*"])?;
            }
        }

        Commands::Build { full } => {
            let mut args = vec!["build", "--release"];
            if full {
                args.push("--all-features");
            }
            cargo(&args)?;
        }

        Commands::Check => {
            cargo(&["check", "--all-targets"])?;
        }

        Commands::Clippy => {
            cargo(&["clippy", "--all-targets", "--", "-D", "warnings"])?;
        }

        Commands::Fmt { check } => {
            if check {
                cargo(&["fmt", "--all", "--", "--check"])?;
            } else {
                cargo(&["fmt", "--all"])?;
            }
        }
    }

    Ok(())
}

fn cargo(args: &[&str]) -> Result<()> {
    println!("cargo {}", args.join(" "));

    let status = Command::new("cargo")
        .args(args)
        .status()?;

    if !status.success() {
        anyhow::bail!("cargo command failed with status: {}", status);
    }

    Ok(())
}
