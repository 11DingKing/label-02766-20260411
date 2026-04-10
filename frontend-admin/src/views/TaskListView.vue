<template>
  <div class="task-list-page">
    <div class="page-header animate-fade-in-up">
      <div>
        <h1 class="page-title">任务管理</h1>
        <p class="page-desc">创建、编辑和管理任务</p>
      </div>
      <div style="display: flex; gap: 8px;">
        <el-button type="success" @click="showWorkflowDialog = true">
          <el-icon><Connection /></el-icon>工作流编排
        </el-button>
        <el-button type="primary" @click="showCreateDialog = true">
          <el-icon><Plus /></el-icon>创建任务
        </el-button>
      </div>
    </div>

    <!-- Filters -->
    <div class="filters card animate-fade-in-up" style="animation-delay: 80ms;">
      <el-input v-model="keyword" placeholder="搜索任务名称..." clearable style="width: 260px;" @clear="loadData" @keyup.enter="loadData">
        <template #prefix><el-icon><Search /></el-icon></template>
      </el-input>
      <el-select v-model="statusFilter" placeholder="状态筛选" clearable @change="loadData" style="width: 140px;">
        <el-option label="空闲" value="idle" />
        <el-option label="运行中" value="running" />
        <el-option label="失败" value="failed" />
      </el-select>
      <el-button @click="loadData"><el-icon><Refresh /></el-icon>刷新</el-button>
    </div>

    <!-- Table -->
    <div class="card animate-fade-in-up" style="animation-delay: 160ms;">
      <el-table :data="tasks" v-loading="loading" stripe>
        <el-table-column prop="name" label="任务名称" min-width="160">
          <template #default="{ row }">
            <router-link :to="`/tasks/${row.id}`" class="task-link">{{ row.name }}</router-link>
          </template>
        </el-table-column>
        <el-table-column prop="script_name" label="关联脚本" width="140">
          <template #default="{ row }">
            <span v-if="row.script_name">{{ row.script_name }}</span>
            <span v-else class="text-muted">未绑定</span>
          </template>
        </el-table-column>
        <el-table-column prop="schedule_type" label="调度类型" width="100">
          <template #default="{ row }">
            <el-tag size="small" effect="plain">{{ getStatusLabel(row.schedule_type) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="status" label="状态" width="100">
          <template #default="{ row }">
            <el-tag size="small" :type="getStatusType(row.status)" effect="dark">{{ getStatusLabel(row.status) }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="priority" label="优先级" width="80" align="center" />
        <el-table-column prop="updated_at" label="更新时间" width="170">
          <template #default="{ row }">{{ formatDate(row.updated_at) }}</template>
        </el-table-column>
        <el-table-column label="操作" width="200" fixed="right">
          <template #default="{ row }">
            <el-button size="small" type="success" text :disabled="!row.script_id || row.status === 'running'" @click="handleExecute(row)">
              <el-icon><VideoPlay /></el-icon>执行
            </el-button>
            <el-button size="small" type="primary" text @click="handleEdit(row)">
              <el-icon><Edit /></el-icon>编辑
            </el-button>
            <el-button size="small" type="danger" text @click="handleDelete(row)">
              <el-icon><Delete /></el-icon>
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="pagination-area">
        <el-pagination
          v-model:current-page="page"
          v-model:page-size="pageSize"
          :total="total"
          :page-sizes="[10, 20, 50]"
          layout="total, sizes, prev, pager, next"
          @current-change="loadData"
          @size-change="loadData"
        />
      </div>
    </div>

    <!-- Create/Edit Dialog -->
    <el-dialog v-model="showCreateDialog" :title="editingTask ? '编辑任务' : '创建任务'" width="560px" destroy-on-close>
      <el-form :model="taskForm" label-width="100px" ref="taskFormRef" :rules="taskRules">
        <el-form-item label="任务名称" prop="name">
          <el-input v-model="taskForm.name" placeholder="输入任务名称" />
        </el-form-item>
        <el-form-item label="描述">
          <el-input v-model="taskForm.description" type="textarea" :rows="3" placeholder="任务描述（可选）" />
        </el-form-item>
        <el-form-item label="关联脚本">
          <el-select v-model="taskForm.script_id" placeholder="选择脚本" clearable filterable style="width: 100%;">
            <el-option v-for="s in scriptOptions" :key="s.id" :label="s.name" :value="s.id" />
          </el-select>
        </el-form-item>
        <el-form-item label="调度类型">
          <el-select v-model="taskForm.schedule_type" style="width: 100%;">
            <el-option label="手动" value="manual" />
            <el-option label="一次性" value="one_time" />
            <el-option label="循环" value="recurring" />
          </el-select>
        </el-form-item>
        <el-form-item label="Cron 表达式" v-if="taskForm.schedule_type === 'recurring'">
          <el-input v-model="taskForm.cron_expression" placeholder="例: 0 0 * * * * (每小时)" />
        </el-form-item>
        <el-form-item label="计划执行时间" v-if="taskForm.schedule_type === 'one_time'">
          <el-date-picker
            v-model="taskForm.scheduled_at"
            type="datetime"
            placeholder="选择执行时间"
            value-format="YYYY-MM-DDTHH:mm:ssZ"
            style="width: 100%;"
          />
        </el-form-item>
        <el-form-item label="依赖任务">
          <el-select v-model="taskForm.dependency_ids" multiple filterable clearable placeholder="选择前置依赖任务" style="width: 100%;">
            <el-option
              v-for="t in availableDependencyTasks"
              :key="t.id"
              :label="t.name"
              :value="t.id"
            />
          </el-select>
        </el-form-item>
        <el-form-item label="优先级">
          <el-input-number v-model="taskForm.priority" :min="0" :max="100" />
        </el-form-item>
        <el-form-item label="最大重试">
          <el-input-number v-model="taskForm.max_retries" :min="0" :max="10" />
        </el-form-item>
        <el-form-item label="超时(秒)">
          <el-input-number v-model="taskForm.timeout_seconds" :min="10" :max="3600" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showCreateDialog = false">取消</el-button>
        <el-button type="primary" :loading="submitting" @click="handleSubmit">{{ editingTask ? '保存' : '创建' }}</el-button>
      </template>
    </el-dialog>

    <!-- Workflow Dialog -->
    <el-dialog v-model="showWorkflowDialog" title="工作流编排执行" width="720px" destroy-on-close class="workflow-dialog">
      <el-form :model="workflowForm" label-width="100px">
        <el-form-item label="工作流名称">
          <el-input v-model="workflowForm.name" placeholder="为本次工作流命名" />
        </el-form-item>
      </el-form>

      <div class="workflow-stages">
        <div class="workflow-stages-header">
          <span class="workflow-stages-title">执行阶段</span>
          <el-button size="small" type="primary" text @click="addWorkflowStage">
            <el-icon><Plus /></el-icon>添加阶段
          </el-button>
        </div>
        <div class="workflow-stages-hint">各阶段按从上到下的顺序依次执行，前一阶段全部完成后才进入下一阶段。每个阶段内的任务可选择并行或串行模式。</div>

        <div v-for="(stage, idx) in workflowForm.stages" :key="idx" class="workflow-stage-card">
          <div class="workflow-stage-header">
            <span class="workflow-stage-label">阶段 {{ idx + 1 }}</span>
            <el-radio-group v-model="stage.mode" size="small">
              <el-radio-button value="parallel">并行</el-radio-button>
              <el-radio-button value="sequential">串行</el-radio-button>
            </el-radio-group>
            <el-button size="small" type="danger" text @click="removeWorkflowStage(idx)" :disabled="workflowForm.stages.length <= 1">
              <el-icon><Delete /></el-icon>
            </el-button>
          </div>
          <el-select v-model="stage.task_ids" multiple filterable placeholder="选择本阶段要执行的任务" style="width: 100%;">
            <el-option v-for="t in allTasks" :key="t.id" :label="t.name" :value="t.id">
              <span>{{ t.name }}</span>
              <span style="color: var(--color-text-muted); font-size: 12px; margin-left: 8px;">{{ t.script_name || '未绑定脚本' }}</span>
            </el-option>
          </el-select>
          <div class="workflow-hint">
            <template v-if="stage.mode === 'parallel'">本阶段任务将同时并发执行，全部完成后进入下一阶段。</template>
            <template v-else>本阶段任务将按顺序依次执行，前一个成功后才执行下一个。</template>
          </div>
        </div>
      </div>

      <div v-if="workflowResult" class="workflow-result">
        <el-alert :title="`工作流 ${workflowResult.status === 'completed' ? '执行成功' : '部分失败'}`"
          :type="workflowResult.status === 'completed' ? 'success' : 'warning'" show-icon :closable="false" style="margin-bottom: 12px;">
          <span>耗时 {{ workflowResult.duration_ms }}ms</span>
        </el-alert>
        <el-table :data="workflowResult.step_results" size="small" stripe>
          <el-table-column prop="task_name" label="任务" />
          <el-table-column prop="status" label="状态" width="100">
            <template #default="{ row }">
              <el-tag size="small" :type="row.status === 'completed' ? 'success' : 'danger'" effect="dark">{{ getStatusLabel(row.status) }}</el-tag>
            </template>
          </el-table-column>
          <el-table-column prop="duration_ms" label="耗时(ms)" width="100" />
          <el-table-column prop="error" label="错误" min-width="160">
            <template #default="{ row }">{{ row.error || '-' }}</template>
          </el-table-column>
        </el-table>
      </div>
      <template #footer>
        <el-button @click="showWorkflowDialog = false; workflowResult = null">关闭</el-button>
        <el-button type="primary" :loading="workflowExecuting" :disabled="!canExecuteWorkflow" @click="handleWorkflowExecute">
          执行工作流
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { ElMessage, type FormInstance, type FormRules } from 'element-plus'
import { taskApi, type TaskItem, type CreateTaskParams } from '@/api/task'
import { scriptApi, type ScriptItem } from '@/api/script'
import { workflowApi, type WorkflowResult, type WorkflowStep } from '@/api/workflow'
import { formatDate, getStatusType, getStatusLabel, confirmAction } from '@/utils'

const tasks = ref<TaskItem[]>([])
const total = ref(0)
const page = ref(1)
const pageSize = ref(20)
const keyword = ref('')
const statusFilter = ref('')
const loading = ref(false)
const showCreateDialog = ref(false)
const editingTask = ref<TaskItem | null>(null)
const submitting = ref(false)
const scriptOptions = ref<ScriptItem[]>([])
const taskFormRef = ref<FormInstance>()

const taskForm = reactive<CreateTaskParams>({
  name: '',
  description: '',
  script_id: undefined,
  schedule_type: 'manual',
  cron_expression: '',
  scheduled_at: undefined,
  priority: 0,
  max_retries: 0,
  timeout_seconds: 300,
  dependency_ids: [],
})

const allTasks = ref<TaskItem[]>([])

const availableDependencyTasks = computed(() => {
  const currentId = editingTask.value?.id
  return allTasks.value.filter(t => t.id !== currentId)
})

const taskRules: FormRules = {
  name: [{ required: true, message: '请输入任务名称', trigger: 'blur' }],
}

async function loadData() {
  loading.value = true
  try {
    const res = await taskApi.list({ page: page.value, page_size: pageSize.value, keyword: keyword.value, status: statusFilter.value || undefined })
    tasks.value = res.data.items
    total.value = res.data.total
  } finally {
    loading.value = false
  }
}

async function loadScripts() {
  try {
    const res = await scriptApi.list({ page_size: 100 })
    scriptOptions.value = res.data.items
  } catch {}
}

async function loadAllTasks() {
  try {
    const res = await taskApi.list({ page_size: 200 })
    allTasks.value = res.data.items
  } catch {}
}

function handleEdit(task: TaskItem) {
  editingTask.value = task
  Object.assign(taskForm, {
    name: task.name,
    description: task.description,
    script_id: task.script_id || undefined,
    schedule_type: task.schedule_type,
    cron_expression: task.cron_expression,
    scheduled_at: task.scheduled_at || undefined,
    priority: task.priority,
    max_retries: task.max_retries,
    timeout_seconds: task.timeout_seconds,
    dependency_ids: task.dependencies || [],
  })
  showCreateDialog.value = true
}

async function handleSubmit() {
  const valid = await taskFormRef.value?.validate().catch(() => false)
  if (!valid) return

  submitting.value = true
  try {
    if (editingTask.value) {
      await taskApi.update(editingTask.value.id, taskForm)
      ElMessage.success('任务更新成功')
    } else {
      await taskApi.create(taskForm)
      ElMessage.success('任务创建成功')
    }
    showCreateDialog.value = false
    editingTask.value = null
    resetForm()
    loadData()
  } finally {
    submitting.value = false
  }
}

async function handleDelete(task: TaskItem) {
  const ok = await confirmAction(`确定删除任务「${task.name}」吗？此操作不可撤销。`)
  if (!ok) return
  await taskApi.delete(task.id)
  ElMessage.success('任务已删除')
  loadData()
}

async function handleExecute(task: TaskItem) {
  const ok = await confirmAction(`确定执行任务「${task.name}」吗？`)
  if (!ok) return
  try {
    await taskApi.execute(task.id)
    ElMessage.success('任务已触发执行')
    loadData()
  } catch {}
}

function resetForm() {
  Object.assign(taskForm, { name: '', description: '', script_id: undefined, schedule_type: 'manual', cron_expression: '', scheduled_at: undefined, priority: 0, max_retries: 0, timeout_seconds: 300, dependency_ids: [] })
}

// Workflow orchestration
interface WorkflowStage {
  mode: 'parallel' | 'sequential'
  task_ids: string[]
}

const showWorkflowDialog = ref(false)
const workflowExecuting = ref(false)
const workflowResult = ref<WorkflowResult | null>(null)
const workflowForm = reactive({
  name: '',
  stages: [{ mode: 'parallel', task_ids: [] }] as WorkflowStage[],
})

const canExecuteWorkflow = computed(() => {
  return workflowForm.name && workflowForm.stages.some(s => s.task_ids.length > 0)
})

function addWorkflowStage() {
  workflowForm.stages.push({ mode: 'parallel', task_ids: [] })
}

function removeWorkflowStage(idx: number) {
  if (workflowForm.stages.length > 1) {
    workflowForm.stages.splice(idx, 1)
  }
}

function buildWorkflowSteps(): WorkflowStep {
  const stageSteps = workflowForm.stages
    .filter(s => s.task_ids.length > 0)
    .map(stage => {
      const taskSteps: WorkflowStep[] = stage.task_ids.map(id => ({ type: 'task' as const, task_id: id }))
      if (taskSteps.length === 1) return taskSteps[0]
      return { type: stage.mode as 'parallel' | 'sequential', steps: taskSteps }
    })
  if (stageSteps.length === 1) return stageSteps[0]
  return { type: 'sequential', steps: stageSteps }
}

async function handleWorkflowExecute() {
  if (!canExecuteWorkflow.value) return
  workflowExecuting.value = true
  workflowResult.value = null
  try {
    const steps = buildWorkflowSteps()
    const res = await workflowApi.execute({ name: workflowForm.name, steps })
    workflowResult.value = res.data
    ElMessage.success('工作流执行完成')
    loadData()
  } catch {
    // error handled by interceptor
  } finally {
    workflowExecuting.value = false
  }
}

onMounted(() => { loadData(); loadScripts(); loadAllTasks() })
</script>

<style scoped>
.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  margin-bottom: var(--space-4);
}
.page-title { font-size: var(--text-2xl); margin-bottom: var(--space-1); }
.page-desc { color: var(--color-text-muted); font-size: var(--text-sm); }

.filters {
  display: flex;
  gap: var(--space-3);
  align-items: center;
  margin-bottom: var(--space-4);
  padding: var(--space-4) var(--space-6);
}

.task-link {
  color: var(--color-primary-light);
  font-weight: var(--font-medium);
}
.task-link:hover { text-decoration: underline; }

.text-muted { color: var(--color-text-muted); font-size: var(--text-sm); }

.pagination-area {
  display: flex;
  justify-content: flex-end;
  margin-top: var(--space-4);
}

.workflow-stages {
  margin: 0 0 16px;
  padding: 12px;
  border: 1px solid var(--color-border);
  border-radius: var(--radius-lg);
  background: linear-gradient(180deg, rgba(99, 102, 241, 0.08), rgba(15, 23, 42, 0.02));
}

.workflow-stages-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 4px;
}

.workflow-stages-title {
  font-weight: 500;
  font-size: 14px;
}

.workflow-stages-hint {
  font-size: 12px;
  color: var(--color-text-muted);
  margin-bottom: 12px;
  padding: 8px 10px;
  border-radius: var(--radius-md);
  background: rgba(15, 23, 42, 0.45);
  border: 1px dashed var(--color-border-hover);
}

.workflow-stage-card {
  position: relative;
  border: 1px solid var(--color-border);
  border-radius: 8px;
  padding: 12px 16px;
  margin-bottom: 10px;
  overflow: hidden;
  background:
    linear-gradient(135deg, rgba(99, 102, 241, 0.12), rgba(139, 92, 246, 0.06)),
    var(--color-bg-elevated);
  box-shadow: var(--shadow-sm);
  transition:
    border-color var(--transition-fast),
    transform var(--transition-fast),
    box-shadow var(--transition-fast);
}

.workflow-stage-card::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  width: 3px;
  height: 100%;
  background: linear-gradient(180deg, var(--color-primary), var(--color-secondary));
  opacity: 0.8;
}

.workflow-stage-card:hover {
  border-color: var(--color-border-active);
  transform: translateY(-1px);
  box-shadow: var(--shadow-md);
}

.workflow-stage-header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 10px;
}

.workflow-stage-label {
  font-weight: 500;
  font-size: 13px;
  min-width: 50px;
}

.workflow-hint {
  margin-top: 6px;
  font-size: 12px;
  color: var(--color-text-secondary);
}

.workflow-result {
  margin-top: 16px;
  padding: 14px;
  border-radius: var(--radius-lg);
  border: 1px solid var(--color-border);
  background: linear-gradient(180deg, rgba(99, 102, 241, 0.06), rgba(30, 41, 59, 0.6));
}

:deep(.workflow-dialog),
:deep(.workflow-dialog .el-dialog) {
  background:
    radial-gradient(120% 100% at 10% 0%, rgba(99, 102, 241, 0.16), rgba(30, 41, 59, 0)),
    var(--color-bg-card);
  border: 1px solid var(--color-border-hover);
  box-shadow: var(--shadow-xl), 0 0 0 1px rgba(99, 102, 241, 0.12) inset;
}

:deep(.workflow-dialog .el-dialog__header) {
  border-bottom: 1px solid var(--color-border);
  padding-bottom: 14px;
}

:deep(.workflow-dialog .el-dialog__body) {
  padding-top: 14px;
}

:deep(.workflow-dialog .el-dialog__footer) {
  border-top: 1px solid var(--color-border);
  padding-top: 14px;
}

@media (prefers-reduced-motion: reduce) {
  .workflow-stage-card {
    transition: border-color var(--transition-fast), box-shadow var(--transition-fast);
  }
  .workflow-stage-card:hover {
    transform: none;
  }
}
</style>
