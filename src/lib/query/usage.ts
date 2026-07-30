import type { AppId } from "@/lib/api/types";

/**
 * Query keys for provider-defined quota scripts.
 *
 * Aggregate proxy/session analytics were intentionally removed from the
 * Pi Switch 0.1 MVP.
 */
export const usageKeys = {
  all: ["provider-usage"] as const,
  script: (providerId: string, appId: AppId) =>
    [...usageKeys.all, appId, providerId] as const,
};
