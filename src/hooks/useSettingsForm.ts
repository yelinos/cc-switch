import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSettingsQuery } from "@/lib/query";
import type { Settings } from "@/types";

type Language = "zh" | "en";
export type SettingsFormState = Omit<Settings, "language"> & {
  language: Language;
};

const normalizeLanguage = (value?: string | null): Language =>
  value?.toLowerCase().startsWith("en") ? "en" : "zh";
const clean = (value?: string | null) => value?.trim() || undefined;

export interface UseSettingsFormResult {
  settings: SettingsFormState | null;
  isLoading: boolean;
  initialLanguage: Language;
  updateSettings: (updates: Partial<SettingsFormState>) => void;
  resetSettings: (serverData: Settings | null) => void;
  readPersistedLanguage: () => Language;
  syncLanguage: (lang: Language) => void;
}

export function useSettingsForm(): UseSettingsFormResult {
  const { i18n } = useTranslation();
  const { data, isLoading } = useSettingsQuery();
  const [settings, setSettings] = useState<SettingsFormState | null>(null);
  const initialLanguage = useRef<Language>("zh");

  const readPersistedLanguage = useCallback(
    () =>
      normalizeLanguage(
        typeof window !== "undefined"
          ? localStorage.getItem("language") || i18n.language
          : i18n.language,
      ),
    [i18n.language],
  );
  const syncLanguage = useCallback(
    (language: Language) => {
      if (normalizeLanguage(i18n.language) !== language) {
        void i18n.changeLanguage(language);
      }
    },
    [i18n],
  );
  const normalize = useCallback(
    (source: Settings): SettingsFormState => ({
      ...source,
      language: normalizeLanguage(source.language || readPersistedLanguage()),
      showInTray: source.showInTray ?? true,
      minimizeToTrayOnClose: source.minimizeToTrayOnClose ?? true,
      useAppWindowControls: source.useAppWindowControls ?? false,
      silentStartup: source.silentStartup ?? false,
      piConfigDir: clean(source.piConfigDir),
      ompConfigDir: clean(source.ompConfigDir),
    }),
    [readPersistedLanguage],
  );

  useEffect(() => {
    if (!data) return;
    const next = normalize(data);
    setSettings(next);
    initialLanguage.current = next.language;
    syncLanguage(next.language);
  }, [data, normalize, syncLanguage]);

  const updateSettings = useCallback(
    (updates: Partial<SettingsFormState>) => {
      setSettings((current) => {
        if (!current) return current;
        const next = { ...current, ...updates };
        if (updates.language) syncLanguage(updates.language);
        return next;
      });
    },
    [syncLanguage],
  );

  const resetSettings = useCallback(
    (source: Settings | null) => {
      if (!source) return;
      const next = normalize(source);
      setSettings(next);
      syncLanguage(next.language);
    },
    [normalize, syncLanguage],
  );

  return {
    settings,
    isLoading,
    initialLanguage: initialLanguage.current,
    updateSettings,
    resetSettings,
    readPersistedLanguage,
    syncLanguage,
  };
}
