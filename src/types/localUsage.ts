import type { AppId } from "@/lib/api/types";

export type LocalUsageRangePreset =
  | "today"
  | "1d"
  | "7d"
  | "14d"
  | "30d"
  | "all";

export interface LocalUsageQuery {
  appType: AppId;
  startDate?: number;
  endDate?: number;
  providerId?: string;
  model?: string;
  successful?: boolean;
  page?: number;
  pageSize?: number;
}

export interface LocalUsageSummary {
  totalRequests: number;
  successfulRequests: number;
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheWriteTokens: number;
  totalCostUsd?: number | null;
  pricedRequests: number;
  cacheHitRate: number;
}

export interface LocalUsageTrendPoint {
  bucketStart: number;
  requestCount: number;
  totalTokens: number;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheWriteTokens: number;
  totalCostUsd?: number | null;
}

export interface LocalUsageProviderStats {
  providerId: string;
  requestCount: number;
  totalTokens: number;
  totalCostUsd?: number | null;
  pricedRequests: number;
  successRate: number;
  averageDurationMs?: number | null;
}

export interface LocalUsageModelStats {
  model: string;
  requestCount: number;
  totalTokens: number;
  totalCostUsd?: number | null;
  pricedRequests: number;
}

export interface LocalUsageRequestLog {
  requestId: string;
  providerId: string;
  model: string;
  inputTokens: number;
  outputTokens: number;
  cacheReadTokens: number;
  cacheWriteTokens: number;
  totalTokens: number;
  totalCostUsd?: number | null;
  durationMs?: number | null;
  firstTokenMs?: number | null;
  successful: boolean;
  createdAt: number;
}

export interface LocalUsageDashboardData {
  appType: AppId;
  summary: LocalUsageSummary;
  trends: LocalUsageTrendPoint[];
  providerStats: LocalUsageProviderStats[];
  modelStats: LocalUsageModelStats[];
  requestLogs: LocalUsageRequestLog[];
  totalLogs: number;
  providerOptions: string[];
  modelOptions: string[];
  filesScanned: number;
  skippedLines: number;
}
