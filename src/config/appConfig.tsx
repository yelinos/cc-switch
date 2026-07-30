import type React from "react";
import type { AppId } from "@/lib/api/types";
import { ProviderIcon } from "@/components/ProviderIcon";

export interface AppConfig {
  label: string;
  icon: React.ReactNode;
  activeClass: string;
  badgeClass: string;
}

export const APP_IDS: AppId[] = ["pi", "omp"];
export const SKILLS_APP_IDS: AppId[] = ["pi", "omp"];
export const MCP_APP_IDS: "omp"[] = ["omp"];

export const APP_ICON_MAP: Record<AppId, AppConfig> = {
  pi: {
    label: "Pi",
    icon: <ProviderIcon icon="pi" name="Pi" size={14} />,
    activeClass:
      "bg-fuchsia-500/10 ring-1 ring-fuchsia-500/20 hover:bg-fuchsia-500/20 text-fuchsia-700 dark:text-fuchsia-300",
    badgeClass:
      "bg-fuchsia-500/10 text-fuchsia-700 dark:text-fuchsia-300 hover:bg-fuchsia-500/20 border-0 gap-1.5",
  },
  omp: {
    label: "Oh My Pi",
    icon: <ProviderIcon icon="omp" name="Oh My Pi" size={14} />,
    activeClass:
      "bg-sky-500/10 ring-1 ring-sky-500/20 hover:bg-sky-500/20 text-sky-700 dark:text-sky-300",
    badgeClass:
      "bg-sky-500/10 text-sky-700 dark:text-sky-300 hover:bg-sky-500/20 border-0 gap-1.5",
  },
};
