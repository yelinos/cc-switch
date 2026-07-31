import { keepPreviousData, useQuery } from "@tanstack/react-query";
import { usageApi } from "@/lib/api/usage";
import type { LocalUsageQuery } from "@/types/localUsage";

export const localUsageKeys = {
  all: ["local-session-usage"] as const,
  dashboard: (query: LocalUsageQuery) =>
    [...localUsageKeys.all, query] as const,
};

export function useLocalUsageDashboard(query: LocalUsageQuery) {
  return useQuery({
    queryKey: localUsageKeys.dashboard(query),
    queryFn: () => usageApi.getLocalDashboard(query),
    placeholderData: keepPreviousData,
    staleTime: 10_000,
  });
}
