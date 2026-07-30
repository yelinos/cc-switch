import type { IconMetadata } from "@/types/icon";

export const iconMetadata: Record<string, IconMetadata> = {
  pi: {
    name: "pi",
    displayName: "Pi",
    category: "ai-provider",
    keywords: ["pi", "coding agent"],
    defaultColor: "#d946ef",
  },
  omp: {
    name: "omp",
    displayName: "Oh My Pi",
    category: "ai-provider",
    keywords: ["omp", "oh my pi"],
    defaultColor: "#a855f7",
  },
  openai: {
    name: "openai",
    displayName: "OpenAI",
    category: "ai-provider",
    keywords: ["openai", "chatgpt", "codex"],
    defaultColor: "#10a37f",
  },
  anthropic: {
    name: "anthropic",
    displayName: "Anthropic",
    category: "ai-provider",
    keywords: ["anthropic", "claude"],
    defaultColor: "#d97757",
  },
  openrouter: {
    name: "openrouter",
    displayName: "OpenRouter",
    category: "ai-provider",
    keywords: ["openrouter", "router"],
    defaultColor: "#6566f1",
  },
  deepseek: {
    name: "deepseek",
    displayName: "DeepSeek",
    category: "ai-provider",
    keywords: ["deepseek"],
    defaultColor: "#4d6bfe",
  },
  gemini: {
    name: "gemini",
    displayName: "Gemini",
    category: "ai-provider",
    keywords: ["gemini", "google"],
    defaultColor: "#3186ff",
  },
  grok: {
    name: "grok",
    displayName: "Grok",
    category: "ai-provider",
    keywords: ["grok", "xai"],
    defaultColor: "#111111",
  },
};

export function getIconMetadata(name: string): IconMetadata | undefined {
  return iconMetadata[name.toLowerCase()];
}

export function searchIcons(query: string): string[] {
  const keyword = query.trim().toLowerCase();
  return Object.values(iconMetadata)
    .filter((item) =>
      [item.name, item.displayName, ...item.keywords].some((value) =>
        value.toLowerCase().includes(keyword),
      ),
    )
    .map((item) => item.name);
}
