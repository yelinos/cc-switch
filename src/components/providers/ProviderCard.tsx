import { useMemo } from "react";
import { GripVertical } from "lucide-react";
import type {
  DraggableAttributes,
  DraggableSyntheticListeners,
} from "@dnd-kit/core";
import { useTranslation } from "react-i18next";
import type { Provider } from "@/types";
import type { AppId } from "@/lib/api";
import { cn } from "@/lib/utils";
import { ProviderIcon } from "@/components/ProviderIcon";
import { ProviderActions } from "@/components/providers/ProviderActions";
import UsageFooter from "@/components/UsageFooter";

interface DragHandleProps {
  attributes: DraggableAttributes;
  listeners: DraggableSyntheticListeners;
  isDragging: boolean;
}

interface ProviderCardProps {
  provider: Provider;
  isCurrent: boolean;
  appId: AppId;
  isInConfig?: boolean;
  onSwitch: (provider: Provider) => void;
  onEdit: (provider: Provider) => void;
  onDelete: (provider: Provider) => void;
  onRemoveFromConfig?: (provider: Provider) => void;
  onConfigureUsage: (provider: Provider) => void;
  onOpenWebsite: (url: string) => void;
  onDuplicate: (provider: Provider) => void;
  onTest?: (provider: Provider) => void;
  isTesting?: boolean;
  dragHandleProps?: DragHandleProps;
  onSetAsDefault?: () => void;
  isDefaultModel?: boolean;
}

export function ProviderCard({
  provider,
  isCurrent,
  appId,
  isInConfig = false,
  onSwitch,
  onEdit,
  onDelete,
  onRemoveFromConfig,
  onConfigureUsage,
  onOpenWebsite,
  onDuplicate,
  onTest,
  isTesting,
  dragHandleProps,
  onSetAsDefault,
  isDefaultModel = false,
}: ProviderCardProps) {
  const { t } = useTranslation();
  const config = provider.settingsConfig as Record<string, unknown>;
  const baseUrl = typeof config.baseUrl === "string" ? config.baseUrl : "";
  const modelCount = Array.isArray(config.models) ? config.models.length : 0;
  const usageEnabled = provider.meta?.usage_script?.enabled ?? false;
  const displayUrl = provider.notes?.trim() || baseUrl || provider.websiteUrl;
  const clickableUrl = !provider.notes?.trim() && Boolean(displayUrl);
  const active = isCurrent || isDefaultModel;

  const subtitle = useMemo(() => {
    if (displayUrl) return displayUrl;
    return t("provider.notConfigured", { defaultValue: "未配置 API 端点" });
  }, [displayUrl, t]);

  return (
    <div
      className={cn(
        "group relative overflow-hidden rounded-xl border bg-card p-4 text-card-foreground transition-all duration-300",
        active
          ? "border-fuchsia-500/60 shadow-sm shadow-fuchsia-500/10"
          : isInConfig
            ? "border-sky-500/50 shadow-sm shadow-sky-500/10"
            : "border-border hover:border-border-active hover:shadow-sm",
        dragHandleProps?.isDragging &&
          "z-10 scale-[1.02] cursor-grabbing border-primary shadow-lg",
      )}
    >
      <div
        className={cn(
          "pointer-events-none absolute inset-0 bg-gradient-to-r from-fuchsia-500/10 to-transparent transition-opacity",
          active ? "opacity-100" : "opacity-0",
        )}
      />
      <div className="relative flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
        <div className="flex min-w-0 flex-1 items-center gap-2">
          <button
            type="button"
            className="-ml-1.5 shrink-0 cursor-grab p-1.5 text-muted-foreground/50 transition-colors hover:text-muted-foreground active:cursor-grabbing"
            aria-label={t("provider.dragHandle")}
            {...(dragHandleProps?.attributes ?? {})}
            {...(dragHandleProps?.listeners ?? {})}
          >
            <GripVertical className="h-4 w-4" />
          </button>
          <div className="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-border bg-muted transition-transform group-hover:scale-105">
            <ProviderIcon
              icon={provider.icon}
              name={provider.name}
              color={provider.iconColor}
              size={21}
            />
          </div>
          <div className="min-w-0 flex-1 space-y-1">
            <div className="flex flex-wrap items-center gap-2">
              <h3 className="text-base font-semibold leading-none">
                {provider.name}
              </h3>
              {active && (
                <span className="rounded-md bg-fuchsia-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-fuchsia-700 dark:text-fuchsia-300">
                  {t("provider.inUse")}
                </span>
              )}
              {isInConfig && !active && (
                <span className="rounded-md bg-sky-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-sky-700 dark:text-sky-300">
                  {t("provider.inConfig", { defaultValue: "已写入配置" })}
                </span>
              )}
              <span className="rounded-md bg-muted px-1.5 py-0.5 text-[10px] text-muted-foreground">
                {t("provider.modelCount", {
                  count: modelCount,
                  defaultValue: `${modelCount} models`,
                })}
              </span>
            </div>
            <button
              type="button"
              disabled={!clickableUrl}
              onClick={() =>
                clickableUrl && displayUrl && onOpenWebsite(displayUrl)
              }
              className={cn(
                "block max-w-full truncate text-left text-sm",
                clickableUrl
                  ? "cursor-pointer text-blue-500 hover:underline dark:text-blue-400"
                  : "cursor-default text-muted-foreground",
              )}
              title={subtitle}
            >
              {subtitle}
            </button>
          </div>
        </div>

        <div className="flex min-w-0 items-center gap-3">
          <UsageFooter
            provider={provider}
            providerId={provider.id}
            appId={appId}
            usageEnabled={usageEnabled}
            isCurrent={active}
            isInConfig={isInConfig}
            inline
          />
          <div className="pointer-events-none flex shrink-0 items-center gap-1.5 opacity-0 transition-opacity group-hover:pointer-events-auto group-hover:opacity-100 group-focus-within:pointer-events-auto group-focus-within:opacity-100">
            <ProviderActions
              appId={appId}
              isCurrent={active}
              isInConfig={isInConfig}
              isTesting={isTesting}
              onSwitch={() => onSwitch(provider)}
              onEdit={() => onEdit(provider)}
              onDuplicate={() => onDuplicate(provider)}
              onTest={onTest ? () => onTest(provider) : undefined}
              onConfigureUsage={() => onConfigureUsage(provider)}
              onDelete={() => onDelete(provider)}
              onRemoveFromConfig={
                onRemoveFromConfig
                  ? () => onRemoveFromConfig(provider)
                  : undefined
              }
              isDefaultModel={active}
              onSetAsDefault={onSetAsDefault}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
