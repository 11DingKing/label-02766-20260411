<template>
  <div class="execution-log-page">
    <div class="page-header animate-fade-in-up">
      <div>
        <h1 class="page-title">执行日志</h1>
        <p class="page-desc">查看任务执行记录与输出</p>
      </div>
    </div>

    <div class="filters card animate-fade-in-up" style="animation-delay: 80ms;">
      <el-input v-model="keyword" placeholder="搜索任务名称..." clearable style="width: 260px;" @clear="loadData" @keyup.enter="loadData">
        <template #prefix><el-icon><Search /></el-icon></template>
      </el-input>
      <el-select v-model="statusFilter" placeholder="状态" clearable @change="loadData" style="width: 130px;">
        <el-option label="运行中" value="running" />
        <el-option label="已完成" value="completed" />
        <el-option label="失败" value="failed" />
        <el-option label="已取消" value="cancelled" />
      </el-select>
      <el-button @click="loadData"><el-icon><Refresh /></el-icon>刷新</el-button>
    </div>

    <div class="card animate-fade-in-up" style="animation-delay: 160ms;">
      <el-table :data="logs" v-loading="loading" stripe>
        <el-table-column prop="task_name" label="任务" min-width="140">
          <template #default="{ row }">
            <router-link v-if="row.task_id" :to="`/tasks/${row.task_id}`" class="link">{{ row.task_name || '未知' }}</router-link>
          </template>
        </el-table-column>
        <el-table-column prop="script_name" label="脚本" width="120">
          <template #default="{ row }">{{ row.script_name || '-' }}</template>
        </el-table-column>
        <el-table-column prop="status" label="状态" width="100">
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
        <el-table-column label="操作" width="80">
          <template #default="{ row }">
            <el-button size="small" type="primary" text @click="showDetail(row)">详情</el-button>
          </template>
        </el-table-column>
      </el-table>
      <div class="pagination-area">
        <el-pagination v-model:current-page="page" v-model:page-size="pageSize" :total="total" :page-sizes="[10, 20, 50]" layout="total, sizes, prev, pager, next" @current-change="loadData" @size-change="loadData" />
      </div>
    </div>

    <!-- Detail Drawer -->
    <el-drawer v-model="drawerVisible" title="执行详情" size="560px">
      <div v-if="selectedLog" class="detail-content">
        <div class="detail-info">
          <div class="detail-row"><span class="label">任务:</span><span>{{ selectedLog.task_name }}</span></div>
          <div class="detail-row"><span class="label">脚本:</span><span>{{ selectedLog.script_name }} v{{ selectedLog.script_version }}</span></div>
          <div class="detail-row"><span class="label">状态:</span><el-tag :type="getStatusType(selectedLog.status)" effect="dark" size="small">{{ getStatusLabel(selectedLog.status) }}</el-tag></div>
          <div class="detail-row"><span class="label">触发方式:</span><span>{{ getTriggerLabel(selectedLog.trigger_type) }}</span></div>
          <div class="detail-row"><span class="label">开始时间:</span><span>{{ formatDate(selectedLog.started_at) }}</span></div>
          <div class="detail-row"><span class="label">完成时间:</span><span>{{ formatDate(selectedLog.completed_at) }}</span></div>
          <div class="detail-row"><span class="label">耗时:</span><span>{{ formatDuration(selectedLog.duration_ms) }}</span></div>
        </div>
        <div class="detail-section" v-if="selectedLog.output">
          <h4>输出</h4>
          <pre class="output-block">{{ selectedLog.output }}</pre>
        </div>
        <div class="detail-section error-section" v-if="selectedLog.error_message">
          <h4>错误信息</h4>
          <pre class="output-block error">{{ selectedLog.error_message }}</pre>
        </div>
        <div class="detail-section" v-if="Object.keys(selectedLog.parameters || {}).length">
          <h4>参数</h4>
          <pre class="output-block">{{ JSON.stringify(selectedLog.parameters, null, 2) }}</pre>
        </div>
      </div>
    </el-drawer>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { executionApi, type ExecutionLogItem } from '@/api/execution'
import { formatDate, formatDuration, getStatusType, getStatusLabel, getTriggerLabel } from '@/utils'

const logs = ref<ExecutionLogItem[]>([])
const total = ref(0)
const page = ref(1)
const pageSize = ref(20)
const keyword = ref('')
const statusFilter = ref('')
const loading = ref(false)
const drawerVisible = ref(false)
const selectedLog = ref<ExecutionLogItem | null>(null)

async function loadData() {
  loading.value = true
  try {
    const res = await executionApi.list({ page: page.value, page_size: pageSize.value, keyword: keyword.value, status: statusFilter.value || undefined })
    logs.value = res.data.items
    total.value = res.data.total
  } finally {
    loading.value = false
  }
}

function showDetail(log: ExecutionLogItem) {
  selectedLog.value = log
  drawerVisible.value = true
}

onMounted(loadData)
</script>

<style scoped>
.page-header { margin-bottom: var(--space-4); }
.page-title { font-size: var(--text-2xl); margin-bottom: var(--space-1); }
.page-desc { color: var(--color-text-muted); font-size: var(--text-sm); }

.filters {
  display: flex;
  gap: var(--space-3);
  margin-bottom: var(--space-4);
  padding: var(--space-4) var(--space-6);
}

.link { color: var(--color-primary-light); }
.link:hover { text-decoration: underline; }

.pagination-area {
  display: flex;
  justify-content: flex-end;
  margin-top: var(--space-4);
}

.detail-content { padding: var(--space-2); }
.detail-info { margin-bottom: var(--space-6); }
.detail-row {
  display: flex;
  gap: var(--space-3);
  padding: var(--space-2) 0;
  border-bottom: 1px solid var(--color-border);
}
.detail-row .label {
  color: var(--color-text-muted);
  font-size: var(--text-sm);
  min-width: 80px;
}

.detail-section {
  margin-bottom: var(--space-4);
}
.detail-section h4 {
  font-size: var(--text-sm);
  margin-bottom: var(--space-2);
  color: var(--color-text-secondary);
}
.output-block {
  background: var(--color-bg-input);
  padding: var(--space-4);
  border-radius: var(--radius-md);
  font-family: var(--font-mono);
  font-size: var(--text-sm);
  color: var(--color-text-secondary);
  overflow: auto;
  max-height: 300px;
  white-space: pre-wrap;
}
.output-block.error {
  color: var(--color-error);
  border: 1px solid var(--color-error-bg);
}
</style>
