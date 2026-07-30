import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";

import {
  getIconMetadata,
  getIconUrl,
  hasIcon,
  isUrlIcon,
} from "@/icons/extracted";

const PNG_SIGNATURE = Buffer.from([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
]);

function readPngBitDepth(data: Buffer): number {
  if (!data.subarray(0, PNG_SIGNATURE.length).equals(PNG_SIGNATURE)) {
    throw new Error("Expected PNG data");
  }
  return data.readUInt8(24);
}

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

  it("uses Windows-compatible 8-bit PNG data in application assets", () => {
    const pngPaths = [
      "src/assets/icons/app-icon.png",
      "src-tauri/icons/icon.png",
      "src-tauri/icons/128x128.png",
      "src-tauri/icons/128x128@2x.png",
      "src-tauri/icons/32x32.png",
    ];

    for (const pngPath of pngPaths) {
      const data = readFileSync(resolve(process.cwd(), pngPath));
      expect(readPngBitDepth(data), pngPath).toBe(8);
    }

    const ico = readFileSync(
      resolve(process.cwd(), "src-tauri/icons/icon.ico"),
    );
    const imageCount = ico.readUInt16LE(4);
    let embeddedPngCount = 0;

    for (let index = 0; index < imageCount; index += 1) {
      const entryOffset = 6 + index * 16;
      const imageOffset = ico.readUInt32LE(entryOffset + 12);
      const image = ico.subarray(imageOffset);
      if (image.subarray(0, PNG_SIGNATURE.length).equals(PNG_SIGNATURE)) {
        embeddedPngCount += 1;
        expect(readPngBitDepth(image), `ICO layer ${index}`).toBe(8);
      }
    }

    expect(embeddedPngCount).toBeGreaterThan(0);
  });
});
