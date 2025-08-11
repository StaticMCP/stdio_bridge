#!/usr/bin/env node

import { Server } from "@modelcontextprotocol/sdk/server/index.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import {
  CallToolRequestSchema,
  ListToolsRequestSchema,
  ListResourcesRequestSchema,
  ReadResourceRequestSchema,
} from "@modelcontextprotocol/sdk/types.js";
import { GenericStaticMCPBridge } from "./bridge.js";

interface ResourceFile {
  contents?: Array<{
    uri: string;
    mimeType: string;
    text: string;
    metadata?: object;
  }>;
  uri?: string;
  mimeType?: string;
  text?: string;
}

interface ToolResponse {
  content?: Array<{
    type: string;
    text: string;
  }>;
  contents?: Array<any>;
  isError?: boolean;
}

function parseArgs(): { baseUrl: string; localDir: string | null } {
  const args = process.argv.slice(2);
  if (args.length === 0) {
    console.error(`
Usage: node mcp-bridge.ts <BASE_URL_OR_PATH> [options]

Examples:
  # Remote static MCP
  node mcp-bridge.ts https://example.com/my-mcp

  # Local static MCP
  node mcp-bridge.ts ./my-static-mcp

  # Use with MCP Inspector
  npx @modelcontextprotocol/inspector node mcp-bridge.ts https://binhong.me/resume-mcp-exp

Environment variables:
  LOCAL_DIR - Force local directory mode
`);
    process.exit(1);
  }
  const baseUrl = args[0];
  const localDir = process.env.LOCAL_DIR || (!baseUrl.startsWith('http') ? baseUrl : null);
  return { baseUrl, localDir };
}

const { baseUrl, localDir } = parseArgs();
const bridge = new GenericStaticMCPBridge(baseUrl, localDir);

const server = new Server(
  {
    name: "generic-static-mcp-bridge",
    version: "1.0.0",
  },
  {
    capabilities: {
      resources: {},
      tools: {},
    },
  }
);

server.setRequestHandler(ListResourcesRequestSchema, async () => {
  try {
    const manifest = await bridge.loadManifest();
    const resources = manifest.capabilities?.resources || [];
    console.error(`📋 Listed ${resources.length} resources`);
    return { resources };
  } catch (error: any) {
    console.error(`❌ Error listing resources: ${error.message}`);
    throw error;
  }
});

server.setRequestHandler(ReadResourceRequestSchema, async (request: { params: { uri: string } }) => {
  const { uri } = request.params;
  console.error(`📖 Reading resource: ${uri}`);
  try {
    const resourcePath = bridge.uriToPath(uri);
    const resource: ResourceFile = await bridge.loadJson(resourcePath);
    if (resource.contents) {
      return { contents: resource.contents };
    }
    if (resource.uri && resource.mimeType && resource.text) {
      return {
        contents: [{
          uri: resource.uri,
          mimeType: resource.mimeType,
          text: resource.text,
        }],
      };
    }
    return {
      contents: [{
        uri,
        mimeType: "application/json",
        text: JSON.stringify(resource, null, 2),
      }],
    };
  } catch (error: any) {
    console.error(`❌ Error reading resource ${uri}: ${error.message}`);
    throw error;
  }
});

server.setRequestHandler(ListToolsRequestSchema, async () => {
  try {
    const manifest = await bridge.loadManifest();
    const tools = manifest.capabilities?.tools || [];
    console.error(`🔧 Listed ${tools.length} tools`);
    return { tools };
  } catch (error: any) {
    console.error(`❌ Error listing tools: ${error.message}`);
    throw error;
  }
});

server.setRequestHandler(CallToolRequestSchema, async (request: any) => {
  const { name, arguments: args = {} } = request.params;
  console.error(`🛠️  Calling tool: ${name} with args:`, args);
  try {
    const toolPath = bridge.toolToPath(name, args);
    const result = await bridge.loadJson(toolPath);
    if (result.content || result.contents) {
      return result;
    }
    return {
      content: [{
        type: "text",
        text: JSON.stringify(result, null, 2),
      }],
    };
  } catch (error: any) {
    console.error(`❌ Error calling tool ${name}: ${error.message}`);
    return {
      content: [{
        type: "text",
        text: `Error calling ${name}: ${error.message}`,
      }],
      isError: true,
    };
  }
});

async function runServer() {
  try {
    await bridge.loadManifest();
    console.error("🚀 Generic Static MCP Bridge Server ready");
    const transport = new StdioServerTransport();
    await server.connect(transport);
  } catch (error: any) {
    console.error("💥 Failed to start server:", error.message);
    console.error("🔍 Troubleshooting:");
    console.error("  1. Check that mcp.json exists at the specified location");
    console.error("  2. Verify the URL/path is accessible");
    console.error("  3. Ensure the JSON is valid");
    process.exit(1);
  }
}

runServer().catch(console.error);
