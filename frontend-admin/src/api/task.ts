import api from './index'

export interface TaskItem {
  id: string
  name: string
  description: string
  script_id: string | null
  script_name: string | null
  schedule_type: string
  cron_expression: string
  scheduled_at: string | null
  parameters: Record<string, any>
  status: string
  priority: number
  max_retries: number
  timeout_seconds: number
  is_active: boolean
  created_by: string | null
  created_at: string
  updated_at: string
  dependencies: string[]
}

export interface CreateTaskParams {
  name: string
  description?: string
  script_id?: string
  schedule_type?: string
  cron_expression?: string
  scheduled_at?: string
  parameters?: Record<string, any>
  priority?: number
  max_retries?: number
  timeout_seconds?: number
  dependency_ids?: string[]
}

export interface UpdateTaskParams extends Partial<CreateTaskParams> {
  is_active?: boolean
}

export interface ExecuteTaskParams {
  parameters?: Record<string, any>
}

export const taskApi = {
  list: (params?: { page?: number; page_size?: number; keyword?: string; status?: string }) =>
    api.get<any, { data: { items: TaskItem[]; total: number; page: number; page_size: number } }>('/tasks', { params }),

  get: (id: string) =>
    api.get<any, { data: TaskItem }>(`/tasks/${id}`),

  create: (params: CreateTaskParams) =>
    api.post<any, { data: TaskItem }>('/tasks', params),

  update: (id: string, params: UpdateTaskParams) =>
    api.put<any, { data: TaskItem }>(`/tasks/${id}`, params),

  delete: (id: string) =>
    api.delete<any, { data: null }>(`/tasks/${id}`),

  execute: (id: string, params?: ExecuteTaskParams) =>
    api.post<any, { data: any }>(`/tasks/${id}/execute`, params || {}),

  cancel: (id: string) =>
    api.post<any, { data: null }>(`/tasks/${id}/cancel`),
}
