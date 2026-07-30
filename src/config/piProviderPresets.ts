import type { PiProviderConfig } from "@/types";
import type { ProviderCategory } from "@/types";

export interface PiProviderPreset {
  id: string;
  name: string;
  providerKey: string;
  websiteUrl: string;
  category: ProviderCategory;
  icon: string;
  settingsConfig: PiProviderConfig;
}

export const PI_API_PROTOCOLS = [
  { value: "openai-completions", label: "OpenAI Chat Completions" },
  { value: "openai-responses", label: "OpenAI Responses" },
  { value: "anthropic-messages", label: "Anthropic Messages" },
  { value: "google-generative-ai", label: "Google Generative AI" },
] as const;

export const piProviderPresets: PiProviderPreset[] = [
  {
    id: "openai-api",
    name: "OpenAI API",
    providerKey: "openai-api",
    websiteUrl: "https://platform.openai.com/api-keys",
    category: "official",
    icon: "openai",
    settingsConfig: {
      baseUrl: "https://api.openai.com/v1",
      apiKey: "",
      api: "openai-responses",
      models: [
        {
          id: "gpt-5.6-sol",
          name: "GPT-5.6 Sol",
          reasoning: true,
          input: ["text", "image"],
          contextWindow: 272000,
          maxTokens: 128000,
        },
      ],
    },
  },
  {
    id: "anthropic-api",
    name: "Anthropic API",
    providerKey: "anthropic-api",
    websiteUrl: "https://console.anthropic.com/settings/keys",
    category: "official",
    icon: "anthropic",
    settingsConfig: {
      baseUrl: "https://api.anthropic.com",
      apiKey: "",
      api: "anthropic-messages",
      models: [
        {
          id: "claude-sonnet-4-6",
          name: "Claude Sonnet 4.6",
          reasoning: true,
          input: ["text", "image"],
          contextWindow: 200000,
          maxTokens: 64000,
        },
      ],
    },
  },
  {
    id: "openrouter",
    name: "OpenRouter",
    providerKey: "openrouter",
    websiteUrl: "https://openrouter.ai/settings/keys",
    category: "aggregator",
    icon: "openrouter",
    settingsConfig: {
      baseUrl: "https://openrouter.ai/api/v1",
      apiKey: "",
      api: "openai-completions",
      models: [],
    },
  },
  {
    id: "deepseek",
    name: "DeepSeek",
    providerKey: "deepseek",
    websiteUrl: "https://platform.deepseek.com/api_keys",
    category: "cn_official",
    icon: "deepseek",
    settingsConfig: {
      baseUrl: "https://api.deepseek.com",
      apiKey: "",
      api: "openai-completions",
      models: [
        {
          id: "deepseek-chat",
          name: "DeepSeek Chat",
          reasoning: false,
          input: ["text"],
          contextWindow: 128000,
          maxTokens: 8192,
        },
        {
          id: "deepseek-reasoner",
          name: "DeepSeek Reasoner",
          reasoning: true,
          input: ["text"],
          contextWindow: 128000,
          maxTokens: 65536,
        },
      ],
    },
  },
  {
    id: "gemini-api",
    name: "Google AI Studio",
    providerKey: "google-ai-studio",
    websiteUrl: "https://aistudio.google.com/apikey",
    category: "official",
    icon: "gemini",
    settingsConfig: {
      baseUrl: "https://generativelanguage.googleapis.com/v1beta",
      apiKey: "",
      api: "google-generative-ai",
      models: [
        {
          id: "gemini-3-pro-preview",
          name: "Gemini 3 Pro Preview",
          reasoning: true,
          input: ["text", "image"],
          contextWindow: 1048576,
          maxTokens: 65536,
        },
      ],
    },
  },
];
