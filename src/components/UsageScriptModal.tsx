import { useEffect, useState } from "react";
import { Loader2, Play } from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import type { Provider, UsageScript } from "@/types";
import { createUsageScript } from "@/types";
import { usageApi, type AppId } from "@/lib/api";
import { extractErrorMessage } from "@/utils/errorUtils";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";

interface UsageScriptModalProps {
  provider: Provider;
  appId: AppId;
  isOpen: boolean;
  onClose: () => void;
  onSave: (script: UsageScript) => void;
}

const DEFAULT_CODE = `({
  request: {
    url: "{{baseUrl}}/usage",
    method: "GET",
    headers: { Authorization: "Bearer {{apiKey}}" }
  },
  extractor: function (response) {
    return {
      remaining: response.remaining,
      total: response.total,
      used: response.used,
      unit: response.unit || "tokens"
    };
  }
})`;

export default function UsageScriptModal({
  provider,
  appId,
  isOpen,
  onClose,
  onSave,
}: UsageScriptModalProps) {
  const { t } = useTranslation();
  const [script, setScript] = useState<UsageScript>(() =>
    createUsageScript({ code: DEFAULT_CODE }),
  );
  const [testing, setTesting] = useState(false);

  useEffect(() => {
    const current = provider.meta?.usage_script;
    setScript(
      current
        ? { ...createUsageScript(), ...current }
        : createUsageScript({ code: DEFAULT_CODE }),
    );
  }, [provider]);

  const update = <K extends keyof UsageScript>(key: K, value: UsageScript[K]) =>
    setScript((current) => ({ ...current, [key]: value }));

  const test = async () => {
    if (!script.code.trim()) {
      toast.error(t("usageScript.scriptEmpty"));
      return;
    }
    setTesting(true);
    try {
      const result = await usageApi.testScript(
        provider.id,
        appId,
        script.code,
        script.timeout,
        script.apiKey,
        script.baseUrl,
        script.accessToken,
        script.userId,
        "custom",
      );
      if (result.success) toast.success(t("usageScript.testSuccess"));
      else toast.error(result.error || t("usageScript.testFailed"));
    } catch (error) {
      toast.error(extractErrorMessage(error));
    } finally {
      setTesting(false);
    }
  };

  const save = () => {
    if (script.enabled && !script.code.trim()) {
      toast.error(t("usageScript.scriptEmpty"));
      return;
    }
    onSave({
      ...script,
      timeout: Math.min(30, Math.max(2, Math.trunc(script.timeout ?? 10))),
      autoQueryInterval: Math.max(0, Math.trunc(script.autoQueryInterval ?? 0)),
      templateType: "custom",
    });
    onClose();
  };

  return (
    <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-h-[88vh] max-w-2xl overflow-y-auto">
        <DialogHeader>
          <DialogTitle>
            {t("usageScript.title")} · {provider.name}
          </DialogTitle>
        </DialogHeader>

        <div className="space-y-5 px-6 py-2">
          <div className="flex items-center justify-between rounded-lg border p-4">
            <div>
              <Label>{t("usageScript.enableUsageQuery")}</Label>
              <p className="mt-1 text-xs text-muted-foreground">
                Pi / Oh My Pi Provider
              </p>
            </div>
            <Switch
              checked={script.enabled}
              onCheckedChange={(checked) => update("enabled", checked)}
            />
          </div>

          <div className="grid gap-4 sm:grid-cols-2">
            <div className="space-y-2">
              <Label>{t("usageScript.baseUrl")}</Label>
              <Input
                value={script.baseUrl ?? ""}
                onChange={(event) => update("baseUrl", event.target.value)}
                placeholder={t("usageScript.baseUrlPlaceholder")}
              />
            </div>
            <div className="space-y-2">
              <Label>API Key</Label>
              <Input
                type="password"
                value={script.apiKey ?? ""}
                onChange={(event) => update("apiKey", event.target.value)}
                placeholder={t("usageScript.apiKeyPlaceholder")}
              />
            </div>
            <div className="space-y-2">
              <Label>{t("usageScript.timeoutSeconds")}</Label>
              <Input
                type="number"
                min={2}
                max={30}
                value={script.timeout ?? 10}
                onChange={(event) =>
                  update("timeout", Number(event.target.value))
                }
              />
            </div>
            <div className="space-y-2">
              <Label>{t("usageScript.autoIntervalMinutes")}</Label>
              <Input
                type="number"
                min={0}
                value={script.autoQueryInterval ?? 0}
                onChange={(event) =>
                  update("autoQueryInterval", Number(event.target.value))
                }
              />
            </div>
          </div>

          <div className="space-y-2">
            <Label>{t("usageScript.queryScript")}</Label>
            <textarea
              value={script.code}
              onChange={(event) => update("code", event.target.value)}
              spellCheck={false}
              className="min-h-72 w-full resize-y rounded-md border border-input bg-transparent px-3 py-2 font-mono text-sm shadow-sm outline-none focus-visible:ring-1 focus-visible:ring-ring"
            />
            <p className="text-xs text-muted-foreground">
              {t("usageScript.variablesHint")}
            </p>
          </div>
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button
            variant="secondary"
            onClick={() => void test()}
            disabled={testing}
          >
            {testing ? (
              <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            ) : (
              <Play className="mr-2 h-4 w-4" />
            )}
            {t("usageScript.testScript")}
          </Button>
          <Button onClick={save}>{t("usageScript.saveConfig")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
