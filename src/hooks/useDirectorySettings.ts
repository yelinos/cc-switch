import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { homeDir, join } from "@tauri-apps/api/path";
import { settingsApi } from "@/lib/api";
import type { SettingsFormState } from "@/hooks/useSettingsForm";

export type DirectoryAppId = "pi" | "omp";
type DirectoryKey = "appConfig" | DirectoryAppId;

export interface ResolvedDirectories {
  appConfig: string;
  pi: string;
  omp: string;
}

const META: Record<
  DirectoryAppId,
  { field: "piConfigDir" | "ompConfigDir"; folder: string }
> = {
  pi: { field: "piConfigDir", folder: ".pi/agent" },
  omp: { field: "ompConfigDir", folder: ".omp/agent" },
};

const clean = (value?: string | null) => value?.trim() || undefined;

async function defaultDir(key: DirectoryKey) {
  const home = await homeDir();
  return join(home, key === "appConfig" ? ".pi-switch" : META[key].folder);
}

export interface UseDirectorySettingsResult {
  appConfigDir?: string;
  resolvedDirs: ResolvedDirectories;
  isLoading: boolean;
  initialAppConfigDir?: string;
  updateDirectory: (app: DirectoryAppId, value?: string) => void;
  updateAppConfigDir: (value?: string) => void;
  browseDirectory: (app: DirectoryAppId) => Promise<void>;
  browseAppConfigDir: () => Promise<void>;
  resetDirectory: (app: DirectoryAppId) => Promise<void>;
  resetAppConfigDir: () => Promise<void>;
  resetAllDirectories: (
    overrides?: Partial<Record<DirectoryAppId, string | undefined>>,
  ) => void;
}

export function useDirectorySettings({
  onUpdateSettings,
}: {
  settings: SettingsFormState | null;
  onUpdateSettings: (updates: Partial<SettingsFormState>) => void;
}): UseDirectorySettingsResult {
  const { t } = useTranslation();
  const [appConfigDir, setAppConfigDir] = useState<string>();
  const [resolvedDirs, setResolvedDirs] = useState<ResolvedDirectories>({
    appConfig: "",
    pi: "",
    omp: "",
  });
  const [isLoading, setIsLoading] = useState(true);
  const defaults = useRef<ResolvedDirectories>({
    appConfig: "",
    pi: "",
    omp: "",
  });
  const initialAppConfigDir = useRef<string>();

  useEffect(() => {
    let active = true;
    void Promise.all([
      settingsApi.getAppConfigDirOverride(),
      settingsApi.getConfigDir("pi"),
      settingsApi.getConfigDir("omp"),
      defaultDir("appConfig"),
      defaultDir("pi"),
      defaultDir("omp"),
    ])
      .then(([override, pi, omp, appDefault, piDefault, ompDefault]) => {
        if (!active) return;
        defaults.current = {
          appConfig: appDefault,
          pi: piDefault,
          omp: ompDefault,
        };
        const normalized = clean(override);
        setAppConfigDir(normalized);
        initialAppConfigDir.current = normalized;
        setResolvedDirs({
          appConfig: normalized ?? appDefault,
          pi: pi || piDefault,
          omp: omp || ompDefault,
        });
      })
      .catch((error) => console.error("Failed to load directories", error))
      .finally(() => active && setIsLoading(false));
    return () => {
      active = false;
    };
  }, []);

  const update = useCallback(
    (key: DirectoryKey, value?: string) => {
      const normalized = clean(value);
      if (key === "appConfig") setAppConfigDir(normalized);
      else onUpdateSettings({ [META[key].field]: normalized });
      setResolvedDirs((current) => ({
        ...current,
        [key]: normalized ?? defaults.current[key],
      }));
    },
    [onUpdateSettings],
  );

  const browse = useCallback(
    async (key: DirectoryKey) => {
      try {
        const selected = await settingsApi.selectConfigDirectory(
          resolvedDirs[key],
        );
        if (selected) update(key, selected);
      } catch (error) {
        console.error("Failed to select directory", error);
        toast.error(t("settings.advanced.configDir.selectFailed"));
      }
    },
    [resolvedDirs, t, update],
  );

  return {
    appConfigDir,
    resolvedDirs,
    isLoading,
    initialAppConfigDir: initialAppConfigDir.current,
    updateDirectory: (app, value) => update(app, value),
    updateAppConfigDir: (value) => update("appConfig", value),
    browseDirectory: (app) => browse(app),
    browseAppConfigDir: () => browse("appConfig"),
    resetDirectory: async (app) => update(app),
    resetAppConfigDir: async () => update("appConfig"),
    resetAllDirectories: (overrides = {}) => {
      update("pi", overrides.pi);
      update("omp", overrides.omp);
    },
  };
}
