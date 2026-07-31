import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { AnimatePresence, motion } from "framer-motion";
import { toast } from "sonner";
import { useQueryClient } from "@tanstack/react-query";
import {
  ArrowLeft,
  BarChart3,
  Book,
  Download,
  FolderArchive,
  History,
  Maximize2,
  Minimize2,
  Minus,
  Plus,
  Search,
  Settings,
  Wrench,
  X,
} from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { Provider, VisibleApps } from "@/types";
import type { AppId } from "@/lib/api";
import { providersApi, settingsApi } from "@/lib/api";
import { useProvidersQuery, useSettingsQuery } from "@/lib/query";
import { useProviderActions } from "@/hooks/useProviderActions";
import { extractErrorMessage } from "@/utils/errorUtils";
import { deepClone } from "@/utils/deepClone";
import {
  isLinux,
  isWindows,
  DRAG_REGION_ATTR,
  DRAG_REGION_STYLE,
} from "@/lib/platform";
import { AppSwitcher } from "@/components/AppSwitcher";
import { ProfileSwitcher } from "@/components/profiles/ProfileSwitcher";
import { ProviderList } from "@/components/providers/ProviderList";
import { AddProviderDialog } from "@/components/providers/AddProviderDialog";
import { EditProviderDialog } from "@/components/providers/EditProviderDialog";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import { SettingsPage } from "@/components/settings/SettingsPage";
import UsageScriptModal from "@/components/UsageScriptModal";
import UnifiedMcpPanel, {
  type UnifiedMcpPanelHandle,
} from "@/components/mcp/UnifiedMcpPanel";
import PromptPanel, {
  type PromptPanelHandle,
} from "@/components/prompts/PromptPanel";
import {
  SkillsPage,
  getSkillsPageHeaderActions,
  type SkillsPageHandle,
  type SkillsPageSource,
} from "@/components/skills/SkillsPage";
import UnifiedSkillsPanel, {
  type UnifiedSkillsPanelHandle,
} from "@/components/skills/UnifiedSkillsPanel";
import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { LocalUsageDashboard } from "@/components/usage/LocalUsageDashboard";
import { DeepLinkImportDialog } from "@/components/DeepLinkImportDialog";
import { FirstRunNoticeDialog } from "@/components/FirstRunNoticeDialog";
import { McpIcon } from "@/components/BrandIcons";
import { Button } from "@/components/ui/button";

const APP_STORAGE_KEY = "pi-switch-last-app";
const VIEW_STORAGE_KEY = "pi-switch-last-view";
const HEADER_HEIGHT = 64;
const DEFAULT_DRAG_BAR_HEIGHT = isWindows() || isLinux() ? 0 : 28;

type View =
  | "providers"
  | "settings"
  | "prompts"
  | "skills"
  | "skillsDiscovery"
  | "mcp"
  | "usage"
  | "sessions";

const VALID_VIEWS: View[] = [
  "providers",
  "settings",
  "prompts",
  "skills",
  "skillsDiscovery",
  "mcp",
  "usage",
  "sessions",
];

function initialApp(): AppId {
  const value = localStorage.getItem(APP_STORAGE_KEY);
  return value === "omp" ? "omp" : "pi";
}

function initialView(): View {
  const value = localStorage.getItem(VIEW_STORAGE_KEY) as View | null;
  return value && VALID_VIEWS.includes(value) ? value : "providers";
}

function nextCopyKey(original: string, keys: string[]): string {
  const base = `${original}-copy`;
  if (!keys.includes(base)) return base;
  let suffix = 2;
  while (keys.includes(`${base}-${suffix}`)) suffix += 1;
  return `${base}-${suffix}`;
}

function App() {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const [activeApp, setActiveApp] = useState<AppId>(initialApp);
  const [currentView, setCurrentView] = useState<View>(initialView);
  const [settingsDefaultTab, setSettingsDefaultTab] = useState("general");
  const [isAddOpen, setIsAddOpen] = useState(false);
  const [editingProvider, setEditingProvider] = useState<Provider | null>(null);
  const [usageProvider, setUsageProvider] = useState<Provider | null>(null);
  const [confirmAction, setConfirmAction] = useState<{
    provider: Provider;
    action: "remove" | "delete";
  } | null>(null);
  const [isWindowMaximized, setIsWindowMaximized] = useState(false);
  const [skillsDiscoverySource, setSkillsDiscoverySource] =
    useState<SkillsPageSource>("repos");

  const promptPanelRef = useRef<PromptPanelHandle>(null);
  const mcpPanelRef = useRef<UnifiedMcpPanelHandle>(null);
  const skillsPageRef = useRef<SkillsPageHandle>(null);
  const unifiedSkillsPanelRef = useRef<UnifiedSkillsPanelHandle>(null);

  const { data: settingsData } = useSettingsQuery();
  const useAppWindowControls =
    isLinux() && (settingsData?.useAppWindowControls ?? false);
  const dragBarHeight = useAppWindowControls ? 32 : DEFAULT_DRAG_BAR_HEIGHT;
  const contentTopOffset = dragBarHeight + HEADER_HEIGHT;
  const visibleApps: VisibleApps = {
    pi: true,
    omp: true,
  };

  const { data, isLoading, refetch } = useProvidersQuery(activeApp);
  const providers = useMemo(() => data?.providers ?? {}, [data?.providers]);
  const currentProviderId = data?.currentProviderId ?? "";
  const {
    addProvider,
    updateProvider,
    switchProvider,
    deleteProvider,
    saveUsageScript,
  } = useProviderActions(activeApp);

  useEffect(() => {
    localStorage.setItem(APP_STORAGE_KEY, activeApp);
    if (activeApp === "pi" && currentView === "mcp") {
      setCurrentView("providers");
    }
  }, [activeApp, currentView]);

  useEffect(() => {
    localStorage.setItem(VIEW_STORAGE_KEY, currentView);
  }, [currentView]);

  useEffect(() => {
    if (!useAppWindowControls) return;
    const currentWindow = getCurrentWindow();
    void currentWindow.isMaximized().then(setIsWindowMaximized);
    const unlisten = currentWindow.onResized(() => {
      void currentWindow.isMaximized().then(setIsWindowMaximized);
    });
    return () => {
      void unlisten.then((fn) => fn());
    };
  }, [useAppWindowControls]);

  const handleOpenWebsite = async (url: string) => {
    try {
      await settingsApi.openExternal(url);
    } catch (error) {
      toast.error(
        t("notifications.openLinkFailed", {
          defaultValue: `打开链接失败：${extractErrorMessage(error)}`,
        }),
      );
    }
  };

  const handleDuplicate = async (provider: Provider) => {
    let liveIds: string[] = [];
    try {
      liveIds =
        activeApp === "pi"
          ? await providersApi.getPiLiveProviderIds()
          : await providersApi.getOmpLiveProviderIds();
    } catch (error) {
      toast.error(extractErrorMessage(error));
      return;
    }
    const providerKey = nextCopyKey(provider.id, [
      ...Object.keys(providers),
      ...liveIds,
    ]);
    await addProvider({
      name: `${provider.name} copy`,
      settingsConfig: deepClone(provider.settingsConfig),
      websiteUrl: provider.websiteUrl,
      notes: provider.notes,
      category: provider.category,
      sortIndex:
        provider.sortIndex === undefined ? undefined : provider.sortIndex + 1,
      meta: provider.meta ? deepClone(provider.meta) : undefined,
      icon: provider.icon,
      iconColor: provider.iconColor,
      providerKey,
      addToLive: false,
    });
  };

  const handleConfirmAction = async () => {
    if (!confirmAction) return;
    try {
      if (confirmAction.action === "remove") {
        await providersApi.removeFromLiveConfig(
          confirmAction.provider.id,
          activeApp,
        );
        await queryClient.invalidateQueries({
          queryKey: [`${activeApp}LiveProviderIds`],
        });
        toast.success(t("notifications.removeFromConfigSuccess"));
      } else {
        await deleteProvider(confirmAction.provider.id);
      }
    } finally {
      setConfirmAction(null);
    }
  };

  const handleImportSuccess = async () => {
    await queryClient.invalidateQueries({ queryKey: ["providers"] });
    await refetch();
    await providersApi.updateTrayMenu().catch(() => undefined);
  };

  const handleWindow = async (action: "minimize" | "maximize" | "close") => {
    try {
      const window = getCurrentWindow();
      if (action === "minimize") await window.minimize();
      if (action === "maximize") {
        await window.toggleMaximize();
        setIsWindowMaximized(await window.isMaximized());
      }
      if (action === "close") await window.close();
    } catch (error) {
      toast.error(extractErrorMessage(error));
    }
  };

  const renderContent = () => {
    switch (currentView) {
      case "settings":
        return (
          <SettingsPage
            open
            onOpenChange={() => setCurrentView("providers")}
            onImportSuccess={handleImportSuccess}
            defaultTab={settingsDefaultTab}
          />
        );
      case "prompts":
        return (
          <PromptPanel
            ref={promptPanelRef}
            open
            onOpenChange={() => setCurrentView("providers")}
            appId={activeApp}
          />
        );
      case "skills":
        return (
          <UnifiedSkillsPanel
            ref={unifiedSkillsPanelRef}
            onOpenDiscovery={() => setCurrentView("skillsDiscovery")}
            currentApp={activeApp}
          />
        );
      case "skillsDiscovery":
        return (
          <SkillsPage
            ref={skillsPageRef}
            initialApp={activeApp}
            onSourceChange={setSkillsDiscoverySource}
          />
        );
      case "mcp":
        return (
          <UnifiedMcpPanel
            ref={mcpPanelRef}
            onOpenChange={() => setCurrentView("providers")}
          />
        );
      case "sessions":
        return <SessionManagerPage key={activeApp} appId={activeApp} />;
      case "usage":
        return <LocalUsageDashboard initialApp={activeApp} />;
      default:
        return (
          <div className="flex min-h-0 flex-1 flex-col overflow-hidden px-6">
            <div className="flex-1 overflow-y-auto overflow-x-hidden px-1 pb-12">
              <AnimatePresence mode="wait">
                <motion.div
                  key={activeApp}
                  initial={{ opacity: 0 }}
                  animate={{ opacity: 1 }}
                  exit={{ opacity: 0 }}
                  transition={{ duration: 0.15 }}
                >
                  <ProviderList
                    providers={providers}
                    currentProviderId={currentProviderId}
                    appId={activeApp}
                    isLoading={isLoading}
                    onSwitch={switchProvider}
                    onSetAsDefault={switchProvider}
                    onEdit={setEditingProvider}
                    onDelete={(provider) =>
                      setConfirmAction({ provider, action: "delete" })
                    }
                    onRemoveFromConfig={(provider) =>
                      setConfirmAction({ provider, action: "remove" })
                    }
                    onDuplicate={handleDuplicate}
                    onConfigureUsage={setUsageProvider}
                    onOpenWebsite={handleOpenWebsite}
                    onCreate={() => setIsAddOpen(true)}
                  />
                </motion.div>
              </AnimatePresence>
            </div>
          </div>
        );
    }
  };

  return (
    <div
      className="flex h-screen flex-col overflow-hidden bg-background pb-4 text-foreground selection:bg-primary/30"
      style={{ paddingTop: contentTopOffset }}
    >
      {(dragBarHeight > 0 || useAppWindowControls) && (
        <div
          className="fixed left-0 right-0 top-0 z-[70] flex items-center justify-end px-2"
          data-tauri-drag-region
          style={{ WebkitAppRegion: "drag", height: dragBarHeight } as any}
        >
          {useAppWindowControls && (
            <div
              className="flex h-full items-center"
              style={{ WebkitAppRegion: "no-drag" } as any}
            >
              <Button
                variant="ghost"
                size="icon"
                className="h-full w-10 rounded-none"
                onClick={() => void handleWindow("minimize")}
              >
                <Minus className="h-4 w-4" />
              </Button>
              <Button
                variant="ghost"
                size="icon"
                className="h-full w-10 rounded-none"
                onClick={() => void handleWindow("maximize")}
              >
                {isWindowMaximized ? (
                  <Minimize2 className="h-4 w-4" />
                ) : (
                  <Maximize2 className="h-4 w-4" />
                )}
              </Button>
              <Button
                variant="ghost"
                size="icon"
                className="h-full w-10 rounded-none hover:bg-red-500 hover:text-white"
                onClick={() => void handleWindow("close")}
              >
                <X className="h-4 w-4" />
              </Button>
            </div>
          )}
        </div>
      )}

      <header
        className="fixed z-50 w-full bg-background/80 backdrop-blur-md transition-all duration-300"
        {...DRAG_REGION_ATTR}
        style={
          {
            ...DRAG_REGION_STYLE,
            top: dragBarHeight,
            height: HEADER_HEIGHT,
          } as any
        }
      >
        <div
          className="flex h-full items-center justify-between gap-2 px-6"
          {...DRAG_REGION_ATTR}
          style={{ ...DRAG_REGION_STYLE } as any}
        >
          <div
            className="flex items-center gap-2"
            style={{ WebkitAppRegion: "no-drag" } as any}
          >
            {currentView !== "providers" ? (
              <>
                <Button
                  variant="outline"
                  size="icon"
                  onClick={() =>
                    setCurrentView(
                      currentView === "skillsDiscovery"
                        ? "skills"
                        : "providers",
                    )
                  }
                  className="rounded-lg"
                >
                  <ArrowLeft className="h-4 w-4" />
                </Button>
                <h1 className="text-lg font-semibold">
                  {currentView === "settings" && t("settings.title")}
                  {currentView === "prompts" && t("prompts.title")}
                  {(currentView === "skills" ||
                    currentView === "skillsDiscovery") &&
                    t("skills.title")}
                  {currentView === "mcp" && t("mcp.unifiedPanel.title")}
                  {currentView === "usage" && t("usage.title")}
                  {currentView === "sessions" && t("sessionManager.title")}
                </h1>
              </>
            ) : (
              <>
                <a
                  href="https://github.com/yelinos/cc-switch"
                  target="_blank"
                  rel="noreferrer"
                  className="text-xl font-semibold text-fuchsia-600 transition-colors hover:text-fuchsia-700 dark:text-fuchsia-400 dark:hover:text-fuchsia-300"
                >
                  Pi Switch
                </a>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={() => {
                    setSettingsDefaultTab("general");
                    setCurrentView("settings");
                  }}
                  title={t("common.settings")}
                >
                  <Settings className="h-4 w-4" />
                </Button>
              </>
            )}
          </div>

          <div
            className="flex min-w-0 flex-1 items-center justify-end gap-1.5"
            style={{ WebkitAppRegion: "no-drag" } as any}
          >
            {currentView === "providers" && (
              <ProfileSwitcher activeApp={activeApp} />
            )}
            {currentView === "prompts" && (
              <Button
                variant="ghost"
                size="sm"
                onClick={() => promptPanelRef.current?.openAdd()}
              >
                <Plus className="mr-2 h-4 w-4" />
                {t("prompts.add")}
              </Button>
            )}
            {currentView === "mcp" && (
              <>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => mcpPanelRef.current?.openImport()}
                >
                  <Download className="mr-2 h-4 w-4" />
                  {t("mcp.importExisting")}
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => mcpPanelRef.current?.openAdd()}
                >
                  <Plus className="mr-2 h-4 w-4" />
                  {t("mcp.addMcp")}
                </Button>
              </>
            )}
            {currentView === "skills" && (
              <>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() =>
                    unifiedSkillsPanelRef.current?.openRestoreFromBackup()
                  }
                >
                  <History className="mr-2 h-4 w-4" />
                  {t("skills.restoreFromBackup.button")}
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() =>
                    unifiedSkillsPanelRef.current?.openInstallFromZip()
                  }
                >
                  <FolderArchive className="mr-2 h-4 w-4" />
                  {t("skills.installFromZip.button")}
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => unifiedSkillsPanelRef.current?.openImport()}
                >
                  <Download className="mr-2 h-4 w-4" />
                  {t("skills.import")}
                </Button>
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => setCurrentView("skillsDiscovery")}
                >
                  <Search className="mr-2 h-4 w-4" />
                  {t("skills.discover")}
                </Button>
              </>
            )}
            {currentView === "skillsDiscovery" &&
              getSkillsPageHeaderActions(skillsDiscoverySource).map(
                ({ key, labelKey, Icon, execute }) => (
                  <Button
                    key={key}
                    variant="ghost"
                    size="sm"
                    onClick={() => execute(skillsPageRef.current)}
                  >
                    <Icon className="mr-2 h-4 w-4" />
                    {t(labelKey)}
                  </Button>
                ),
              )}

            {currentView === "providers" && (
              <>
                <AppSwitcher
                  activeApp={activeApp}
                  onSwitch={setActiveApp}
                  visibleApps={visibleApps}
                />
                <div className="flex items-center gap-1 rounded-xl bg-muted p-1">
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => setCurrentView("skills")}
                    className="h-8 w-8 px-2 text-muted-foreground hover:text-foreground"
                    title={t("skills.manage")}
                  >
                    <Wrench className="h-4 w-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => setCurrentView("prompts")}
                    className="h-8 w-8 px-2 text-muted-foreground hover:text-foreground"
                    title={t("prompts.manage")}
                  >
                    <Book className="h-4 w-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => setCurrentView("usage")}
                    className="h-8 w-8 px-2 text-muted-foreground hover:text-foreground"
                    title={t("usage.title")}
                  >
                    <BarChart3 className="h-4 w-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="sm"
                    onClick={() => setCurrentView("sessions")}
                    className="h-8 w-8 px-2 text-muted-foreground hover:text-foreground"
                    title={t("sessionManager.title")}
                  >
                    <History className="h-4 w-4" />
                  </Button>
                  {activeApp === "omp" && (
                    <Button
                      variant="ghost"
                      size="sm"
                      onClick={() => setCurrentView("mcp")}
                      className="h-8 w-8 px-2 text-muted-foreground hover:text-foreground"
                      title={t("mcp.title")}
                    >
                      <McpIcon size={16} />
                    </Button>
                  )}
                </div>
                <Button
                  onClick={() => setIsAddOpen(true)}
                  size="icon"
                  className="ml-2 h-8 w-8 rounded-full bg-fuchsia-500 text-white shadow-lg shadow-fuchsia-500/30 hover:bg-fuchsia-600"
                >
                  <Plus className="h-5 w-5" />
                </Button>
              </>
            )}
          </div>
        </div>
      </header>

      <main className="flex min-h-0 flex-1 flex-col overflow-y-auto animate-fade-in">
        <AnimatePresence mode="wait">
          <motion.div
            key={currentView}
            className="flex min-h-0 flex-1"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            exit={{ opacity: 0 }}
          >
            {renderContent()}
          </motion.div>
        </AnimatePresence>
      </main>

      <AddProviderDialog
        open={isAddOpen}
        onOpenChange={setIsAddOpen}
        appId={activeApp}
        onSubmit={addProvider}
      />
      <EditProviderDialog
        open={Boolean(editingProvider)}
        provider={editingProvider}
        onOpenChange={(open) => !open && setEditingProvider(null)}
        onSubmit={async ({ provider, originalId }) => {
          await updateProvider(provider, originalId);
          setEditingProvider(null);
        }}
        appId={activeApp}
      />
      {usageProvider && (
        <UsageScriptModal
          key={usageProvider.id}
          provider={usageProvider}
          appId={activeApp}
          isOpen
          onClose={() => setUsageProvider(null)}
          onSave={(script) => void saveUsageScript(usageProvider, script)}
        />
      )}
      <ConfirmDialog
        isOpen={Boolean(confirmAction)}
        title={
          confirmAction?.action === "remove"
            ? t("confirm.removeProvider")
            : t("confirm.deleteProvider")
        }
        message={
          confirmAction?.action === "remove"
            ? t("confirm.removeProviderMessage", {
                name: confirmAction?.provider.name,
              })
            : t("confirm.deleteProviderMessage", {
                name: confirmAction?.provider.name,
              })
        }
        variant="destructive"
        onConfirm={() => void handleConfirmAction()}
        onCancel={() => setConfirmAction(null)}
      />
      <DeepLinkImportDialog />
      <FirstRunNoticeDialog />
    </div>
  );
}

export default App;
