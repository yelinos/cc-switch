import type { AppId } from "@/lib/api/types";
import type {
  McpServer,
  Provider,
  SessionMessage,
  SessionMeta,
  Settings,
} from "@/types";
import { deepClone } from "@/utils/deepClone";

type ProvidersByApp = Record<AppId, Record<string, Provider>>;
type CurrentProviderState = Record<AppId, string>;
type LiveProviderIdsByApp = Record<AppId, string[]>;

const piProvider = (id: string, name: string, sortIndex: number): Provider => ({
  id,
  name,
  settingsConfig: {
    baseUrl: "https://api.example.com/v1",
    apiKey: "test-key",
    api: "openai-completions",
    models: [{ id: `${id}-model`, name: `${name} Model` }],
  },
  category: sortIndex === 0 ? "official" : "custom",
  sortIndex,
  createdAt: Date.now() + sortIndex,
});

const createDefaultProviders = (): ProvidersByApp => ({
  pi: {
    "pi-1": piProvider("pi-1", "Pi Default", 0),
    "pi-2": piProvider("pi-2", "Pi Custom", 1),
  },
  omp: {
    "omp-1": piProvider("omp-1", "Oh My Pi Default", 0),
  },
});

const createDefaultCurrent = (): CurrentProviderState => ({
  pi: "pi-1",
  omp: "omp-1",
});

const createDefaultLiveProviderIds = (): LiveProviderIdsByApp => ({
  pi: ["pi-1"],
  omp: ["omp-1"],
});

const createDefaultSettings = (): Settings => ({
  showInTray: true,
  minimizeToTrayOnClose: true,
  language: "zh",
  visibleApps: { pi: true, omp: true },
  piConfigDir: "/home/mock/.pi/agent",
  ompConfigDir: "/home/mock/.omp/agent",
});

const sessionMessageKey = (providerId: string, sourcePath: string) =>
  `${providerId}:${sourcePath}`;

const createDefaultSessions = (): SessionMeta[] => {
  const now = Date.now();
  return [
    {
      providerId: "pi",
      sessionId: "pi-session-1",
      title: "Pi Session",
      summary: "Pi summary",
      projectDir: "/mock/pi",
      createdAt: now - 2000,
      lastActiveAt: now - 1000,
      sourcePath: "/mock/pi/session-1.jsonl",
      resumeCommand: "pi --session pi-session-1",
    },
    {
      providerId: "omp",
      sessionId: "omp-session-1",
      title: "Oh My Pi Session",
      summary: "OMP summary",
      projectDir: "/mock/omp",
      createdAt: now - 4000,
      lastActiveAt: now - 3000,
      sourcePath: "/mock/omp/session-1.jsonl",
      resumeCommand: "omp --resume omp-session-1",
    },
  ];
};

const createDefaultSessionMessages = (): Record<string, SessionMessage[]> => ({
  [sessionMessageKey("pi", "/mock/pi/session-1.jsonl")]: [
    { role: "user", content: "First Pi message", ts: Date.now() - 1000 },
  ],
  [sessionMessageKey("omp", "/mock/omp/session-1.jsonl")]: [
    { role: "user", content: "First OMP message", ts: Date.now() - 3000 },
  ],
});

const createDefaultMcpServers = (): Record<string, McpServer> => ({
  sample: {
    id: "sample",
    name: "Sample OMP Server",
    apps: { omp: true },
    server: { type: "stdio", command: "omp-server" },
    tags: ["test"],
  },
});

let providers = createDefaultProviders();
let current = createDefaultCurrent();
let liveProviderIds = createDefaultLiveProviderIds();
let settingsState = createDefaultSettings();
let appConfigDirOverride: string | null = null;
let sessionsState = createDefaultSessions();
let sessionMessagesState = createDefaultSessionMessages();
let mcpServers = createDefaultMcpServers();

const cloneProviders = (value: ProvidersByApp) =>
  deepClone(value) as ProvidersByApp;

export const resetProviderState = () => {
  providers = createDefaultProviders();
  current = createDefaultCurrent();
  liveProviderIds = createDefaultLiveProviderIds();
  settingsState = createDefaultSettings();
  appConfigDirOverride = null;
  sessionsState = createDefaultSessions();
  sessionMessagesState = createDefaultSessionMessages();
  mcpServers = createDefaultMcpServers();
};

export const getProviders = (app: AppId) =>
  cloneProviders(providers)[app] ?? {};

export const listProviders = (app: AppId) =>
  deepClone(providers[app] ?? {}) as Record<string, Provider>;

export const getCurrentProviderId = (app: AppId) => current[app] ?? "";

export const setCurrentProviderId = (app: AppId, providerId: string) => {
  current[app] = providerId;
};

export const getLiveProviderIds = (app: AppId) => [...liveProviderIds[app]];

export const addProvider = (app: AppId, provider: Provider) => {
  providers[app][provider.id] = deepClone(provider) as Provider;
};

export const updateProvider = (app: AppId, provider: Provider) => {
  providers[app][provider.id] = {
    ...providers[app][provider.id],
    ...(deepClone(provider) as Provider),
  };
};

export const deleteProvider = (app: AppId, providerId: string) => {
  delete providers[app][providerId];
  liveProviderIds[app] = liveProviderIds[app].filter((id) => id !== providerId);
  if (current[app] === providerId) {
    current[app] = Object.keys(providers[app])[0] ?? "";
  }
};

export const updateSortOrder = (
  app: AppId,
  updates: { id: string; sortIndex: number }[],
) => {
  for (const { id, sortIndex } of updates) {
    if (providers[app][id]) providers[app][id].sortIndex = sortIndex;
  }
};

export const importLiveProviders = (app: AppId) => {
  liveProviderIds[app] = Object.keys(providers[app]);
  return liveProviderIds[app].length;
};

export const getSettings = () => deepClone(settingsState) as Settings;

export const setSettings = (data: Partial<Settings>) => {
  settingsState = { ...settingsState, ...deepClone(data) };
};

export const getAppConfigDirOverride = () => appConfigDirOverride;

export const setAppConfigDirOverrideState = (value: string | null) => {
  appConfigDirOverride = value;
};

export const getMcpServers = () =>
  deepClone(mcpServers) as Record<string, McpServer>;

export const upsertMcpServer = (server: McpServer) => {
  mcpServers[server.id] = deepClone(server) as McpServer;
};

export const setMcpServerEnabled = (id: string, enabled: boolean) => {
  if (mcpServers[id]) {
    mcpServers[id] = {
      ...mcpServers[id],
      apps: { omp: enabled },
    };
  }
};

export const deleteMcpServer = (id: string) => {
  delete mcpServers[id];
};

export const listSessions = () => deepClone(sessionsState) as SessionMeta[];

export const getSessionMessages = (providerId: string, sourcePath: string) =>
  deepClone(
    sessionMessagesState[sessionMessageKey(providerId, sourcePath)] ?? [],
  ) as SessionMessage[];

export const deleteSession = (
  providerId: string,
  sessionId: string,
  sourcePath: string,
) => {
  sessionsState = sessionsState.filter(
    (session) =>
      !(
        session.providerId === providerId &&
        session.sessionId === sessionId &&
        session.sourcePath === sourcePath
      ),
  );
  delete sessionMessagesState[sessionMessageKey(providerId, sourcePath)];
  return true;
};
