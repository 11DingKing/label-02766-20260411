import api from './index'

export interface WorkflowStep {
  type: 'task' | 'parallel' | 'sequential'
  task_id?: string
  steps?: WorkflowStep[]
}

export interface ExecuteWorkflowParams {
  name: string
  steps: WorkflowStep
  parameters?: Record<string, any>
}

export interface StepResult {
  task_id: string
  task_name: string
  status: string
  execution_id: string | null
  error: string | null
  duration_ms: number
}

export interface WorkflowResult {
  workflow_name: string
  status: string
  step_results: StepResult[]
  duration_ms: number
}

export const workflowApi = {
  execute: (params: ExecuteWorkflowParams) =>
    api.post<any, { data: WorkflowResult }>('/workflows/execute', params),
}
