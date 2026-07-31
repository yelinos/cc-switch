import type { AppId } from "@/lib/api/types";

/**
 * Query keys for provider-defined quota scripts.
 *
 * Local session analytics use their own query-key namespace in localUsage.ts.
 */
export const usageKeys = {
  all: ["provider-usage"] as const,
  script: (providerId: string, appId: AppId) =>
    [...usageKeys.all, appId, providerId] as const,
};
