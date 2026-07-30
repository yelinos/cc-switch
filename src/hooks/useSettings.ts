import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { providersApi, settingsApi } from "@/lib/api";
import { syncCurrentProvidersLiveSafe } from "@/utils/postChangeSync";
import { useSettingsQuery, useSaveSettingsMutation } from "@/lib/query";
import type { Settings } from "@/types";
import {
  useSettingsForm,
  type SettingsFormState,
} from "@/hooks/useSettingsForm";
import {
  useDirectorySettings,
  type DirectoryAppId,
  type ResolvedDirectories,
} from "@/hooks/useDirectorySettings";
import { useSettingsMetadata } from "@/hooks/useSettingsMetadata";

interface SaveResult {
  requiresRestart: boolean;
}

export type { SettingsFormState, ResolvedDirectories };

const clean = (value?: string | null) => value?.trim() || undefined;

export function useSettings() {
  const { t } = useTranslation();
  const { data } = useSettingsQuery();
  const saveMutation = useSaveSettingsMutation();
  const form = useSettingsForm();
  const directory = useDirectorySettings({
    settings: form.settings,
    onUpdateSettings: form.updateSettings,
  });
  const metadata = useSettingsMetadata();

  const resetSettings = useCallback(() => {
    form.resetSettings(data ?? null);
    form.syncLanguage(form.initialLanguage);
    directory.resetAllDirectories({
      pi: clean(data?.piConfigDir),
      omp: clean(data?.ompConfigDir),
    });
    metadata.setRequiresRestart(false);
  }, [data, directory, form, metadata]);

  const persist = useCallback(
    async (
      next: SettingsFormState,
      options: { appConfigDir?: string; silent?: boolean; full?: boolean } = {},
    ): Promise<SaveResult> => {
      const { webdavSync: _webdav, s3Sync: _s3, ...rest } = next;
      const payload: Settings = {
        ...rest,
        piConfigDir: clean(next.piConfigDir),
        ompConfigDir: clean(next.ompConfigDir),
        language: next.language,
      };
      await saveMutation.mutateAsync(payload);

      if (
        payload.launchOnStartup !== undefined &&
        payload.launchOnStartup !== data?.launchOnStartup
      ) {
        await settingsApi.setAutoLaunch(payload.launchOnStartup);
      }
      if (options.full) {
        await settingsApi.setAppConfigDirOverride(
          clean(options.appConfigDir) ?? null,
        );
        const dirsChanged =
          clean(payload.piConfigDir) !== clean(data?.piConfigDir) ||
          clean(payload.ompConfigDir) !== clean(data?.ompConfigDir);
        if (dirsChanged) await syncCurrentProvidersLiveSafe();
      }
      localStorage.setItem("language", payload.language || "zh");
      await providersApi.updateTrayMenu().catch(() => undefined);

      const appDirChanged =
        options.full &&
        clean(options.appConfigDir) !== clean(directory.initialAppConfigDir);
      metadata.setRequiresRestart(Boolean(appDirChanged));
      if (!options.silent) toast.success(t("notifications.settingsSaved"));
      return { requiresRestart: Boolean(appDirChanged) };
    },
    [data, directory.initialAppConfigDir, metadata, saveMutation, t],
  );

  const autoSaveSettings = useCallback(
    async (updates: Partial<SettingsFormState>) => {
      if (!form.settings) return null;
      return persist({ ...form.settings, ...updates }, { silent: true });
    },
    [form.settings, persist],
  );

  const saveSettings = useCallback(
    async (
      overrides: Partial<SettingsFormState> = {},
      options: { silent?: boolean } = {},
    ) => {
      if (!form.settings) return null;
      return persist(
        { ...form.settings, ...overrides },
        {
          appConfigDir: directory.appConfigDir,
          silent: options.silent,
          full: true,
        },
      );
    },
    [directory.appConfigDir, form.settings, persist],
  );

  const isLoading = useMemo(
    () => form.isLoading || directory.isLoading || metadata.isLoading,
    [directory.isLoading, form.isLoading, metadata.isLoading],
  );

  return {
    settings: form.settings,
    isLoading,
    isSaving: saveMutation.isPending,
    isPortable: metadata.isPortable,
    appConfigDir: directory.appConfigDir,
    resolvedDirs: directory.resolvedDirs,
    requiresRestart: metadata.requiresRestart,
    updateSettings: form.updateSettings,
    updateDirectory: directory.updateDirectory as (
      app: DirectoryAppId,
      value?: string,
    ) => void,
    updateAppConfigDir: directory.updateAppConfigDir,
    browseDirectory: directory.browseDirectory,
    browseAppConfigDir: directory.browseAppConfigDir,
    resetDirectory: directory.resetDirectory,
    resetAppConfigDir: directory.resetAppConfigDir,
    saveSettings,
    autoSaveSettings,
    resetSettings,
    acknowledgeRestart: metadata.acknowledgeRestart,
  };
}
