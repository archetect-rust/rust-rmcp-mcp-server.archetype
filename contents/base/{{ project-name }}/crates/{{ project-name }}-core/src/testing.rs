//! Tool testing utilities
{% if has_tools %}
use crate::{{ ServerName }}Server;
use anyhow::Result;
use std::time::Instant;

/// Runs validation tests against tools.
pub async fn run(server: &{{ ServerName }}Server, tool_filter: Option<String>, verbose: bool) -> Result<()> {
    eprintln!("Running tool tests...");
    eprintln!();

    let mut passed = 0;
    let mut failed = 0;

    // Test the echo tool
    if tool_filter.is_none() || tool_filter.as_deref() == Some("echo") {
        let result = test_echo(server, verbose).await;
        if result {
            passed += 1;
        } else {
            failed += 1;
        }
    }

    // Summary
    eprintln!();
    eprintln!("Results: {} passed, {} failed", passed, failed);

    if failed > 0 {
        std::process::exit(3);
    }

    Ok(())
}

async fn test_echo(server: &{{ ServerName }}Server, verbose: bool) -> bool {
    if verbose {
        eprintln!("Testing: echo");
    }

    let start = Instant::now();
    let result = server.echo("test message".to_string()).await;
    let duration = start.elapsed();

    match result {
        Ok(call_result) => {
            if call_result.is_error.unwrap_or(false) {
                eprintln!("  FAIL: echo returned error");
                false
            } else {
                let text = call_result.content.first()
                    .and_then(|c| c.as_text())
                    .unwrap_or("");
                if text == "test message" {
                    if verbose {
                        eprintln!("  PASS ({:.2?})", duration);
                    } else {
                        eprintln!("  echo: PASS");
                    }
                    true
                } else {
                    eprintln!("  FAIL: echo returned unexpected content: {:?}", text);
                    false
                }
            }
        }
        Err(err) => {
            eprintln!("  FAIL: echo failed with error: {:?}", err);
            false
        }
    }
}
{% else %}
use crate::{{ ServerName }}Server;
use anyhow::Result;

/// Runs validation tests (no tools configured).
pub async fn run(_server: &{{ ServerName }}Server, _tool_filter: Option<String>, _verbose: bool) -> Result<()> {
    eprintln!("No tools configured for testing.");
    Ok(())
}
{% endif %}
