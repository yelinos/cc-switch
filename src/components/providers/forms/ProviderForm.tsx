import { useCallback, useEffect, useMemo, useState } from "react";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { Form, FormField, FormItem, FormMessage } from "@/components/ui/form";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { providerSchema, type ProviderFormData } from "@/lib/schemas/provider";
import type { AppId } from "@/lib/api";
import type {
  PiModel,
  PiProviderConfig,
  ProviderCategory,
  ProviderMeta,
} from "@/types";
import { useProvidersQuery } from "@/lib/query";
import { useDarkMode } from "@/hooks/useDarkMode";
import { BasicFormFields } from "./BasicFormFields";
import { PiProviderFields } from "./PiProviderFields";
import JsonEditor from "@/components/JsonEditor";
import {
  piProviderPresets,
  type PiProviderPreset,
} from "@/config/piProviderPresets";

const EMPTY_CONFIG: PiProviderConfig = {
  baseUrl: "",
  apiKey: "",
  api: "openai-completions",
  models: [],
};

export interface ProviderFormValues extends ProviderFormData {
  presetId?: string;
  presetCategory?: ProviderCategory;
  meta?: ProviderMeta;
  providerKey?: string;
}

export interface ProviderFormProps {
  appId: AppId;
  providerId?: string;
  submitLabel: string;
  onSubmit: (values: ProviderFormValues) => Promise<void> | void;
  onCancel: () => void;
  onSubmittingChange?: (isSubmitting: boolean) => void;
  initialData?: {
    name?: string;
    websiteUrl?: string;
    notes?: string;
    settingsConfig?: Record<string, unknown>;
    category?: ProviderCategory;
    meta?: ProviderMeta;
    icon?: string;
    iconColor?: string;
  };
  showButtons?: boolean;
  isProxyTakeover?: boolean;
  onUniversalPresetSelect?: (preset: unknown) => void;
  onManageUniversalProviders?: () => void;
}

function parseConfig(value: string): PiProviderConfig | null {
  try {
    const parsed = JSON.parse(value) as PiProviderConfig;
    return parsed && typeof parsed === "object" && !Array.isArray(parsed)
      ? parsed
      : null;
  } catch {
    return null;
  }
}

function normalizeConfig(config: PiProviderConfig): PiProviderConfig {
  return {
    ...config,
    baseUrl: config.baseUrl?.trim().replace(/\/+$/, "") ?? "",
    apiKey: config.apiKey ?? "",
    api: config.api ?? "openai-completions",
    models: config.models ?? [],
  };
}

export function ProviderForm({
  appId,
  providerId,
  submitLabel,
  onSubmit,
  onCancel,
  onSubmittingChange,
  initialData,
  showButtons = true,
}: ProviderFormProps) {
  const { t } = useTranslation();
  const isDarkMode = useDarkMode();
  const isEditMode = Boolean(initialData);
  const initialConfig = normalizeConfig(
    (initialData?.settingsConfig as PiProviderConfig | undefined) ??
      EMPTY_CONFIG,
  );
  const form = useForm<ProviderFormData>({
    resolver: zodResolver(providerSchema),
    mode: "onSubmit",
    defaultValues: {
      name: initialData?.name ?? "",
      websiteUrl: initialData?.websiteUrl ?? "",
      notes: initialData?.notes ?? "",
      settingsConfig: JSON.stringify(initialConfig, null, 2),
      icon: initialData?.icon ?? "",
      iconColor: initialData?.iconColor ?? "",
    },
  });
  const { isSubmitting } = form.formState;
  const [providerKey, setProviderKey] = useState(providerId ?? "");
  const [selectedPresetId, setSelectedPresetId] = useState(
    isEditMode ? "custom" : "custom",
  );
  const [category, setCategory] = useState<ProviderCategory | undefined>(
    initialData?.category,
  );
  const settingsConfig = form.watch("settingsConfig");
  const parsedConfig = useMemo(
    () => parseConfig(settingsConfig),
    [settingsConfig],
  );
  const { data: providerData } = useProvidersQuery(appId);
  const existingKeys = useMemo(
    () =>
      Object.keys(providerData?.providers ?? {}).filter(
        (key) => key !== providerId,
      ),
    [providerData?.providers, providerId],
  );

  useEffect(() => {
    onSubmittingChange?.(isSubmitting);
  }, [isSubmitting, onSubmittingChange]);

  const setConfig = useCallback(
    (updater: (config: PiProviderConfig) => void) => {
      const current = parseConfig(form.getValues("settingsConfig"));
      if (!current) return;
      const next = structuredClone(current);
      updater(next);
      form.setValue("settingsConfig", JSON.stringify(next, null, 2), {
        shouldDirty: true,
        shouldValidate: false,
      });
    },
    [form],
  );

  const applyPreset = (preset: PiProviderPreset) => {
    setSelectedPresetId(preset.id);
    setCategory(preset.category);
    setProviderKey(preset.providerKey);
    form.setValue("name", preset.name);
    form.setValue("websiteUrl", preset.websiteUrl);
    form.setValue("icon", preset.icon);
    form.setValue(
      "settingsConfig",
      JSON.stringify(preset.settingsConfig, null, 2),
    );
  };

  const handlePresetChange = (value: string) => {
    if (value === "custom") {
      setSelectedPresetId(value);
      setCategory("custom");
      if (!isEditMode) {
        setProviderKey("");
        form.reset({
          name: "",
          websiteUrl: "",
          notes: "",
          settingsConfig: JSON.stringify(EMPTY_CONFIG, null, 2),
          icon: "",
          iconColor: "",
        });
      }
      return;
    }
    const preset = piProviderPresets.find((item) => item.id === value);
    if (preset) applyPreset(preset);
  };

  const submit = async (values: ProviderFormData) => {
    const key = providerKey.trim();
    if (!values.name.trim()) {
      toast.error(
        t("providerForm.nameRequired", { defaultValue: "请输入供应商名称" }),
      );
      return;
    }
    if (!/^[a-z0-9]+(?:-[a-z0-9]+)*$/.test(key)) {
      toast.error(
        t("piProvider.providerKeyInvalid", {
          defaultValue: "Provider Key 只能包含小写字母、数字和连字符",
        }),
      );
      return;
    }
    if (existingKeys.includes(key)) {
      toast.error(
        t("piProvider.providerKeyDuplicate", {
          defaultValue: "Provider Key 已存在",
        }),
      );
      return;
    }

    const config = parseConfig(values.settingsConfig);
    if (!config) {
      toast.error(t("jsonEditor.invalidJson"));
      return;
    }
    const normalized = normalizeConfig(config);
    if (!normalized.baseUrl || !normalized.api) {
      toast.error(
        t("providerForm.endpointRequired", {
          defaultValue: "请填写 API 端点和协议",
        }),
      );
      return;
    }
    if (!normalized.models?.some((model) => model.id?.trim())) {
      toast.error(
        t("piProvider.noModels", {
          defaultValue: "请至少配置一个模型",
        }),
      );
      return;
    }

    await onSubmit({
      ...values,
      settingsConfig: JSON.stringify(normalized, null, 2),
      providerKey: key,
      presetId: selectedPresetId === "custom" ? undefined : selectedPresetId,
      presetCategory: category,
      meta: initialData?.meta,
    });
  };

  const config = parsedConfig ?? EMPTY_CONFIG;
  const models = (config.models ?? []) as PiModel[];

  return (
    <Form {...form}>
      <form
        id="provider-form"
        onSubmit={form.handleSubmit(submit)}
        className="space-y-6"
      >
        {!isEditMode && (
          <div className="space-y-2">
            <Label>
              {t("providerForm.selectPreset", { defaultValue: "选择预设" })}
            </Label>
            <Select value={selectedPresetId} onValueChange={handlePresetChange}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="custom">
                  {t("providerForm.customProvider", {
                    defaultValue: "自定义 Provider",
                  })}
                </SelectItem>
                {piProviderPresets.map((preset) => (
                  <SelectItem key={preset.id} value={preset.id}>
                    {preset.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
        )}

        <BasicFormFields
          form={form}
          beforeNameSlot={
            <div className="space-y-2">
              <Label htmlFor="pi-provider-key">Provider Key</Label>
              <input
                id="pi-provider-key"
                value={providerKey}
                onChange={(event) =>
                  setProviderKey(
                    event.target.value.toLowerCase().replace(/[^a-z0-9-]/g, ""),
                  )
                }
                disabled={isEditMode}
                placeholder="my-provider"
                className="flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background disabled:cursor-not-allowed disabled:opacity-50"
              />
              <p className="text-xs text-muted-foreground">
                {t("piProvider.providerKeyHint", {
                  defaultValue:
                    "写入 models.json/models.yml 的唯一标识，保存后不可修改。",
                })}
              </p>
            </div>
          }
        />

        <PiProviderFields
          baseUrl={config.baseUrl ?? ""}
          onBaseUrlChange={(value) =>
            setConfig((next) => {
              next.baseUrl = value;
            })
          }
          apiKey={config.apiKey ?? ""}
          onApiKeyChange={(value) =>
            setConfig((next) => {
              next.apiKey = value;
            })
          }
          category={category}
          shouldShowApiKeyLink={Boolean(form.watch("websiteUrl"))}
          websiteUrl={form.watch("websiteUrl") ?? ""}
          api={config.api ?? "openai-completions"}
          onApiChange={(value) =>
            setConfig((next) => {
              next.api = value;
            })
          }
          models={models}
          onModelsChange={(value) =>
            setConfig((next) => {
              next.models = value;
            })
          }
          userAgent={Boolean(config.headers?.["User-Agent"])}
          onUserAgentChange={(enabled) =>
            setConfig((next) => {
              if (enabled) {
                next.headers = {
                  ...(next.headers ?? {}),
                  "User-Agent": "Pi-Switch/0.1",
                };
              } else if (next.headers) {
                delete next.headers["User-Agent"];
                if (Object.keys(next.headers).length === 0) delete next.headers;
              }
            })
          }
        />

        <div className="space-y-2">
          <Label>{t("provider.configJson")}</Label>
          <p className="text-xs text-muted-foreground">
            {t("providerForm.piRawConfigHint", {
              defaultValue:
                "高级配置可直接编辑。上方表单与此 JSON 保持同步，未知字段会原样保留。",
            })}
          </p>
          <JsonEditor
            value={settingsConfig}
            onChange={(value) =>
              form.setValue("settingsConfig", value, { shouldDirty: true })
            }
            rows={14}
            showValidation
            language="json"
            darkMode={isDarkMode}
          />
          <FormField
            control={form.control}
            name="settingsConfig"
            render={() => (
              <FormItem className="space-y-0">
                <FormMessage />
              </FormItem>
            )}
          />
        </div>

        {showButtons && (
          <div className="flex justify-end gap-2">
            <Button type="button" variant="outline" onClick={onCancel}>
              {t("common.cancel")}
            </Button>
            <Button type="submit" disabled={isSubmitting}>
              {submitLabel}
            </Button>
          </div>
        )}
      </form>
    </Form>
  );
}
