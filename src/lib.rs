use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;

#[derive(Debug, Serialize, Deserialize)]
pub struct MCPRequest {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MCPResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<MCPError>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MCPError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MCPManifest {
    #[serde(rename = "serverInfo")]
    pub server_info: Option<ServerInfo>,
    pub capabilities: Option<Capabilities>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Capabilities {
    pub resources: Option<Vec<Value>>,
    pub tools: Option<Vec<Value>>,
}

#[derive(Debug, Clone)]
pub enum SourceType {
    Local(PathBuf),
    Remote(String),
}

pub struct StaticMCPBridge {
    pub source: SourceType,
    pub manifest: Option<MCPManifest>,
    pub client: reqwest::Client,
}

impl StaticMCPBridge {
    pub fn new(source_path: String) -> Self {
        let source = if source_path.starts_with("http://") || source_path.starts_with("https://") {
            SourceType::Remote(source_path.trim_end_matches('/').to_string())
        } else {
            SourceType::Local(PathBuf::from(source_path))
        };

        eprintln!(
            "🔗 Bridge mode: {}",
            match &source {
                SourceType::Remote(_) => "Remote",
                SourceType::Local(_) => "Local",
            }
        );

        match &source {
            SourceType::Remote(url) => eprintln!("📍 Source: {url}"),
            SourceType::Local(path) => eprintln!("📍 Source: {}", path.display()),
        }

        Self {
            source,
            manifest: None,
            client: reqwest::Client::new(),
        }
    }

    pub async fn load_json(
        &self,
        relative_path: &str,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        match &self.source {
            SourceType::Remote(base_url) => {
                let url = format!("{base_url}/{relative_path}");
                eprintln!("🌐 Fetching: {url}");
                let response = self.client.get(&url).send().await?;
                if !response.status().is_success() {
                    return Err(format!(
                        "HTTP {}: {}",
                        response.status(),
                        response.status().canonical_reason().unwrap_or("Unknown")
                    )
                    .into());
                }
                let text = response.text().await?;
                Ok(serde_json::from_str(&text)?)
            }
            SourceType::Local(base_path) => {
                let full_path = base_path.join(relative_path);
                eprintln!("📁 Reading: {}", full_path.display());
                let content = fs::read_to_string(full_path).await?;
                Ok(serde_json::from_str(&content)?)
            }
        }
    }

    pub async fn load_manifest(&mut self) -> Result<&MCPManifest, Box<dyn std::error::Error>> {
        if self.manifest.is_none() {
            let manifest_data = self.load_json("mcp.json").await?;
            let manifest: MCPManifest = serde_json::from_value(manifest_data)?;

            let server_name = manifest
                .server_info
                .as_ref()
                .map(|s| s.name.as_str())
                .unwrap_or("Unknown");
            let server_version = manifest
                .server_info
                .as_ref()
                .map(|s| s.version.as_str())
                .unwrap_or("0.0.0");

            eprintln!("✅ Loaded manifest: {server_name} v{server_version}");
            self.manifest = Some(manifest);
        }
        Ok(self.manifest.as_ref().unwrap())
    }

    pub fn uri_to_path(&self, uri: &str) -> String {
        if uri.starts_with("file://") {
            format!("resources/{}.json", uri.strip_prefix("file://").unwrap())
        } else if uri.contains("://") {
            let parts: Vec<&str> = uri.split("://").collect();
            if parts.len() == 2 {
                format!("resources/{}.json", parts[1])
            } else {
                format!("{uri}.json")
            }
        } else if uri.ends_with(".json") {
            uri.to_string()
        } else {
            format!("{uri}.json")
        }
    }

    pub fn tool_to_path(&self, tool_name: &str, args: &HashMap<String, Value>) -> String {
        let tool_dir = format!("tools/{tool_name}");

        if args.is_empty() {
            return format!("{tool_dir}.json");
        }

        if args.len() == 1 {
            let arg_value = args.values().next().unwrap();
            let arg_str = match arg_value {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                Value::Bool(b) => b.to_string(),
                _ => serde_json::to_string(arg_value).unwrap_or_default(),
            };
            return format!("{tool_dir}/{arg_str}.json");
        }

        if args.len() == 2 {
            let mut values: Vec<String> = args
                .values()
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    _ => serde_json::to_string(v).unwrap_or_default(),
                })
                .collect();
            values.sort(); // Ensure consistent ordering
            return format!("{}/{}/{}.json", tool_dir, values[0], values[1]);
        }

        // Multiple arguments - create a hash-like path
        let mut sorted_args: Vec<(String, String)> = args
            .iter()
            .map(|(k, v)| {
                let val_str = match v {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    Value::Bool(b) => b.to_string(),
                    _ => serde_json::to_string(v).unwrap_or_default(),
                };
                (k.clone(), val_str)
            })
            .collect();
        sorted_args.sort_by(|a, b| a.0.cmp(&b.0));

        let arg_string = sorted_args
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("&");

        let hash = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            arg_string.as_bytes(),
        )
        .replace(['/', '+', '='], "_");

        format!("{tool_dir}/{hash}.json")
    }

    pub async fn handle_initialize(&mut self, id: Option<Value>) -> MCPResponse {
        MCPResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "resources": {},
                    "tools": {}
                },
                "serverInfo": {
                    "name": "generic-static-mcp-bridge",
                    "version": "1.0.0"
                }
            })),
            error: None,
        }
    }

    pub async fn handle_list_resources(&mut self, id: Option<Value>) -> MCPResponse {
        match self.load_manifest().await {
            Ok(manifest) => {
                let resources = manifest
                    .capabilities
                    .as_ref()
                    .and_then(|c| c.resources.as_ref())
                    .cloned()
                    .unwrap_or_default();

                eprintln!("📋 Listed {} resources", resources.len());

                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({ "resources": resources })),
                    error: None,
                }
            }
            Err(e) => {
                eprintln!("❌ Error listing resources: {e}");
                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(MCPError {
                        code: -32603,
                        message: format!("Failed to list resources: {e}"),
                        data: None,
                    }),
                }
            }
        }
    }

    pub async fn handle_read_resource(&mut self, id: Option<Value>, params: Value) -> MCPResponse {
        let uri = params.get("uri").and_then(|u| u.as_str()).unwrap_or("");
        eprintln!("📖 Reading resource: {uri}");

        let resource_path = self.uri_to_path(uri);

        match self.load_json(&resource_path).await {
            Ok(resource) => {
                let contents = if let Some(contents) = resource.get("contents") {
                    contents.clone()
                } else if resource.get("uri").is_some()
                    && resource.get("mimeType").is_some()
                    && resource.get("text").is_some()
                {
                    json!([{
                        "uri": resource["uri"],
                        "mimeType": resource["mimeType"],
                        "text": resource["text"]
                    }])
                } else {
                    json!([{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&resource).unwrap_or_default()
                    }])
                };

                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({ "contents": contents })),
                    error: None,
                }
            }
            Err(e) => {
                eprintln!("❌ Error reading resource {uri}: {e}");
                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(MCPError {
                        code: -32603,
                        message: format!("Failed to read resource {uri}: {e}"),
                        data: None,
                    }),
                }
            }
        }
    }

    pub async fn handle_list_tools(&mut self, id: Option<Value>) -> MCPResponse {
        match self.load_manifest().await {
            Ok(manifest) => {
                let tools = manifest
                    .capabilities
                    .as_ref()
                    .and_then(|c| c.tools.as_ref())
                    .cloned()
                    .unwrap_or_default();

                eprintln!("🔧 Listed {} tools", tools.len());

                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({ "tools": tools })),
                    error: None,
                }
            }
            Err(e) => {
                eprintln!("❌ Error listing tools: {e}");
                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: None,
                    error: Some(MCPError {
                        code: -32603,
                        message: format!("Failed to list tools: {e}"),
                        data: None,
                    }),
                }
            }
        }
    }

    pub async fn handle_call_tool(&mut self, id: Option<Value>, params: Value) -> MCPResponse {
        let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
        let arguments = params
            .get("arguments")
            .and_then(|a| a.as_object())
            .cloned()
            .unwrap_or_default();

        let args_map: HashMap<String, Value> = arguments.into_iter().collect();

        eprintln!("🛠️  Calling tool: {name} with args: {args_map:?}");

        let tool_path = self.tool_to_path(name, &args_map);

        match self.load_json(&tool_path).await {
            Ok(result) => {
                let content = if result.get("content").is_some() || result.get("contents").is_some()
                {
                    result
                } else {
                    json!({
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&result).unwrap_or_default()
                        }]
                    })
                };

                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(content),
                    error: None,
                }
            }
            Err(e) => {
                eprintln!("❌ Error calling tool {name}: {e}");
                MCPResponse {
                    jsonrpc: "2.0".to_string(),
                    id,
                    result: Some(json!({
                        "content": [{
                            "type": "text",
                            "text": format!("Error calling {}: {}", name, e)
                        }],
                        "isError": true
                    })),
                    error: None,
                }
            }
        }
    }

    pub async fn handle_request(&mut self, request: MCPRequest) -> MCPResponse {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request.id).await,
            "resources/list" => self.handle_list_resources(request.id).await,
            "resources/read" => {
                self.handle_read_resource(request.id, request.params.unwrap_or(json!({})))
                    .await
            }
            "tools/list" => self.handle_list_tools(request.id).await,
            "tools/call" => {
                self.handle_call_tool(request.id, request.params.unwrap_or(json!({})))
                    .await
            }
            _ => MCPResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(MCPError {
                    code: -32601,
                    message: "Method not found".to_string(),
                    data: None,
                }),
            },
        }
    }
}
