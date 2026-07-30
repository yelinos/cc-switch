import { useEffect, useState } from "react";
import { AlertCircle, Clock, RefreshCw } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { AppId } from "@/lib/api";
import { useUsageQuery } from "@/lib/query/queries";
import type { Provider } from "@/types";

interface UsageFooterProps {
  provider: Provider;
  providerId: string;
  appId: AppId;
  usageEnabled: boolean;
  isCurrent: boolean;
  isInConfig?: boolean;
  inline?: boolean;
}

export default function UsageFooter({
  provider,
  providerId,
  appId,
  usageEnabled,
  isCurrent,
  isInConfig = false,
}: UsageFooterProps) {
  const { t } = useTranslation();
  const autoQueryInterval =
    isCurrent || isInConfig
      ? provider.meta?.usage_script?.autoQueryInterval || 0
      : 0;
  const { data, isFetching, isError, lastQueriedAt, refetch } = useUsageQuery(
    providerId,
    appId,
    { enabled: usageEnabled, autoQueryInterval },
  );
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    if (!lastQueriedAt) return;
    const timer = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => window.clearInterval(timer);
  }, [lastQueriedAt]);

  if (!usageEnabled || (!data && !isError)) return null;
  if (!data?.success) {
    return (
      <div className="inline-flex items-center gap-2 rounded-lg border px-3 py-2 text-xs text-red-500">
        <AlertCircle className="h-3 w-3" />
        <span>{data?.error || t("usage.queryFailed")}</span>
        <RefreshButton loading={isFetching} onClick={() => void refetch()} />
      </div>
    );
  }
  const usage = data.data?.[0];
  if (!usage) return null;
  return (
    <div className="flex shrink-0 flex-col items-end gap-1 whitespace-nowrap text-xs">
      <div className="flex items-center gap-2 text-[10px] text-muted-foreground/70">
        <Clock className="h-2.5 w-2.5" />
        {lastQueriedAt ? relativeTime(lastQueriedAt, now, t) : t("usage.never")}
        <RefreshButton loading={isFetching} onClick={() => void refetch()} />
      </div>
      <div className="flex items-center gap-2 tabular-nums">
        {usage.used !== undefined && (
          <span className="text-muted-foreground">
            {t("usage.used")} {usage.used.toFixed(2)}
          </span>
        )}
        {usage.remaining !== undefined && (
          <span className="font-semibold text-emerald-600">
            {t("usage.remaining")} {usage.remaining.toFixed(2)}
          </span>
        )}
        {usage.unit && (
          <span className="text-muted-foreground">{usage.unit}</span>
        )}
      </div>
    </div>
  );
}

function RefreshButton({
  loading,
  onClick,
}: {
  loading: boolean;
  onClick: () => void;
}) {
  const { t } = useTranslation();
  return (
    <button
      type="button"
      onClick={(event) => {
        event.stopPropagation();
        onClick();
      }}
      disabled={loading}
      className="rounded p-1 text-muted-foreground hover:bg-muted disabled:opacity-50"
      title={t("usage.refreshUsage")}
    >
      <RefreshCw className={`h-3 w-3 ${loading ? "animate-spin" : ""}`} />
    </button>
  );
}

function relativeTime(
  timestamp: number,
  now: number,
  t: (key: string, options?: Record<string, unknown>) => string,
) {
  const minutes = Math.floor((now - timestamp) / 60_000);
  if (minutes < 1) return t("usage.justNow");
  if (minutes < 60) return t("usage.minutesAgo", { count: minutes });
  return t("usage.hoursAgo", { count: Math.floor(minutes / 60) });
}
