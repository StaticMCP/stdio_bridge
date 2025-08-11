interface ResourceManifest {
    uri: string;
    name: string;
    description: string;
    mimeType?: string;
}
interface ToolManifest {
    name: string;
    description: string;
    inputSchema?: object;
}
interface Manifest {
    serverInfo?: {
        name?: string;
        version?: string;
    };
    capabilities?: {
        resources?: ResourceManifest[];
        tools?: ToolManifest[];
    };
}
export declare class GenericStaticMCPBridge {
    baseUrl: string;
    localDir: string | null;
    manifest: Manifest | null;
    isRemote: boolean;
    constructor(baseUrl: string, localDir?: string | null);
    loadJson(relativePath: string): Promise<any>;
    loadManifest(): Promise<Manifest>;
    uriToPath(uri: string): string;
    toolToPath(toolName: string, args: Record<string, any>): string;
}
export {};
