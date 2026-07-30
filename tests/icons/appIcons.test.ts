import { describe, expect, it } from "vitest";

import {
  getIconMetadata,
  getIconUrl,
  hasIcon,
  isUrlIcon,
} from "@/icons/extracted";

describe("application icons", () => {
  it.each([
    ["pi", "Pi"],
    ["omp", "Oh My Pi"],
  ])("registers the %s icon and metadata", (icon, displayName) => {
    expect(hasIcon(icon)).toBe(true);
    expect(isUrlIcon(icon)).toBe(true);
    expect(getIconUrl(icon)).toBeTruthy();
    expect(getIconMetadata(icon)?.displayName).toBe(displayName);
  });
});
