import { invoke } from "@tauri-apps/api/core";
import type { Provider } from "@/types";
import type { AppId } from "@/lib/api/types";

export interface ProviderSortUpdate {
  id: string;
  sortIndex: number;
}

export interface SwitchResult {
  warnings: string[];
}

export const providersApi = {
  getAll: (appId: AppId): Promise<Record<string, Provider>> =>
    invoke("get_providers", { app: appId }),
  getCurrent: (appId: AppId): Promise<string> =>
    invoke("get_current_provider", { app: appId }),
  add: (
    provider: Provider,
    appId: AppId,
    addToLive?: boolean,
  ): Promise<boolean> =>
    invoke("add_provider", { provider, app: appId, addToLive }),
  update: (
    provider: Provider,
    appId: AppId,
    originalId?: string,
  ): Promise<boolean> =>
    invoke("update_provider", { provider, app: appId, originalId }),
  delete: (id: string, appId: AppId): Promise<boolean> =>
    invoke("delete_provider", { id, app: appId }),
  removeFromLiveConfig: (id: string, appId: AppId): Promise<boolean> =>
    invoke("remove_provider_from_live_config", { id, app: appId }),
  switch: (id: string, appId: AppId): Promise<SwitchResult> =>
    invoke("switch_provider", { id, app: appId }),
  updateTrayMenu: (): Promise<boolean> => invoke("update_tray_menu"),
  updateSortOrder: (
    updates: ProviderSortUpdate[],
    appId: AppId,
  ): Promise<boolean> =>
    invoke("update_providers_sort_order", { updates, app: appId }),
  importPiFromLive: (): Promise<number> =>
    invoke("import_pi_providers_from_live"),
  importOmpFromLive: (): Promise<number> =>
    invoke("import_omp_providers_from_live"),
  getPiLiveProviderIds: (): Promise<string[]> =>
    invoke("get_pi_live_provider_ids"),
  getOmpLiveProviderIds: (): Promise<string[]> =>
    invoke("get_omp_live_provider_ids"),
};
