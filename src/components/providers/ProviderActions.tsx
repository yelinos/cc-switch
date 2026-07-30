import {
  Activity,
  BarChart3,
  Check,
  Copy,
  Edit,
  Loader2,
  Minus,
  Plus,
  Trash2,
  Zap,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import type { AppId } from "@/lib/api";

interface ProviderActionsProps {
  appId?: AppId;
  isCurrent: boolean;
  isInConfig?: boolean;
  isTesting?: boolean;
  onSwitch: () => void;
  onEdit: () => void;
  onDuplicate: () => void;
  onTest?: () => void;
  onConfigureUsage?: () => void;
  onDelete: () => void;
  onRemoveFromConfig?: () => void;
  isDefaultModel?: boolean;
  onSetAsDefault?: () => void;
}

export function ProviderActions({
  isCurrent,
  isInConfig = false,
  isTesting,
  onSwitch,
  onEdit,
  onDuplicate,
  onTest,
  onConfigureUsage,
  onDelete,
  onRemoveFromConfig,
  isDefaultModel = false,
  onSetAsDefault,
}: ProviderActionsProps) {
  const { t } = useTranslation();
  const active = isCurrent || isDefaultModel;
  const iconButtonClass = "h-8 w-8 p-1";

  return (
    <div className="flex items-center gap-1.5">
      {isInConfig && onSetAsDefault && (
        <Button
          size="sm"
          variant={active ? "secondary" : "default"}
          disabled={active}
          onClick={active ? undefined : onSetAsDefault}
          className={cn(
            "w-fit px-2.5",
            active
              ? "cursor-not-allowed bg-gray-200 text-muted-foreground opacity-60 dark:bg-gray-700"
              : "bg-fuchsia-500 hover:bg-fuchsia-600 dark:bg-fuchsia-600 dark:hover:bg-fuchsia-700",
          )}
        >
          {active ? <Check className="h-4 w-4" /> : <Zap className="h-4 w-4" />}
          {active
            ? t("provider.inUse")
            : t("provider.enable", { defaultValue: "启用" })}
        </Button>
      )}

      {!isInConfig ? (
        <Button
          size="sm"
          onClick={onSwitch}
          className="w-[4.5rem] bg-emerald-500 px-2.5 hover:bg-emerald-600 dark:bg-emerald-600 dark:hover:bg-emerald-700"
        >
          <Plus className="h-4 w-4" />
          {t("provider.addToConfig", { defaultValue: "添加" })}
        </Button>
      ) : (
        <Button
          size="sm"
          variant="secondary"
          onClick={onRemoveFromConfig}
          disabled={!onRemoveFromConfig || active}
          title={
            active
              ? t("provider.activeCannotRemove", {
                  defaultValue: "当前 Provider 不能移除",
                })
              : undefined
          }
          className="w-[4.5rem] px-2.5"
        >
          <Minus className="h-4 w-4" />
          {t("provider.removeFromConfig", { defaultValue: "移除" })}
        </Button>
      )}

      <Button
        size="icon"
        variant="ghost"
        onClick={onEdit}
        title={t("common.edit")}
        className={iconButtonClass}
      >
        <Edit className="h-4 w-4" />
      </Button>
      <Button
        size="icon"
        variant="ghost"
        onClick={onDuplicate}
        title={t("provider.duplicate")}
        className={iconButtonClass}
      >
        <Copy className="h-4 w-4" />
      </Button>
      {onTest && (
        <Button
          size="icon"
          variant="ghost"
          onClick={onTest}
          disabled={isTesting}
          title={t("provider.connectivityCheck", { defaultValue: "检测连通" })}
          className={iconButtonClass}
        >
          {isTesting ? (
            <Loader2 className="h-4 w-4 animate-spin" />
          ) : (
            <Activity className="h-4 w-4" />
          )}
        </Button>
      )}
      {onConfigureUsage && (
        <Button
          size="icon"
          variant="ghost"
          onClick={onConfigureUsage}
          title={t("provider.configureUsage")}
          className={iconButtonClass}
        >
          <BarChart3 className="h-4 w-4" />
        </Button>
      )}
      <Button
        size="icon"
        variant="ghost"
        onClick={onDelete}
        title={t("common.delete")}
        className={cn(iconButtonClass, "text-red-500 hover:text-red-600")}
      >
        <Trash2 className="h-4 w-4" />
      </Button>
    </div>
  );
}
