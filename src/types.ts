export type ProviderCategory =
  | "official"
  | "cn_official"
  | "cloud_provider"
  | "aggregator"
  | "third_party"
  | "custom";

export type UsageTemplateType = "custom" | "general" | "newapi";

export interface UsageScript {
  enabled: boolean;
  language: "javascript";
  code: string;
  timeout?: number;
  templateType?: UsageTemplateType;
  apiKey?: string;
  baseUrl?: string;
  accessToken?: string;
  userId?: string;
  autoQueryInterval?: number;
  autoIntervalMinutes?: number;
  request?: {
    url?: string;
    method?: string;
    headers?: Record<string, string>;
    body?: unknown;
  };
}

const DEFAULT_USAGE_SCRIPT: UsageScript = {
  enabled: false,
  language: "javascript",
  code: "",
  timeout: 10,
  autoQueryInterval: 5,
};

export function createUsageScript(
  overrides?: Partial<UsageScript>,
): UsageScript {
  return { ...DEFAULT_USAGE_SCRIPT, ...overrides };
}

export interface UsageData {
  planName?: string;
  extra?: string;
  isValid?: boolean;
  invalidMessage?: string;
  total?: number;
  used?: number;
  remaining?: number;
  unit?: string;
}

export interface UsageResult {
  success: boolean;
  data?: UsageData[];
  error?: string;
}

export interface AuthBinding {
  source: "provider_config" | "managed_account";
  authProvider?: string;
  accountId?: string;
}

export interface ProviderMeta {
  usage_script?: UsageScript;
  authBinding?: AuthBinding;
  isPartner?: boolean;
  [key: string]: unknown;
}

export interface Provider {
  id: string;
  name: string;
  settingsConfig: Record<string, unknown>;
  websiteUrl?: string;
  category?: ProviderCategory;
  createdAt?: number;
  sortIndex?: number;
  notes?: string;
  meta?: ProviderMeta;
  icon?: string;
  iconColor?: string;
}

export interface PiModel {
  id: string;
  name: string;
  alias?: string;
  reasoning?: boolean;
  input?: string[];
  cost?: {
    input: number;
    output: number;
    cacheRead?: number;
    cacheWrite?: number;
  };
  contextWindow?: number;
  maxTokens?: number;
  compat?: { maxTokensField?: string };
}

export interface PiProviderConfig {
  baseUrl?: string;
  apiKey?: string;
  api?: string;
  models?: PiModel[];
  headers?: Record<string, string>;
  authHeader?: boolean;
  compat?: Record<string, unknown>;
  [key: string]: unknown;
}

export type SkillSyncMethod = "auto" | "symlink" | "copy";
export type SkillStorageLocation = "pi_switch" | "unified";

export interface VisibleApps {
  pi: boolean;
  omp: boolean;
}

export interface WebDavSyncStatus {
  lastSyncAt?: number | null;
  lastError?: string | null;
  lastErrorSource?: string | null;
  lastRemoteEtag?: string | null;
  lastLocalManifestHash?: string | null;
  lastRemoteManifestHash?: string | null;
}

export interface WebDavSyncSettings {
  enabled?: boolean;
  autoSync?: boolean;
  baseUrl?: string;
  username?: string;
  password?: string;
  remoteRoot?: string;
  profile?: string;
  status?: WebDavSyncStatus;
}

export interface S3SyncSettings {
  enabled?: boolean;
  autoSync?: boolean;
  region?: string;
  bucket?: string;
  accessKeyId?: string;
  secretAccessKey?: string;
  endpoint?: string;
  remoteRoot?: string;
  profile?: string;
  status?: WebDavSyncStatus;
}

export interface RemoteSnapshotInfo {
  deviceName: string;
  createdAt: string;
  snapshotId: string;
  version: number;
  protocolVersion: number;
  dbCompatVersion?: number | null;
  compatible: boolean;
  artifacts: string[];
  layout: "current" | "legacy";
  remotePath: string;
}

export interface Settings {
  showInTray: boolean;
  minimizeToTrayOnClose: boolean;
  useAppWindowControls?: boolean;
  launchOnStartup?: boolean;
  silentStartup?: boolean;
  firstRunNoticeConfirmed?: boolean;
  autoSyncConfirmed?: boolean;
  language?: "en" | "zh";
  visibleApps?: VisibleApps;
  piConfigDir?: string;
  ompConfigDir?: string;
  skillSyncMethod?: SkillSyncMethod;
  skillStorageLocation?: SkillStorageLocation;
  webdavSync?: WebDavSyncSettings;
  s3Sync?: S3SyncSettings;
  backupIntervalHours?: number;
  backupRetainCount?: number;
  preferredTerminal?: string;
}

export interface SessionMeta {
  providerId: string;
  sessionId: string;
  title?: string;
  summary?: string;
  projectDir?: string | null;
  createdAt?: number;
  lastActiveAt?: number;
  sourcePath?: string;
  resumeCommand?: string;
}

export interface SessionMessage {
  role: string;
  content: string;
  ts?: number;
}

export interface McpServerSpec {
  type?: "stdio" | "http" | "sse";
  command?: string;
  args?: string[];
  env?: Record<string, string>;
  cwd?: string;
  url?: string;
  headers?: Record<string, string>;
  [key: string]: unknown;
}

export interface McpApps {
  omp: boolean;
}

export interface McpServer {
  id: string;
  name: string;
  server: McpServerSpec;
  apps: McpApps;
  description?: string;
  tags?: string[];
  homepage?: string;
  docs?: string;
  source?: string;
}

export type McpServersMap = Record<string, McpServer>;
