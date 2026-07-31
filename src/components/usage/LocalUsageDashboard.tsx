import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { motion } from "framer-motion";
import {
  Activity,
  ArrowDownToLine,
  ArrowUpFromLine,
  BarChart3,
  ChevronLeft,
  ChevronRight,
  Database,
  ListFilter,
  Loader2,
  RefreshCw,
  Sparkles,
} from "lucide-react";
import {
  Area,
  AreaChart,
  CartesianGrid,
  Legend,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";

import type { AppId } from "@/lib/api";
import { useLocalUsageDashboard, useProvidersQuery } from "@/lib/query";
import { resolveLocalUsageRange } from "@/lib/localUsageRange";
import type {
  LocalUsageDashboardData,
  LocalUsageModelStats,
  LocalUsageProviderStats,
  LocalUsageRangePreset,
  LocalUsageRequestLog,
  LocalUsageSummary,
} from "@/types/localUsage";
import { cn } from "@/lib/utils";
import { ProviderIcon } from "@/components/ProviderIcon";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

const PAGE_SIZE = 20;
const ALL_VALUE = "__all__";
const OPTION_PREFIX = "value:";
const RANGE_OPTIONS: LocalUsageRangePreset[] = [
  "today",
  "1d",
  "7d",
  "14d",
  "30d",
  "all",
];

const APP_THEME: Record<
  AppId,
  { icon: string; label: string; accent: string; iconBg: string }
> = {
  pi: {
    icon: "pi",
    label: "Pi",
    accent: "text-fuchsia-600 dark:text-fuchsia-400",
    iconBg: "bg-fuchsia-500/10",
  },
  omp: {
    icon: "omp",
    label: "Oh My Pi",
    accent: "text-sky-600 dark:text-sky-400",
    iconBg: "bg-sky-500/10",
  },
};

const encodeOption = (value: string) => `${OPTION_PREFIX}${value}`;
const decodeOption = (value: string) =>
  value === ALL_VALUE ? undefined : value.slice(OPTION_PREFIX.length);

interface LocalUsageDashboardProps {
  initialApp: AppId;
}

export function LocalUsageDashboard({ initialApp }: LocalUsageDashboardProps) {
  const { t, i18n } = useTranslation();
  const [appType, setAppType] = useState<AppId>(initialApp);
  const [rangePreset, setRangePreset] =
    useState<LocalUsageRangePreset>("today");
  const [providerId, setProviderId] = useState<string | undefined>();
  const [model, setModel] = useState<string | undefined>();
  const [page, setPage] = useState(0);
  const [snapshotAt, setSnapshotAt] = useState(() => Date.now());

  const range = useMemo(
    () => resolveLocalUsageRange(rangePreset, snapshotAt),
    [rangePreset, snapshotAt],
  );
  const query = useMemo(
    () => ({
      appType,
      startDate: range.startDate,
      endDate: range.endDate,
      providerId,
      model,
      page,
      pageSize: PAGE_SIZE,
    }),
    [appType, model, page, providerId, range.endDate, range.startDate],
  );

  const usageQuery = useLocalUsageDashboard(query);
  const providersQuery = useProvidersQuery(appType);
  const data =
    usageQuery.data?.appType === appType ? usageQuery.data : undefined;
  const providers = providersQuery.data?.providers ?? {};

  useEffect(() => {
    setPage(0);
  }, [appType, model, providerId, rangePreset]);

  const language = i18n.resolvedLanguage || i18n.language || "en";
  const locale = language.startsWith("zh") ? "zh-CN" : "en-US";
  const theme = APP_THEME[appType];
  const providerLabel = (id: string) =>
    providers[id]?.name || (id === "unknown" ? t("usage.unknownProvider") : id);
  const totalPages = Math.max(1, Math.ceil((data?.totalLogs ?? 0) / PAGE_SIZE));

  const switchApp = (app: AppId) => {
    if (app === appType) return;
    setAppType(app);
    setProviderId(undefined);
    setModel(undefined);
    setPage(0);
    setSnapshotAt(Date.now());
  };

  const changeProvider = (value: string) => {
    setProviderId(decodeOption(value));
    setModel(undefined);
  };

  const changeRange = (value: LocalUsageRangePreset) => {
    setRangePreset(value);
    setSnapshotAt(Date.now());
  };

  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-6 pb-12">
      <motion.div
        initial={{ opacity: 0, y: 10 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.25 }}
        className="mx-auto max-w-[1500px] space-y-7 pt-2"
      >
        <div className="flex flex-col justify-between gap-4 lg:flex-row lg:items-end">
          <div className="space-y-1">
            <h2 className="text-2xl font-bold tracking-tight">
              {t("usage.title")}
            </h2>
            <p className="text-sm text-muted-foreground">
              {t("usage.localSubtitle")}
            </p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center rounded-lg border border-border/50 bg-muted/30 p-1">
              {(["pi", "omp"] as const).map((app) => (
                <button
                  key={app}
                  type="button"
                  onClick={() => switchApp(app)}
                  aria-label={APP_THEME[app].label}
                  className={cn(
                    "flex h-8 items-center gap-2 rounded-md px-3 text-sm font-medium transition-all",
                    appType === app
                      ? "bg-background text-foreground shadow-sm"
                      : "text-muted-foreground hover:bg-muted/50 hover:text-foreground",
                  )}
                >
                  <ProviderIcon
                    icon={APP_THEME[app].icon}
                    name={APP_THEME[app].label}
                    size={16}
                  />
                  {APP_THEME[app].label}
                </button>
              ))}
            </div>

            <Select
              value={providerId ? encodeOption(providerId) : ALL_VALUE}
              onValueChange={changeProvider}
            >
              <SelectTrigger
                className="h-9 w-[150px] bg-background text-xs"
                title={
                  providerId ? providerLabel(providerId) : t("usage.allSources")
                }
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent className="max-w-[320px]">
                <SelectItem value={ALL_VALUE}>
                  {t("usage.allSources")}
                </SelectItem>
                {(data?.providerOptions ?? []).map((id) => (
                  <SelectItem key={id} value={encodeOption(id)} title={id}>
                    {providerLabel(id)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>

            <Select
              value={model ? encodeOption(model) : ALL_VALUE}
              onValueChange={(value) => setModel(decodeOption(value))}
            >
              <SelectTrigger
                className="h-9 w-[150px] bg-background text-xs"
                title={model ?? t("usage.allModels")}
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent className="max-w-[360px]">
                <SelectItem value={ALL_VALUE}>
                  {t("usage.allModels")}
                </SelectItem>
                {(data?.modelOptions ?? []).map((name) => (
                  <SelectItem
                    key={name}
                    value={encodeOption(name)}
                    title={name}
                  >
                    {name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>

            <Select
              value={rangePreset}
              onValueChange={(value) =>
                changeRange(value as LocalUsageRangePreset)
              }
            >
              <SelectTrigger
                className="h-9 w-[112px] bg-background text-xs"
                aria-label={t("usage.timeRange")}
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {RANGE_OPTIONS.map((preset) => (
                  <SelectItem key={preset} value={preset}>
                    {rangeLabel(preset, t)}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>

            <Button
              variant="outline"
              size="icon"
              className="h-9 w-9"
              onClick={() =>
                setSnapshotAt((previous) => Math.max(Date.now(), previous + 1))
              }
              title={t("usage.refreshUsage")}
            >
              <RefreshCw
                className={cn(
                  "h-4 w-4",
                  usageQuery.isFetching && "animate-spin",
                )}
              />
            </Button>
          </div>
        </div>

        {usageQuery.error ? (
          <Card className="border-destructive/40 bg-destructive/5">
            <CardContent className="p-6 text-sm text-destructive">
              {t("usage.localLoadFailed")}:{" "}
              {usageQuery.error instanceof Error
                ? usageQuery.error.message
                : String(usageQuery.error)}
            </CardContent>
          </Card>
        ) : !data && usageQuery.isPending ? (
          <div className="flex min-h-[260px] items-center justify-center">
            <Loader2 className="h-7 w-7 animate-spin text-muted-foreground" />
          </div>
        ) : (
          <>
            <UsageHero
              appType={appType}
              summary={data?.summary ?? emptySummary}
              theme={theme}
              locale={locale}
              t={t}
            />

            <UsageTrend
              data={data}
              locale={locale}
              rangePreset={rangePreset}
              t={t}
            />

            <Tabs defaultValue="logs" className="w-full">
              <TabsList className="mb-4 bg-muted/50">
                <TabsTrigger value="logs" className="gap-2">
                  <ListFilter className="h-4 w-4" />
                  {t("usage.requestLogs")}
                </TabsTrigger>
                <TabsTrigger value="providers" className="gap-2">
                  <Activity className="h-4 w-4" />
                  {t("usage.providerStats")}
                </TabsTrigger>
                <TabsTrigger value="models" className="gap-2">
                  <BarChart3 className="h-4 w-4" />
                  {t("usage.modelStats")}
                </TabsTrigger>
              </TabsList>

              <TabsContent value="logs" className="mt-0">
                <RequestLogsTable
                  logs={data?.requestLogs ?? []}
                  total={data?.totalLogs ?? 0}
                  page={page}
                  totalPages={totalPages}
                  locale={locale}
                  providerLabel={providerLabel}
                  onPageChange={setPage}
                  t={t}
                />
              </TabsContent>

              <TabsContent value="providers" className="mt-0">
                <ProviderStatsTable
                  stats={data?.providerStats ?? []}
                  providerLabel={providerLabel}
                  locale={locale}
                  t={t}
                />
              </TabsContent>

              <TabsContent value="models" className="mt-0">
                <ModelStatsTable
                  stats={data?.modelStats ?? []}
                  locale={locale}
                  t={t}
                />
              </TabsContent>
            </Tabs>

            {data && data.filesScanned === 0 && (
              <p className="text-center text-sm text-muted-foreground">
                {t("usage.noLocalSessions", { app: theme.label })}
              </p>
            )}
          </>
        )}
      </motion.div>
    </div>
  );
}

const emptySummary: LocalUsageSummary = {
  totalRequests: 0,
  successfulRequests: 0,
  totalTokens: 0,
  inputTokens: 0,
  outputTokens: 0,
  cacheReadTokens: 0,
  cacheWriteTokens: 0,
  totalCostUsd: null,
  pricedRequests: 0,
  cacheHitRate: 0,
};

interface UsageHeroProps {
  appType: AppId;
  summary: LocalUsageSummary;
  theme: (typeof APP_THEME)[AppId];
  locale: string;
  t: ReturnType<typeof useTranslation>["t"];
}

function UsageHero({ appType, summary, theme, locale, t }: UsageHeroProps) {
  const hitPercent = Math.max(0, Math.min(100, summary.cacheHitRate * 100));
  return (
    <Card className="overflow-hidden border-border/50 bg-card/60 shadow-sm backdrop-blur-xl">
      <CardContent className="p-4 md:p-5">
        <div className="flex flex-col gap-4">
          <div className="flex flex-col justify-between gap-4 md:flex-row md:items-center">
            <div className="flex items-center gap-3">
              <div className={cn("rounded-xl p-2.5 shadow-sm", theme.iconBg)}>
                <ProviderIcon icon={theme.icon} name={theme.label} size={20} />
              </div>
              <div>
                <div className="mb-0.5 flex items-center gap-1.5 text-xs font-medium text-muted-foreground">
                  <span className={cn("font-semibold", theme.accent)}>
                    {APP_THEME[appType].label}
                  </span>
                  <span className="text-muted-foreground/30">•</span>
                  {t("usage.realTotal")}
                </div>
                <div className="flex items-baseline gap-2">
                  <span
                    className="text-2xl font-bold leading-none tabular-nums tracking-tight md:text-3xl"
                    title={summary.totalTokens.toLocaleString(locale)}
                  >
                    {summary.totalTokens.toLocaleString(locale)}
                  </span>
                  <span className="rounded-md bg-muted/40 px-1.5 py-0.5 text-xs font-medium text-muted-foreground">
                    ≈ {formatTokensShort(summary.totalTokens, locale)}
                  </span>
                </div>
              </div>
            </div>

            <div className="flex items-center gap-5 rounded-xl border border-border/40 bg-background/50 px-4 py-2.5 shadow-sm">
              <div className="flex flex-col">
                <span className="text-[10px] font-medium uppercase tracking-wider text-muted-foreground">
                  {t("usage.totalRequests")}
                </span>
                <span className="flex items-center gap-1.5 text-sm font-semibold tabular-nums">
                  <Activity className="h-3.5 w-3.5 text-blue-500" />
                  {summary.totalRequests.toLocaleString(locale)}
                </span>
              </div>
              <div className="h-8 w-px bg-border/60" />
              <div className="flex flex-col">
                <span className="text-[10px] font-medium uppercase tracking-wider text-muted-foreground">
                  {t("usage.totalCost")}
                </span>
                <span
                  className="text-sm font-semibold tabular-nums text-green-500"
                  title={
                    summary.pricedRequests < summary.totalRequests
                      ? t("usage.partialCostHint")
                      : undefined
                  }
                >
                  {formatCost(
                    summary.totalCostUsd,
                    summary.pricedRequests,
                    summary.totalRequests,
                  )}
                </span>
              </div>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3 lg:grid-cols-5">
            <MiniStat
              icon={<ArrowDownToLine className="h-3.5 w-3.5" />}
              label={t("usage.freshInput")}
              value={formatTokensShort(summary.inputTokens, locale)}
              accent="text-blue-500"
            />
            <MiniStat
              icon={<ArrowUpFromLine className="h-3.5 w-3.5" />}
              label={t("usage.output")}
              value={formatTokensShort(summary.outputTokens, locale)}
              accent="text-purple-500"
            />
            <MiniStat
              icon={<Database className="h-3.5 w-3.5" />}
              label={t("usage.cacheWrite")}
              value={formatTokensShort(summary.cacheWriteTokens, locale)}
              accent="text-amber-500"
            />
            <MiniStat
              icon={<Sparkles className="h-3.5 w-3.5" />}
              label={t("usage.cacheRead")}
              value={formatTokensShort(summary.cacheReadTokens, locale)}
              accent="text-emerald-500"
            />
            <div className="col-span-2 flex flex-col justify-center rounded-xl border border-border/40 bg-background/40 p-3 shadow-sm lg:col-span-1">
              <div className="mb-2 flex items-center justify-between text-[11px]">
                <span className="font-medium text-muted-foreground">
                  {t("usage.cacheHitRate")}
                </span>
                <span className="font-bold tabular-nums text-emerald-500">
                  {hitPercent.toFixed(1)}%
                </span>
              </div>
              <div className="relative h-1.5 overflow-hidden rounded-full bg-muted/60">
                <motion.div
                  className="absolute inset-y-0 left-0 rounded-full bg-emerald-500"
                  initial={{ width: 0 }}
                  animate={{ width: `${hitPercent}%` }}
                />
              </div>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}

function MiniStat({
  icon,
  label,
  value,
  accent,
}: {
  icon: React.ReactNode;
  label: string;
  value: string;
  accent: string;
}) {
  return (
    <div className="rounded-xl border border-border/40 bg-background/40 p-3 shadow-sm">
      <div className={cn("mb-1 flex items-center gap-1.5 text-xs", accent)}>
        {icon}
        <span className="font-medium text-muted-foreground">{label}</span>
      </div>
      <div className="text-base font-semibold tabular-nums">{value}</div>
    </div>
  );
}

function UsageTrend({
  data,
  locale,
  rangePreset,
  t,
}: {
  data?: LocalUsageDashboardData;
  locale: string;
  rangePreset: LocalUsageRangePreset;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  const hourly = rangePreset === "today" || rangePreset === "1d";
  const chartData = (data?.trends ?? []).map((point) => ({
    ...point,
    label: new Date(point.bucketStart * 1000).toLocaleString(locale, {
      month: "2-digit",
      day: "2-digit",
      ...(hourly ? { hour: "2-digit", minute: "2-digit" } : {}),
    }),
  }));

  return (
    <div className="rounded-xl border border-border/50 bg-card/40 p-6 backdrop-blur-sm">
      <div className="mb-6 flex items-center justify-between">
        <h3 className="text-lg font-semibold">{t("usage.trends")}</h3>
        <span className="text-sm text-muted-foreground">
          {rangeLabel(rangePreset, t)}
        </span>
      </div>
      {chartData.length === 0 ? (
        <div className="flex h-[260px] items-center justify-center text-sm text-muted-foreground">
          {t("usage.noData")}
        </div>
      ) : (
        <div className="h-[330px] w-full">
          <ResponsiveContainer width="100%" height="100%">
            <AreaChart
              data={chartData}
              margin={{ top: 10, right: 10, left: 0, bottom: 0 }}
            >
              <defs>
                <linearGradient id="localInput" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor="#3b82f6" stopOpacity={0.2} />
                  <stop offset="95%" stopColor="#3b82f6" stopOpacity={0} />
                </linearGradient>
                <linearGradient id="localOutput" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor="#22c55e" stopOpacity={0.2} />
                  <stop offset="95%" stopColor="#22c55e" stopOpacity={0} />
                </linearGradient>
                <linearGradient id="localCacheRead" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="5%" stopColor="#a855f7" stopOpacity={0.2} />
                  <stop offset="95%" stopColor="#a855f7" stopOpacity={0} />
                </linearGradient>
                <linearGradient
                  id="localCacheWrite"
                  x1="0"
                  y1="0"
                  x2="0"
                  y2="1"
                >
                  <stop offset="5%" stopColor="#f97316" stopOpacity={0.2} />
                  <stop offset="95%" stopColor="#f97316" stopOpacity={0} />
                </linearGradient>
              </defs>
              <CartesianGrid
                strokeDasharray="3 3"
                vertical={false}
                stroke="hsl(var(--border))"
                opacity={0.4}
              />
              <XAxis
                dataKey="label"
                axisLine={false}
                tickLine={false}
                tick={{ fill: "hsl(var(--muted-foreground))", fontSize: 12 }}
                dy={10}
              />
              <YAxis
                axisLine={false}
                tickLine={false}
                tick={{ fill: "hsl(var(--muted-foreground))", fontSize: 12 }}
                tickFormatter={(value) => formatAxisTokens(Number(value))}
              />
              <Tooltip
                formatter={(value, name) => [
                  Number(value).toLocaleString(locale),
                  name,
                ]}
              />
              <Legend />
              <Area
                type="monotone"
                dataKey="inputTokens"
                name={t("usage.inputTokens")}
                stroke="#3b82f6"
                fill="url(#localInput)"
                strokeWidth={2}
              />
              <Area
                type="monotone"
                dataKey="outputTokens"
                name={t("usage.outputTokens")}
                stroke="#22c55e"
                fill="url(#localOutput)"
                strokeWidth={2}
              />
              <Area
                type="monotone"
                dataKey="cacheWriteTokens"
                name={t("usage.cacheCreationTokens")}
                stroke="#f97316"
                fill="url(#localCacheWrite)"
                strokeWidth={2}
              />
              <Area
                type="monotone"
                dataKey="cacheReadTokens"
                name={t("usage.cacheReadTokens")}
                stroke="#a855f7"
                fill="url(#localCacheRead)"
                strokeWidth={2}
              />
            </AreaChart>
          </ResponsiveContainer>
        </div>
      )}
    </div>
  );
}

function ProviderStatsTable({
  stats,
  providerLabel,
  locale,
  t,
}: {
  stats: LocalUsageProviderStats[];
  providerLabel: (id: string) => string;
  locale: string;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <StatsTableShell
      empty={stats.length === 0}
      columns={6}
      headers={[
        t("usage.provider"),
        t("usage.requests"),
        t("usage.tokens"),
        t("usage.cost"),
        t("usage.successRate"),
        t("usage.avgLatency"),
      ]}
      t={t}
    >
      {stats.map((stat) => (
        <TableRow key={stat.providerId}>
          <TableCell className="font-medium">
            {providerLabel(stat.providerId)}
            {providerLabel(stat.providerId) !== stat.providerId && (
              <div className="text-xs font-normal text-muted-foreground">
                {stat.providerId}
              </div>
            )}
          </TableCell>
          <TableCell className="text-right">
            {stat.requestCount.toLocaleString(locale)}
          </TableCell>
          <TableCell className="text-right">
            {stat.totalTokens.toLocaleString(locale)}
          </TableCell>
          <TableCell className="text-right">
            {formatCost(
              stat.totalCostUsd,
              stat.pricedRequests,
              stat.requestCount,
            )}
          </TableCell>
          <TableCell className="text-right">
            {stat.successRate.toFixed(1)}%
          </TableCell>
          <TableCell className="text-right">
            {formatDuration(stat.averageDurationMs)}
          </TableCell>
        </TableRow>
      ))}
    </StatsTableShell>
  );
}

function ModelStatsTable({
  stats,
  locale,
  t,
}: {
  stats: LocalUsageModelStats[];
  locale: string;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <StatsTableShell
      empty={stats.length === 0}
      columns={4}
      headers={[
        t("usage.model"),
        t("usage.requests"),
        t("usage.tokens"),
        t("usage.totalCost"),
      ]}
      t={t}
    >
      {stats.map((stat) => (
        <TableRow key={stat.model}>
          <TableCell className="font-mono text-sm">{stat.model}</TableCell>
          <TableCell className="text-right">
            {stat.requestCount.toLocaleString(locale)}
          </TableCell>
          <TableCell className="text-right">
            {stat.totalTokens.toLocaleString(locale)}
          </TableCell>
          <TableCell className="text-right">
            {formatCost(
              stat.totalCostUsd,
              stat.pricedRequests,
              stat.requestCount,
            )}
          </TableCell>
        </TableRow>
      ))}
    </StatsTableShell>
  );
}

function StatsTableShell({
  empty,
  columns,
  headers,
  children,
  t,
}: {
  empty: boolean;
  columns: number;
  headers: string[];
  children: React.ReactNode;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <div className="overflow-hidden rounded-lg border border-border/50 bg-card/40 backdrop-blur-sm">
      <Table>
        <TableHeader>
          <TableRow>
            {headers.map((header, index) => (
              <TableHead key={header} className={index ? "text-right" : ""}>
                {header}
              </TableHead>
            ))}
          </TableRow>
        </TableHeader>
        <TableBody>
          {empty ? (
            <TableRow>
              <TableCell
                colSpan={columns}
                className="text-center text-muted-foreground"
              >
                {t("usage.noData")}
              </TableCell>
            </TableRow>
          ) : (
            children
          )}
        </TableBody>
      </Table>
    </div>
  );
}

function RequestLogsTable({
  logs,
  total,
  page,
  totalPages,
  locale,
  providerLabel,
  onPageChange,
  t,
}: {
  logs: LocalUsageRequestLog[];
  total: number;
  page: number;
  totalPages: number;
  locale: string;
  providerLabel: (id: string) => string;
  onPageChange: (page: number) => void;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <div className="space-y-4">
      <div className="overflow-x-auto rounded-lg border border-border/50 bg-card/40 backdrop-blur-sm">
        <Table>
          <TableHeader>
            <TableRow>
              {[
                t("usage.time"),
                t("usage.provider"),
                t("usage.model"),
                t("usage.inputTokens"),
                t("usage.outputTokens"),
                t("usage.tokens"),
                t("usage.totalCost"),
                t("usage.timingInfo"),
                t("usage.status"),
              ].map((header) => (
                <TableHead
                  key={header}
                  className="whitespace-nowrap text-center"
                >
                  {header}
                </TableHead>
              ))}
            </TableRow>
          </TableHeader>
          <TableBody>
            {logs.length === 0 ? (
              <TableRow>
                <TableCell
                  colSpan={9}
                  className="text-center text-muted-foreground"
                >
                  {t("usage.noData")}
                </TableCell>
              </TableRow>
            ) : (
              logs.map((log) => (
                <RequestLogRow
                  key={log.requestId}
                  log={log}
                  locale={locale}
                  providerLabel={providerLabel}
                  t={t}
                />
              ))
            )}
          </TableBody>
        </Table>
      </div>

      <div className="flex items-center justify-between text-sm text-muted-foreground">
        <span>{t("usage.totalRecords", { total })}</span>
        <div className="flex items-center gap-2">
          <Button
            size="sm"
            variant="outline"
            disabled={page <= 0}
            onClick={() => onPageChange(Math.max(0, page - 1))}
          >
            <ChevronLeft className="h-4 w-4" />
          </Button>
          <span className="min-w-[80px] text-center tabular-nums">
            {Math.min(page + 1, totalPages)} / {totalPages}
          </span>
          <Button
            size="sm"
            variant="outline"
            disabled={page >= totalPages - 1 || total === 0}
            onClick={() => onPageChange(Math.min(totalPages - 1, page + 1))}
          >
            <ChevronRight className="h-4 w-4" />
          </Button>
        </div>
      </div>
    </div>
  );
}

function RequestLogRow({
  log,
  locale,
  providerLabel,
  t,
}: {
  log: LocalUsageRequestLog;
  locale: string;
  providerLabel: (id: string) => string;
  t: ReturnType<typeof useTranslation>["t"];
}) {
  return (
    <TableRow>
      <TableCell className="whitespace-nowrap px-2 text-center text-xs">
        {new Date(log.createdAt * 1000).toLocaleString(locale, {
          month: "2-digit",
          day: "2-digit",
          hour: "2-digit",
          minute: "2-digit",
        })}
      </TableCell>
      <TableCell className="text-center">
        {providerLabel(log.providerId)}
      </TableCell>
      <TableCell
        className="max-w-[240px] truncate text-center font-mono text-xs"
        title={log.model}
      >
        {log.model}
      </TableCell>
      <TableCell className="px-2 text-center">
        <div className="tabular-nums">
          {log.inputTokens.toLocaleString(locale)}
        </div>
        {(log.cacheReadTokens > 0 || log.cacheWriteTokens > 0) && (
          <div className="whitespace-nowrap text-[10px] text-muted-foreground">
            {log.cacheReadTokens > 0 &&
              `R ${formatTokensShort(log.cacheReadTokens, locale)}`}
            {log.cacheReadTokens > 0 && log.cacheWriteTokens > 0 && " · "}
            {log.cacheWriteTokens > 0 &&
              `W ${formatTokensShort(log.cacheWriteTokens, locale)}`}
          </div>
        )}
      </TableCell>
      <TableCell className="text-center tabular-nums">
        {log.outputTokens.toLocaleString(locale)}
      </TableCell>
      <TableCell className="text-center tabular-nums">
        {log.totalTokens.toLocaleString(locale)}
      </TableCell>
      <TableCell className="text-center">
        {log.totalCostUsd == null ? "--" : `$${log.totalCostUsd.toFixed(4)}`}
      </TableCell>
      <TableCell className="whitespace-nowrap text-center text-xs tabular-nums">
        {formatDuration(log.durationMs)}
        {log.firstTokenMs != null && (
          <span className="text-muted-foreground">
            {" / "}
            {formatDuration(log.firstTokenMs)}
          </span>
        )}
      </TableCell>
      <TableCell className="text-center">
        <span className={log.successful ? "text-green-600" : "text-red-600"}>
          {log.successful ? t("usage.success") : t("usage.failed")}
        </span>
      </TableCell>
    </TableRow>
  );
}

function rangeLabel(
  preset: LocalUsageRangePreset,
  t: ReturnType<typeof useTranslation>["t"],
): string {
  if (preset === "all") return t("usage.allTime");
  return t(`usage.preset${preset === "today" ? "Today" : preset}`);
}

function formatTokensShort(value: number, locale: string): string {
  if (!Number.isFinite(value) || value <= 0) return "0";
  if (locale.startsWith("zh")) {
    if (value >= 1e8) return `${(value / 1e8).toFixed(2)} 亿`;
    if (value >= 1e4) return `${(value / 1e4).toFixed(1)} 万`;
  }
  if (value >= 1e9) return `${(value / 1e9).toFixed(2)}B`;
  if (value >= 1e6) return `${(value / 1e6).toFixed(2)}M`;
  if (value >= 1e3) return `${(value / 1e3).toFixed(1)}K`;
  return value.toLocaleString(locale);
}

function formatAxisTokens(value: number): string {
  if (value >= 1e9) return `${(value / 1e9).toFixed(1)}B`;
  if (value >= 1e6) return `${(value / 1e6).toFixed(1)}M`;
  if (value >= 1e3) return `${(value / 1e3).toFixed(0)}K`;
  return String(value);
}

function formatCost(
  value: number | null | undefined,
  pricedRequests: number,
  totalRequests: number,
): string {
  if (value == null || pricedRequests === 0) return "--";
  const prefix = pricedRequests < totalRequests ? "~" : "";
  return `${prefix}$${value.toFixed(4)}`;
}

function formatDuration(value: number | null | undefined): string {
  if (value == null) return "--";
  if (value < 1000) return `${value}ms`;
  return `${(value / 1000).toFixed(1)}s`;
}
