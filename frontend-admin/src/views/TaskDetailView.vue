<template>
  <div class="task-detail-page" v-loading="loading">
    <div class="page-header animate-fade-in-up">
      <div>
        <el-breadcrumb>
          <el-breadcrumb-item :to="{ path: '/tasks' }">任务管理</el-breadcrumb-item>
          <el-breadcrumb-item>{{ task?.name }}</el-breadcrumb-item>
        </el-breadcrumb>
        <h1 class="page-title">{{ task?.name }}</h1>
      </div>
      <div class="header-actions">
        <el-button type="success" :disabled="!task?.script_id || task?.status === 'running'" @click="handleExecute">
          <el-icon><VideoPlay /></el-icon>执行任务
        </el-button>
        <el-button v-if="task?.status === 'running'" type="warning" @click="handleCancel">
          <el-icon><VideoPause /></el-icon>取消
        </el-button>
      </div>
    </div>

    <div class="detail-grid" v-if="task">
      <!-- Task Info -->
      <div class="card animate-fade-in-up" style="animation-delay: 80ms;">
        <h3 class="section-title">任务信息</h3>
        <div class="info-grid">
          <div class="info-item">
            <span class="info-label">状态</span>
            <el-tag :type="getStatusType(task.status)" effect="dark">{{ getStatusLabel(task.status) }}</el-tag>
          </div>
          <div class="info-item">
            <span class="info-label">调度类型</span>
            <span>{{ getStatusLabel(task.schedule_type) }}</span>
          </div>
          <div class="info-item">
            <span class="info-label">关联脚本</span>
            <router-link v-if="task.script_id" :to="`/scripts/${task.script_id}/edit`">{{ task.script_name }}</router-link>
            <span v-else class="text-muted">未绑定</span>
          </div>
          <div class="info-item">
            <span class="info-label">优先级</span>
            <span>{{ task.priority }}</span>
          </div>
          <div class="info-item" v-if="task.cron_expression">
            <span class="info-label">Cron 表达式</span>
            <code>{{ task.cron_expression }}</code>
          </div>
          <div class="info-item">
            <span class="info-label">超时时间</span>
            <span>{{ task.timeout_seconds }}s</span>
          </div>
          <div class="info-item">
            <span class="info-label">最大重试</span>
            <span>{{ task.max_retries }} 次</span>
          </div>
          <div class="info-item">
            <span class="info-label">创建时间</span>
            <span>{{ formatDate(task.created_at) }}</span>
          </div>
        </div>
        <div v-if="task.description" class="task-desc">
          <span class="info-label">描述</span>
          <p>{{ task.description }}</p>
        </div>
        <div v-if="Object.keys(task.parameters || {}).length" class="task-params">
          <span class="info-label">参数</span>
          <pre class="params-code">{{ JSON.stringify(task.parameters, null, 2) }}</pre>
        </div>
      </div>

      <!-- Execution History -->
      <div class="card animate-fade-in-up" style="animation-delay: 160ms;">
        <h3 class="section-title">执行历史</h3>
        <el-table :data="executions" stripe size="small" v-loading="execLoading">
          <el-table-column prop="status" label="状态" width="90">
            <template #default="{ row }">
              <el-tag size="small" :type="getStatusType(row.status)" effect="dark">{{ getStatusLabel(row.status) }}</el-tag>
            </template>
          </el-table-column>
          <el-table-column prop="trigger_type" label="触发方式" width="100">
            <template #default="{ row }">{{ getTriggerLabel(row.trigger_type) }}</template>
          </el-table-column>
          <el-table-column prop="started_at" label="开始时间" width="170">
            <template #default="{ row }">{{ formatDate(row.started_at) }}</template>
          </el-table-column>
          <el-table-column prop="duration_ms" label="耗时" width="90">
            <template #default="{ row }">{{ formatDuration(row.duration_ms) }}</template>
          </el-table-column>
          <el-table-column prop="output" label="输出" min-width="200">
            <template #default="{ row }">
              <span class="output-preview">{{ row.status === 'failed' ? row.error_message : row.output }}</span>
            </template>
          </el-table-column>
        </el-table>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'
import { taskApi, type TaskItem } from '@/api/task'
import { executionApi, type ExecutionLogItem } from '@/api/execution'
import { formatDate, formatDuration, getStatusType, getStatusLabel, getTriggerLabel, confirmAction } from '@/utils'

const route = useRoute()
const taskId = route.params.id as string

const task = ref<TaskItem | null>(null)
const executions = ref<ExecutionLogItem[]>([])
const loading = ref(false)
const execLoading = ref(false)

async function loadTask() {
  loading.value = true
  try {
    const res = await taskApi.get(taskId)
    task.value = res.data
  } finally {
    loading.value = false
  }
}

async function loadExecutions() {
  execLoading.value = true
  try {
    const res = await executionApi.list({ page_size: 20 })
    executions.value = res.data.items.filter((e: ExecutionLogItem) => e.task_id === taskId)
  } finally {
    execLoading.value = false
  }
}

async function handleExecute() {
  const ok = await confirmAction('确定执行此任务吗？')
  if (!ok) return
  try {
    await taskApi.execute(taskId)
    ElMessage.success('任务已触发执行')
    loadTask()
    loadExecutions()
  } catch {}
}

async function handleCancel() {
  await taskApi.cancel(taskId)
  ElMessage.success('任务已取消')
  loadTask()
}

onMounted(() => { loadTask(); loadExecutions() })
</script>

<style scoped>
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: var(--space-6);
}
.page-title {
  font-size: var(--text-2xl);
  margin-top: var(--space-2);
}
.header-actions {
  display: flex;
  gap: var(--space-2);
}

.detail-grid {
  display: flex;
  flex-direction: column;
  gap: var(--space-4);
}
.section-title {
  font-size: var(--text-base);
  margin-bottom: var(--space-4);
  padding-bottom: var(--space-3);
  border-bottom: 1px solid var(--color-border);
}

.info-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: var(--space-4);
}
.info-item {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}
.info-label {
  font-size: var(--text-xs);
  color: var(--color-text-muted);
  text-transform: uppercase;
  letter-spacing: 0.5px;
}
.text-muted { color: var(--color-text-muted); }

.task-desc, .task-params {
  margin-top: var(--space-4);
  padding-top: var(--space-4);
  border-top: 1px solid var(--color-border);
}
.task-desc p {
  margin-top: var(--space-2);
  color: var(--color-text-secondary);
}
.params-code {
  margin-top: var(--space-2);
  background: var(--color-bg-input);
  padding: var(--space-3);
  border-radius: var(--radius-md);
  font-family: var(--font-mono);
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
  overflow-x: auto;
}

.output-preview {
  font-family: var(--font-mono);
  font-size: var(--text-xs);
  color: var(--color-text-secondary);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
</style>
