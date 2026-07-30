import { CSS } from "@dnd-kit/utilities";
import { DndContext, closestCenter } from "@dnd-kit/core";
import {
  SortableContext,
  useSortable,
  verticalListSortingStrategy,
} from "@dnd-kit/sortable";
import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
} from "react";
import { AnimatePresence, motion } from "framer-motion";
import { Search, X } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import type { Provider } from "@/types";
import type { AppId } from "@/lib/api";
import { providersApi } from "@/lib/api/providers";
import { useDragSort } from "@/hooks/useDragSort";
import { useStreamCheck } from "@/hooks/useStreamCheck";
import { ProviderCard } from "@/components/providers/ProviderCard";
import { ProviderEmptyState } from "@/components/providers/ProviderEmptyState";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import { isTextEditableTarget } from "@/utils/domUtils";

interface ProviderListProps {
  providers: Record<string, Provider>;
  currentProviderId: string;
  appId: AppId;
  onSwitch: (provider: Provider) => void;
  onEdit: (provider: Provider) => void;
  onDelete: (provider: Provider) => void;
  onRemoveFromConfig?: (provider: Provider) => void;
  onDuplicate: (provider: Provider) => void;
  onConfigureUsage?: (provider: Provider) => void;
  onOpenWebsite: (url: string) => void;
  onCreate?: () => void;
  isLoading?: boolean;
  onSetAsDefault?: (provider: Provider) => void;
}

export function ProviderList({
  providers,
  currentProviderId,
  appId,
  onSwitch,
  onEdit,
  onDelete,
  onRemoveFromConfig,
  onDuplicate,
  onConfigureUsage,
  onOpenWebsite,
  onCreate,
  isLoading = false,
  onSetAsDefault,
}: ProviderListProps) {
  const { t } = useTranslation();
  const queryClient = useQueryClient();
  const { checkProvider, isChecking } = useStreamCheck(appId);
  const { sortedProviders, sensors, handleDragEnd } = useDragSort(
    providers,
    appId,
  );
  const [searchTerm, setSearchTerm] = useState("");
  const [isSearchOpen, setIsSearchOpen] = useState(false);
  const searchInputRef = useRef<HTMLInputElement>(null);

  const { data: liveProviderIds = [] } = useQuery({
    queryKey: [`${appId}LiveProviderIds`],
    queryFn: () =>
      appId === "pi"
        ? providersApi.getPiLiveProviderIds()
        : providersApi.getOmpLiveProviderIds(),
  });

  const importMutation = useMutation({
    mutationFn: () =>
      appId === "pi"
        ? providersApi.importPiFromLive()
        : providersApi.importOmpFromLive(),
    onSuccess: async (count) => {
      await queryClient.invalidateQueries({ queryKey: ["providers", appId] });
      await queryClient.invalidateQueries({
        queryKey: [`${appId}LiveProviderIds`],
      });
      if (count > 0) {
        toast.success(
          t("provider.importCurrentDescription", {
            defaultValue: `已导入 ${count} 个 Provider`,
            count,
          }),
        );
      } else {
        toast.info(t("provider.noProviders"));
      }
    },
  });

  useEffect(() => {
    if (isSearchOpen) searchInputRef.current?.focus();
  }, [isSearchOpen]);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "f") {
        if (isTextEditableTarget(event.target)) return;
        event.preventDefault();
        setIsSearchOpen(true);
      }
      if (event.key === "Escape" && isSearchOpen) {
        setIsSearchOpen(false);
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isSearchOpen]);

  const filteredProviders = useMemo(() => {
    const keyword = searchTerm.trim().toLowerCase();
    if (!keyword) return sortedProviders;
    return sortedProviders.filter((provider) =>
      [
        provider.id,
        provider.name,
        provider.notes,
        provider.websiteUrl,
        (provider.settingsConfig as Record<string, unknown>).baseUrl,
      ].some((value) =>
        String(value ?? "")
          .toLowerCase()
          .includes(keyword),
      ),
    );
  }, [searchTerm, sortedProviders]);

  const handleTest = useCallback(
    (provider: Provider) => checkProvider(provider.id, provider.name),
    [checkProvider],
  );

  if (isLoading) {
    return (
      <div className="space-y-3 pt-4">
        {[0, 1, 2].map((index) => (
          <div
            key={index}
            className="h-28 w-full rounded-lg border border-dashed border-muted-foreground/40 bg-muted/40"
          />
        ))}
      </div>
    );
  }

  if (sortedProviders.length === 0) {
    return (
      <ProviderEmptyState
        appId={appId}
        onCreate={onCreate}
        onImport={() => importMutation.mutate()}
      />
    );
  }

  return (
    <div className="mt-4 space-y-4">
      <AnimatePresence>
        {isSearchOpen && (
          <motion.div
            initial={{ opacity: 0, y: -8, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={{ opacity: 0, y: -8, scale: 0.98 }}
            className="fixed left-1/2 top-[6.5rem] z-40 w-[min(90vw,26rem)] -translate-x-1/2 sm:left-auto sm:right-6 sm:translate-x-0"
          >
            <div className="rounded-2xl border border-white/10 bg-background/95 p-4 shadow-md shadow-black/20 backdrop-blur-md">
              <div className="relative flex items-center gap-2">
                <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                <Input
                  ref={searchInputRef}
                  value={searchTerm}
                  onChange={(event) => setSearchTerm(event.target.value)}
                  placeholder={t("provider.searchPlaceholder")}
                  className="pl-9 pr-12"
                />
                <Button
                  variant="ghost"
                  size="icon"
                  className="absolute right-1"
                  onClick={() => setIsSearchOpen(false)}
                >
                  <X className="h-4 w-4" />
                </Button>
              </div>
            </div>
          </motion.div>
        )}
      </AnimatePresence>

      {filteredProviders.length === 0 ? (
        <div className="rounded-lg border border-dashed border-border px-6 py-8 text-center text-sm text-muted-foreground">
          {t("provider.noSearchResults")}
        </div>
      ) : (
        <DndContext
          sensors={sensors}
          collisionDetection={closestCenter}
          onDragEnd={handleDragEnd}
        >
          <SortableContext
            items={filteredProviders.map((provider) => provider.id)}
            strategy={verticalListSortingStrategy}
          >
            <div className="space-y-3">
              {filteredProviders.map((provider) => (
                <SortableProviderCard
                  key={provider.id}
                  provider={provider}
                  isCurrent={provider.id === currentProviderId}
                  appId={appId}
                  isInConfig={liveProviderIds.includes(provider.id)}
                  onSwitch={onSwitch}
                  onEdit={onEdit}
                  onDelete={onDelete}
                  onRemoveFromConfig={onRemoveFromConfig}
                  onDuplicate={onDuplicate}
                  onConfigureUsage={onConfigureUsage}
                  onOpenWebsite={onOpenWebsite}
                  onTest={handleTest}
                  isTesting={isChecking(provider.id)}
                  onSetAsDefault={
                    onSetAsDefault ? () => onSetAsDefault(provider) : undefined
                  }
                />
              ))}
            </div>
          </SortableContext>
        </DndContext>
      )}
    </div>
  );
}

interface SortableProviderCardProps {
  provider: Provider;
  isCurrent: boolean;
  appId: AppId;
  isInConfig: boolean;
  onSwitch: (provider: Provider) => void;
  onEdit: (provider: Provider) => void;
  onDelete: (provider: Provider) => void;
  onRemoveFromConfig?: (provider: Provider) => void;
  onDuplicate: (provider: Provider) => void;
  onConfigureUsage?: (provider: Provider) => void;
  onOpenWebsite: (url: string) => void;
  onTest: (provider: Provider) => void;
  isTesting: boolean;
  onSetAsDefault?: () => void;
}

function SortableProviderCard(props: SortableProviderCardProps) {
  const {
    setNodeRef,
    attributes,
    listeners,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: props.provider.id });
  const style: CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  return (
    <div ref={setNodeRef} style={style}>
      <ProviderCard
        {...props}
        onConfigureUsage={props.onConfigureUsage ?? (() => undefined)}
        isDefaultModel={props.isCurrent}
        dragHandleProps={{ attributes, listeners, isDragging }}
      />
    </div>
  );
}
