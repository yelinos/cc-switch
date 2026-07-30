import { invoke } from "@tauri-apps/api/core";
import type { UsageResult, UsageTemplateType } from "@/types";
import type { AppId } from "./types";

/**
 * Provider-defined quota queries. Pi Switch 0.1 does not collect aggregate
 * request or cost analytics.
 */
export const usageApi = {
  query: async (providerId: string, appId: AppId): Promise<UsageResult> => {
    return invoke("queryProviderUsage", { providerId, app: appId });
  },

  testScript: async (
    providerId: string,
    appId: AppId,
    scriptCode: string,
    timeout?: number,
    apiKey?: string,
    baseUrl?: string,
    accessToken?: string,
    userId?: string,
    templateType?: UsageTemplateType,
  ): Promise<UsageResult> => {
    return invoke("testUsageScript", {
      providerId,
      app: appId,
      scriptCode,
      timeout,
      apiKey,
      baseUrl,
      accessToken,
      userId,
      templateType,
    });
  },
};
