import { describe, expect, it } from "vitest";
import { resolveLocalUsageRange } from "@/lib/localUsageRange";

describe("resolveLocalUsageRange", () => {
  const now = new Date(2026, 6, 30, 18, 0, 0).getTime();

  it("uses the local calendar boundary for today", () => {
    const range = resolveLocalUsageRange("today", now);
    expect(range.startDate).toBe(
      Math.floor(new Date(2026, 6, 30, 0, 0, 0).getTime() / 1000),
    );
    expect(range.endDate).toBe(Math.floor(now / 1000));
  });

  it("uses an exact rolling 24 hour window for 1d", () => {
    const range = resolveLocalUsageRange("1d", now);
    expect(range.endDate - (range.startDate ?? 0)).toBe(24 * 60 * 60);
  });

  it("leaves all-time queries without a lower bound", () => {
    expect(resolveLocalUsageRange("all", now)).toEqual({
      endDate: Math.floor(now / 1000),
    });
  });
});
