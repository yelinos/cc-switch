import type { LocalUsageRangePreset } from "@/types/localUsage";

const DAY_MS = 24 * 60 * 60 * 1000;

export interface ResolvedLocalUsageRange {
  startDate?: number;
  endDate: number;
}

function startOfLocalDay(nowMs: number): number {
  const now = new Date(nowMs);
  return new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
}

export function resolveLocalUsageRange(
  preset: LocalUsageRangePreset,
  nowMs: number = Date.now(),
): ResolvedLocalUsageRange {
  const endDate = Math.floor(nowMs / 1000);
  if (preset === "all") return { endDate };
  if (preset === "today") {
    return {
      startDate: Math.floor(startOfLocalDay(nowMs) / 1000),
      endDate,
    };
  }
  if (preset === "1d") {
    return { startDate: endDate - 24 * 60 * 60, endDate };
  }

  const days = preset === "7d" ? 7 : preset === "14d" ? 14 : 30;
  return {
    startDate: Math.floor(startOfLocalDay(nowMs - (days - 1) * DAY_MS) / 1000),
    endDate,
  };
}
