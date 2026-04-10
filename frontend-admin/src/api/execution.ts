import api from './index'

export interface ExecutionLogItem {
  id: string
  task_id: string
  task_name: string | null
  script_id: string | null
  script_name: string | null
  script_version: number | null
  status: string
  started_at: string
  completed_at: string | null
  duration_ms: number | null
  output: string
  error_message: string
  parameters: Record<string, any>
  triggered_by: string | null
  trigger_type: string
}

export interface DashboardStats {
  total_tasks: number
  active_tasks: number
  total_scripts: number
  total_executions: number
  running_executions: number
  success_rate: number
  recent_executions: ExecutionLogItem[]
}

export const executionApi = {
  list: (params?: { page?: number; page_size?: number; keyword?: string; status?: string }) =>
    api.get<any, { data: { items: ExecutionLogItem[]; total: number; page: number; page_size: number } }>('/executions', { params }),

  get: (id: string) =>
    api.get<any, { data: ExecutionLogItem }>(`/executions/${id}`),

  getDashboardStats: () =>
    api.get<any, { data: DashboardStats }>('/dashboard/stats'),
}
