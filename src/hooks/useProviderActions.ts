import { useCallback } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { useTranslation } from "react-i18next";
import { providersApi, type AppId } from "@/lib/api";
import type { Provider, UsageScript } from "@/types";
import {
  useAddProviderMutation,
  useUpdateProviderMutation,
  useDeleteProviderMutation,
  useSwitchProviderMutation,
} from "@/lib/query";
import { usageKeys } from "@/lib/query/usage";

export function useProviderActions(activeApp: AppId) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const addMutation = useAddProviderMutation(activeApp);
  const updateMutation = useUpdateProviderMutation(activeApp);
  const deleteMutation = useDeleteProviderMutation(activeApp);
  const switchMutation = useSwitchProviderMutation(activeApp);

  const addProvider = useCallback(
    async (
      provider: Omit<Provider, "id"> & {
        providerKey?: string;
        addToLive?: boolean;
      },
    ) => {
      await addMutation.mutateAsync(provider);
    },
    [addMutation],
  );

  const updateProvider = useCallback(
    async (provider: Provider, originalId?: string) => {
      await updateMutation.mutateAsync({ provider, originalId });
      await providersApi.updateTrayMenu().catch(() => undefined);
    },
    [updateMutation],
  );

  const switchProvider = useCallback(
    async (provider: Provider) => {
      const result = await switchMutation.mutateAsync(provider.id);
      if (result?.warnings?.length) {
        toast.warning(
          t("notifications.switchWarning", {
            defaultValue: "Provider 已启用，但部分附加同步失败",
          }),
        );
      } else {
        toast.success(
          t("notifications.switchSuccess", {
            defaultValue: "Provider 已启用",
          }),
        );
      }
    },
    [switchMutation, t],
  );

  const deleteProvider = useCallback(
    async (id: string) => deleteMutation.mutateAsync(id),
    [deleteMutation],
  );

  const saveUsageScript = useCallback(
    async (provider: Provider, script: UsageScript) => {
      const updated: Provider = {
        ...provider,
        meta: { ...provider.meta, usage_script: script },
      };
      await providersApi.update(updated, activeApp);
      await queryClient.invalidateQueries({
        queryKey: ["providers", activeApp],
      });
      await queryClient.invalidateQueries({
        queryKey: usageKeys.script(provider.id, activeApp),
      });
      toast.success(t("provider.usageSaved"));
    },
    [activeApp, queryClient, t],
  );

  return {
    addProvider,
    updateProvider,
    switchProvider,
    deleteProvider,
    saveUsageScript,
  };
}
