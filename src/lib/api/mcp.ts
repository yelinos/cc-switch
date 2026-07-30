import { invoke } from "@tauri-apps/api/core";
import type { McpServer, McpServersMap } from "@/types";
import type { AppId } from "@/lib/api/types";

export const mcpApi = {
  getAllServers: (): Promise<McpServersMap> => invoke("get_mcp_servers"),
  upsertUnifiedServer: (server: McpServer): Promise<void> =>
    invoke("upsert_mcp_server", { server }),
  deleteUnifiedServer: (id: string): Promise<boolean> =>
    invoke("delete_mcp_server", { id }),
  toggleApp: (serverId: string, app: AppId, enabled: boolean): Promise<void> =>
    invoke("toggle_mcp_app", { serverId, app, enabled }),
  importFromApps: (): Promise<number> => invoke("import_mcp_from_apps"),
};
