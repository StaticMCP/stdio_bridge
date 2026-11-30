#[cfg(test)]
mod tests {
    use serde_json::json;
    use staticmcp_stdio_bridge_lib::*;
    use std::collections::HashMap;
    use tempfile::tempdir;
    use tokio::fs;

    async fn create_test_bridge_local() -> (StaticMCPBridge, tempfile::TempDir) {
        let temp_dir = tempdir().unwrap();
        let bridge = StaticMCPBridge::new(temp_dir.path().to_string_lossy().to_string());
        (bridge, temp_dir)
    }

    async fn create_test_files(temp_dir: &tempfile::TempDir) {
        let manifest = json!({
            "serverInfo": {
                "name": "test-server",
                "version": "1.0.0"
            },
            "capabilities": {
                "resources": [
                    {
                        "uri": "file://test-resource",
                        "name": "Test Resource",
                        "description": "A test resource"
                    }
                ],
                "tools": [
                    {
                        "name": "test-tool",
                        "description": "A test tool",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "query": {"type": "string"}
                            }
                        }
                    }
                ]
            }
        });

        fs::write(
            temp_dir.path().join("mcp.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .await
        .unwrap();

        fs::create_dir_all(temp_dir.path().join("resources"))
            .await
            .unwrap();
        let resource_content = json!({
            "uri": "file://test-resource",
            "mimeType": "application/json",
            "text": "This is test resource content"
        });
        fs::write(
            temp_dir.path().join("resources/test-resource.json"),
            serde_json::to_string_pretty(&resource_content).unwrap(),
        )
        .await
        .unwrap();

        fs::create_dir_all(temp_dir.path().join("tools/test-tool"))
            .await
            .unwrap();
        let tool_response = json!({
            "content": [{
                "type": "text",
                "text": "Test tool response"
            }]
        });
        fs::write(
            temp_dir.path().join("tools/test-tool.json"),
            serde_json::to_string_pretty(&tool_response).unwrap(),
        )
        .await
        .unwrap();

        let tool_with_args = json!({
            "content": [{
                "type": "text",
                "text": "Test tool response with query: hello"
            }]
        });
        fs::write(
            temp_dir.path().join("tools/test-tool/hello.json"),
            serde_json::to_string_pretty(&tool_with_args).unwrap(),
        )
        .await
        .unwrap();
    }

    #[test]
    fn test_new_local_source() {
        let bridge = StaticMCPBridge::new("/path/to/local".to_string());
        match bridge.source {
            SourceType::Local(path) => {
                assert_eq!(path.to_string_lossy(), "/path/to/local");
            }
            _ => panic!("Expected local source type"),
        }
    }

    #[test]
    fn test_new_remote_source() {
        let bridge = StaticMCPBridge::new("https://example.com/api".to_string());
        match bridge.source {
            SourceType::Remote(url) => {
                assert_eq!(url, "https://example.com/api");
            }
            _ => panic!("Expected remote source type"),
        }
    }

    #[test]
    fn test_new_remote_source_strips_trailing_slash() {
        let bridge = StaticMCPBridge::new("https://example.com/api/".to_string());
        match bridge.source {
            SourceType::Remote(url) => {
                assert_eq!(url, "https://example.com/api");
            }
            _ => panic!("Expected remote source type"),
        }
    }

    #[test]
    fn test_uri_to_path_file_uri() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("file://test-resource"),
            "resources/test-resource.json"
        );
    }

    #[test]
    fn test_uri_to_path_custom_scheme() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("custom://resource-name"),
            "resources/resource-name.json"
        );
    }

    #[test]
    fn test_uri_to_path_json_extension() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(bridge.uri_to_path("resource.json"), "resource.json");
    }

    #[test]
    fn test_uri_to_path_plain_string() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(bridge.uri_to_path("resource"), "resources/resource.json");
    }

    #[test]
    fn test_tool_to_path_no_args() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let args = HashMap::new();
        assert_eq!(
            bridge.tool_to_path("test-tool", &args),
            "tools/test-tool.json"
        );
    }

    #[test]
    fn test_tool_to_path_single_arg() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let mut args = HashMap::new();
        args.insert("query".to_string(), json!("hello"));
        assert_eq!(
            bridge.tool_to_path("test-tool", &args),
            "tools/test-tool/hello.json"
        );
    }

    #[test]
    fn test_tool_to_path_single_arg_number() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let mut args = HashMap::new();
        args.insert("count".to_string(), json!(42));
        assert_eq!(
            bridge.tool_to_path("test-tool", &args),
            "tools/test-tool/42.json"
        );
    }

    #[test]
    fn test_tool_to_path_single_arg_bool() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let mut args = HashMap::new();
        args.insert("enabled".to_string(), json!(true));
        assert_eq!(
            bridge.tool_to_path("test-tool", &args),
            "tools/test-tool/true.json"
        );
    }

    #[test]
    fn test_tool_to_path_two_args() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let mut args = HashMap::new();
        args.insert("query".to_string(), json!("hello"));
        args.insert("count".to_string(), json!(10));

        let path = bridge.tool_to_path("test-tool", &args);
        assert_eq!(path, "tools/test-tool/10/hello.json");
    }

    #[test]
    fn test_tool_to_path_multiple_args_creates_hash() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        let mut args = HashMap::new();
        args.insert("query".to_string(), json!("hello"));
        args.insert("count".to_string(), json!(10));
        args.insert("enabled".to_string(), json!(true));

        let path = bridge.tool_to_path("test-tool", &args);
        assert!(path.starts_with("tools/test-tool/"));
        assert!(path.ends_with(".json"));
        let hash_part = path
            .strip_prefix("tools/test-tool/")
            .unwrap()
            .strip_suffix(".json")
            .unwrap();
        assert!(!hash_part.is_empty());
        assert!(!hash_part.contains('/'));
    }

    #[tokio::test]
    async fn test_load_manifest() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let manifest = bridge.load_manifest().await.unwrap();
        assert_eq!(manifest.server_info.as_ref().unwrap().name, "test-server");
        assert_eq!(manifest.server_info.as_ref().unwrap().version, "1.0.0");

        let manifest2 = bridge.load_manifest().await.unwrap();
        assert_eq!(manifest2.server_info.as_ref().unwrap().name, "test-server");
    }

    #[tokio::test]
    async fn test_handle_initialize() {
        let (mut bridge, _temp_dir) = create_test_bridge_local().await;

        let response = bridge.handle_initialize(Some(json!(1))).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        assert_eq!(result["protocolVersion"], "2024-11-05");
        assert_eq!(result["serverInfo"]["name"], "generic-static-mcp-bridge");
    }

    #[tokio::test]
    async fn test_handle_list_resources_success() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let response = bridge.handle_list_resources(Some(json!(1))).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        let resources = result["resources"].as_array().unwrap();
        assert_eq!(resources.len(), 1);
        assert_eq!(resources[0]["uri"], "file://test-resource");
    }

    #[tokio::test]
    async fn test_handle_list_resources_manifest_error() {
        let (mut bridge, _temp_dir) = create_test_bridge_local().await;
        let response = bridge.handle_list_resources(Some(json!(1))).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_none());
        assert!(response.error.is_some());

        let error = response.error.unwrap();
        assert_eq!(error.code, -32603);
        assert!(error.message.contains("Failed to list resources"));
    }

    #[tokio::test]
    async fn test_handle_read_resource_success() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let params = json!({
            "uri": "file://test-resource"
        });

        let response = bridge.handle_read_resource(Some(json!(1)), params).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        let contents = result["contents"].as_array().unwrap();
        assert_eq!(contents.len(), 1);
        assert_eq!(contents[0]["text"], "This is test resource content");
    }

    #[tokio::test]
    async fn test_handle_read_resource_not_found() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let params = json!({
            "uri": "file://nonexistent"
        });

        let response = bridge.handle_read_resource(Some(json!(1)), params).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_none());
        assert!(response.error.is_some());

        let error = response.error.unwrap();
        assert_eq!(error.code, -32603);
        assert!(error.message.contains("Failed to read resource"));
    }

    #[tokio::test]
    async fn test_handle_list_tools_success() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let response = bridge.handle_list_tools(Some(json!(1))).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        let tools = result["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "test-tool");
    }

    #[tokio::test]
    async fn test_handle_call_tool_no_args() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let params = json!({
            "name": "test-tool",
            "arguments": {}
        });

        let response = bridge.handle_call_tool(Some(json!(1)), params).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        let content = result["content"].as_array().unwrap();
        assert_eq!(content[0]["text"], "Test tool response");
    }

    #[tokio::test]
    async fn test_handle_call_tool_with_args() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let params = json!({
            "name": "test-tool",
            "arguments": {
                "query": "hello"
            }
        });

        let response = bridge.handle_call_tool(Some(json!(1)), params).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        let content = result["content"].as_array().unwrap();
        assert_eq!(content[0]["text"], "Test tool response with query: hello");
    }

    #[tokio::test]
    async fn test_handle_call_tool_not_found() {
        let (mut bridge, temp_dir) = create_test_bridge_local().await;
        create_test_files(&temp_dir).await;

        let params = json!({
            "name": "nonexistent-tool",
            "arguments": {}
        });

        let response = bridge.handle_call_tool(Some(json!(1)), params).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_some());
        assert!(response.error.is_none());

        let result = response.result.unwrap();
        assert_eq!(result["isError"], true);
        let content = result["content"].as_array().unwrap();
        assert!(
            content[0]["text"]
                .as_str()
                .unwrap()
                .contains("Error calling nonexistent-tool")
        );
    }

    #[tokio::test]
    async fn test_handle_request_initialize() {
        let (mut bridge, _temp_dir) = create_test_bridge_local().await;

        let request = MCPRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "initialize".to_string(),
            params: None,
        };

        let response = bridge.handle_request(request).await;
        assert_eq!(response.jsonrpc, "2.0");
        assert!(response.result.is_some());
    }

    #[tokio::test]
    async fn test_handle_request_unknown_method() {
        let (mut bridge, _temp_dir) = create_test_bridge_local().await;

        let request = MCPRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "unknown/method".to_string(),
            params: None,
        };

        let response = bridge.handle_request(request).await;

        assert_eq!(response.jsonrpc, "2.0");
        assert_eq!(response.id, Some(json!(1)));
        assert!(response.result.is_none());
        assert!(response.error.is_some());

        let error = response.error.unwrap();
        assert_eq!(error.code, -32601);
        assert_eq!(error.message, "Method not found");
    }

    #[tokio::test]
    async fn test_serde_round_trip_request() {
        let request = MCPRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            method: "test".to_string(),
            params: Some(json!({"key": "value"})),
        };

        let json_str = serde_json::to_string(&request).unwrap();
        let deserialized: MCPRequest = serde_json::from_str(&json_str).unwrap();

        assert_eq!(deserialized.jsonrpc, request.jsonrpc);
        assert_eq!(deserialized.id, request.id);
        assert_eq!(deserialized.method, request.method);
        assert_eq!(deserialized.params, request.params);
    }

    #[tokio::test]
    async fn test_serde_round_trip_response() {
        let response = MCPResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            result: Some(json!({"status": "ok"})),
            error: None,
        };

        let json_str = serde_json::to_string(&response).unwrap();
        let deserialized: MCPResponse = serde_json::from_str(&json_str).unwrap();

        assert_eq!(deserialized.jsonrpc, response.jsonrpc);
        assert_eq!(deserialized.id, response.id);
        assert_eq!(deserialized.result, response.result);
        assert!(deserialized.error.is_none());
    }

    #[tokio::test]
    async fn test_serde_response_with_error() {
        let response = MCPResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            result: None,
            error: Some(MCPError {
                code: -32603,
                message: "Internal error".to_string(),
                data: Some(json!({"details": "test error"})),
            }),
        };

        let json_str = serde_json::to_string(&response).unwrap();
        let deserialized: MCPResponse = serde_json::from_str(&json_str).unwrap();

        assert_eq!(deserialized.jsonrpc, response.jsonrpc);
        assert!(deserialized.result.is_none());

        let error = deserialized.error.unwrap();
        assert_eq!(error.code, -32603);
        assert_eq!(error.message, "Internal error");
        assert_eq!(error.data, Some(json!({"details": "test error"})));
    }

    #[test]
    fn test_serde_skip_serializing_if_none() {
        let response = MCPResponse {
            jsonrpc: "2.0".to_string(),
            id: Some(json!(1)),
            result: None,
            error: None,
        };

        let json_str = serde_json::to_string(&response).unwrap();
        assert!(!json_str.contains("result"));
        assert!(!json_str.contains("error"));

        let error = MCPError {
            code: -32603,
            message: "test".to_string(),
            data: None,
        };

        let json_str = serde_json::to_string(&error).unwrap();
        assert!(!json_str.contains("data"));
    }

    #[test]
    fn test_uri_to_path_docs_scheme_no_subpath() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("docs://getting-started"),
            "resources/getting-started.json"
        );
    }

    #[test]
    fn test_uri_to_path_docs_scheme_with_subpath() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("docs://docs/getting-started"),
            "resources/docs/getting-started.json"
        );
    }

    #[test]
    fn test_uri_to_path_blog_scheme_no_subpath() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("blog://2024-01-15-welcome"),
            "resources/2024-01-15-welcome.json"
        );
    }

    #[test]
    fn test_uri_to_path_blog_scheme_with_subpath() {
        let bridge = StaticMCPBridge::new("/test".to_string());
        assert_eq!(
            bridge.uri_to_path("blog://blog/2024-01-15-welcome"),
            "resources/blog/2024-01-15-welcome.json"
        );
    }
}
