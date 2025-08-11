import assert from 'assert';
import fs from 'fs/promises';
import path from 'path';
import { GenericStaticMCPBridge } from '../../src/node/bridge.js';
async function setupMockDir() {
    const tmpDir = path.join(process.cwd(), 'tmp-mcp-test');
    await fs.rm(tmpDir, { recursive: true, force: true }).catch(() => { });
    await fs.mkdir(tmpDir, { recursive: true });
    await fs.mkdir(path.join(tmpDir, 'resources'), { recursive: true });
    await fs.mkdir(path.join(tmpDir, 'tools', 'list_docs'), { recursive: true });
    // Write manifest
    const manifest = {
        serverInfo: { name: 'Test Server', version: '1.0.0' },
        capabilities: {
            resources: [
                { uri: 'docs://getting-started', name: 'Getting Started', description: 'Test doc', mimeType: 'text/markdown' }
            ],
            tools: [
                { name: 'list_docs', description: 'List docs', inputSchema: { type: 'object' } }
            ]
        }
    };
    await fs.writeFile(path.join(tmpDir, 'mcp.json'), JSON.stringify(manifest));
    // Write resource file for docs://getting-started
    const resourceFile = {
        contents: [
            {
                uri: 'docs://getting-started',
                mimeType: 'text/markdown',
                text: '# Getting Started\nHello world!',
                metadata: { title: 'Getting Started', description: 'Test doc' }
            }
        ]
    };
    await fs.writeFile(path.join(tmpDir, 'resources', 'getting-started.json'), JSON.stringify(resourceFile));
    // Write resource file for docs://docs/getting-started
    await fs.mkdir(path.join(tmpDir, 'resources', 'docs'), { recursive: true });
    const resourceFileSubpath = {
        contents: [
            {
                uri: 'docs://docs/getting-started',
                mimeType: 'text/markdown',
                text: '# Getting Started Subpath\nHello again!',
                metadata: { title: 'Getting Started Subpath', description: 'Test doc subpath' }
            }
        ]
    };
    await fs.writeFile(path.join(tmpDir, 'resources', 'docs/getting-started.json'), JSON.stringify(resourceFileSubpath));
    // Write resource file for blog://2024-01-15-welcome
    const blogResourceFile = {
        contents: [
            {
                uri: 'blog://2024-01-15-welcome',
                mimeType: 'text/markdown',
                text: '# Welcome Blog\nBlog content!',
                metadata: { title: 'Welcome Blog', description: 'Blog post' }
            }
        ]
    };
    await fs.writeFile(path.join(tmpDir, 'resources', '2024-01-15-welcome.json'), JSON.stringify(blogResourceFile));
    // Write resource file for blog://blog/2024-01-15-welcome
    await fs.mkdir(path.join(tmpDir, 'resources', 'blog'), { recursive: true });
    const blogResourceFileSubpath = {
        contents: [
            {
                uri: 'blog://blog/2024-01-15-welcome',
                mimeType: 'text/markdown',
                text: '# Welcome Blog Subpath\nBlog content subpath!',
                metadata: { title: 'Welcome Blog Subpath', description: 'Blog post subpath' }
            }
        ]
    };
    await fs.writeFile(path.join(tmpDir, 'resources', 'blog/2024-01-15-welcome.json'), JSON.stringify(blogResourceFileSubpath));
    // Write tool response file
    const toolFile = {
        content: [
            {
                type: 'text',
                text: JSON.stringify([{ uri: 'docs://getting-started', name: 'Getting Started', description: 'Test doc', mimeType: 'text/markdown' }])
            }
        ]
    };
    await fs.writeFile(path.join(tmpDir, 'tools', 'list_docs', 'docs.json'), JSON.stringify(toolFile));
    return tmpDir;
}
async function testManifestLoading() {
    const tmpDir = await setupMockDir();
    const bridge = new GenericStaticMCPBridge(tmpDir, tmpDir);
    const manifest = await bridge.loadManifest();
    assert.strictEqual(manifest.serverInfo?.name, 'Test Server');
    assert.strictEqual(manifest.serverInfo?.version, '1.0.0');
    assert.ok(Array.isArray(manifest.capabilities?.resources));
    assert.ok(Array.isArray(manifest.capabilities?.tools));
    await fs.rm(tmpDir, { recursive: true, force: true });
}
async function testResourceReading() {
    const tmpDir = await setupMockDir();
    const bridge = new GenericStaticMCPBridge(tmpDir, tmpDir);
    // Test docs://getting-started
    let resourcePath = bridge.uriToPath('docs://getting-started');
    let resource = await bridge.loadJson(resourcePath);
    assert.ok(resource.contents);
    assert.strictEqual(resource.contents[0].uri, 'docs://getting-started');
    assert.strictEqual(resource.contents[0].mimeType, 'text/markdown');
    assert.ok(resource.contents[0].text.includes('Getting Started'));
    // Test docs://docs/getting-started
    resourcePath = bridge.uriToPath('docs://docs/getting-started');
    resource = await bridge.loadJson(resourcePath);
    assert.ok(resource.contents);
    assert.strictEqual(resource.contents[0].uri, 'docs://docs/getting-started');
    assert.strictEqual(resource.contents[0].mimeType, 'text/markdown');
    assert.ok(resource.contents[0].text.includes('Subpath'));
    // Test blog://2024-01-15-welcome
    resourcePath = bridge.uriToPath('blog://2024-01-15-welcome');
    resource = await bridge.loadJson(resourcePath);
    assert.ok(resource.contents);
    assert.strictEqual(resource.contents[0].uri, 'blog://2024-01-15-welcome');
    assert.strictEqual(resource.contents[0].mimeType, 'text/markdown');
    assert.ok(resource.contents[0].text.includes('Welcome Blog'));
    // Test blog://blog/2024-01-15-welcome
    resourcePath = bridge.uriToPath('blog://blog/2024-01-15-welcome');
    resource = await bridge.loadJson(resourcePath);
    assert.ok(resource.contents);
    assert.strictEqual(resource.contents[0].uri, 'blog://blog/2024-01-15-welcome');
    assert.strictEqual(resource.contents[0].mimeType, 'text/markdown');
    assert.ok(resource.contents[0].text.includes('Subpath'));
    await fs.rm(tmpDir, { recursive: true, force: true });
}
async function testToolResponse() {
    const tmpDir = await setupMockDir();
    const bridge = new GenericStaticMCPBridge(tmpDir, tmpDir);
    const toolPathWithArg = bridge.toolToPath('list_docs', { type: 'docs' });
    const result = await bridge.loadJson(toolPathWithArg);
    assert.ok(result.content);
    assert.strictEqual(result.content[0].type, 'text');
    const parsed = JSON.parse(result.content[0].text);
    assert.ok(Array.isArray(parsed));
    assert.strictEqual(parsed[0].name, 'Getting Started');
    await fs.rm(tmpDir, { recursive: true, force: true });
}
async function runAllTests() {
    await testManifestLoading();
    await testResourceReading();
    await testToolResponse();
    console.log('✅ All bridge tests passed');
}
runAllTests().catch(e => {
    console.error('❌ Bridge tests failed:', e);
    process.exit(1);
});
