import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { providersApi, sessionsApi, settingsApi, type AppId } from "@/lib/api";
import type { DeleteSessionOptions } from "@/lib/api/sessions";
import type { SwitchResult } from "@/lib/api/providers";
import type { Provider, SessionMeta, Settings } from "@/types";
import { extractErrorMessage } from "@/utils/errorUtils";
import { usageKeys } from "@/lib/query/usage";

export const useAddProviderMutation = (appId: AppId) => {
  const queryClient = useQueryClient();
  const { t } = useTranslation();
  return useMutation({
    mutationFn: async (
      input: Omit<Provider, "id"> & {
        providerKey?: string;
        addToLive?: boolean;
      },
    ) => {
      const { providerKey, addToLive, ...provider } = input;
      if (!providerKey)
        throw new Error(`Provider key is required for ${appId}`);
      const next: Provider = {
        ...provider,
        id: providerKey,
        createdAt: Date.now(),
      };
      await providersApi.add(next, appId, addToLive);
      return next;
    },
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["providers", appId] });
      await queryClient.invalidateQueries({
        queryKey: [`${appId}LiveProviderIds`],
      });
      await providersApi.updateTrayMenu().catch(() => undefined);
      toast.success(t("notifications.providerAdded"));
    },
    onError: (error: Error) =>
      toast.error(
        t("notifications.addFailed", {
          error: extractErrorMessage(error),
        }),
      ),
  });
};

export const useUpdateProviderMutation = (appId: AppId) => {
  const queryClient = useQueryClient();
  const { t } = useTranslation();
  return useMutation({
    mutationFn: async ({
      provider,
      originalId,
    }: {
      provider: Provider;
      originalId?: string;
    }) => {
      await providersApi.update(provider, appId, originalId);
      return provider;
    },
    onSuccess: async (provider, variables) => {
      await queryClient.invalidateQueries({ queryKey: ["providers", appId] });
      await queryClient.invalidateQueries({
        queryKey: usageKeys.script(provider.id, appId),
      });
      if (variables.originalId && variables.originalId !== provider.id) {
        await queryClient.invalidateQueries({
          queryKey: usageKeys.script(variables.originalId, appId),
        });
      }
      toast.success(t("notifications.updateSuccess"));
    },
    onError: (error: Error) =>
      toast.error(
        t("notifications.updateFailed", {
          error: extractErrorMessage(error),
        }),
      ),
  });
};

export const useDeleteProviderMutation = (appId: AppId) => {
  const queryClient = useQueryClient();
  const { t } = useTranslation();
  return useMutation({
    mutationFn: (providerId: string) => providersApi.delete(providerId, appId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["providers", appId] });
      await queryClient.invalidateQueries({
        queryKey: [`${appId}LiveProviderIds`],
      });
      await providersApi.updateTrayMenu().catch(() => undefined);
      toast.success(t("notifications.deleteSuccess"));
    },
    onError: (error: Error) =>
      toast.error(
        t("notifications.deleteFailed", {
          error: extractErrorMessage(error),
        }),
      ),
  });
};

export const useSwitchProviderMutation = (appId: AppId) => {
  const queryClient = useQueryClient();
  const { t } = useTranslation();
  return useMutation({
    mutationFn: (providerId: string): Promise<SwitchResult> =>
      providersApi.switch(providerId, appId),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["providers", appId] });
      await queryClient.invalidateQueries({
        queryKey: [`${appId}LiveProviderIds`],
      });
      await providersApi.updateTrayMenu().catch(() => undefined);
    },
    onError: (error: Error) => {
      const detail = extractErrorMessage(error) || t("common.unknown");
      toast.error(t("notifications.switchFailedTitle"), {
        description: detail,
        duration: 6000,
        action: {
          label: t("common.copy"),
          onClick: () =>
            navigator.clipboard?.writeText(detail).catch(() => undefined),
        },
      });
    },
  });
};

export const useDeleteSessionMutation = () => {
  const queryClient = useQueryClient();
  const { t } = useTranslation();
  return useMutation({
    mutationFn: async (input: DeleteSessionOptions) => {
      await sessionsApi.delete(input);
      return input;
    },
    onSuccess: async (input) => {
      queryClient.setQueryData<SessionMeta[]>(["sessions"], (current) =>
        (current ?? []).filter(
          (session) =>
            !(
              session.providerId === input.providerId &&
              session.sessionId === input.sessionId &&
              session.sourcePath === input.sourcePath
            ),
        ),
      );
      queryClient.removeQueries({
        queryKey: ["sessionMessages", input.providerId, input.sourcePath],
      });
      await queryClient.invalidateQueries({ queryKey: ["sessions"] });
      toast.success(t("sessionManager.sessionDeleted"));
    },
    onError: (error: Error) =>
      toast.error(
        t("sessionManager.deleteFailed", {
          error: extractErrorMessage(error),
        }),
      ),
  });
};

export const useSaveSettingsMutation = () => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (settings: Settings) => settingsApi.save(settings),
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: ["settings"] });
    },
  });
};
