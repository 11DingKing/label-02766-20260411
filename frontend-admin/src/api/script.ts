import api from './index'

export interface ScriptItem {
  id: string
  name: string
  description: string
  content: string
  version: number
  is_active: boolean
  created_by: string | null
  created_at: string
  updated_at: string
}

export interface ScriptVersionItem {
  id: string
  script_id: string
  version: number
  content: string
  change_note: string
  created_by: string | null
  created_at: string
}

export interface CreateScriptParams {
  name: string
  description?: string
  content: string
}

export interface UpdateScriptParams {
  name?: string
  description?: string
  content?: string
  change_note?: string
}

export interface TestScriptParams {
  content?: string
  parameters?: Record<string, any>
}

export interface TestScriptResult {
  success: boolean
  output: string
  error: string | null
  duration_ms: number
}

export const scriptApi = {
  list: (params?: { page?: number; page_size?: number; keyword?: string }) =>
    api.get<any, { data: { items: ScriptItem[]; total: number; page: number; page_size: number } }>('/scripts', { params }),

  get: (id: string) =>
    api.get<any, { data: ScriptItem }>(`/scripts/${id}`),

  create: (params: CreateScriptParams) =>
    api.post<any, { data: ScriptItem }>('/scripts', params),

  update: (id: string, params: UpdateScriptParams) =>
    api.put<any, { data: ScriptItem }>(`/scripts/${id}`, params),

  delete: (id: string) =>
    api.delete<any, { data: null }>(`/scripts/${id}`),

  test: (id: string, params?: TestScriptParams) =>
    api.post<any, { data: TestScriptResult }>(`/scripts/${id}/test`, params || {}),

  getVersions: (id: string) =>
    api.get<any, { data: ScriptVersionItem[] }>(`/scripts/${id}/versions`),

  rollback: (id: string, version: number) =>
    api.post<any, { data: ScriptItem }>(`/scripts/${id}/rollback/${version}`),
}
