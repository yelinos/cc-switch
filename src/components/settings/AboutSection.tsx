import { useEffect, useState } from "react";
import { getVersion } from "@tauri-apps/api/app";
import {
  CheckCircle2,
  ExternalLink,
  Github,
  Loader2,
  RefreshCw,
  Terminal,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { motion } from "framer-motion";
import { settingsApi } from "@/lib/api";
import { extractErrorMessage } from "@/utils/errorUtils";
import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import appIcon from "@/assets/icons/app-icon.png";

interface AboutSectionProps {
  isPortable: boolean;
}

interface ToolVersion {
  name: string;
  version: string | null;
  latest_version: string | null;
  error: string | null;
  installed_but_broken: boolean;
  env_type: "windows" | "wsl" | "macos" | "linux" | "unknown";
  wsl_distro: string | null;
}

const TOOLS = ["pi", "omp"] as const;
const TOOL_NAMES: Record<(typeof TOOLS)[number], string> = {
  pi: "Pi",
  omp: "Oh My Pi",
};

export function AboutSection({ isPortable }: AboutSectionProps) {
  const { t } = useTranslation();
  const [version, setVersion] = useState("");
  const [tools, setTools] = useState<ToolVersion[]>([]);
  const [loadingTools, setLoadingTools] = useState(true);
  const [runningTool, setRunningTool] = useState<string | null>(null);

  const loadTools = async () => {
    setLoadingTools(true);
    try {
      setTools(await settingsApi.getToolVersions([...TOOLS]));
    } catch (error) {
      toast.error(extractErrorMessage(error));
    } finally {
      setLoadingTools(false);
    }
  };

  useEffect(() => {
    void getVersion().then(setVersion);
    void loadTools();
  }, []);

  const runToolAction = async (
    tool: (typeof TOOLS)[number],
    action: "install" | "update",
  ) => {
    setRunningTool(tool);
    try {
      await settingsApi.runToolLifecycleAction([tool], action);
      toast.success(t("settings.toolActionStarted"));
      window.setTimeout(() => void loadTools(), 1500);
    } catch (error) {
      toast.error(extractErrorMessage(error));
    } finally {
      setRunningTool(null);
    }
  };

  return (
    <motion.div
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      className="space-y-6 pb-8"
    >
      <section className="glass-card flex flex-col items-center rounded-xl p-8 text-center">
        <img
          src={appIcon}
          alt="Pi Switch"
          className="mb-4 h-20 w-20 rounded-2xl"
        />
        <h2 className="text-2xl font-bold">Pi Switch</h2>
        <div className="mt-2 flex items-center gap-2">
          <Badge variant="secondary">v{version || "0.1.0"}</Badge>
          {isPortable && <Badge variant="outline">Portable</Badge>}
        </div>
        <p className="mt-4 max-w-lg text-sm text-muted-foreground">
          {t("settings.about.description", {
            defaultValue:
              "A focused desktop configuration manager for Pi and Oh My Pi.",
          })}
        </p>
        <div className="mt-5 flex flex-wrap justify-center gap-2">
          <Button
            variant="outline"
            onClick={() =>
              void settingsApi.openExternal(
                "https://github.com/yelinos/cc-switch",
              )
            }
          >
            <Github className="mr-2 h-4 w-4" />
            GitHub
          </Button>
          <Button
            variant="outline"
            onClick={() =>
              void settingsApi.openExternal(
                "https://github.com/yelinos/cc-switch/issues",
              )
            }
          >
            <ExternalLink className="mr-2 h-4 w-4" />
            Issues
          </Button>
        </div>
      </section>

      <section className="glass-card rounded-xl p-6">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h3 className="font-semibold">
              {t("settings.manualUpdates.title", {
                defaultValue: "Application updates",
              })}
            </h3>
            <p className="mt-1 text-sm text-muted-foreground">
              {t("settings.manualUpdates.description", {
                defaultValue:
                  "Pi Switch 0.1 uses manual downloads from GitHub Releases.",
              })}
            </p>
          </div>
          <Button
            variant="outline"
            onClick={() =>
              void settingsApi.openExternal(
                "https://github.com/yelinos/cc-switch/releases",
              )
            }
          >
            <ExternalLink className="mr-2 h-4 w-4" />
            {t("settings.manualUpdates.openReleases", {
              defaultValue: "Open Releases",
            })}
          </Button>
        </div>
      </section>

      <section className="glass-card rounded-xl p-6">
        <div className="mb-4 flex items-center justify-between">
          <div>
            <h3 className="font-semibold">Pi CLI</h3>
            <p className="mt-1 text-sm text-muted-foreground">
              {t("settings.tools.description")}
            </p>
          </div>
          <Button variant="ghost" size="icon" onClick={() => void loadTools()}>
            <RefreshCw
              className={`h-4 w-4 ${loadingTools ? "animate-spin" : ""}`}
            />
          </Button>
        </div>
        <div className="space-y-3">
          {TOOLS.map((name) => {
            const item = tools.find((tool) => tool.name === name);
            const installed = Boolean(item?.version);
            const updateAvailable =
              installed &&
              item?.latest_version &&
              item.latest_version !== item.version;
            return (
              <div
                key={name}
                className="flex items-center justify-between rounded-lg border p-4"
              >
                <div className="flex items-center gap-3">
                  {installed ? (
                    <CheckCircle2 className="h-5 w-5 text-emerald-500" />
                  ) : (
                    <Terminal className="h-5 w-5 text-muted-foreground" />
                  )}
                  <div>
                    <div className="font-medium">{TOOL_NAMES[name]}</div>
                    <div className="text-xs text-muted-foreground">
                      {item?.version || t("settings.notInstalled")}
                      {item?.env_type ? ` · ${item.env_type}` : ""}
                    </div>
                  </div>
                </div>
                <Button
                  size="sm"
                  variant={updateAvailable ? "default" : "outline"}
                  disabled={runningTool === name}
                  onClick={() =>
                    void runToolAction(name, installed ? "update" : "install")
                  }
                >
                  {runningTool === name && (
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                  )}
                  {installed
                    ? t("settings.updateTool")
                    : t("settings.installTool")}
                </Button>
              </div>
            );
          })}
        </div>
      </section>
    </motion.div>
  );
}
