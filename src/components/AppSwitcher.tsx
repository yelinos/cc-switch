import type { AppId } from "@/lib/api";
import type { VisibleApps } from "@/types";
import { ProviderIcon } from "@/components/ProviderIcon";
import { cn } from "@/lib/utils";

interface AppSwitcherProps {
  activeApp: AppId;
  onSwitch: (app: AppId) => void;
  visibleApps?: VisibleApps;
  compact?: boolean;
}

const APPS: Array<{ id: AppId; icon: string; name: string }> = [
  { id: "pi", icon: "pi", name: "Pi" },
  { id: "omp", icon: "omp", name: "Oh My Pi" },
];

export function AppSwitcher({
  activeApp,
  onSwitch,
  visibleApps,
  compact,
}: AppSwitcherProps) {
  return (
    <div className="inline-flex gap-1 rounded-xl bg-muted p-1">
      {APPS.filter(({ id }) => visibleApps?.[id] ?? true).map((app) => (
        <button
          key={app.id}
          type="button"
          onClick={() => {
            if (app.id === activeApp) return;
            localStorage.setItem("pi-switch-last-app", app.id);
            onSwitch(app.id);
          }}
          className={cn(
            "group inline-flex h-8 items-center rounded-md px-3 text-sm font-medium transition-all duration-200",
            activeApp === app.id
              ? "bg-background text-foreground shadow-sm"
              : "text-muted-foreground hover:bg-background/50 hover:text-foreground",
          )}
        >
          <ProviderIcon icon={app.icon} name={app.name} size={20} />
          <span
            className={cn(
              "overflow-hidden whitespace-nowrap transition-all duration-200",
              compact
                ? "ml-0 max-w-0 opacity-0"
                : "ml-2 max-w-[120px] opacity-100",
            )}
          >
            {app.name}
          </span>
        </button>
      ))}
    </div>
  );
}
