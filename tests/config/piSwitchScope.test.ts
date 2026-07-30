import { describe, expect, it } from "vitest";
import { APP_IDS, MCP_APP_IDS, SKILLS_APP_IDS } from "@/config/appConfig";
import { piProviderPresets } from "@/config/piProviderPresets";
import { iconList } from "@/icons/extracted";
import packageManifest from "../../package.json";
import tauriConfig from "../../src-tauri/tauri.conf.json";

const PI_FAMILY = ["pi", "omp"];

describe("Pi Switch scope", () => {
  it("exposes only Pi and Oh My Pi as applications", () => {
    expect(APP_IDS).toEqual(PI_FAMILY);
    expect(SKILLS_APP_IDS).toEqual(PI_FAMILY);
  });

  it("enables native MCP only for Oh My Pi", () => {
    expect(MCP_APP_IDS).toEqual(["omp"]);
  });

  it("ships Pi-family provider presets and a curated icon set", () => {
    expect(piProviderPresets.length).toBeGreaterThan(0);
    expect(
      piProviderPresets.some((preset) => preset.settingsConfig.models?.length),
    ).toBe(true);
    expect(iconList).toEqual(
      expect.arrayContaining([
        "pi",
        "omp",
        "openai",
        "anthropic",
        "openrouter",
      ]),
    );
    expect(iconList).not.toEqual(
      expect.arrayContaining(["openclaw", "opencode", "hermes"]),
    );
  });

  it("keeps automatic application updates disabled for the 0.1 release", () => {
    expect(packageManifest.dependencies).not.toHaveProperty(
      "@tauri-apps/plugin-updater",
    );
    expect(tauriConfig.bundle.createUpdaterArtifacts).toBe(false);
    expect(tauriConfig.plugins).not.toHaveProperty("updater");
  });
});
