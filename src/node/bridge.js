import fs from 'fs/promises';
import path from 'path';
export class GenericStaticMCPBridge {
    baseUrl;
    localDir;
    manifest;
    isRemote;
    constructor(baseUrl, localDir = null) {
        this.baseUrl = baseUrl.replace(/\/$/, '');
        this.localDir = localDir;
        this.manifest = null;
        this.isRemote = !localDir && baseUrl.startsWith('http');
        console.error(`🔗 Bridge mode: ${this.isRemote ? 'Remote' : 'Local'}`);
        console.error(`📍 Source: ${this.isRemote ? this.baseUrl : this.localDir}`);
    }
    async loadJson(relativePath) {
        try {
            let content;
            if (this.isRemote) {
                const url = `${this.baseUrl}/${relativePath}`;
                console.error(`🌐 Fetching: ${url}`);
                const response = await fetch(url);
                if (!response.ok) {
                    throw new Error(`HTTP ${response.status}: ${response.statusText}`);
                }
                content = await response.text();
            }
            else {
                const fullPath = path.join(this.localDir || this.baseUrl, relativePath);
                console.error(`📁 Reading: ${fullPath}`);
                content = await fs.readFile(fullPath, 'utf8');
            }
            return JSON.parse(content);
        }
        catch (error) {
            console.error(`❌ Failed to load ${relativePath}: ${error.message}`);
            throw error;
        }
    }
    async loadManifest() {
        if (!this.manifest) {
            const loaded = await this.loadJson('mcp.json');
            if (!loaded)
                throw new Error('Manifest could not be loaded or is null');
            this.manifest = loaded;
            if (this.manifest && this.manifest.serverInfo) {
                console.error(`✅ Loaded manifest: ${this.manifest.serverInfo.name || 'Unknown'} v${this.manifest.serverInfo.version || '0.0.0'}`);
            }
            else {
                console.error('✅ Loaded manifest: Unknown v0.0.0');
            }
        }
        // Always return a Manifest, never null
        return this.manifest;
    }
    uriToPath(uri) {
        if (uri.includes('://')) {
            const parts = uri.split('://');
            if (parts[1].includes('/')) {
                return `resources/${parts[1]}.json`;
            }
            else {
                return `resources/${parts[1]}.json`;
            }
        }
        return uri.endsWith('.json') ? uri : `resources/${uri}.json`;
    }
    toolToPath(toolName, args) {
        const toolDir = `tools/${toolName}`;
        if (Object.keys(args).length === 0) {
            return `${toolDir}.json`;
        }
        if (Object.keys(args).length === 1) {
            const argValue = Object.values(args)[0];
            return `${toolDir}/${argValue}.json`;
        }
        if (Object.keys(args).length === 2) {
            const [firstArg, secondArg] = Object.values(args);
            return `${toolDir}/${firstArg}/${secondArg}.json`;
        }
        const argString = Object.entries(args)
            .sort(([a], [b]) => a.localeCompare(b))
            .map(([k, v]) => `${k}=${v}`)
            .join('&');
        const hash = Buffer.from(argString).toString('base64').replace(/[/+=]/g, '_');
        return `${toolDir}/${hash}.json`;
    }
}
