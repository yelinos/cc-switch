import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { APP_IDS, MCP_APP_IDS, SKILLS_APP_IDS } from "@/config/appConfig";
import { piProviderPresets } from "@/config/piProviderPresets";
import { iconList } from "@/icons/extracted";
import packageManifest from "../../package.json";
import tauriConfig from "../../src-tauri/tauri.conf.json";

const PI_FAMILY = ["pi", "omp"];
const PI_SWITCH_WIX_UPGRADE_CODE = "001b8e88-04ee-58e3-83f0-470563e2dffc";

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

  it("keeps Pi Switch installation identity separate from CC Switch", () => {
    expect(packageManifest.name).toBe("pi-switch");
    expect(tauriConfig.productName).toBe("Pi Switch");
    expect(tauriConfig.identifier).toBe("io.piswitch.desktop");
    expect(tauriConfig.bundle.publisher).toBe("Pi Switch Contributors");
    expect(tauriConfig.plugins["deep-link"].desktop.schemes).toEqual([
      "piswitch",
    ]);
    expect(tauriConfig.bundle.windows.wix.upgradeCode).toBe(
      PI_SWITCH_WIX_UPGRADE_CODE,
    );
  });

  it("rejects stale or mislabeled Windows installer artifacts", () => {
    const testWorkflow = readFileSync(
      resolve(process.cwd(), ".github/workflows/windows-test-build.yml"),
      "utf8",
    );
    const releaseWorkflow = readFileSync(
      resolve(process.cwd(), ".github/workflows/release.yml"),
      "utf8",
    );

    expect(testWorkflow).not.toMatch(/^\s+src-tauri\/target\s*$/m);
    expect(testWorkflow).toContain("Clean stale Windows bundles");
    expect(testWorkflow).toContain("verify-windows-msi.ps1");
    expect(releaseWorkflow).toContain("verify-windows-msi.ps1");
  });
});
