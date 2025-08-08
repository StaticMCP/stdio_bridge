use serde_json::json;
use staticmcp_stdio_bridge_lib::*;
use std::env;
use std::io::{self, BufRead, Write};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <BASE_URL_OR_PATH>", args[0]);
        eprintln!();
        eprintln!("Examples:");
        eprintln!("  {} https://example.com/my-mcp", args[0]);
        eprintln!("  {} ./my-static-mcp", args[0]);
        eprintln!();
        eprintln!("Use with MCP Inspector:");
        eprintln!(
            "  npx @modelcontextprotocol/inspector {} https://example.com/my-mcp",
            args[0]
        );
        std::process::exit(1);
    }

    let source_path = args[1].clone();
    let mut bridge = StaticMCPBridge::new(source_path);

    // Test manifest loading
    match bridge.load_manifest().await {
        Ok(_) => eprintln!("🚀 Generic StaticMCP Bridge Server ready"),
        Err(e) => {
            eprintln!("💥 Failed to load manifest: {e}");
            eprintln!();
            eprintln!("🔍 Troubleshooting:");
            eprintln!("  1. Check that mcp.json exists at the specified location");
            eprintln!("  2. Verify the URL/path is accessible");
            eprintln!("  3. Ensure the JSON is valid");
            std::process::exit(1);
        }
    }

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }

        match serde_json::from_str::<MCPRequest>(&line) {
            Ok(request) => {
                let response = bridge.handle_request(request).await;
                let response_json = serde_json::to_string(&response)?;
                writeln!(stdout, "{response_json}")?;
                stdout.flush()?;
            }
            Err(e) => {
                eprintln!("❌ Invalid JSON-RPC request: {e}");
                let error_response = MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id: None,
                    result: None,
                    error: Some(MCPError {
                        code: -32700,
                        message: "Parse error".to_string(),
                        data: Some(json!({ "details": format!("{}", e) })),
                    }),
                };
                let response_json = serde_json::to_string(&error_response)?;
                writeln!(stdout, "{response_json}")?;
                stdout.flush()?;
            }
        }
    }

    Ok(())
}
