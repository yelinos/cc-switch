import { invoke } from "@tauri-apps/api/core";

export type ProfileScope = "pi" | "omp";

export interface PerApp<T> {
  pi: T;
  omp: T;
}

export interface ProfilePayload {
  providers: PerApp<string | null>;
  mcp: PerApp<string[] | null>;
  skills: PerApp<string[] | null>;
  prompts: PerApp<string | null>;
}

export interface Profile {
  id: string;
  name: string;
  payload: ProfilePayload;
  createdAt?: number;
  updatedAt?: number;
}

export interface CurrentProfileIds {
  pi: string | null;
  omp: string | null;
}

export interface ProfilesResponse {
  profiles: Profile[];
  currentIds: CurrentProfileIds;
}

export const profilesApi = {
  list: (): Promise<ProfilesResponse> => invoke("list_profiles"),
  create: (name: string, scope: ProfileScope): Promise<Profile> =>
    invoke("create_profile", { name, scope }),
  update: (
    id: string,
    options: { name?: string; resnapshot?: boolean; scope?: ProfileScope },
  ): Promise<Profile> => invoke("update_profile", { id, ...options }),
  delete: (id: string): Promise<void> => invoke("delete_profile", { id }),
  apply: (id: string, scope: ProfileScope): Promise<string[]> =>
    invoke("apply_profile", { id, scope }),
  clearCurrent: (scope: ProfileScope): Promise<void> =>
    invoke("clear_current_profile", { scope }),
};
