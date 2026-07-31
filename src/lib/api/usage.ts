import { invoke } from "@tauri-apps/api/core";
import type { UsageResult, UsageTemplateType } from "@/types";
import type {
  LocalUsageDashboardData,
  LocalUsageQuery,
} from "@/types/localUsage";
import type { AppId } from "./types";

/** Local session analytics plus provider-defined quota queries. */
export const usageApi = {
  getLocalDashboard: async (
    query: LocalUsageQuery,
  ): Promise<LocalUsageDashboardData> => {
    return invoke("get_local_usage_dashboard", { query });
  },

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
