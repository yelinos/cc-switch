import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useTranslation } from "react-i18next";
import { useQueryClient } from "@tanstack/react-query";
import { Loader2 } from "lucide-react";
import { toast } from "sonner";
import { deeplinkApi, type DeepLinkImportRequest } from "@/lib/api/deeplink";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { PromptConfirmation } from "@/components/deeplink/PromptConfirmation";
import { McpConfirmation } from "@/components/deeplink/McpConfirmation";
import { SkillConfirmation } from "@/components/deeplink/SkillConfirmation";

interface DeeplinkError {
  url: string;
  error: string;
}

export function DeepLinkImportDialog() {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const [request, setRequest] = useState<DeepLinkImportRequest | null>(null);
  const [open, setOpen] = useState(false);
  const [importing, setImporting] = useState(false);

  useEffect(() => {
    const importListener = listen<DeepLinkImportRequest>(
      "deeplink-import",
      async ({ payload }) => {
        try {
          const merged =
            payload.config || payload.configUrl
              ? await deeplinkApi.mergeDeeplinkConfig(payload)
              : payload;
          setRequest(merged);
          setOpen(true);
        } catch (error) {
          toast.error(t("deeplink.configMergeError"), {
            description: error instanceof Error ? error.message : String(error),
          });
        }
      },
    );
    const errorListener = listen<DeeplinkError>(
      "deeplink-error",
      ({ payload }) =>
        toast.error(t("deeplink.parseError"), { description: payload.error }),
    );
    return () => {
      void importListener.then((unlisten) => unlisten());
      void errorListener.then((unlisten) => unlisten());
    };
  }, [t]);

  const runImport = async () => {
    if (!request) return;
    setImporting(true);
    try {
      const result = await deeplinkApi.importFromDeeplink(request);
      if (request.resource === "provider") {
        await queryClient.invalidateQueries({
          queryKey: ["providers", request.app],
        });
      } else if (request.resource === "prompt") {
        window.dispatchEvent(
          new CustomEvent("prompt-imported", { detail: { app: request.app } }),
        );
      } else if (request.resource === "mcp") {
        await queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
      } else if (request.resource === "skill") {
        await queryClient.invalidateQueries({ queryKey: ["skills"] });
      }
      const failed =
        typeof result === "object" &&
        result &&
        "failed" in result &&
        Array.isArray(result.failed)
          ? result.failed.length
          : 0;
      if (failed > 0) toast.warning(t("deeplink.mcpPartialSuccess"));
      else toast.success(t("deeplink.importSuccess"));
      setOpen(false);
    } catch (error) {
      toast.error(t("deeplink.importError"), {
        description: error instanceof Error ? error.message : String(error),
      });
    } finally {
      setImporting(false);
    }
  };

  const providerDetails = request?.resource === "provider" && request && (
    <div className="space-y-3 rounded-lg border bg-muted/30 p-4 text-sm">
      <Detail label={t("common.application")} value={request.app} />
      <Detail label={t("common.name")} value={request.name} />
      <Detail label="Endpoint" value={request.endpoint} />
      <Detail label={t("provider.model")} value={request.model} />
      <Detail
        label="API Key"
        value={
          request.apiKey ? `${request.apiKey.slice(0, 4)}••••••••` : undefined
        }
      />
      <Detail label={t("provider.notes")} value={request.notes} />
    </div>
  );

  return (
    <Dialog open={open} onOpenChange={(value) => !importing && setOpen(value)}>
      <DialogContent className="max-w-lg">
        <DialogHeader>
          <DialogTitle>{t("deeplink.confirmTitle")}</DialogTitle>
          <DialogDescription>
            {t("deeplink.confirmDescription")}
          </DialogDescription>
        </DialogHeader>
        <div className="px-6 py-2">
          {providerDetails}
          {request?.resource === "prompt" && (
            <PromptConfirmation request={request} />
          )}
          {request?.resource === "mcp" && <McpConfirmation request={request} />}
          {request?.resource === "skill" && (
            <SkillConfirmation request={request} />
          )}
        </div>
        <DialogFooter>
          <Button
            variant="outline"
            onClick={() => setOpen(false)}
            disabled={importing}
          >
            {t("common.cancel")}
          </Button>
          <Button onClick={() => void runImport()} disabled={importing}>
            {importing && <Loader2 className="mr-2 h-4 w-4 animate-spin" />}
            {t("common.import")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function Detail({ label, value }: { label: string; value?: string }) {
  if (!value) return null;
  return (
    <div className="grid grid-cols-[7rem_1fr] gap-2">
      <span className="text-muted-foreground">{label}</span>
      <span className="break-all font-medium">{value}</span>
    </div>
  );
}
